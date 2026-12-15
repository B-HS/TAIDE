use std::collections::HashMap;
use std::sync::{Mutex, OnceLock, PoisonError};

use serde::Deserialize;

use crate::prompt;
use crate::providers::{
    api_key_header_value, model_path_segment, post_json_and_parse, provider_endpoint, provider_http_error, send_and_parse, AiProviderClient,
};
use taide_infra::redact::mask_provider_error;
use taide_model::ai::{AiInlineCompleteRequest, AiModelInfo, AiPromptTemplate, AiPromptVars};
use taide_model::error::{AppError, AppResult};

pub const ANTHROPIC_BASE_URL: &str = "https://api.anthropic.com";
const ANTHROPIC_PROVIDER_NAME: &str = "anthropic";
const API_KEY_HEADER: &str = "x-api-key";
const API_VERSION_HEADER: &str = "anthropic-version";
const API_VERSION: &str = "2026-10-21";
const API_VERSION_SEGMENT: &str = "v1";
const MODELS_SEGMENT: &str = "models";
const MESSAGES_SEGMENT: &str = "messages";
const PAGE_LIMIT_PARAM: &str = "limit";
const PAGE_AFTER_PARAM: &str = "after_id";
const MODELS_PAGE_LIMIT: &str = "1000";
const MODELS_MAX_PAGES: usize = 20;
const COMPLETE_MAX_TOKENS: u32 = 4_096;
const INSTRUCT_MAX_TOKENS: u32 = 16_000;
const AUTO_TAB_EFFORT: &str = "low";
const EFFORT_SUPPORT_POINTER: &str = "/effort/low/supported";
const TEXT_BLOCK_TYPE: &str = "text";
const STOP_REASON_END_TURN: &str = "end_turn";
const STOP_REASON_STOP_SEQUENCE: &str = "stop_sequence";
const STOP_REASON_REFUSAL: &str = "refusal";
const MISSING_STOP_REASON: &str = "none";

type EffortSupportCache = Mutex<HashMap<String, bool>>;

fn effort_support_cache() -> &'static EffortSupportCache {
    static CACHE: OnceLock<EffortSupportCache> = OnceLock::new();
    CACHE.get_or_init(Default::default)
}

fn cached_effort_support(cache: &EffortSupportCache, model: &str) -> Option<bool> {
    cache.lock().unwrap_or_else(PoisonError::into_inner).get(model).copied()
}

fn remember_effort_support(cache: &EffortSupportCache, model: &str, supported: bool) {
    cache
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(model.to_string(), supported);
}

pub struct AnthropicProvider {
    pub api_key: String,
    pub base_url: String,
}

#[derive(Debug, Default, Deserialize)]
struct AnthropicModelsPage {
    #[serde(default)]
    data: Vec<AnthropicModel>,
    #[serde(default)]
    has_more: bool,
    #[serde(default)]
    last_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AnthropicModel {
    id: String,
    #[serde(default)]
    display_name: Option<String>,
    #[serde(default)]
    capabilities: Option<serde_json::Value>,
}

#[derive(Debug, Default, Deserialize)]
struct AnthropicMessageResponse {
    #[serde(default)]
    content: Vec<serde_json::Value>,
    #[serde(default)]
    stop_reason: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StopOutcome {
    Complete,
    Refused,
    Incomplete,
}

fn supports_low_effort(capabilities: Option<&serde_json::Value>) -> bool {
    capabilities
        .and_then(|capabilities| capabilities.pointer(EFFORT_SUPPORT_POINTER))
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false)
}

fn next_page_cursor(page: &AnthropicModelsPage) -> Option<&str> {
    if !page.has_more {
        return None;
    }
    page.last_id.as_deref().filter(|last_id| !last_id.is_empty())
}

fn build_messages_body(model: &str, system: &str, user: &str, max_tokens: u32, effort: Option<&str>) -> serde_json::Value {
    let mut body = serde_json::json!({
        "model": model,
        "max_tokens": max_tokens,
        "system": system,
        "messages": [{ "role": "user", "content": user }],
    });
    if let Some(effort) = effort {
        body["output_config"] = serde_json::json!({ "effort": effort });
    }
    body
}

fn joined_text(content: &[serde_json::Value]) -> Option<String> {
    let text: String = content
        .iter()
        .filter(|block| block.get("type").and_then(serde_json::Value::as_str) == Some(TEXT_BLOCK_TYPE))
        .filter_map(|block| block.get("text").and_then(serde_json::Value::as_str))
        .collect();
    (!text.trim().is_empty()).then_some(text)
}

fn classify_stop_reason(stop_reason: Option<&str>) -> StopOutcome {
    match stop_reason {
        Some(STOP_REASON_END_TURN | STOP_REASON_STOP_SEQUENCE) => StopOutcome::Complete,
        Some(STOP_REASON_REFUSAL) => StopOutcome::Refused,
        _ => StopOutcome::Incomplete,
    }
}

fn extract_message_text(parsed: AnthropicMessageResponse, fail_on_incomplete: bool) -> AppResult<Option<String>> {
    let outcome = classify_stop_reason(parsed.stop_reason.as_deref());
    match (outcome, fail_on_incomplete) {
        (StopOutcome::Complete, _) | (StopOutcome::Incomplete, false) => Ok(joined_text(&parsed.content)),
        (StopOutcome::Refused, false) => Ok(None),
        (StopOutcome::Refused, true) => Err(AppError::Internal("anthropic declined to answer this request".to_string())),
        (StopOutcome::Incomplete, true) => Err(AppError::Internal(format!(
            "anthropic response stopped before it was complete (stop_reason: {})",
            mask_provider_error(parsed.stop_reason.as_deref().unwrap_or(MISSING_STOP_REASON))
        ))),
    }
}

fn anthropic_http_error(status: reqwest::StatusCode, body: &str) -> AppError {
    provider_http_error(ANTHROPIC_PROVIDER_NAME, status, body)
}

impl AnthropicProvider {
    fn authorized(&self, request: reqwest::RequestBuilder) -> AppResult<reqwest::RequestBuilder> {
        Ok(request
            .header(API_KEY_HEADER, api_key_header_value(ANTHROPIC_PROVIDER_NAME, &self.api_key)?)
            .header(API_VERSION_HEADER, API_VERSION))
    }

