use super::*;
use taide_model::ids::ProjectId;
use taide_runtime::{EventSink, TaskSupervisor};

const DEADLINE: Duration = Duration::from_secs(10);
const POLL: Duration = Duration::from_millis(10);
const TAURI_PROGRAM: &str = "/Applications/TAIDE.app/Contents/MacOS/TAIDE";
const NATIVE_PROGRAM: &str = "/synthetic/taide-native-app";
const SYNTHETIC_CWD: &str = "/synthetic/cwd";

struct InboxSink(Arc<crate::provider_events::Inbox>);

impl EventSink for InboxSink {
    fn publish(&self, event: AppEvent) {
        self.0.record(&event);
    }
}

fn unique_socket() -> PathBuf {
    socket_path(&std::env::temp_dir().join(format!("taide-single-instance-{}", ProjectId::new())))
}

fn served() -> (
    tokio::runtime::Runtime,
    Arc<AppServices>,
    Arc<crate::provider_events::Inbox>,
    PathBuf,
    SocketFile,
) {
    served_at(unique_socket())
}

fn running() -> (
    tokio::runtime::Runtime,
    Arc<AppServices>,
    Arc<crate::provider_events::Inbox>,
) {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();
    let tasks = TaskSupervisor::new(runtime.handle().clone());
    let state = taide_runtime::AppState::new(taide_model::paths::AppPaths::new(
        std::env::temp_dir().join(format!("taide-single-instance-data-{}", ProjectId::new())),
    ));
    let inbox = Arc::new(crate::provider_events::Inbox::default());
    let services = crate::bootstrap::services(state, tasks, Arc::new(InboxSink(inbox.clone())));
    (runtime, services, inbox)
}

fn served_at(
    path: PathBuf,
) -> (
    tokio::runtime::Runtime,
    Arc<AppServices>,
    Arc<crate::provider_events::Inbox>,
    PathBuf,
    SocketFile,
) {
    let (runtime, services, inbox) = running();
    let Claim::Primary(listener, file) = acquire(&path, &[]) else {
        panic!("first claim owns the socket");
    };
    {
        let _context = runtime.enter();
        serve(services.clone(), inbox.clone(), listener, Protocol::Native);
    }
    (runtime, services, inbox, path, file)
}

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

fn original_tauri_primary_once(listener: UnixListener) -> (String, Vec<String>) {
    let (mut stream, _) = listener.accept().unwrap();
    let mut payload = String::new();
    stream.read_to_string(&mut payload).unwrap();
    let (cwd, args) = payload.split_once("\0\0").unwrap_or_default();
    (cwd.to_owned(), args.split('\0').map(String::from).collect())
}

fn original_tauri_second_launch(socket: &Path, cwd: &str, argv: &[&str]) {
    let mut stream = UnixStream::connect(socket).unwrap();
    stream.write_all(cwd.as_bytes()).unwrap();
    stream.write_all(b"\0\0").unwrap();
    stream.write_all(argv.join("\0").as_bytes()).unwrap();
}

fn wait_raised(inbox: &crate::provider_events::Inbox) -> bool {
    let deadline = std::time::Instant::now() + DEADLINE;
    let mut announced = false;
    while std::time::Instant::now() < deadline {
        let pending = inbox.take();
        announced |= pending.external_opens;
        if pending.raise_main_window {
            return announced;
        }
        std::thread::sleep(POLL);
    }
    panic!("the relayed launch never raised the main window");
}

#[test]
fn 단일_인스턴스는_두번째_실행의_인자를_중계하고_창을_앞으로_요청한다() {
    let (_runtime, services, inbox, path, file) = served();
    let mode = std::fs::metadata(&path).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, SOCKET_MODE);
    let arguments = vec![
        "/synthetic/notes.md".to_owned(),
        "--wait-marker".to_owned(),
        "/tmp/taide-wait-synthetic".to_owned(),
    ];
    assert!(matches!(acquire(&path, &arguments), Claim::Relayed));
    let queued = services.agents.drain_pending_external_opens();
    assert_eq!(queued.len(), 1);
    assert_eq!(queued[0].path, "/synthetic/notes.md");
    assert_eq!(
        queued[0].wait_marker.as_deref(),
        Some("/tmp/taide-wait-synthetic")
    );
    let pending = inbox.take();
    assert!(pending.raise_main_window && pending.external_opens);

    assert!(matches!(acquire(&path, &[]), Claim::Relayed));
    assert!(services.agents.drain_pending_external_opens().is_empty());
    let pending = inbox.take();
    assert!(pending.raise_main_window && !pending.external_opens);
    drop(file);
    assert!(!path.exists());
}

