use super::*;
use crate::test_runtime::block_on;
use crate::test_server::{respond, respond_text, serve, RecordedRequest};
use taide_model::ai::{AiChatPromptTemplate, AiFimPromptTemplate};

const ABSENT_BODY_FIELDS: [&str; 7] = ["thinking", "temperature", "top_p", "top_k", "stream", "tools", "fallbacks"];
const TEMPLATE_VERSION: u32 = 1;
const UNAUTHORIZED: u16 = 401;
const RATE_LIMITED: u16 = 429;
const SERVER_ERROR: u16 = 500;
const OVERLOADED: u16 = 529;
const OK: u16 = 200;

fn fixture_key() -> String {
    format!("{}{}", "sk-ant-", "fixture0fixture0fixture0fixture0-fixture_key")
}

fn provider(base_url: &str) -> AnthropicProvider {
    AnthropicProvider {
        api_key: fixture_key(),
        base_url: base_url.to_string(),
    }
}

fn client() -> reqwest::Client {
    reqwest::Client::builder().no_proxy().build().expect("검사용 HTTP 클라이언트")
}

fn template() -> AiPromptTemplate {
    AiPromptTemplate {
        version: TEMPLATE_VERSION,
        fim: AiFimPromptTemplate {
            prompt: "fim {prefix}".to_string(),
            suffix: "fim {suffix}".to_string(),
            stop: Vec::new(),
        },
        chat: AiChatPromptTemplate {
            system: "complete {language} code".to_string(),
            user: "{prefix}<CURSOR>{suffix}".to_string(),
        },
    }
}

fn complete_request(model: &str) -> AiInlineCompleteRequest {
    AiInlineCompleteRequest {
        request_id: "request-1".to_string(),
        owner: "main".to_string(),
        provider: taide_model::ai::AiProviderId::Anthropic,
        model: model.to_string(),
        prefix: "fn main() {".to_string(),
        suffix: "}".to_string(),
        language: "rust".to_string(),
        file_path: "/tmp/main.rs".to_string(),
    }
}

fn message_response(content: serde_json::Value, stop_reason: &str) -> serde_json::Value {
    serde_json::json!({
        "id": "msg_fixture",
        "type": "message",
        "role": "assistant",
        "content": content,
        "stop_reason": stop_reason,
        "usage": { "input_tokens": 1, "output_tokens": 1 },
    })
}

fn parse_message(json: serde_json::Value) -> AnthropicMessageResponse {
    serde_json::from_value(json).expect("Messages 응답은 역직렬화되어야 한다")
}

fn assert_authorized(request: &RecordedRequest) {
    assert_eq!(request.header(API_KEY_HEADER), Some(fixture_key().as_str()));
    assert_eq!(request.header(API_VERSION_HEADER), Some("2026-10-21"));
    assert_eq!(request.header("authorization"), None);
    assert_eq!(request.header("anthropic-beta"), None);
    assert!(
        !request.target.contains(&fixture_key()),
        "키가 URL 에 있으면 안 된다: {}",
        request.target
    );
}

fn localized_key(error: &AppError) -> &str {
    match error {
        AppError::Localized(localized) => &localized.key,
        other => panic!("localized 에러여야 한다: {other:?}"),
    }
}

#[test]
fn 자동_완성_body는_model_max_tokens_system_user만_보내고_effort는_지원할_때만_더한다() {
    let with_effort = build_messages_body(
        "claude-fixture",
        "system text",
        "user text",
        COMPLETE_MAX_TOKENS,
        Some(AUTO_TAB_EFFORT),
    );

    assert_eq!(with_effort["model"], "claude-fixture");
    assert_eq!(with_effort["max_tokens"], 4_096);
    assert_eq!(with_effort["system"], "system text");
    assert_eq!(
        with_effort["messages"],
        serde_json::json!([{ "role": "user", "content": "user text" }])
    );
    assert_eq!(with_effort["output_config"], serde_json::json!({ "effort": "low" }));
    for field in ABSENT_BODY_FIELDS {
        assert!(with_effort.get(field).is_none(), "{field} 는 보내지 않는다");
    }

    let without_effort = build_messages_body("claude-fixture", "system text", "user text", COMPLETE_MAX_TOKENS, None);
    assert!(without_effort.get("output_config").is_none());
}

