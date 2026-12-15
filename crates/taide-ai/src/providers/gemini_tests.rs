use super::*;
use crate::test_runtime::block_on;
use crate::test_server::{respond, respond_text, serve, RecordedRequest};
use taide_model::ai::{AiChatPromptTemplate, AiFimPromptTemplate};

const ABSENT_CONFIG_FIELDS: [&str; 4] = ["thinkingConfig", "temperature", "topP", "topK"];
const ABSENT_BODY_FIELDS: [&str; 3] = ["safetySettings", "tools", "thinkingConfig"];
const TEMPLATE_VERSION: u32 = 1;
const BAD_REQUEST: u16 = 400;
const UNAUTHORIZED: u16 = 401;
const RATE_LIMITED: u16 = 429;
const SERVER_ERROR: u16 = 500;
const OK: u16 = 200;

fn fixture_key() -> String {
    format!("{}{}", "AIza", "SyFixtureFixtureFixtureFixture12345")
}

fn provider(base_url: &str) -> GeminiProvider {
    GeminiProvider {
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
        provider: taide_model::ai::AiProviderId::Gemini,
        model: model.to_string(),
        prefix: "fn main() {".to_string(),
        suffix: "}".to_string(),
        language: "rust".to_string(),
        file_path: "/tmp/main.rs".to_string(),
    }
}

fn generate_response(parts: serde_json::Value, finish_reason: &str) -> serde_json::Value {
    serde_json::json!({
        "candidates": [{
            "content": { "role": "model", "parts": parts },
            "finishReason": finish_reason,
            "index": 0,
            "safetyRatings": [],
        }],
        "usageMetadata": { "promptTokenCount": 1, "thoughtsTokenCount": 3 },
        "modelVersion": "fixture",
    })
}

fn parse(json: serde_json::Value) -> GeminiGenerateResponse {
    serde_json::from_value(json).expect("generateContent 응답은 역직렬화되어야 한다")
}

fn assert_authorized(request: &RecordedRequest) {
    assert_eq!(request.header(API_KEY_HEADER), Some(fixture_key().as_str()));
    assert_eq!(request.header("authorization"), None);
    assert!(
        !request.target.contains(&fixture_key()),
        "키가 URL 에 있으면 안 된다: {}",
        request.target
    );
    assert!(!request.target.contains("key="), "키를 쿼리로 보내면 안 된다: {}", request.target);
}

fn localized(error: &AppError) -> &taide_model::error::LocalizedError {
    match error {
        AppError::Localized(localized) => localized,
        other => panic!("localized 에러여야 한다: {other:?}"),
    }
}

fn invalid_key_body() -> String {
    serde_json::json!({
        "error": {
            "code": 400,
            "message": format!("API key not valid. Please pass a valid API key. {}", fixture_key()),
            "status": "INVALID_ARGUMENT",
            "details": [
                { "@type": "type.googleapis.com/google.rpc.ErrorInfo", "reason": "API_KEY_INVALID", "domain": "googleapis.com" },
                { "@type": "type.googleapis.com/google.rpc.LocalizedMessage", "locale": "en-US", "message": "API key not valid." },
            ],
        }
    })
    .to_string()
}

#[test]
fn 요청_body는_system_user_maxoutputtokens만_보내고_thinking과_샘플링_설정은_보내지_않는다() {
    let body = build_generate_body("system text", "user text", COMPLETE_MAX_OUTPUT_TOKENS);

    assert_eq!(
        body["systemInstruction"],
        serde_json::json!({ "parts": [{ "text": "system text" }] })
    );
    assert_eq!(
        body["contents"],
        serde_json::json!([{ "role": "user", "parts": [{ "text": "user text" }] }])
    );
    assert_eq!(body["generationConfig"], serde_json::json!({ "maxOutputTokens": 4_096 }));
    for field in ABSENT_CONFIG_FIELDS {
        assert!(
            body["generationConfig"].get(field).is_none(),
            "generationConfig.{field} 는 보내지 않는다"
        );
    }
    for field in ABSENT_BODY_FIELDS {
        assert!(body.get(field).is_none(), "{field} 는 보내지 않는다");
    }

    let instruct = build_generate_body("s", "u", INSTRUCT_MAX_OUTPUT_TOKENS);
    assert_eq!(instruct["generationConfig"]["maxOutputTokens"], 16_000);
}

