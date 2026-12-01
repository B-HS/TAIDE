use std::io::{Read, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{FileTypeExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use taide_model::agent::ExternalOpenRequest;
use taide_model::app_event::AppEvent;
use taide_runtime::AppServices;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt};

use crate::bootstrap::{DataScope, PRODUCT_IDENTIFIER};

/// How long a second launch waits for the running instance to confirm the relay.
pub const RELAY_ACK_TIMEOUT: Duration = Duration::from_secs(5);
/// How long the running instance waits for a relayed argument line.
pub const RELAY_READ_TIMEOUT: Duration = Duration::from_secs(2);
/// Largest relayed argument line, newline included.
pub const MAX_RELAY_BYTES: usize = 64 * 1024;
const SOCKET_MODE: u32 = 0o600;
const RELAY_ACK: u8 = 1;
const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;
const TAURI_SOCKET_DIRECTORY: &str = "/tmp";
const TAURI_SOCKET_SUFFIX: &str = "_si.sock";
const TAURI_IDENTIFIER_SEPARATORS: [char; 2] = ['.', '-'];
const TAURI_IDENTIFIER_REPLACEMENT: &str = "_";
const TAURI_CWD_SEPARATOR: &str = "\0\0";
const TAURI_ARGUMENT_SEPARATOR: &str = "\0";

fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(FNV_OFFSET_BASIS, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(FNV_PRIME)
    })
}

/// The per-data-directory relay socket, kept under the OS temporary directory because a data
/// directory path can exceed the `sun_path` limit.
pub fn socket_path(data_dir: &Path) -> PathBuf {
    std::env::temp_dir().join(format!(
        "taide-native-{:016x}.sock",
        fnv1a(data_dir.as_os_str().as_bytes())
    ))
}

/// Removes the relay socket file when the first instance ends.
#[derive(Debug)]
pub struct SocketFile(PathBuf);

impl Drop for SocketFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// The outcome of claiming a data directory, as `tauri-plugin-single-instance` decides it.
#[derive(Debug)]
pub enum Claim {
    /// This launch owns the data directory and serves later launches.
    Primary(UnixListener, SocketFile),
    /// A running instance accepted this launch's arguments; this launch ends without a window.
    Relayed,
    /// Neither relay nor claim worked; this launch runs alone.
    Unavailable,
}

/// The socket `tauri-plugin-single-instance` 2.4.3 serves on macOS without its `semver` feature:
/// `/tmp/<identifier with '.' and '-' as '_'>_si.sock`.
pub fn tauri_socket_path(identifier: &str) -> PathBuf {
    Path::new(TAURI_SOCKET_DIRECTORY).join(format!(
        "{}{TAURI_SOCKET_SUFFIX}",
        identifier.replace(TAURI_IDENTIFIER_SEPARATORS, TAURI_IDENTIFIER_REPLACEMENT)
    ))
}

/// The Tauri app's socket for a launch that owns the product data directory. An isolated
/// `--data-dir` launch never shares data with the Tauri app, so it has none.
pub fn tauri_relay_socket(scope: DataScope) -> Option<PathBuf> {
    (scope == DataScope::Product).then(|| tauri_socket_path(PRODUCT_IDENTIFIER))
}

/// The Tauri app's single-instance socket and what this launch reports there, as the Tauri app's
/// own second launch does: its working directory and program path.
pub struct TauriRelay<'a> {
    pub socket: &'a Path,
    pub cwd: &'a str,
    pub program: &'a str,
}

/// How a relay socket frames its request.
#[derive(Clone, Copy, Debug)]
pub enum Protocol {
    /// Native launches: one JSON argument line, answered with an acknowledgement byte.
    Native,
    /// `tauri-plugin-single-instance` on macOS: the working directory, `\0\0`, then the
    /// `\0`-joined argv including the program, until the writer closes. Nothing is answered.
    Tauri,
}

impl Protocol {
    fn task_name(self) -> &'static str {
        match self {
            Self::Native => "native-single-instance",
            Self::Tauri => "native-tauri-single-instance",
        }
    }
}

/// The relay sockets a launch serves once it runs.
#[derive(Debug, Default)]
pub struct Relays {
    pub native: Option<UnixListener>,
    pub tauri: Option<UnixListener>,
}