#[test]
fn instruct_body는_16000_토큰이고_output_config와_prefill을_보내지_않는다() {
    let body = build_messages_body("claude-fixture", "system text", "user text", INSTRUCT_MAX_TOKENS, None);

    assert_eq!(body["max_tokens"], 16_000);
    assert!(body.get("output_config").is_none());
    let messages = body["messages"].as_array().expect("messages 배열");
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0]["role"], "user");
    for field in ABSENT_BODY_FIELDS {
        assert!(body.get(field).is_none(), "{field} 는 보내지 않는다");
    }
}

#[test]
fn 응답의_text_블록만_순서대로_이어_붙이고_thinking과_모르는_type은_무시한다() {
    let parsed = parse_message(message_response(
        serde_json::json!([
            { "type": "thinking", "thinking": "hidden reasoning", "signature": "sig" },
            { "type": "text", "text": "first ", "citations": null },
            { "type": "future_block", "text": { "nested": true }, "extra": [1, 2] },
            { "type": "redacted_thinking", "data": "opaque" },
            { "type": "text", "text": "second" },
        ]),
        STOP_REASON_END_TURN,
    ));

    assert_eq!(extract_message_text(parsed, true).unwrap(), Some("first second".to_string()));
}

#[test]
fn 이어_붙인_글자가_비었거나_공백뿐이면_none이다() {
    let blank = parse_message(message_response(
        serde_json::json!([{ "type": "text", "text": "  \n" }, { "type": "thinking", "thinking": "x" }]),
        STOP_REASON_END_TURN,
    ));
    assert_eq!(extract_message_text(blank, true).unwrap(), None);

    let missing = parse_message(serde_json::json!({ "stop_reason": STOP_REASON_END_TURN }));
    assert_eq!(extract_message_text(missing, true).unwrap(), None);
}

#[test]
fn stop_reason_판정표는_완료_거절_미완료로_나뉜다() {
    let rows = [
        (Some("end_turn"), StopOutcome::Complete),
        (Some("stop_sequence"), StopOutcome::Complete),
        (Some("refusal"), StopOutcome::Refused),
        (Some("max_tokens"), StopOutcome::Incomplete),
        (Some("pause_turn"), StopOutcome::Incomplete),
        (Some("some_future_reason"), StopOutcome::Incomplete),
        (None, StopOutcome::Incomplete),
    ];
    for (stop_reason, expected) in rows {
        assert_eq!(classify_stop_reason(stop_reason), expected, "{stop_reason:?}");
    }
}

#[test]
fn 자동_완성은_미완료면_받은_글자를_거절이면_none을_돌려준다() {
    let text = serde_json::json!([{ "type": "text", "text": "partial" }]);

    let truncated = parse_message(message_response(text.clone(), "max_tokens"));
    assert_eq!(extract_message_text(truncated, false).unwrap(), Some("partial".to_string()));

    let unknown = parse_message(message_response(text.clone(), "some_future_reason"));
    assert_eq!(extract_message_text(unknown, false).unwrap(), Some("partial".to_string()));

    let refused = parse_message(message_response(text, STOP_REASON_REFUSAL));
    assert_eq!(extract_message_text(refused, false).unwrap(), None);

    let empty_truncated = parse_message(message_response(serde_json::json!([]), "max_tokens"));
    assert_eq!(extract_message_text(empty_truncated, false).unwrap(), None);
}