#[test]
fn 첫_candidate의_thought가_아닌_part_text만_순서대로_이어_붙인다() {
    let parsed = parse(serde_json::json!({
        "candidates": [
            {
                "content": { "parts": [
                    { "text": "hidden", "thought": true },
                    { "text": "first ", "thoughtSignature": "sig" },
                    { "functionCall": { "name": "f", "args": {} } },
                    { "text": "second", "thought": false },
                    { "inlineData": { "mimeType": "image/png", "data": "" } },
                ] },
                "finishReason": "STOP",
            },
            { "content": { "parts": [{ "text": "other candidate" }] }, "finishReason": "STOP" },
        ],
    }));

    assert_eq!(extract_generated_text(parsed, true).unwrap(), Some("first second".to_string()));
}

#[test]
fn candidates_content_parts가_없어도_역직렬화되고_글자가_없으면_none이다() {
    let shapes = [
        serde_json::json!({}),
        serde_json::json!({ "candidates": [] }),
        serde_json::json!({ "candidates": [{ "finishReason": "STOP" }] }),
        serde_json::json!({ "candidates": [{ "content": {}, "finishReason": "STOP" }] }),
        serde_json::json!({ "candidates": [{ "content": { "parts": [{ "text": "  " }] } }] }),
    ];
    for shape in shapes {
        let parsed = parse(shape.clone());
        assert_eq!(extract_generated_text(parsed, false).unwrap(), None, "{shape}");
    }
}

#[test]
fn 판정표는_완료_잘림_차단으로_나뉜다() {
    let candidate = |finish_reason: Option<&str>| GeminiGenerateResponse {
        candidates: vec![GeminiCandidate {
            content: None,
            finish_reason: finish_reason.map(str::to_string),
        }],
        prompt_feedback: None,
    };
    let rows = [
        (candidate(Some("STOP")), GenerateOutcome::Complete),
        (candidate(None), GenerateOutcome::Complete),
        (candidate(Some("MAX_TOKENS")), GenerateOutcome::Truncated),
        (candidate(Some("SAFETY")), GenerateOutcome::Blocked("SAFETY".to_string())),
        (candidate(Some("RECITATION")), GenerateOutcome::Blocked("RECITATION".to_string())),
        (
            candidate(Some("PROHIBITED_CONTENT")),
            GenerateOutcome::Blocked("PROHIBITED_CONTENT".to_string()),
        ),
        (
            candidate(Some("SOME_FUTURE_REASON")),
            GenerateOutcome::Blocked("SOME_FUTURE_REASON".to_string()),
        ),
        (
            GeminiGenerateResponse::default(),
            GenerateOutcome::Blocked(NO_CANDIDATE_REASON.to_string()),
        ),
        (
            GeminiGenerateResponse {
                candidates: Vec::new(),
                prompt_feedback: Some(GeminiPromptFeedback {
                    block_reason: Some("BLOCKLIST".to_string()),
                }),
            },
            GenerateOutcome::Blocked("BLOCKLIST".to_string()),
        ),
    ];
    for (response, expected) in rows {
        assert_eq!(classify_response(&response), expected, "{response:?}");
    }
}

#[test]
fn 자동_완성은_완료와_잘림이면_받은_글자를_차단이면_none을_돌려준다() {
    let parts = serde_json::json!([{ "text": "partial" }]);

    let complete = parse(generate_response(parts.clone(), "STOP"));
    assert_eq!(extract_generated_text(complete, false).unwrap(), Some("partial".to_string()));

    let truncated = parse(generate_response(parts.clone(), "MAX_TOKENS"));
    assert_eq!(extract_generated_text(truncated, false).unwrap(), Some("partial".to_string()));

    let blocked = parse(generate_response(parts.clone(), "SAFETY"));
    assert_eq!(extract_generated_text(blocked, false).unwrap(), None);

    let prompt_blocked = parse(serde_json::json!({ "promptFeedback": { "blockReason": "SAFETY" } }));
    assert_eq!(extract_generated_text(prompt_blocked, false).unwrap(), None);
}

#[test]
fn instruct는_완료만_글자를_돌려주고_잘림과_차단은_사유를_담은_내부_오류다() {
    let parts = serde_json::json!([{ "text": "answer" }]);

    let complete = parse(generate_response(parts.clone(), "STOP"));
    assert_eq!(extract_generated_text(complete, true).unwrap(), Some("answer".to_string()));

    let truncated = parse(generate_response(parts.clone(), "MAX_TOKENS"));
    assert!(matches!(extract_generated_text(truncated, true), Err(AppError::Internal(_))));

    for reason in ["SAFETY", "RECITATION", "SOME_FUTURE_REASON"] {
        let blocked = parse(generate_response(parts.clone(), reason));
        let Err(AppError::Internal(message)) = extract_generated_text(blocked, true) else {
            panic!("{reason} 는 내부 오류여야 한다");
        };
        assert!(message.contains(reason), "{message}");
    }

    let prompt_blocked = parse(serde_json::json!({ "promptFeedback": { "blockReason": "OTHER" } }));
    let Err(AppError::Internal(message)) = extract_generated_text(prompt_blocked, true) else {
        panic!("promptFeedback 차단은 내부 오류여야 한다");
    };
    assert!(message.contains("OTHER"), "{message}");
}

