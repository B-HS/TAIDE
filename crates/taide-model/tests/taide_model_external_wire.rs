use taide_model::agent::HookPayload;
use taide_model::ide::IdeLockfileContent;

#[test]
fn ide_lockfile의_기존_기본값과_저장_wire를_유지한다() {
    let content: IdeLockfileContent = serde_json::from_value(serde_json::json!({
        "pid": 12,
        "workspaceFolders": ["/repo"],
        "ideName": "TAIDE",
        "transport": "ws",
        "authToken": "fixture-token"
    }))
    .expect("기존 IDE lockfile");
    assert!(!content.running_in_windows);
    let saved = serde_json::to_value(content).expect("IDE lockfile 저장");
    assert!(saved.get("runningInWindows").is_none());
    assert_eq!(saved["workspaceFolders"], serde_json::json!(["/repo"]));
}

#[test]
fn agent_hook의_기존_기본값과_공개_경로를_유지한다() {
    let payload: HookPayload = serde_json::from_value(serde_json::json!({
        "hook_event_name": "Stop"
    }))
    .expect("기존 agent hook");
    assert_eq!(payload.hook_event_name, "Stop");
    assert!(payload.cwd.is_empty());
}
