#![cfg(unix)]

use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixListener;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

use taide_model::ids::ProjectId;
use taide_native_app::{preview_web_helper, single_instance};

const EXECUTABLE: &str = env!("CARGO_BIN_EXE_taide-native-app");
const LAUNCHD_PATH: &str = "/usr/bin:/bin:/usr/sbin:/sbin";
const ENTRIES_WITH_TOOLS: usize = 5;
const RUNTIME_GUARD_ENV: &str = "TOKIO_WORKER_THREADS";
const RUNTIME_GUARD_VALUE: &str = "0";
const RUNTIME_GUARD_MESSAGE: &str = "\"TOKIO_WORKER_THREADS\" cannot be set to 0";
const SCRIPT_MODE: u32 = 0o755;
const RELAY_ACK: u8 = 1;
const SHELL_NOISE: &str = "synthetic-shell-secret";
const RELAYED_FILE: &str = "/synthetic/notes.md";
const PS_HEADER_LINES: usize = 1;

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let directory =
            std::env::temp_dir().join(format!("taide-startup-path-{}", ProjectId::new()));
        for name in ["home", "data"] {
            std::fs::create_dir_all(directory.join(name)).unwrap();
        }
        Self(directory.canonicalize().unwrap())
    }

    fn data(&self) -> PathBuf {
        self.0.join("data")
    }

    fn text(&self, file: &str) -> Option<String> {
        std::fs::read_to_string(self.0.join(file)).ok()
    }

    fn log(&self) -> String {
        self.text("data/logs/TAIDE.log").unwrap_or_default()
    }

    fn launch(&self, body: &str, arguments: &[&str]) -> Output {
        let shell = self.0.join("shell");
        std::fs::write(
            &shell,
            format!(
                "#!/bin/sh\nROOT='{}'\necho run >> \"$ROOT/runs\"\n{body}\n",
                self.0.display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&shell, std::fs::Permissions::from_mode(SCRIPT_MODE)).unwrap();
        Command::new(EXECUTABLE)
            .args(arguments)
            .env(RUNTIME_GUARD_ENV, RUNTIME_GUARD_VALUE)
            .env("HOME", self.0.join("home"))
            .env("SHELL", shell)
            .env("PATH", LAUNCHD_PATH)
            .stdin(Stdio::null())
            .output()
            .unwrap()
    }

    fn launch_primary(&self, body: &str) -> String {
        let output = self.launch(body, &["--data-dir", self.data().to_str().unwrap()]);
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(!output.status.success());
        assert!(stderr.contains(RUNTIME_GUARD_MESSAGE), "{stderr}");
        stderr
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}

#[test]
fn 시작은_파일_로그를_연_뒤_tokio_runtime_전에_로그인_셸을_한_번_실행하고_항목_수만_기록한다() {
    let fixture = Fixture::new();
    let stderr = fixture.launch_primary(&format!(
        "[ -f \"$ROOT/data/logs/TAIDE.log\" ] && echo attached > \"$ROOT/order\"\n\
         /bin/ps -M -p $PPID > \"$ROOT/threads\"\n\
         echo {SHELL_NOISE}; echo {SHELL_NOISE} >&2\n\
         PATH=\"$ROOT/tools:$PATH\"; export PATH; eval \"$2\""
    ));
    assert_eq!(fixture.text("runs").as_deref(), Some("run\n"));
    assert_eq!(fixture.text("order").as_deref(), Some("attached\n"));
    if cfg!(target_os = "macos") {
        let threads = fixture.text("threads").unwrap();
        assert_eq!(threads.lines().count(), PS_HEADER_LINES + 1, "{threads}");
    }
    let log = fixture.log();
    assert!(
        log.contains(&format!(
            "[INFO] native login shell PATH applied: {ENTRIES_WITH_TOOLS} entries"
        )),
        "{log}"
    );
    for private in [SHELL_NOISE, LAUNCHD_PATH, fixture.0.to_str().unwrap()] {
        assert!(!log.contains(private), "{log}");
        assert!(!stderr.contains(private), "{stderr}");
    }
}

#[test]
fn 로그인_셸이_실패해도_경고만_남기고_시작을_이어_간다() {
    let fixture = Fixture::new();
    let stderr = fixture.launch_primary(&format!("echo {SHELL_NOISE} >&2; exit 3"));
    assert_eq!(fixture.text("runs").as_deref(), Some("run\n"));
    let log = fixture.log();
    let warning = "native login shell PATH was not applied: the shell exited with code 3";
    assert!(log.contains(&format!("[WARN] {warning}")), "{log}");
    assert!(!log.contains("PATH applied"), "{log}");
    assert!(stderr.contains(warning), "{stderr}");
    assert!(!stderr.contains(SHELL_NOISE), "{stderr}");
}

#[test]
fn 떠_있는_앱에_넘기고_끝나는_실행은_로그인_셸을_띄우지_않는다() {
    let fixture = Fixture::new();
    let socket = single_instance::socket_path(&fixture.data());
    let listener = UnixListener::bind(&socket).unwrap();
    let running = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut line = String::new();
        BufReader::new(stream.try_clone().unwrap())
            .read_line(&mut line)
            .unwrap();
        stream.write_all(&[RELAY_ACK]).unwrap();
        line
    });
    let output = fixture.launch(
        "eval \"$2\"",
        &["--data-dir", fixture.data().to_str().unwrap(), RELAYED_FILE],
    );
    std::fs::remove_file(&socket).unwrap();
    assert!(output.status.success());
    assert_eq!(running.join().unwrap(), format!("[\"{RELAYED_FILE}\"]\n"));
    assert_eq!(fixture.text("runs"), None);
}

#[test]
fn html_helper_실행은_로그인_셸을_띄우지_않는다() {
    let fixture = Fixture::new();
    let output = fixture.launch("eval \"$2\"", &[preview_web_helper::FLAG]);
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(!stderr.contains(RUNTIME_GUARD_MESSAGE), "{stderr}");
    assert_eq!(fixture.text("runs"), None);
}
