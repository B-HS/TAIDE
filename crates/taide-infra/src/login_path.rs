use std::ffi::{OsStr, OsString};
use std::fmt;
use std::io::{self, Read};
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStringExt;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, ChildStdout, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use crate::owned_child;

/// How long the login shell may take before startup goes on with the PATH the process already has.
pub const LOGIN_SHELL_LIMIT: Duration = Duration::from_secs(10);
const REAP_LIMIT: Duration = Duration::from_secs(1);
const POLL_INTERVAL: Duration = Duration::from_millis(10);
const MAX_OUTPUT_BYTES: usize = 1024 * 1024;
const READ_CHUNK_BYTES: usize = 8 * 1024;
const DEFAULT_SHELL: &str = if cfg!(target_os = "macos") { "/bin/zsh" } else { "/bin/sh" };
const SHELL_FLAGS: &str = "-ilc";
const SHELL_COMMAND: &str =
    "/usr/bin/printf '_%s_' TAIDE_LOGIN_PATH; /usr/bin/printenv PATH; /usr/bin/printf '_%s_' TAIDE_LOGIN_PATH; exit";
const DELIMITER: &[u8] = b"_TAIDE_LOGIN_PATH_";
const DISABLE_AUTO_UPDATE_ENV: (&str, &str) = ("DISABLE_AUTO_UPDATE", "true");

/// Why the login shell gave no usable PATH. It never carries shell output, paths or values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoginPathError {
    Start(io::ErrorKind),
    Read(io::ErrorKind),
    TimedOut,
    OutputTooLarge,
    /// The exit code, or `None` when a signal ended the shell.
    Exited(Option<i32>),
    MissingDelimiter,
    Empty,
    ControlCharacter,
}

impl fmt::Display for LoginPathError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Start(kind) => write!(formatter, "the shell did not start: {kind}"),
            Self::Read(kind) => write!(formatter, "the shell could not be read: {kind}"),
            Self::TimedOut => formatter.write_str("the shell did not answer in time"),
            Self::OutputTooLarge => formatter.write_str("the shell printed too much"),
            Self::Exited(Some(code)) => write!(formatter, "the shell exited with code {code}"),
            Self::Exited(None) => formatter.write_str("the shell was ended by a signal"),
            Self::MissingDelimiter => formatter.write_str("the shell printed no PATH delimiters"),
            Self::Empty => formatter.write_str("the shell has no PATH"),
            Self::ControlCharacter => formatter.write_str("the PATH has control characters"),
        }
    }
}

impl std::error::Error for LoginPathError {}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stream {
    Open,
    Closed,
    Full,
}

struct Collected {
    output: Vec<u8>,
    stream: Stream,
    has_exited: bool,
}

/// The shell to ask: the `SHELL` value, or the platform default when it is unset or empty.
pub fn shell_or_default(value: Option<OsString>) -> OsString {
    value.filter(|value| !value.is_empty()).unwrap_or_else(|| DEFAULT_SHELL.into())
}

/// Runs `shell` once as an interactive login shell in `home` and returns the PATH its startup files leave.
/// The shell gets its own session, so it has no controlling terminal to stop on, and it is ended together
/// with its process group when `limit` passes. The caller's own environment is not changed, and no helper
/// thread is started.
pub fn read(shell: &OsStr, home: Option<&Path>, limit: Duration) -> Result<OsString, LoginPathError> {
    let deadline = Instant::now() + limit;
    let mut child = spawn(shell, home).map_err(|error| LoginPathError::Start(error.kind()))?;
    let collected = collect(&mut child, deadline);
    let is_released = matches!(&collected, Ok(collected) if collected.has_exited && collected.stream == Stream::Closed);
    let status = finish(&mut child, is_released);
    let Collected {
        output,
        stream,
        has_exited,
    } = collected.map_err(|error| LoginPathError::Read(error.kind()))?;
    if has_exited && !status.is_some_and(|status| status.success()) {
        return Err(LoginPathError::Exited(status.and_then(|status| status.code())));
    }
    match delimited(&output) {
        Some(value) => path_value(value),
        None if stream == Stream::Full => Err(LoginPathError::OutputTooLarge),
        None if has_exited => Err(LoginPathError::MissingDelimiter),
        None => Err(LoginPathError::TimedOut),
    }
}