#[test]
fn 단일_인스턴스는_남은_소켓파일을_바꾸고_상한을_넘는_중계를_닫는다() {
    let stale = unique_socket();
    drop(UnixListener::bind(&stale).unwrap());
    assert!(stale.exists());
    let Claim::Primary(_listener, file) = acquire(&stale, &[]) else {
        panic!("a stale socket is replaced");
    };
    drop(file);
    assert!(!stale.exists());

    let (_runtime, services, inbox, path, _file) = served();
    let mut stream = UnixStream::connect(&path).unwrap();
    stream.set_read_timeout(Some(DEADLINE)).unwrap();
    let oversized = vec![b'a'; MAX_RELAY_BYTES + 1];
    let _ = stream.write_all(&oversized);
    let mut answer = Vec::new();
    let _ = stream.read_to_end(&mut answer);
    assert!(answer.is_empty());
    assert!(services.agents.drain_pending_external_opens().is_empty());
    assert!(!inbox.take().raise_main_window);
}

#[test]
fn data_dir_없는_cli_실행은_제품_경로의_소켓으로_cli_인자를_그대로_중계한다() {
    let product = std::env::temp_dir().join(format!(
        "taide-single-instance-product-{}",
        ProjectId::new()
    ));
    let cli = [
        "/synthetic/a.md",
        "/synthetic/b.md",
        "--wait-marker",
        "/tmp/taide-wait-cli",
    ]
    .map(String::from)
    .to_vec();
    let primary = crate::bootstrap::Launch::parse(Vec::new(), || Ok(product.clone())).unwrap();
    let second = crate::bootstrap::Launch::parse(cli.clone(), || Ok(product.clone())).unwrap();
    assert_eq!(second.relay_arguments, cli);
    let path = socket_path(&second.config.data_dir);
    assert_eq!(path, socket_path(&primary.config.data_dir));
    let (_runtime, services, inbox, path, _file) = served_at(path);
    assert!(matches!(
        acquire(&path, &second.relay_arguments),
        Claim::Relayed
    ));
    let queued = services.agents.drain_pending_external_opens();
    assert_eq!(queued.len(), 1);
    assert_eq!(queued[0].path, "/synthetic/a.md");
    assert_eq!(
        queued[0].wait_marker.as_deref(),
        Some("/tmp/taide-wait-cli")
    );
    assert!(inbox.take().raise_main_window);
}

#[test]
fn tauri_소켓은_원본_플러그인의_macos_경로이고_data_dir_실행은_tauri_소켓을_쓰지_않는다() {
    assert_eq!(
        tauri_socket_path("net.gumyo.taide"),
        PathBuf::from("/tmp/net_gumyo_taide_si.sock")
    );
    assert_eq!(
        tauri_socket_path("net.gumyo-taide.dev"),
        PathBuf::from("/tmp/net_gumyo_taide_dev_si.sock")
    );
    assert_eq!(
        tauri_relay_socket(DataScope::Product),
        Some(PathBuf::from("/tmp/net_gumyo_taide_si.sock"))
    );
    assert_eq!(tauri_relay_socket(DataScope::Isolated), None);

    let native = unique_socket();
    let Some((relays, sockets)) = start(&native, None, &[]) else {
        panic!("an isolated launch with nothing running owns its socket");
    };
    assert!(relays.native.is_some() && relays.tauri.is_none());
    drop(sockets);
    assert!(!native.exists());
}

