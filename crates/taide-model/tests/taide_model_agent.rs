use taide_model::agent::{AgentActivity, AgentHooksStatus, BlockedReason, DetectedAgent, ExternalOpenRequest, ProjectAgents};

#[test]
fn 감지된_에이전트의_기존_상태_wire를_유지한다() {
    let model: DetectedAgent = serde_json::from_value(serde_json::json!({
        "sessionId": "pty-1",
        "name": "codex",
        "pid": 42,
        "activity": "awaitingInput",
        "blockedReason": "permission"
    }))
    .expect("기존 에이전트 상태");
    assert_eq!(model.activity, AgentActivity::AwaitingInput);
    assert_eq!(model.blocked_reason, Some(BlockedReason::Permission));

    let agents: ProjectAgents = serde_json::from_value(serde_json::json!({
        "projectId": "prj-1",
        "agents": []
    }))
    .expect("프로젝트 에이전트 목록");
    assert!(agents.agents.is_empty());
}

#[test]
fn hook과_외부_열기_요청의_기존_wire를_유지한다() {
    let status: AgentHooksStatus = serde_json::from_value(serde_json::json!({
        "agentName": "claude",
        "scope": "project",
        "installed": true,
        "requiresTaideCli": false
    }))
    .expect("기존 hook 상태");
    assert!(status.installed);
    assert!(!status.requires_taide_cli);

    let request: ExternalOpenRequest = serde_json::from_value(serde_json::json!({
        "path": "/repo/main.rs"
    }))
    .expect("기존 외부 열기 요청");
    assert_eq!(request.wait_marker, None);
}