fn spawn(shell: &OsStr, home: Option<&Path>) -> io::Result<Child> {
    let (name, value) = DISABLE_AUTO_UPDATE_ENV;
    let mut command = Command::new(shell);
    command
        .args([SHELL_FLAGS, SHELL_COMMAND])
        .env(name, value)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    if let Some(home) = home {
        command.current_dir(home);
    }
    unsafe {
        command.pre_exec(|| match libc::setsid() {
            -1 => Err(io::Error::last_os_error()),
            _ => Ok(()),
        });
    }
    command.spawn()
}

fn collect(child: &mut Child, deadline: Instant) -> io::Result<Collected> {
    let mut stdout = child.stdout.take().ok_or_else(|| io::Error::from(io::ErrorKind::BrokenPipe))?;
    set_nonblocking(&stdout)?;
    let mut output = Vec::new();
    loop {
        let exit_success = owned_child::exit_success_unreaped(child)?;
        let stream = read_available(&mut stdout, &mut output)?;
        let remaining = deadline.saturating_duration_since(Instant::now());
        let is_answered = match exit_success {
            None => false,
            Some(true) => stream == Stream::Closed || delimited(&output).is_some(),
            Some(false) => true,
        };
        if is_answered || stream == Stream::Full || remaining.is_zero() {
            return Ok(Collected {
                output,
                stream,
                has_exited: exit_success.is_some(),
            });
        }
        if stream == Stream::Closed {
            std::thread::sleep(remaining.min(POLL_INTERVAL));
        } else {
            wait_readable(&stdout, remaining.min(POLL_INTERVAL))?;
        }
    }
}