/// Starts a launch. A running native instance of the same data directory takes the arguments
/// first. Then, when `tauri` is given (the product data directory), a running Tauri app takes
/// them in its own second-launch format. Otherwise this launch claims both sockets, so a later
/// Tauri launch hands its arguments here and ends, and keeps their socket files until it ends.
/// `None` when a running instance took the launch and this one ends without a window.
pub fn start(
    native: &Path,
    tauri: Option<TauriRelay<'_>>,
    arguments: &[String],
) -> Option<(Relays, Vec<SocketFile>)> {
    let mut relays = Relays::default();
    let mut sockets = Vec::new();
    match acquire(native, arguments) {
        Claim::Relayed => return None,
        Claim::Primary(listener, file) => {
            relays.native = Some(listener);
            sockets.push(file);
        }
        Claim::Unavailable => {}
    }
    if let Some(tauri) = tauri {
        match acquire_tauri(&tauri, arguments) {
            Claim::Relayed => return None,
            Claim::Primary(listener, file) => {
                relays.tauri = Some(listener);
                sockets.push(file);
            }
            Claim::Unavailable => {}
        }
    }
    Some((relays, sockets))
}

/// Relays `arguments` to the instance that owns `path`, or claims it when nothing answers there.
pub fn acquire(path: &Path, arguments: &[String]) -> Claim {
    match UnixStream::connect(path) {
        Ok(stream) => match relay(stream, arguments) {
            Ok(()) => return Claim::Relayed,
            Err(error) => {
                log::warn!("native single-instance relay failed: {}", error.kind());
                return Claim::Unavailable;
            }
        },
        Err(error) if error.kind() == std::io::ErrorKind::ConnectionRefused => remove_stale(path),
        Err(_) => {}
    }
    claim(path)
}

/// Hands `arguments` to a running Tauri app the way its own second launch does, or claims its
/// socket as the plugin's `init` does: only a missing or refused socket is claimed, and any other
/// failure runs this launch without it.
pub fn acquire_tauri(relay: &TauriRelay<'_>, arguments: &[String]) -> Claim {
    match UnixStream::connect(relay.socket) {
        Ok(stream) => match notify_tauri(stream, relay, arguments) {
            Ok(()) => Claim::Relayed,
            Err(error) => {
                log::warn!(
                    "native Tauri single-instance relay failed: {}",
                    error.kind()
                );
                Claim::Unavailable
            }
        },
        Err(error) if error.kind() == std::io::ErrorKind::ConnectionRefused => {
            remove_stale(relay.socket);
            claim(relay.socket)
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => claim(relay.socket),
        Err(error) => {
            log::warn!(
                "native Tauri single-instance check failed: {}",
                error.kind()
            );
            Claim::Unavailable
        }
    }
}

fn notify_tauri(
    mut stream: UnixStream,
    relay: &TauriRelay<'_>,
    arguments: &[String],
) -> std::io::Result<()> {
    let argv = std::iter::once(relay.program)
        .chain(arguments.iter().map(String::as_str))
        .collect::<Vec<_>>()
        .join(TAURI_ARGUMENT_SEPARATOR);
    stream.write_all(format!("{}{TAURI_CWD_SEPARATOR}{argv}", relay.cwd).as_bytes())?;
    stream.flush()
}

fn remove_stale(path: &Path) {
    let is_socket =
        std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_socket());
    if is_socket && let Err(error) = std::fs::remove_file(path) {
        log::warn!(
            "native single-instance stale socket stays: {}",
            error.kind()
        );
    }
}

fn claim(path: &Path) -> Claim {
    match UnixListener::bind(path) {
        Ok(listener) => {
            let file = SocketFile(path.to_path_buf());
            if let Err(error) =
                std::fs::set_permissions(path, std::fs::Permissions::from_mode(SOCKET_MODE))
            {
                log::warn!(
                    "native single-instance socket mode failed: {}",
                    error.kind()
                );
            }
            Claim::Primary(listener, file)
        }
        Err(error) => {
            log::warn!("native single-instance claim failed: {}", error.kind());
            Claim::Unavailable
        }
    }
}