    async fn fetch_models_page(&self, client: &reqwest::Client, after_id: Option<&str>) -> AppResult<AnthropicModelsPage> {
        let mut query = vec![(PAGE_LIMIT_PARAM, MODELS_PAGE_LIMIT)];
        if let Some(after_id) = after_id {
            query.push((PAGE_AFTER_PARAM, after_id));
        }
        let url = provider_endpoint(&self.base_url, &[API_VERSION_SEGMENT, MODELS_SEGMENT], &query)?;
        send_and_parse(ANTHROPIC_PROVIDER_NAME, self.authorized(client.get(url))?, anthropic_http_error).await
    }

    async fn list_models_with_cache(&self, client: &reqwest::Client, cache: &EffortSupportCache) -> AppResult<Vec<AiModelInfo>> {
        let mut models = Vec::new();
        let mut after_id: Option<String> = None;
        for _ in 0..MODELS_MAX_PAGES {
            let page = self.fetch_models_page(client, after_id.as_deref()).await?;
            let next = next_page_cursor(&page).map(str::to_string);
            for model in page.data {
                remember_effort_support(cache, &model.id, supports_low_effort(model.capabilities.as_ref()));
                models.push(AiModelInfo {
                    model_id: model.id,
                    display_name: model.display_name,
                });
            }
            let Some(next) = next else {
                break;
            };
            after_id = Some(next);
        }
        Ok(models)
    }

    async fn fetch_effort_support(&self, client: &reqwest::Client, model: &str) -> AppResult<bool> {
        let url = provider_endpoint(
            &self.base_url,
            &[API_VERSION_SEGMENT, MODELS_SEGMENT, model_path_segment(model)?],
            &[],
        )?;
        let parsed: AnthropicModel =
            send_and_parse(ANTHROPIC_PROVIDER_NAME, self.authorized(client.get(url))?, anthropic_http_error).await?;
        Ok(supports_low_effort(parsed.capabilities.as_ref()))
    }

    async fn auto_tab_effort(&self, client: &reqwest::Client, model: &str, cache: &EffortSupportCache) -> Option<&'static str> {
        let supported = match cached_effort_support(cache, model) {
            Some(supported) => supported,
            None => {
                let supported = self.fetch_effort_support(client, model).await.ok()?;
                remember_effort_support(cache, model, supported);
                supported
            }
        };
        supported.then_some(AUTO_TAB_EFFORT)
    }

    async fn complete_with_cache(
        &self,
        client: &reqwest::Client,
        request: &AiInlineCompleteRequest,
        template: &AiPromptTemplate,
        cache: &EffortSupportCache,
    ) -> AppResult<Option<String>> {
        let vars = AiPromptVars {
            prefix: &request.prefix,
            suffix: &request.suffix,
            language: &request.language,
            file_path: &request.file_path,
        };
        let system = prompt::render(&template.chat.system, &vars);
        let user = prompt::render(&template.chat.user, &vars);
        let effort = self.auto_tab_effort(client, &request.model, cache).await;
        let body = build_messages_body(&request.model, &system, &user, COMPLETE_MAX_TOKENS, effort);
        self.send_message(client, &body, false).await
    }

    async fn send_message(
        &self,
        client: &reqwest::Client,
        body: &serde_json::Value,
        fail_on_incomplete: bool,
    ) -> AppResult<Option<String>> {
        let url = provider_endpoint(&self.base_url, &[API_VERSION_SEGMENT, MESSAGES_SEGMENT], &[])?;
        let request = self.authorized(client.post(url))?;
        let parsed: AnthropicMessageResponse = post_json_and_parse(ANTHROPIC_PROVIDER_NAME, request, body).await?;
        extract_message_text(parsed, fail_on_incomplete)
    }
}

impl AiProviderClient for AnthropicProvider {
    async fn list_models(&self, client: &reqwest::Client) -> AppResult<Vec<AiModelInfo>> {
        self.list_models_with_cache(client, effort_support_cache()).await
    }

    async fn complete(
        &self,
        client: &reqwest::Client,
        request: &AiInlineCompleteRequest,
        template: &AiPromptTemplate,
    ) -> AppResult<Option<String>> {
        self.complete_with_cache(client, request, template, effort_support_cache()).await
    }

    async fn instruct(&self, client: &reqwest::Client, model: &str, system: &str, user: &str) -> AppResult<Option<String>> {
        let body = build_messages_body(model, system, user, INSTRUCT_MAX_TOKENS, None);
        self.send_message(client, &body, true).await
    }
}

#[cfg(test)]
#[path = "anthropic_tests.rs"]
mod tests;