fn set_nonblocking(stdout: &ChildStdout) -> io::Result<()> {
    let descriptor = stdout.as_raw_fd();
    let flags = unsafe { libc::fcntl(descriptor, libc::F_GETFL) };
    if flags == -1 || unsafe { libc::fcntl(descriptor, libc::F_SETFL, flags | libc::O_NONBLOCK) } == -1 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

fn read_available(stdout: &mut ChildStdout, output: &mut Vec<u8>) -> io::Result<Stream> {
    let mut chunk = [0; READ_CHUNK_BYTES];
    while output.len() < MAX_OUTPUT_BYTES {
        match stdout.read(&mut chunk) {
            Ok(0) => return Ok(Stream::Closed),
            Ok(count) => output.extend_from_slice(&chunk[..count]),
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => return Ok(Stream::Open),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
    Ok(Stream::Full)
}

fn wait_readable(stdout: &ChildStdout, duration: Duration) -> io::Result<()> {
    let mut descriptor = libc::pollfd {
        fd: stdout.as_raw_fd(),
        events: libc::POLLIN,
        revents: 0,
    };
    let timeout = libc::c_int::try_from(duration.as_millis()).unwrap_or(libc::c_int::MAX);
    if unsafe { libc::poll(&mut descriptor, 1, timeout) } == -1 {
        let error = io::Error::last_os_error();
        if error.kind() != io::ErrorKind::Interrupted {
            return Err(error);
        }
    }
    Ok(())
}

fn finish(child: &mut Child, is_released: bool) -> Option<ExitStatus> {
    if !is_released {
        if let Err(error) = owned_child::kill_unreaped_child_group(child) {
            log::warn!("native login shell group was not ended: {}", error.kind());
        }
    }
    match reap(child, Instant::now() + REAP_LIMIT) {
        Ok(status) => Some(status),
        Err(error) => {
            log::warn!("native login shell was not reaped: {}", error.kind());
            None
        }
    }
}

fn reap(child: &mut Child, deadline: Instant) -> io::Result<ExitStatus> {
    while !owned_child::has_exited_unreaped(child)? {
        if Instant::now() >= deadline {
            return Err(io::ErrorKind::TimedOut.into());
        }
        std::thread::sleep(POLL_INTERVAL);
    }
    child.wait()
}

fn delimited(output: &[u8]) -> Option<&[u8]> {
    let start = delimiter_position(output)? + DELIMITER.len();
    let value = &output[start..];
    Some(&value[..delimiter_position(value)?])
}

fn delimiter_position(output: &[u8]) -> Option<usize> {
    output.windows(DELIMITER.len()).position(|window| window == DELIMITER)
}

fn path_value(value: &[u8]) -> Result<OsString, LoginPathError> {
    let value = value.strip_suffix(b"\n").unwrap_or(value);
    if value.is_empty() {
        return Err(LoginPathError::Empty);
    }
    if value.iter().any(u8::is_ascii_control) {
        return Err(LoginPathError::ControlCharacter);
    }
    Ok(OsString::from_vec(value.to_vec()))
}

#[cfg(test)]
mod tests {
    use std::fs::{self, File};
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;

    use portable_pty::{native_pty_system, CommandBuilder, PtySize};

    use super::*;

    const LAUNCHD_PATH: &str = "/usr/bin:/bin:/usr/sbin:/sbin";
    const VALUE: &str = "/opt/tool dir/bin:/Users/한글 이름/bin:/usr/bin";
    const SHORT_LIMIT: Duration = Duration::from_secs(5);
    const LONG_LIMIT: Duration = Duration::from_secs(60);
    const PROMPT_RETURN: Duration = Duration::from_secs(20);
    const GONE_DEADLINE: Duration = Duration::from_secs(10);
    const SCRIPT_MODE: u32 = 0o755;
    const SHELL_PID_FILE: &str = "shell-pid";
    const BACKGROUND_PID_FILE: &str = "background-pid";
    const LOGOUT_FILE: &str = "logged-out";
    const SHELL_LOG_FILE: &str = "shell-log";
    const RELAY_DELAY: &str = "/bin/sleep 0.3";
    const TERMINAL_CHILD_ENV: &str = "TAIDE_LOGIN_PATH_TERMINAL_CHILD";
    const TERMINAL_CHILD_PASSED: &str = "1 passed";

    struct Fixture(PathBuf);

    impl Fixture {
        fn new() -> Self {
            let directory = std::env::temp_dir().join(format!("taide-login-path 시험-{}", uuid::Uuid::new_v4()));
            fs::create_dir_all(&directory).unwrap();
            Self(directory.canonicalize().unwrap())
        }

        fn shell(&self, body: &str) -> PathBuf {
            let path = self.0.join("shell");
            fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(SCRIPT_MODE)).unwrap();
            path
        }

        fn read(&self, body: &str, limit: Duration) -> Result<OsString, LoginPathError> {
            read(self.shell(body).as_os_str(), Some(&self.0), limit)
        }

        fn read_promptly(&self, body: &str) -> Result<OsString, LoginPathError> {
            let started = Instant::now();
            let result = self.read(body, LONG_LIMIT);
            assert!(started.elapsed() < PROMPT_RETURN);
            result
        }

        fn real_shell(&self, program: &str) -> String {
            format!(
                "exec /usr/bin/env -i HOME='{home}' ZDOTDIR='{home}' PATH={LAUNCHD_PATH} DISABLE_AUTO_UPDATE=\"$DISABLE_AUTO_UPDATE\" {program} \"$@\"",
                home = self.0.display()
            )
        }

        fn pid(&self, file: &str) -> libc::pid_t {
            fs::read_to_string(self.0.join(file)).unwrap().trim().parse().unwrap()
        }

        fn assert_gone(&self, file: &str) {
            let pid = self.pid(file);
            let deadline = Instant::now() + GONE_DEADLINE;
            while is_alive(pid) {
                assert!(Instant::now() < deadline, "{file} still runs");
                std::thread::sleep(POLL_INTERVAL);
            }
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).ok();
        }
    }

    fn is_alive(pid: libc::pid_t) -> bool {
        unsafe { libc::kill(pid, 0) == 0 }
    }

    fn value() -> Result<OsString, LoginPathError> {
        Ok(OsString::from(VALUE))
    }

    fn exporting(value: &str) -> String {
        format!("PATH='{value}'; export PATH; ( eval \"$2\" )")
    }

    #[test]
    fn 셸_설정이_구분자_앞뒤에_글을_내도_공백과_한글이_있는_path만_그대로_읽는다() {
        let fixture = Fixture::new();
        let body = format!("echo PATH=/noise/bin; echo welcome; {}; echo PATH=/late/bin", exporting(VALUE));
        assert_eq!(fixture.read(&body, LONG_LIMIT), value());
    }

    #[test]
    fn 셸은_원본과_같은_인자와_환경과_홈_작업_디렉터리와_빈_입력으로_실행된다() {
        let fixture = Fixture::new();
        let body = format!(
            "[ \"$1\" = -ilc ] || exit 11\n[ $# = 2 ] || exit 12\n[ \"$DISABLE_AUTO_UPDATE\" = true ] || exit 13\n[ \"$(pwd -P)\" = '{}' ] || exit 14\nread line && exit 15\n{}",
            fixture.0.display(),
            exporting(VALUE)
        );
        assert_eq!(fixture.read(&body, LONG_LIMIT), value());
    }

    #[test]
    fn 여러_번에_나뉘어_온_구분자와_값도_이어서_읽는다() {
        let fixture = Fixture::new();
        let body = "printf _TAIDE_; sleep 0.1; printf 'LOGIN_PATH_/a'; sleep 0.1; printf '/b\\n_TAIDE_LOGIN'; sleep 0.1; printf _PATH_";
        assert_eq!(fixture.read(body, LONG_LIMIT), Ok(OsString::from("/a/b")));
    }

    #[test]
    fn 값이_비었거나_구분자가_없거나_종료_코드가_0이_아니면_종류만_담은_실패다() {
        let fixture = Fixture::new();
        for (body, expected) in [
            (exporting(""), LoginPathError::Empty),
            ("unset PATH; ( eval \"$2\" )".into(), LoginPathError::Empty),
            ("echo welcome".into(), LoginPathError::MissingDelimiter),
            ("printf '_TAIDE_LOGIN_PATH_/a'".into(), LoginPathError::MissingDelimiter),
            (format!("{}; exit 3", exporting(VALUE)), LoginPathError::Exited(Some(3))),
            ("exit 4".into(), LoginPathError::Exited(Some(4))),
            ("kill -KILL $$".into(), LoginPathError::Exited(None)),
            (
                "PATH=$(printf '/a\\033[0m/b'); export PATH; ( eval \"$2\" )".into(),
                LoginPathError::ControlCharacter,
            ),
        ] {
            assert_eq!(fixture.read(&body, LONG_LIMIT), Err(expected), "{body}");
        }
    }

    #[test]
    fn 없는_셸_경로와_없는_홈은_시작_실패다() {
        let fixture = Fixture::new();
        let missing = fixture.0.join("missing");
        let not_found = Err(LoginPathError::Start(io::ErrorKind::NotFound));
        assert_eq!(read(missing.as_os_str(), Some(&fixture.0), LONG_LIMIT), not_found);
        let shell = fixture.shell(&exporting(VALUE));
        assert_eq!(read(shell.as_os_str(), Some(&missing), LONG_LIMIT), not_found);
        assert_eq!(read(shell.as_os_str(), None, LONG_LIMIT), value());
    }

    #[test]
    fn shell_값이_없거나_비면_기본_셸을_쓴다() {
        let default_shell = if cfg!(target_os = "macos") { "/bin/zsh" } else { "/bin/sh" };
        assert_eq!(shell_or_default(None), default_shell);
        assert_eq!(shell_or_default(Some(OsString::new())), default_shell);
        assert_eq!(shell_or_default(Some("/opt/bin/fish".into())), "/opt/bin/fish");
    }

    #[test]
    fn 끝나지_않는_셸은_제한에서_실패하고_셸과_그_자식이_남지_않는다() {
        let fixture = Fixture::new();
        let body = format!("trap '' TERM HUP INT\necho $$ > {SHELL_PID_FILE}\nsleep 60 &\necho $! > {BACKGROUND_PID_FILE}\nwait\nsleep 60");
        let started = Instant::now();
        assert_eq!(fixture.read(&body, SHORT_LIMIT), Err(LoginPathError::TimedOut));
        assert!(started.elapsed() >= SHORT_LIMIT);
        assert!(started.elapsed() < PROMPT_RETURN);
        fixture.assert_gone(SHELL_PID_FILE);
        fixture.assert_gone(BACKGROUND_PID_FILE);
    }

    #[test]
    fn 값을_낸_뒤_끝나지_않는_셸은_제한에서_끝내고_값은_성공이다() {
        let fixture = Fixture::new();
        let body = format!("echo $$ > {SHELL_PID_FILE}\n{}\n/bin/sleep 60", exporting(VALUE));
        let started = Instant::now();
        assert_eq!(fixture.read(&body, SHORT_LIMIT), value());
        assert!(started.elapsed() < PROMPT_RETURN);
        fixture.assert_gone(SHELL_PID_FILE);
    }

    #[test]
    fn 배경_프로세스가_stdout을_쥐어도_셸이_끝나면_바로_돌아오고_그_프로세스를_남기지_않는다() {
        let fixture = Fixture::new();
        let background = format!("sleep 60 &\necho $! > {BACKGROUND_PID_FILE}");
        assert_eq!(fixture.read_promptly(&format!("{background}\n{}", exporting(VALUE))), value());
        fixture.assert_gone(BACKGROUND_PID_FILE);
        assert_eq!(
            fixture.read_promptly(&format!("{background}\nexit 5")),
            Err(LoginPathError::Exited(Some(5)))
        );
        fixture.assert_gone(BACKGROUND_PID_FILE);
    }

    #[test]
    fn 셸이_먼저_끝나도_출력을_넘겨받은_프로세스가_낸_구분자까지_읽는다() {
        let fixture = Fixture::new();
        let relayed = format!("( {RELAY_DELAY}; {} ) &", exporting(VALUE));
        assert_eq!(fixture.read_promptly(&relayed), value());
        assert_eq!(
            fixture.read_promptly(&format!("( {RELAY_DELAY}; echo welcome ) &")),
            Err(LoginPathError::MissingDelimiter)
        );
        assert_eq!(fixture.read_promptly("/usr/bin/yes noise &"), Err(LoginPathError::OutputTooLarge));
    }

    #[test]
    fn 구분자_없이_끝난_셸의_배경_프로세스가_stdout을_쥐면_제한에서_끝내고_남기지_않는다() {
        let fixture = Fixture::new();
        let started = Instant::now();
        assert_eq!(
            fixture.read(&format!("sleep 60 &\necho $! > {BACKGROUND_PID_FILE}"), SHORT_LIMIT),
            Err(LoginPathError::MissingDelimiter)
        );
        assert!(started.elapsed() < PROMPT_RETURN);
        fixture.assert_gone(BACKGROUND_PID_FILE);
    }

    #[test]
    fn stdout을_놓은_배경_프로세스는_원본처럼_그대로_둔다() {
        let fixture = Fixture::new();
        let body = format!("sleep 60 >/dev/null 2>&1 &\necho $! > {BACKGROUND_PID_FILE}\n{}", exporting(VALUE));
        assert_eq!(fixture.read_promptly(&body), value());
        let pid = fixture.pid(BACKGROUND_PID_FILE);
        assert!(is_alive(pid));
        assert_eq!(unsafe { libc::kill(pid, libc::SIGKILL) }, 0);
        fixture.assert_gone(BACKGROUND_PID_FILE);
    }

    #[test]
    fn 끝없이_출력하는_셸은_읽는_양의_상한에서_끝낸다() {
        let fixture = Fixture::new();
        let flood = format!("echo $$ > {SHELL_PID_FILE}\nexec /usr/bin/yes noise");
        assert_eq!(fixture.read_promptly(&flood), Err(LoginPathError::OutputTooLarge));
        fixture.assert_gone(SHELL_PID_FILE);
        assert_eq!(fixture.read_promptly(&format!("{}\n{flood}", exporting(VALUE))), value());
        fixture.assert_gone(SHELL_PID_FILE);
    }

    #[test]
    fn 단말에서_띄운_프로세스의_셸도_제어_단말이_없고_대화형_셸이_멈추지_않는다() {
        if std::env::var_os(TERMINAL_CHILD_ENV).is_some() {
            assert!(File::open("/dev/tty").is_ok());
            let fixture = Fixture::new();
            let detached = format!("if ( : </dev/tty ) 2>/dev/null; then exit 21; fi\n{}", exporting(VALUE));
            assert_eq!(fixture.read_promptly(&detached), value());
            for program in ["/bin/zsh", "/bin/bash"].into_iter().filter(|program| Path::new(program).exists()) {
                assert!(fixture.read_promptly(&fixture.real_shell(program)).is_ok(), "{program}");
            }
            return;
        }
        let test = std::thread::current().name().unwrap().to_owned();
        let pair = native_pty_system().openpty(PtySize::default()).unwrap();
        let mut command = CommandBuilder::new(std::env::current_exe().unwrap());
        command.args(["--exact", &test, "--test-threads=1"]);
        command.env(TERMINAL_CHILD_ENV, "1");
        let mut child = pair.slave.spawn_command(command).unwrap();
        drop(pair.slave);
        let mut output = Vec::new();
        pair.master.try_clone_reader().unwrap().read_to_end(&mut output).ok();
        let output = String::from_utf8_lossy(&output);
        assert!(
            child.wait().unwrap().success() && output.contains(TERMINAL_CHILD_PASSED),
            "{output}"
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn 실제_zsh와_bash의_로그인_설정이_더한_path를_읽고_설정이_띄운_배경_프로세스를_남기지_않는다() {
        for (program, files) in [
            ("/bin/zsh", [".zprofile", ".zshrc", ".zlogout"]),
            ("/bin/bash", [".bash_profile", ".rc", ".bash_logout"]),
        ] {
            let fixture = Fixture::new();
            let [profile, rc, logout] = files;
            let source = if program == "/bin/bash" { ". \"$HOME/.rc\"\n" } else { "" };
            fs::write(
                fixture.0.join(profile),
                format!("export PATH=\"$HOME/프로필 도구/bin:$PATH\"\n{source}"),
            )
            .unwrap();
            fs::write(
                fixture.0.join(rc),
                format!(
                    "echo PATH=/noise\nexport PATH=\"$HOME/rc/bin:$PATH\"\n/bin/sleep 60 &\necho $! > \"$HOME/{BACKGROUND_PID_FILE}\"\n"
                ),
            )
            .unwrap();
            fs::write(fixture.0.join(logout), format!("echo bye > \"$HOME/{LOGOUT_FILE}\"\n")).unwrap();
            let path = fixture.read_promptly(&fixture.real_shell(program)).unwrap();
            let entries = std::env::split_paths(&path).collect::<Vec<_>>();
            assert_eq!(
                entries[..2],
                [fixture.0.join("rc/bin"), fixture.0.join("프로필 도구/bin")],
                "{program}"
            );
            for entry in LAUNCHD_PATH.split(':') {
                assert!(entries.contains(&PathBuf::from(entry)), "{program}: {entry}");
            }
            assert!(fixture.0.join(LOGOUT_FILE).exists(), "{program}");
            fixture.assert_gone(BACKGROUND_PID_FILE);
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn 실제_zsh와_bash의_설정이_stdout을_tee로_돌려도_path를_읽는다() {
        for (program, profile) in [("/bin/zsh", ".zshrc"), ("/bin/bash", ".bash_profile")] {
            let fixture = Fixture::new();
            fs::write(
                fixture.0.join(profile),
                format!("export PATH=\"$HOME/tools/bin:$PATH\"\nexec > >({RELAY_DELAY}; /usr/bin/tee -a \"$HOME/{SHELL_LOG_FILE}\")\n"),
            )
            .unwrap();
            let path = fixture.read_promptly(&fixture.real_shell(program));
            let path = path.unwrap_or_else(|error| panic!("{program}: {error}"));
            assert_eq!(std::env::split_paths(&path).next(), Some(fixture.0.join("tools/bin")), "{program}");
        }
    }
}