#[test]
fn 제품_실행은_살아있는_tauri_앱에_원본_두번째_실행_형식으로_인자를_넘기고_창_없이_끝나며_자기_소켓을_지운다()
 {
    let native = unique_socket();
    let tauri = unique_socket();
    let original = std::thread::spawn({
        let listener = UnixListener::bind(&tauri).unwrap();
        move || original_tauri_primary_once(listener)
    });
    let arguments = strings(&["/synthetic/a.md", "--wait-marker", "/tmp/taide-wait-tauri"]);
    let relay = TauriRelay {
        socket: &tauri,
        cwd: SYNTHETIC_CWD,
        program: NATIVE_PROGRAM,
    };
    assert!(start(&native, Some(relay), &arguments).is_none());
    let (cwd, argv) = original.join().unwrap();
    assert_eq!(cwd, SYNTHETIC_CWD);
    assert_eq!(
        argv,
        strings(&[
            NATIVE_PROGRAM,
            "/synthetic/a.md",
            "--wait-marker",
            "/tmp/taide-wait-tauri"
        ])
    );
    assert_eq!(
        taide_agent::service::parse_cli_payload(&argv),
        Some(ExternalOpenRequest {
            path: "/synthetic/a.md".into(),
            wait_marker: Some("/tmp/taide-wait-tauri".into()),
        })
    );
    assert!(!native.exists());
    std::fs::remove_file(&tauri).unwrap();
}

#[test]
fn 주_인스턴스인_제품_실행은_tauri_소켓을_원본_프로토콜로_받아_나중_tauri_실행의_인자를_열고_native끼리는_native_소켓으로_중계한다()
 {
    let native = unique_socket();
    let tauri = unique_socket();
    let relay = || TauriRelay {
        socket: &tauri,
        cwd: SYNTHETIC_CWD,
        program: NATIVE_PROGRAM,
    };
    let (runtime, services, inbox) = running();
    let Some((relays, sockets)) = start(&native, Some(relay()), &[]) else {
        panic!("the first product launch owns both sockets");
    };
    assert!(relays.native.is_some() && relays.tauri.is_some());
    let mode = std::fs::metadata(&tauri).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, SOCKET_MODE);
    {
        let _context = runtime.enter();
        serve_relays(&services, &inbox, relays);
    }

    original_tauri_second_launch(
        &tauri,
        "/synthetic/tauri-cwd",
        &[
            TAURI_PROGRAM,
            "/synthetic/from-tauri.md",
            "--wait-marker",
            "/tmp/taide-wait-tauri",
        ],
    );
    assert!(wait_raised(&inbox));
    assert_eq!(
        services.agents.drain_pending_external_opens(),
        vec![ExternalOpenRequest {
            path: "/synthetic/from-tauri.md".into(),
            wait_marker: Some("/tmp/taide-wait-tauri".into()),
        }]
    );

    original_tauri_second_launch(&tauri, "/", &[TAURI_PROGRAM]);
    assert!(!wait_raised(&inbox));
    assert!(services.agents.drain_pending_external_opens().is_empty());

    assert!(
        start(
            &native,
            Some(relay()),
            &strings(&["/synthetic/from-native.md"])
        )
        .is_none()
    );
    let queued = services.agents.drain_pending_external_opens();
    assert_eq!(queued.len(), 1);
    assert_eq!(queued[0].path, "/synthetic/from-native.md");
    assert!(inbox.take().raise_main_window);

    drop(sockets);
    assert!(!native.exists() && !tauri.exists());
}

#[test]
fn tauri_소켓의_남은_파일은_바꾸고_utf8이_아니거나_상한을_넘는_내용은_열지_않는다() {
    let tauri = unique_socket();
    drop(UnixListener::bind(&tauri).unwrap());
    assert!(tauri.exists());
    let relay = TauriRelay {
        socket: &tauri,
        cwd: SYNTHETIC_CWD,
        program: NATIVE_PROGRAM,
    };
    let Claim::Primary(listener, file) = acquire_tauri(&relay, &[]) else {
        panic!("a stale Tauri socket is replaced");
    };
    let (runtime, services, inbox) = running();
    {
        let _context = runtime.enter();
        serve(services.clone(), inbox.clone(), listener, Protocol::Tauri);
    }

    let mut invalid = UnixStream::connect(&tauri).unwrap();
    invalid
        .write_all(b"/\0\0\xff\0/synthetic/invalid.md")
        .unwrap();
    drop(invalid);
    let mut oversized = UnixStream::connect(&tauri).unwrap();
    let _ = oversized.write_all(&vec![b'a'; MAX_RELAY_BYTES + 1]);
    drop(oversized);
    original_tauri_second_launch(&tauri, "/", &[TAURI_PROGRAM, "/synthetic/valid.md"]);

    assert!(wait_raised(&inbox));
    let queued = services.agents.drain_pending_external_opens();
    assert_eq!(queued.len(), 1);
    assert_eq!(queued[0].path, "/synthetic/valid.md");
    drop(file);
    assert!(!tauri.exists());
}