#[test]
fn instruct는_완료만_글자를_돌려주고_거절과_미완료는_내부_오류다() {
    let text = serde_json::json!([{ "type": "text", "text": "answer" }]);

    let complete = parse_message(message_response(text.clone(), STOP_REASON_STOP_SEQUENCE));
    assert_eq!(extract_message_text(complete, true).unwrap(), Some("answer".to_string()));

    let refused = parse_message(message_response(text.clone(), STOP_REASON_REFUSAL));
    assert!(matches!(extract_message_text(refused, true), Err(AppError::Internal(_))));

    for stop_reason in ["max_tokens", "some_future_reason"] {
        let incomplete = parse_message(message_response(text.clone(), stop_reason));
        let Err(AppError::Internal(message)) = extract_message_text(incomplete, true) else {
            panic!("{stop_reason} 는 내부 오류여야 한다");
        };
        assert!(message.contains(stop_reason), "{message}");
    }
}

#[test]
fn 다음_쪽은_has_more와_비지_않은_last_id가_함께_있을_때만_요청한다() {
    let page = |has_more: bool, last_id: Option<&str>| AnthropicModelsPage {
        data: Vec::new(),
        has_more,
        last_id: last_id.map(str::to_string),
    };

    assert_eq!(next_page_cursor(&page(true, Some("model-a"))), Some("model-a"));
    assert_eq!(next_page_cursor(&page(false, Some("model-a"))), None);
    assert_eq!(next_page_cursor(&page(true, None)), None);
    assert_eq!(next_page_cursor(&page(true, Some(""))), None);
}

#[test]
fn effort_지원은_capabilities_effort_low_supported가_true일_때만이다() {
    let rows = [
        (Some(serde_json::json!({ "effort": { "low": { "supported": true } } })), true),
        (Some(serde_json::json!({ "effort": { "low": { "supported": false } } })), false),
        (Some(serde_json::json!({ "effort": { "low": { "supported": "true" } } })), false),
        (Some(serde_json::json!({ "effort": { "low": true } })), false),
        (Some(serde_json::json!({ "effort": { "high": { "supported": true } } })), false),
        (Some(serde_json::json!({ "thinking": { "supported": true } })), false),
        (Some(serde_json::json!("effort")), false),
        (Some(serde_json::Value::Null), false),
        (None, false),
    ];
    for (capabilities, expected) in rows {
        assert_eq!(supports_low_effort(capabilities.as_ref()), expected, "{capabilities:?}");
    }

    let parsed: AnthropicModel = serde_json::from_value(serde_json::json!({
        "id": "claude-fixture",
        "display_name": "Claude Fixture",
        "type": "model",
        "capabilities": { "effort": { "low": { "supported": true }, "max": { "supported": false } }, "vision": [] },
    }))
    .expect("모르는 capabilities 필드가 있어도 역직렬화되어야 한다");
    assert!(supports_low_effort(parsed.capabilities.as_ref()));
}

#[test]
fn 모델_목록은_after_id로_다음_쪽을_받고_순서와_effort_캐시를_채운다() {
    let server = serve(vec![
        respond(
            OK,
            serde_json::json!({
                "data": [
                    { "id": "model-a", "display_name": "Model A", "type": "model",
                      "capabilities": { "effort": { "low": { "supported": true } } } },
                    { "id": "model-b", "display_name": "Model B", "type": "model" },
                ],
                "has_more": true,
                "first_id": "model-a",
                "last_id": "model-b",
            }),
        ),
        respond(
            OK,
            serde_json::json!({
                "data": [{ "id": "model-c", "display_name": "Model C",
                           "capabilities": { "effort": { "low": { "supported": false } } } }],
                "has_more": false,
                "last_id": "model-c",
            }),
        ),
    ]);
    let cache = EffortSupportCache::default();

    let models = block_on(provider(&server.base_url).list_models_with_cache(&client(), &cache)).unwrap();
    let requests = server.finish();

    assert_eq!(
        models,
        vec![
            AiModelInfo {
                model_id: "model-a".to_string(),
                display_name: Some("Model A".to_string())
            },
            AiModelInfo {
                model_id: "model-b".to_string(),
                display_name: Some("Model B".to_string())
            },
            AiModelInfo {
                model_id: "model-c".to_string(),
                display_name: Some("Model C".to_string())
            },
        ]
    );
    assert_eq!(requests.len(), 2);
    for request in &requests {
        assert_eq!(request.method, "GET");
        assert_eq!(request.path(), "/v1/models");
        assert_authorized(request);
    }
    assert_eq!(requests[0].query(), Some("limit=1000"));
    assert_eq!(requests[1].query(), Some("limit=1000&after_id=model-b"));
    assert_eq!(cached_effort_support(&cache, "model-a"), Some(true));
    assert_eq!(cached_effort_support(&cache, "model-b"), Some(false));
    assert_eq!(cached_effort_support(&cache, "model-c"), Some(false));
}

