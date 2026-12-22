use taide_model::terminal::{PtyAttachResult, PtySpawnOptions, ShellProfile, TerminalSession, DEFAULT_SCROLLBACK_BYTES};

#[test]
fn terminal_spawn과_attach의_기존_wire를_유지한다() {
    let model: PtySpawnOptions = serde_json::from_value(serde_json::json!({
        "projectId": "prj-1",
        "cwd": "/repo",
        "cols": 80,
        "rows": 24
    }))
    .expect("기존 spawn 옵션");
    assert_eq!(model.scrollback_bytes, None);
    assert_eq!(
        taide_model::terminal::resolve_scrollback_bytes(model.scrollback_bytes),
        DEFAULT_SCROLLBACK_BYTES
    );

    let attach: PtyAttachResult = serde_json::from_value(serde_json::json!({
        "subscriptionId": 7,
        "replayBytes": 1024
    }))
    .expect("기존 attach 결과");
    assert_eq!(attach.replay_bytes, 1024);
}

#[test]
fn shell_profile과_session의_기존_wire를_유지한다() {
    let profile: ShellProfile = serde_json::from_value(serde_json::json!({
        "id": "default",
        "name": "zsh",
        "path": "/bin/zsh"
    }))
    .expect("기존 shell profile");
    assert!(profile.args.is_empty());

    let session: TerminalSession = serde_json::from_value(serde_json::json!({
        "id": "pty-1",
        "projectId": "prj-1",
        "cwd": "/repo",
        "shell": "/bin/zsh",
        "running": true
    }))
    .expect("기존 terminal session");
    assert!(session.running);
}
