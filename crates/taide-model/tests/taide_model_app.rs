use taide_model::app::{AppFileTarget, PromptTemplateId, AUTO_TAB_PROMPT_ID, COMMIT_MESSAGE_PROMPT_ID, INLINE_EDIT_PROMPT_ID};

#[test]
fn 프롬프트_id는_기존_파일명과_wire를_유지한다() {
    let cases = [
        (PromptTemplateId::AutoTabDefault, AUTO_TAB_PROMPT_ID, "auto-tab-default"),
        (PromptTemplateId::InlineEditDefault, INLINE_EDIT_PROMPT_ID, "inline-edit-default"),
        (
            PromptTemplateId::CommitMessageDefault,
            COMMIT_MESSAGE_PROMPT_ID,
            "commit-message-default",
        ),
    ];

    for (id, constant, expected) in cases {
        assert_eq!(id.as_str(), expected);
        assert_eq!(constant, expected);
        assert_eq!(serde_json::to_value(id).expect("프롬프트 ID 직렬화"), expected);
    }
}

#[test]
fn 앱_소유_파일_대상의_기존_wire를_유지한다() {
    assert_eq!(
        serde_json::to_value(AppFileTarget::Settings).expect("설정 대상 직렬화"),
        serde_json::json!({ "kind": "settings" })
    );

    let wire = serde_json::json!({ "kind": "prompt", "id": "inline-edit-default" });
    let target: AppFileTarget = serde_json::from_value(wire.clone()).expect("기존 프롬프트 대상");
    assert_eq!(serde_json::to_value(target).expect("프롬프트 대상 직렬화"), wire);
}
