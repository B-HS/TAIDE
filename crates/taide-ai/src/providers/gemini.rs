use serde::Deserialize;

use crate::prompt;
use crate::providers::{
    api_key_header_value, model_path_segment, provider_endpoint, provider_http_error, send_and_parse, unauthorized_error, AiProviderClient,
};
use taide_infra::redact::mask_provider_error;
use taide_model::ai::{AiInlineCompleteRequest, AiModelInfo, AiPromptTemplate, AiPromptVars};
use taide_model::error::{AppError, AppResult};

pub const GEMINI_BASE_URL: &str = "https://generativelanguage.googleapis.com";
const GEMINI_PROVIDER_NAME: &str = "gemini";
const API_KEY_HEADER: &str = "x-goog-api-key";
const API_VERSION_SEGMENT: &str = "v1beta";
const MODELS_SEGMENT: &str = "models";
const MODEL_NAME_PREFIX: &str = "models/";
const GENERATE_CONTENT_METHOD: &str = "generateContent";
const PAGE_SIZE_PARAM: &str = "pageSize";
const PAGE_TOKEN_PARAM: &str = "pageToken";
const MODELS_PAGE_SIZE: &str = "1000";
const MODELS_MAX_PAGES: usize = 20;
const COMPLETE_MAX_OUTPUT_TOKENS: u32 = 4_096;
const INSTRUCT_MAX_OUTPUT_TOKENS: u32 = 16_000;
const FINISH_REASON_STOP: &str = "STOP";
const FINISH_REASON_MAX_TOKENS: &str = "MAX_TOKENS";
const NO_CANDIDATE_REASON: &str = "no candidates";
const INVALID_API_KEY_REASON: &str = "API_KEY_INVALID";
const ERROR_DETAILS_POINTER: &str = "/error/details";