#[test]
fn 모델은_generatecontent를_지원하거나_지원_목록이_없을_때만_남기고_models_접두를_뗀다() {
    let model = |name: &str, methods: Option<&[&str]>| GeminiModel {
        name: name.to_string(),
        display_name: Some(format!("{name} display")),
        supported_generation_methods: methods.map(|methods| methods.iter().map(|method| method.to_string()).collect()),
    };

    assert!(supports_generate_content(&model(
        "models/a",
        Some(&["generateContent", "countTokens"])
    )));
    assert!(supports_generate_content(&model("models/b", None)));
    assert!(!supports_generate_content(&model("models/c", Some(&["embedContent"]))));
    assert!(!supports_generate_content(&model("models/d", Some(&[]))));

    assert_eq!(model_info(model("models/gemini-fixture", None)).model_id, "gemini-fixture");
    assert_eq!(model_info(model("tunedModels/x", None)).model_id, "tunedModels/x");
}

#[test]
fn 다음_쪽은_비지_않은_next_page_token이_있을_때만_요청한다() {
    let page = |token: Option<&str>| GeminiModelsPage {
        models: Vec::new(),
        next_page_token: token.map(str::to_string),
    };

    assert_eq!(next_page_token(&page(Some("token-2"))), Some("token-2"));
    assert_eq!(next_page_token(&page(Some(""))), None);
    assert_eq!(next_page_token(&page(None)), None);
}

