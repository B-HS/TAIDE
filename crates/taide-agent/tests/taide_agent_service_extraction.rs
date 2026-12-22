#[test]
fn 에이전트_감지는_codex_명령을_알아본다() {
    assert_eq!(taide_agent::service::detect_agent_name("codex", "codex --help"), Some("codex"));
}
