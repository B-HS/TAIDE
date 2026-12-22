use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Command;

use taide_lsp::service::find_in_path;
use taide_model::ids::ProjectId;
use taide_native_app::settings_ports;

use super::*;

const CHILD_ENV: &str = "TAIDE_NATIVE_LOGIN_PATH_CHILD";
const CHILD_ARGUMENTS: [&str; 2] = ["--exact", "--test-threads=1"];
const CHILD_PASSED: &str = "1 passed";
const LAUNCHD_PATH: &str = "/usr/bin:/bin:/usr/sbin:/sbin";
const LSP_SERVER: &str = "rust-analyzer";
const CLAUDE: &str = "claude";
const CLAUDE_OUTPUT: &str = "synthetic claude";
const SCRIPT_MODE: u32 = 0o755;

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let directory =
            std::env::temp_dir().join(format!("taide-native-login-path-{}", ProjectId::new()));
        std::fs::create_dir_all(directory.join("tools")).unwrap();
        Self(directory)
    }

    fn script(&self, name: &str, body: &str) -> PathBuf {
        let path = self.0.join(name);
        std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(SCRIPT_MODE)).unwrap();
        path
    }

    fn run_child(&self, shell: &std::path::Path) {
        let test = std::thread::current().name().unwrap().to_owned();
        let output = Command::new(std::env::current_exe().unwrap())
            .arg(test)
            .args(CHILD_ARGUMENTS)
            .env(CHILD_ENV, "1")
            .env("HOME", &self.0)
            .env("SHELL", shell)
            .env("PATH", LAUNCHD_PATH)
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success() && stdout.contains(CHILD_PASSED),
            "stdout={stdout}\nstderr={}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}

fn is_child() -> bool {
    std::env::var_os(CHILD_ENV).is_some()
}

fn is_lsp_server_detected() -> bool {
    let detect = settings_ports::Ports::default().detect_lsp_servers;
    detect(&std::env::home_dir().unwrap().join("lsp"))
        .into_iter()
        .any(|server| {
            server
                .resolved_path
                .is_some_and(|path| path.ends_with(&format!("tools/{LSP_SERVER}")))
        })
}

#[test]
fn 적용한_login_path로_lsp_서버와_설정의_서버_감지와_claude_실행이_그_폴더의_파일을_찾는다() {
    if is_child() {
        let home = std::env::home_dir().unwrap();
        assert_eq!(find_in_path(LSP_SERVER), None);
        assert!(!is_lsp_server_detected());
        assert!(Command::new(CLAUDE).output().is_err());
        apply_login_path(Some(&home));
        assert_eq!(
            find_in_path(LSP_SERVER),
            Some(home.join("tools").join(LSP_SERVER))
        );
        assert!(is_lsp_server_detected());
        let output = Command::new(CLAUDE).arg("--version").output().unwrap();
        assert_eq!(
            String::from_utf8(output.stdout).unwrap().trim(),
            CLAUDE_OUTPUT
        );
        return;
    }
    let fixture = Fixture::new();
    fixture.script(&format!("tools/{LSP_SERVER}"), "exit 0");
    fixture.script(
        &format!("tools/{CLAUDE}"),
        &format!("[ \"$1\" = --version ] && echo '{CLAUDE_OUTPUT}'"),
    );
    let shell = fixture.script(
        "shell",
        "PATH=\"$HOME/tools:$PATH\"; export PATH; eval \"$2\"",
    );
    fixture.run_child(&shell);
}

#[test]
fn 로그인_셸이_실패하면_지금_path를_그대로_둔다() {
    if is_child() {
        apply_login_path(std::env::home_dir().as_deref());
        assert_eq!(
            std::env::var_os("PATH").as_deref(),
            Some(LAUNCHD_PATH.as_ref())
        );
        return;
    }
    let fixture = Fixture::new();
    let failing = fixture.script(
        "shell",
        "PATH=/synthetic; export PATH; ( eval \"$2\" ); exit 3",
    );
    fixture.run_child(&failing);
    fixture.run_child(&fixture.0.join("missing"));
}