fn relay(mut stream: UnixStream, arguments: &[String]) -> std::io::Result<()> {
    let mut line = serde_json::to_vec(arguments)?;
    line.push(b'\n');
    stream.write_all(&line)?;
    stream.set_read_timeout(Some(RELAY_ACK_TIMEOUT))?;
    let mut ack = [0; 1];
    stream.read_exact(&mut ack)?;
    if ack[0] != RELAY_ACK {
        return Err(std::io::Error::other("unexpected relay acknowledgement"));
    }
    Ok(())
}

/// Serves every relay socket a launch claimed until the app stops.
pub(crate) fn serve_relays(
    services: &Arc<AppServices>,
    inbox: &Arc<crate::provider_events::Inbox>,
    relays: Relays,
) {
    for (listener, protocol) in [
        (relays.native, Protocol::Native),
        (relays.tauri, Protocol::Tauri),
    ] {
        if let Some(listener) = listener {
            serve(services.clone(), inbox.clone(), listener, protocol);
        }
    }
}

/// Serves later launches until the app stops: each relayed request is queued like a first-launch
/// request and announced, and every relay asks for the main window to come forward.
pub(crate) fn serve(
    services: Arc<AppServices>,
    inbox: Arc<crate::provider_events::Inbox>,
    listener: UnixListener,
    protocol: Protocol,
) {
    if let Err(error) = listener.set_nonblocking(true) {
        log::warn!("native single-instance listener failed: {}", error.kind());
        return;
    }
    let tasks = services.tasks.clone();
    tasks.spawn_transient(protocol.task_name(), async move {
        let listener = match tokio::net::UnixListener::from_std(listener) {
            Ok(listener) => listener,
            Err(error) => {
                log::warn!("native single-instance listener failed: {}", error.kind());
                return;
            }
        };
        while !services.state.is_shutting_down() {
            match listener.accept().await {
                Ok((stream, _)) => match protocol {
                    Protocol::Native => receive(&services, &inbox, stream).await,
                    Protocol::Tauri => receive_tauri(&services, &inbox, stream).await,
                },
                Err(error) => {
                    log::warn!("native single-instance accept failed: {}", error.kind());
                    return;
                }
            }
        }
    });
}

async fn receive(
    services: &AppServices,
    inbox: &crate::provider_events::Inbox,
    stream: tokio::net::UnixStream,
) {
    let (reader, mut writer) = stream.into_split();
    let mut line = Vec::new();
    let mut reader = tokio::io::BufReader::new(reader.take(MAX_RELAY_BYTES as u64));
    let read = tokio::time::timeout(RELAY_READ_TIMEOUT, reader.read_until(b'\n', &mut line)).await;
    if !matches!(read, Ok(Ok(_))) || line.last() != Some(&b'\n') {
        return;
    }
    let Ok(arguments) = serde_json::from_slice::<Vec<String>>(&line) else {
        return;
    };
    deliver(
        services,
        inbox,
        crate::external_open::request_from(&arguments),
    );
    if let Err(error) = writer.write_all(&[RELAY_ACK]).await {
        log::warn!("native single-instance ack failed: {}", error.kind());
    }
}

async fn receive_tauri(
    services: &AppServices,
    inbox: &crate::provider_events::Inbox,
    stream: tokio::net::UnixStream,
) {
    let mut payload = Vec::new();
    let mut reader = stream.take(MAX_RELAY_BYTES as u64 + 1);
    let read = tokio::time::timeout(RELAY_READ_TIMEOUT, reader.read_to_end(&mut payload)).await;
    if !matches!(read, Ok(Ok(_))) || payload.len() > MAX_RELAY_BYTES {
        return;
    }
    let Ok(payload) = String::from_utf8(payload) else {
        return;
    };
    let (_cwd, argv) = payload.split_once(TAURI_CWD_SEPARATOR).unwrap_or_default();
    let argv = argv
        .split(TAURI_ARGUMENT_SEPARATOR)
        .map(String::from)
        .collect::<Vec<_>>();
    deliver(
        services,
        inbox,
        taide_agent::service::parse_cli_payload(&argv),
    );
}

fn deliver(
    services: &AppServices,
    inbox: &crate::provider_events::Inbox,
    request: Option<ExternalOpenRequest>,
) {
    if let Some(request) = request {
        crate::external_open::queue(services, request.clone());
        services
            .events
            .publish(AppEvent::AgentExternalOpen { request });
    }
    inbox.request_main_window();
}

#[cfg(test)]
#[path = "single-instance-tests.rs"]
mod tests;