pub struct GeminiProvider {
    pub api_key: String,
    pub base_url: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GeminiModelsPage {
    #[serde(default)]
    models: Vec<GeminiModel>,
    #[serde(default)]
    next_page_token: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GeminiModel {
    name: String,
    #[serde(default)]
    display_name: Option<String>,
    #[serde(default)]
    supported_generation_methods: Option<Vec<String>>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GeminiGenerateResponse {
    #[serde(default)]
    candidates: Vec<GeminiCandidate>,
    #[serde(default)]
    prompt_feedback: Option<GeminiPromptFeedback>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GeminiCandidate {
    #[serde(default)]
    content: Option<GeminiContent>,
    #[serde(default)]
    finish_reason: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
struct GeminiContent {
    #[serde(default)]
    parts: Vec<serde_json::Value>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GeminiPromptFeedback {
    #[serde(default)]
    block_reason: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum GenerateOutcome {
    Complete,
    Truncated,
    Blocked(String),
}

fn supports_generate_content(model: &GeminiModel) -> bool {
    model
        .supported_generation_methods
        .as_ref()
        .is_none_or(|methods| methods.iter().any(|method| method == GENERATE_CONTENT_METHOD))
}

fn model_info(model: GeminiModel) -> AiModelInfo {
    let model_id = model
        .name
        .strip_prefix(MODEL_NAME_PREFIX)
        .map_or_else(|| model.name.clone(), str::to_string);
    AiModelInfo {
        model_id,
        display_name: model.display_name,
    }
}

fn next_page_token(page: &GeminiModelsPage) -> Option<&str> {
    page.next_page_token.as_deref().filter(|token| !token.is_empty())
}

fn build_generate_body(system: &str, user: &str, max_output_tokens: u32) -> serde_json::Value {
    serde_json::json!({
        "systemInstruction": { "parts": [{ "text": system }] },
        "contents": [{ "role": "user", "parts": [{ "text": user }] }],
        "generationConfig": { "maxOutputTokens": max_output_tokens },
    })
}

fn first_candidate_text(parsed: &GeminiGenerateResponse) -> Option<String> {
    let parts = parsed.candidates.first()?.content.as_ref()?.parts.as_slice();
    let text: String = parts
        .iter()
        .filter(|part| part.get("thought").and_then(serde_json::Value::as_bool) != Some(true))
        .filter_map(|part| part.get("text").and_then(serde_json::Value::as_str))
        .collect();
    (!text.trim().is_empty()).then_some(text)
}

fn classify_response(parsed: &GeminiGenerateResponse) -> GenerateOutcome {
    if let Some(block_reason) = parsed
        .prompt_feedback
        .as_ref()
        .and_then(|feedback| feedback.block_reason.as_deref())
    {
        return GenerateOutcome::Blocked(block_reason.to_string());
    }
    let Some(candidate) = parsed.candidates.first() else {
        return GenerateOutcome::Blocked(NO_CANDIDATE_REASON.to_string());
    };
    match candidate.finish_reason.as_deref() {
        None | Some(FINISH_REASON_STOP) => GenerateOutcome::Complete,
        Some(FINISH_REASON_MAX_TOKENS) => GenerateOutcome::Truncated,
        Some(reason) => GenerateOutcome::Blocked(reason.to_string()),
    }
}

fn extract_generated_text(parsed: GeminiGenerateResponse, fail_on_incomplete: bool) -> AppResult<Option<String>> {
    match (classify_response(&parsed), fail_on_incomplete) {
        (GenerateOutcome::Complete, _) | (GenerateOutcome::Truncated, false) => Ok(first_candidate_text(&parsed)),
        (GenerateOutcome::Blocked(_), false) => Ok(None),
        (GenerateOutcome::Truncated, true) => Err(AppError::Internal(
            "gemini response was truncated at the output token limit".to_string(),
        )),
        (GenerateOutcome::Blocked(reason), true) => {
            Err(AppError::Internal(format!("gemini did not answer this request (reason: {reason})")))
        }
    }
}

fn is_invalid_api_key(body: &str) -> bool {
    let Ok(parsed) = serde_json::from_str::<serde_json::Value>(body) else {
        return false;
    };
    parsed
        .pointer(ERROR_DETAILS_POINTER)
        .and_then(serde_json::Value::as_array)
        .is_some_and(|details| {
            details
                .iter()
                .any(|detail| detail.get("reason").and_then(serde_json::Value::as_str) == Some(INVALID_API_KEY_REASON))
        })
}

fn gemini_http_error(status: reqwest::StatusCode, body: &str) -> AppError {
    if status == reqwest::StatusCode::BAD_REQUEST && is_invalid_api_key(body) {
        return unauthorized_error(GEMINI_PROVIDER_NAME, status.as_u16(), &mask_provider_error(body));
    }
    provider_http_error(GEMINI_PROVIDER_NAME, status, body)
}

impl GeminiProvider {
    fn authorized(&self, request: reqwest::RequestBuilder) -> AppResult<reqwest::RequestBuilder> {
        Ok(request.header(API_KEY_HEADER, api_key_header_value(GEMINI_PROVIDER_NAME, &self.api_key)?))
    }

    async fn fetch_models_page(&self, client: &reqwest::Client, page_token: Option<&str>) -> AppResult<GeminiModelsPage> {
        let mut query = vec![(PAGE_SIZE_PARAM, MODELS_PAGE_SIZE)];
        if let Some(page_token) = page_token {
            query.push((PAGE_TOKEN_PARAM, page_token));
        }
        let url = provider_endpoint(&self.base_url, &[API_VERSION_SEGMENT, MODELS_SEGMENT], &query)?;
        send_and_parse(GEMINI_PROVIDER_NAME, self.authorized(client.get(url))?, gemini_http_error).await
    }

    async fn generate(
        &self,
        client: &reqwest::Client,
        model: &str,
        body: &serde_json::Value,
        fail_on_incomplete: bool,
    ) -> AppResult<Option<String>> {
        let method_segment = format!("{}:{GENERATE_CONTENT_METHOD}", model_path_segment(model)?);
        let url = provider_endpoint(&self.base_url, &[API_VERSION_SEGMENT, MODELS_SEGMENT, &method_segment], &[])?;
        let request = self.authorized(client.post(url))?.json(body);
        let parsed: GeminiGenerateResponse = send_and_parse(GEMINI_PROVIDER_NAME, request, gemini_http_error).await?;
        extract_generated_text(parsed, fail_on_incomplete)
    }
}

impl AiProviderClient for GeminiProvider {
    async fn list_models(&self, client: &reqwest::Client) -> AppResult<Vec<AiModelInfo>> {
        let mut models = Vec::new();
        let mut page_token: Option<String> = None;
        for _ in 0..MODELS_MAX_PAGES {
            let page = self.fetch_models_page(client, page_token.as_deref()).await?;
            let next = next_page_token(&page).map(str::to_string);
            models.extend(page.models.into_iter().filter(supports_generate_content).map(model_info));
            let Some(next) = next else {
                break;
            };
            page_token = Some(next);
        }
        Ok(models)
    }

    async fn complete(
        &self,
        client: &reqwest::Client,
        request: &AiInlineCompleteRequest,
        template: &AiPromptTemplate,
    ) -> AppResult<Option<String>> {
        let vars = AiPromptVars {
            prefix: &request.prefix,
            suffix: &request.suffix,
            language: &request.language,
            file_path: &request.file_path,
        };
        let system = prompt::render(&template.chat.system, &vars);
        let user = prompt::render(&template.chat.user, &vars);
        let body = build_generate_body(&system, &user, COMPLETE_MAX_OUTPUT_TOKENS);
        self.generate(client, &request.model, &body, false).await
    }

    async fn instruct(&self, client: &reqwest::Client, model: &str, system: &str, user: &str) -> AppResult<Option<String>> {
        let body = build_generate_body(system, user, INSTRUCT_MAX_OUTPUT_TOKENS);
        self.generate(client, model, &body, true).await
    }
}

#[cfg(test)]
#[path = "gemini_tests.rs"]
mod tests;