#[test]
fn 자동_완성은_캐시에_없는_모델을_한번만_조회해_effort를_정하고_messages로_보낸다() {
    let model = "claude-wiring-effort-lookup";
    let server = serve(vec![
        respond(
            OK,
            serde_json::json!({ "id": model, "display_name": "Wiring", "capabilities": { "effort": { "low": { "supported": true } } } }),
        ),
        respond(
            OK,
            message_response(
                serde_json::json!([{ "type": "thinking", "thinking": "x" }, { "type": "text", "text": "    1" }]),
                STOP_REASON_END_TURN,
            ),
        ),
        respond(
            OK,
            message_response(serde_json::json!([{ "type": "text", "text": "    2" }]), STOP_REASON_END_TURN),
        ),
    ]);
    let provider = provider(&server.base_url);
    let client = client();

    let first = block_on(provider.complete(&client, &complete_request(model), &template())).unwrap();
    let second = block_on(provider.complete(&client, &complete_request(model), &template())).unwrap();
    let requests = server.finish();

    assert_eq!(first, Some("    1".to_string()));
    assert_eq!(second, Some("    2".to_string()));
    assert_eq!(requests.len(), 3, "모델 조회는 한 번뿐이어야 한다: {requests:?}");
    assert_eq!(requests[0].method, "GET");
    assert_eq!(requests[0].path(), format!("/v1/models/{model}"));
    assert_eq!(requests[0].query(), None);
    for request in &requests {
        assert_authorized(request);
    }
    for request in &requests[1..] {
        assert_eq!(request.method, "POST");
        assert_eq!(request.path(), "/v1/messages");
        assert_eq!(request.header("content-type"), Some("application/json"));
        let body = request.json();
        assert_eq!(body["model"], model);
        assert_eq!(body["max_tokens"], 4_096);
        assert_eq!(body["system"], "complete rust code");
        assert_eq!(
            body["messages"],
            serde_json::json!([{ "role": "user", "content": "fn main() {<CURSOR>}" }])
        );
        assert_eq!(body["output_config"], serde_json::json!({ "effort": "low" }));
        for field in ABSENT_BODY_FIELDS {
            assert!(body.get(field).is_none(), "{field} 는 보내지 않는다");
        }
    }
    assert_eq!(cached_effort_support(effort_support_cache(), model), Some(true));
}

#[test]
fn 모델_조회가_실패하면_effort_없이_완성을_계속하고_캐시에_넣지_않는다() {
    let hostile_model = "../x?y#z";
    let server = serve(vec![
        respond_text(SERVER_ERROR, r#"{"type":"error","error":{"type":"api_error","message":"boom"}}"#),
        respond(
            OK,
            message_response(serde_json::json!([{ "type": "text", "text": "ok" }]), STOP_REASON_END_TURN),
        ),
    ]);
    let cache = EffortSupportCache::default();

    let text =
        block_on(provider(&server.base_url).complete_with_cache(&client(), &complete_request(hostile_model), &template(), &cache)).unwrap();
    let requests = server.finish();

    assert_eq!(text, Some("ok".to_string()));
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[0].path(), "/v1/models/..%2Fx%3Fy%23z");
    assert_eq!(requests[0].query(), None);
    let body = requests[1].json();
    assert_eq!(body["model"], hostile_model);
    assert!(body.get("output_config").is_none());
    assert_eq!(cached_effort_support(&cache, hostile_model), None);
}