#[test]
fn 잘못된_키_판정은_400_body의_details_reason이_api_key_invalid일_때만이다() {
    assert!(is_invalid_api_key(&invalid_key_body()));
    assert!(!is_invalid_api_key(
        r#"{"error":{"code":400,"status":"INVALID_ARGUMENT","details":[{"reason":"OTHER"}]}}"#
    ));
    assert!(!is_invalid_api_key(r#"{"error":{"code":400,"message":"API_KEY_INVALID"}}"#));
    assert!(!is_invalid_api_key("not json"));
}

#[test]
fn 모델_목록은_page_token으로_다음_쪽을_받고_generatecontent_모델만_순서대로_남긴다() {
    let server = serve(vec![
        respond(
            OK,
            serde_json::json!({
                "models": [
                    { "name": "models/gemini-a", "displayName": "Gemini A", "version": "001",
                      "supportedGenerationMethods": ["generateContent", "countTokens"] },
                    { "name": "models/embedding", "displayName": "Embedding",
                      "supportedGenerationMethods": ["embedContent"] },
                ],
                "nextPageToken": "token/2+next",
            }),
        ),
        respond(
            OK,
            serde_json::json!({
                "models": [{ "name": "models/gemini-b", "displayName": "Gemini B" }],
            }),
        ),
    ]);

    let models = block_on(provider(&server.base_url).list_models(&client())).unwrap();
    let requests = server.finish();

    assert_eq!(
        models,
        vec![
            AiModelInfo {
                model_id: "gemini-a".to_string(),
                display_name: Some("Gemini A".to_string())
            },
            AiModelInfo {
                model_id: "gemini-b".to_string(),
                display_name: Some("Gemini B".to_string())
            },
        ]
    );
    assert_eq!(requests.len(), 2);
    for request in &requests {
        assert_eq!(request.method, "GET");
        assert_eq!(request.path(), "/v1beta/models");
        assert_authorized(request);
    }
    assert_eq!(requests[0].query(), Some("pageSize=1000"));
    assert_eq!(requests[1].query(), Some("pageSize=1000&pageToken=token%2F2%2Bnext"));
}

#[test]
fn 자동_완성은_모델_경로의_generatecontent로_4096_토큰_body를_보낸다() {
    let server = serve(vec![respond(
        OK,
        generate_response(
            serde_json::json!([{ "text": "plan", "thought": true }, { "text": "    1" }]),
            "STOP",
        ),
    )]);

    let text = block_on(provider(&server.base_url).complete(&client(), &complete_request("gemini-fixture"), &template())).unwrap();
    let requests = server.finish();

    assert_eq!(text, Some("    1".to_string()));
    assert_eq!(requests.len(), 1);
    let request = &requests[0];
    assert_eq!(request.method, "POST");
    assert_eq!(request.path(), "/v1beta/models/gemini-fixture:generateContent");
    assert_eq!(request.query(), None);
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_authorized(request);
    let body = request.json();
    assert_eq!(body["systemInstruction"]["parts"][0]["text"], "complete rust code");
    assert_eq!(body["contents"][0]["role"], "user");
    assert_eq!(body["contents"][0]["parts"][0]["text"], "fn main() {<CURSOR>}");
    assert_eq!(body["generationConfig"], serde_json::json!({ "maxOutputTokens": 4_096 }));
    for field in ABSENT_BODY_FIELDS {
        assert!(body.get(field).is_none(), "{field} 는 보내지 않는다");
    }
}

#[test]
fn instruct는_16000_토큰으로_보내고_모델_id의_특수_문자는_한_경로_조각에_남는다() {
    let server = serve(vec![
        respond(OK, generate_response(serde_json::json!([{ "text": "edited" }]), "STOP")),
        respond(OK, generate_response(serde_json::json!([{ "text": "half" }]), "MAX_TOKENS")),
    ]);
    let provider = provider(&server.base_url);
    let client = client();

    let edited = block_on(provider.instruct(&client, "../x?y#z", "edit system", "edit user")).unwrap();
    let truncated = block_on(provider.instruct(&client, "gemini-fixture", "edit system", "edit user"));
    let requests = server.finish();

    assert_eq!(edited, Some("edited".to_string()));
    assert!(matches!(truncated, Err(AppError::Internal(_))));
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[0].path(), "/v1beta/models/..%2Fx%3Fy%23z:generateContent");
    assert_eq!(requests[0].query(), None);
    assert_authorized(&requests[0]);
    let body = requests[0].json();
    assert_eq!(body["generationConfig"]["maxOutputTokens"], 16_000);
    assert_eq!(body["systemInstruction"]["parts"][0]["text"], "edit system");
    assert_eq!(body["contents"][0]["parts"][0]["text"], "edit user");
}

#[test]
fn 점_조각_모델_id는_요청을_보내지_않고_설정_오류가_된다() {
    let server = serve(Vec::new());
    let base_url = server.base_url.clone();

    let result = block_on(provider(&base_url).instruct(&client(), "..", "s", "u"));
    let requests = server.finish();

    assert!(matches!(result, Err(AppError::InvalidArgument(_))));
    assert!(requests.is_empty());
}

#[test]
fn http_오류는_상태별_locale_키가_되고_400_api_key_invalid는_실제_상태를_가진_인증_오류다() {
    let echoed = format!(r#"{{"error":{{"code":0,"message":"rejected {}","status":"X"}}}}"#, fixture_key());
    let rows = [
        (UNAUTHORIZED, echoed.clone(), "error.ai.unauthorized"),
        (RATE_LIMITED, echoed.clone(), "error.ai.rateLimited"),
        (SERVER_ERROR, echoed.clone(), "error.ai.providerUnavailable"),
        (BAD_REQUEST, invalid_key_body(), "error.ai.unauthorized"),
        (BAD_REQUEST, echoed, "error.ai.requestFailed"),
    ];
    let server = serve(rows.iter().map(|(status, body, _)| respond_text(*status, body)).collect());
    let provider = provider(&server.base_url);
    let client = client();

    let errors: Vec<AppError> = rows
        .iter()
        .map(|_| block_on(provider.list_models(&client)).expect_err("2xx 가 아니면 오류여야 한다"))
        .collect();
    let requests = server.finish();

    assert_eq!(requests.len(), rows.len());
    for ((status, _, key), error) in rows.iter().zip(&errors) {
        let localized = localized(error);
        assert_eq!(localized.key, *key, "{status}");
        let serialized = serde_json::to_string(error).unwrap();
        assert!(!serialized.contains(&fixture_key()), "{status} 오류에 키가 남았다: {serialized}");
        assert!(!format!("{error:?}").contains(&fixture_key()));
    }
    assert_eq!(localized(&errors[3]).args["status"], "400");
    assert_eq!(localized(&errors[3]).args["provider"], "gemini");
}

#[test]
fn 연결할_수_없는_주소의_전송_오류에도_키가_남지_않는다() {
    let server = serve(Vec::new());
    let base_url = server.base_url.clone();
    server.finish();

    let error = block_on(provider(&base_url).instruct(&client(), "gemini-offline", "s", "u")).unwrap_err();

    assert_eq!(localized(&error).key, "error.ai.networkFailed");
    assert!(!format!("{error:?}").contains(&fixture_key()));
}
