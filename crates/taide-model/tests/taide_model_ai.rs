use taide_model::ai::{AiInlineEditRequest, AiPromptTemplate, AiProviderId};

#[test]
fn ai_provider와_구버전_편집_요청의_wire를_유지한다() {
    let provider: taide_model::ai::AiProviderId = serde_json::from_str("\"ollamaCloud\"").expect("기존 provider ID");
    assert_eq!(provider, AiProviderId::OllamaCloud);

    let legacy = serde_json::json!({
        "requestId": "req-1", "owner": "main", "selection": "before", "instruction": "edit",
        "language": "rust", "filePath": "/project/main.rs", "prefix": "", "suffix": ""
    });
    let model: AiInlineEditRequest = serde_json::from_value(legacy).expect("기존 인라인 편집 요청");
    assert_eq!(model.owner, "main");
    assert!(model.provider.is_none());
    assert!(model.model.is_none());
    assert_eq!(serde_json::to_value(model).expect("요청 직렬화")["filePath"], "/project/main.rs");
}

#[test]
fn 저장된_프롬프트_템플릿과_텍스트_응답_타입을_유지한다() {
    let legacy = serde_json::json!({
        "version": 1,
        "fim": { "prompt": "prefix", "suffix": "suffix" },
        "chat": { "system": "system", "user": "user" }
    });
    let model: AiPromptTemplate = serde_json::from_value(legacy).expect("기존 프롬프트 템플릿");
    assert!(model.fim.stop.is_empty());
    assert_eq!(model.chat.user, "user");

    let response: taide_model::ai::AiTextResponse = serde_json::from_value(serde_json::json!({
        "requestId": "req-1", "text": null
    }))
    .expect("기존 취소 응답");
    assert!(response.text.is_none());
}