#[test]
fn 지원하지_않는_모델은_조회_뒤_effort를_보내지_않는다() {
    let model = "claude-without-effort";
    let server = serve(vec![
        respond(
            OK,
            serde_json::json!({ "id": model, "capabilities": { "effort": { "low": { "supported": false } } } }),
        ),
        respond(
            OK,
            message_response(serde_json::json!([{ "type": "text", "text": "ok" }]), STOP_REASON_END_TURN),
        ),
    ]);
    let cache = EffortSupportCache::default();

    block_on(provider(&server.base_url).complete_with_cache(&client(), &complete_request(model), &template(), &cache)).unwrap();
    let requests = server.finish();

    assert_eq!(requests.len(), 2);
    assert!(requests[1].json().get("output_config").is_none());
    assert_eq!(cached_effort_support(&cache, model), Some(false));
}

#[test]
fn instruct는_output_config_없이_16000_토큰으로_보내고_잘리면_오류다() {
    let server = serve(vec![
        respond(
            OK,
            message_response(serde_json::json!([{ "type": "text", "text": "edited" }]), STOP_REASON_END_TURN),
        ),
        respond(
            OK,
            message_response(serde_json::json!([{ "type": "text", "text": "half" }]), "max_tokens"),
        ),
    ]);
    let provider = provider(&server.base_url);
    let client = client();

    let edited = block_on(provider.instruct(&client, "claude-instruct", "edit system", "edit user")).unwrap();
    let truncated = block_on(provider.instruct(&client, "claude-instruct", "edit system", "edit user"));
    let requests = server.finish();

    assert_eq!(edited, Some("edited".to_string()));
    assert!(matches!(truncated, Err(AppError::Internal(_))));
    assert_eq!(requests.len(), 2);
    let body = requests[0].json();
    assert_eq!(requests[0].method, "POST");
    assert_eq!(requests[0].path(), "/v1/messages");
    assert_authorized(&requests[0]);
    assert_eq!(body["max_tokens"], 16_000);
    assert_eq!(body["system"], "edit system");
    assert_eq!(body["messages"], serde_json::json!([{ "role": "user", "content": "edit user" }]));
    assert!(body.get("output_config").is_none());
    for field in ABSENT_BODY_FIELDS {
        assert!(body.get(field).is_none(), "{field} 는 보내지 않는다");
    }
}

#[test]
fn http_오류는_상태별_locale_키가_되고_응답에_되돌아온_키를_남기지_않는다() {
    let echoed = format!(
        r#"{{"type":"error","error":{{"type":"authentication_error","message":"invalid x-api-key {}"}}}}"#,
        fixture_key()
    );
    let rows = [
        (UNAUTHORIZED, "error.ai.unauthorized"),
        (RATE_LIMITED, "error.ai.rateLimited"),
        (SERVER_ERROR, "error.ai.providerUnavailable"),
        (OVERLOADED, "error.ai.providerUnavailable"),
    ];
    let server = serve(rows.iter().map(|(status, _)| respond_text(*status, &echoed)).collect());
    let provider = provider(&server.base_url);
    let client = client();

    let errors: Vec<AppError> = rows
        .iter()
        .map(|_| block_on(provider.list_models(&client)).expect_err("2xx 가 아니면 오류여야 한다"))
        .collect();
    let requests = server.finish();

    assert_eq!(requests.len(), rows.len());
    for ((status, key), error) in rows.iter().zip(&errors) {
        assert_eq!(localized_key(error), *key, "{status}");
        let serialized = serde_json::to_string(error).unwrap();
        assert!(!serialized.contains(&fixture_key()), "{status} 오류에 키가 남았다: {serialized}");
        assert!(!format!("{error:?}").contains(&fixture_key()));
    }
}

#[test]
fn 연결할_수_없는_주소의_전송_오류에도_키가_남지_않는다() {
    let server = serve(Vec::new());
    let base_url = server.base_url.clone();
    server.finish();

    let error = block_on(provider(&base_url).instruct(&client(), "claude-offline", "s", "u")).unwrap_err();

    assert_eq!(localized_key(&error), "error.ai.networkFailed");
    assert!(!format!("{error:?}").contains(&fixture_key()));
}
