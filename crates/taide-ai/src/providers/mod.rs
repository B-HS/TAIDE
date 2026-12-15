pub mod anthropic;
pub mod codex;
pub mod gemini;
pub mod ollama;
pub mod omlx;

use reqwest::header::HeaderValue;
use taide_infra::redact::mask_provider_error;
use taide_model::ai::{AiInlineCompleteRequest, AiModelInfo, AiPromptTemplate};
use taide_model::error::{AppError, AppErrorKind, AppResult};

const DOT_PATH_SEGMENTS: [&str; 3] = ["", ".", ".."];

pub trait AiProviderClient {
    fn list_models(&self, client: &reqwest::Client) -> impl std::future::Future<Output = AppResult<Vec<AiModelInfo>>> + Send;
    fn complete(
        &self,
        client: &reqwest::Client,
        request: &AiInlineCompleteRequest,
        template: &AiPromptTemplate,
    ) -> impl std::future::Future<Output = AppResult<Option<String>>> + Send;
    /// General-purpose system+user chat completion, already rendered by the caller — the
    /// entry point Inline Edit and AI commit messages call, as opposed to [`Self::complete`]'s
    /// FIM-first/chat-fallback auto-tab contract. Every provider already had this exact chat
    /// mechanics as its `complete` fallback path (or, for Codex, as `complete` itself); this
    /// method reuses that same request-building/parsing code, just with pre-rendered strings
    /// instead of a template.
    fn instruct(
        &self,
        client: &reqwest::Client,
        model: &str,
        system: &str,
        user: &str,
    ) -> impl std::future::Future<Output = AppResult<Option<String>>> + Send;
}

/// Classifies a non-2xx provider response into a locale key, shared by every provider's
/// `list_models`/`complete`/`instruct` paths (T2-J 축2 — see
/// `docs/acknowledge/2026-08-24-d34-apperror-campaign-contract.md` §3.2). `body` is masked once
/// here rather than by each call site.
pub(crate) fn provider_http_error(provider: &str, status: reqwest::StatusCode, body: &str) -> AppError {
    let detail = mask_provider_error(body);
    let status_code = status.as_u16();
    match status {
        reqwest::StatusCode::UNAUTHORIZED | reqwest::StatusCode::FORBIDDEN => unauthorized_error(provider, status_code, &detail),
        reqwest::StatusCode::NOT_FOUND => AppError::localized(
            AppErrorKind::Internal,
            "error.ai.endpointNotFound",
            format!("{provider}: endpoint not found ({status_code})"),
        )
        .with_arg("provider", provider)
        .with_arg("status", status_code)
        .with_arg("detail", &detail),
        reqwest::StatusCode::REQUEST_TIMEOUT | reqwest::StatusCode::GATEWAY_TIMEOUT => {
            AppError::localized(AppErrorKind::Internal, "error.ai.timeout", format!("{provider}: request timed out"))
                .with_arg("provider", provider)
                .with_arg("detail", &detail)
        }
        reqwest::StatusCode::TOO_MANY_REQUESTS => AppError::localized(
            AppErrorKind::Internal,
            "error.ai.rateLimited",
            format!("{provider}: rate limit exceeded"),
        )
        .with_arg("provider", provider)
        .with_arg("detail", &detail),
        s if s.is_server_error() => AppError::localized(
            AppErrorKind::Internal,
            "error.ai.providerUnavailable",
            format!("{provider} is temporarily unavailable ({status_code})"),
        )
        .with_arg("provider", provider)
        .with_arg("status", status_code)
        .with_arg("detail", &detail),
        _ => AppError::localized(
            AppErrorKind::Internal,
            "error.ai.requestFailed",
            format!("{provider} request failed ({status_code}): {detail}"),
        )
        .with_arg("provider", provider)
        .with_arg("status", status_code)
        .with_arg("detail", &detail),
    }
}

/// Classifies a `send()`/`.json()` transport failure into a locale key — the counterpart to
/// [`provider_http_error`] for errors that never produced an HTTP response at all.
pub(crate) fn provider_transport_error(provider: &str, error: &reqwest::Error) -> AppError {
    let detail = mask_provider_error(&error.to_string());
    if error.is_timeout() {
        return AppError::localized(AppErrorKind::Internal, "error.ai.timeout", format!("{provider}: request timed out"))
            .with_arg("provider", provider)
            .with_arg("detail", &detail);
    }
    AppError::localized(
        AppErrorKind::Internal,
        "error.ai.networkFailed",
        format!("{provider}: network error: {detail}"),
    )
    .with_arg("provider", provider)
    .with_arg("detail", &detail)
}

/// The HTTP mechanics genuinely shared by Ollama Cloud's and oMLX's `send_chat_request` (auto-tab
/// chat-fallback + [`AiProviderClient::instruct`]): send `body` as the request's JSON payload,
/// classify a non-2xx response via [`provider_http_error`]/[`provider_transport_error`], then
/// decode the JSON body into the caller's own response DTO. Deliberately stops here — it does
/// *not* try to also unify request-body construction or response-text extraction, because those
/// two providers' JSON shapes genuinely differ (`options.num_predict` vs flat `max_tokens` on the
/// way in, `done_reason` vs `choices[].finish_reason` on the way out); forcing them into one
/// shape would be exactly the "억지 통합" the T2-A/d-37 investigations warned against. See
/// `docs/acknowledge/2026-08-25-d37-ai-batch-contract.md` §3 for the full judgment (what was and
/// wasn't abstracted, and why).
pub(crate) async fn post_json_and_parse<T: serde::de::DeserializeOwned>(
    provider: &str,
    request: reqwest::RequestBuilder,
    body: &serde_json::Value,
) -> AppResult<T> {
    let res = request
        .json(body)
        .send()
        .await
        .map_err(|error| provider_transport_error(provider, &error))?;

    if !res.status().is_success() {
        let status = res.status();
        let text = res.text().await.unwrap_or_default();
        return Err(provider_http_error(provider, status, &text));
    }

    res.json().await.map_err(|error| provider_transport_error(provider, &error))
}

/// The `error.ai.unauthorized` error [`provider_http_error`] gives a 401/403, also used by a
/// provider that reports a rejected key under another status (Gemini answers an invalid key with
/// 400 `API_KEY_INVALID`), so `status_code` stays the status the server actually sent.
pub(crate) fn unauthorized_error(provider: &str, status_code: u16, detail: &str) -> AppError {
    AppError::localized(
        AppErrorKind::Internal,
        "error.ai.unauthorized",
        format!("{provider}: request was unauthorized ({status_code})"),
    )
    .with_arg("provider", provider)
    .with_arg("status", status_code)
    .with_arg("detail", detail)
}

/// Sends `request` and decodes its JSON body, like [`post_json_and_parse`], but lets the provider
/// classify a non-2xx response itself (`classify_http_error` receives the status and raw body).
pub(crate) async fn send_and_parse<T: serde::de::DeserializeOwned>(
    provider: &str,
    request: reqwest::RequestBuilder,
    classify_http_error: impl FnOnce(reqwest::StatusCode, &str) -> AppError,
) -> AppResult<T> {
    let res = request.send().await.map_err(|error| provider_transport_error(provider, &error))?;

    if !res.status().is_success() {
        let status = res.status();
        let text = res.text().await.unwrap_or_default();
        return Err(classify_http_error(status, &text));
    }

    res.json().await.map_err(|error| provider_transport_error(provider, &error))
}

/// Builds `{base_url}/{segments}?{query}`. Every segment is appended as exactly one
/// percent-encoded path segment (`/`, `?`, `#`, `%` included) and every query value is
/// form-encoded, so a user-typed model id can never reach another path, the query or a fragment.
pub(crate) fn provider_endpoint(base_url: &str, segments: &[&str], query: &[(&str, &str)]) -> AppResult<reqwest::Url> {
    let mut url =
        reqwest::Url::parse(base_url).map_err(|_| AppError::InvalidArgument("AI provider base URL is not a valid URL".to_string()))?;
    url.path_segments_mut()
        .map_err(|_| AppError::InvalidArgument("AI provider base URL cannot carry a path".to_string()))?
        .pop_if_empty()
        .extend(segments);
    if !query.is_empty() {
        url.query_pairs_mut().extend_pairs(query);
    }
    Ok(url)
}

/// Rejects a model id that [`provider_endpoint`] could not keep as its own path segment: an empty
/// or dot segment is dropped or resolved by URL normalization, and the URL parser silently strips
/// tabs and newlines, which can turn the remainder into a dot segment.
pub(crate) fn model_path_segment(model: &str) -> AppResult<&str> {
    if DOT_PATH_SEGMENTS.contains(&model) || model.chars().any(char::is_control) {
        return Err(AppError::InvalidArgument(
            "AI model id cannot be used as a request path segment".to_string(),
        ));
    }
    Ok(model)
}

/// An API key header value marked sensitive, so `Debug` output of the request never shows it.
/// The error never carries the key itself.
pub(crate) fn api_key_header_value(provider: &str, api_key: &str) -> AppResult<HeaderValue> {
    let mut value = HeaderValue::from_str(api_key)
        .map_err(|_| AppError::InvalidArgument(format!("{provider} API key contains characters an HTTP header cannot carry")))?;
    value.set_sensitive(true);
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE_URL: &str = "http://127.0.0.1:9";
    const HOSTILE_MODEL_ID: &str = "../x?y#z";

    #[test]
    fn 모델_id의_슬래시_물음표_샵은_한_경로_조각_안에_인코딩되어_다른_경로나_쿼리가_되지_않는다() {
        let model = model_path_segment(HOSTILE_MODEL_ID).unwrap();
        let url = provider_endpoint(BASE_URL, &["v1", "models", model], &[]).unwrap();

        assert_eq!(url.path(), "/v1/models/..%2Fx%3Fy%23z");
        assert_eq!(url.query(), None);
        assert_eq!(url.fragment(), None);
        assert_eq!(url.path_segments().unwrap().count(), 3);
    }

    #[test]
    fn 모델_id에_동작_접미사를_붙여도_한_조각으로_남는다() {
        let segment = format!("{}:generateContent", model_path_segment(HOSTILE_MODEL_ID).unwrap());
        let url = provider_endpoint(BASE_URL, &["v1beta", "models", &segment], &[]).unwrap();

        assert_eq!(url.path(), "/v1beta/models/..%2Fx%3Fy%23z:generateContent");
        assert_eq!(url.query(), None);
        assert_eq!(url.fragment(), None);
    }

    #[test]
    fn 빈_조각_점_조각과_제어_문자가_든_모델_id는_거부한다() {
        for model in ["", ".", "..", ".\n.", "\t..", "model\r"] {
            assert!(
                matches!(model_path_segment(model), Err(AppError::InvalidArgument(_))),
                "{model:?} 는 거부되어야 한다"
            );
        }
        assert_eq!(model_path_segment("claude-sonnet-4-5").unwrap(), "claude-sonnet-4-5");
        assert_eq!(model_path_segment("%2e%2e").unwrap(), "%2e%2e");
    }

    #[test]
    fn 퍼센트로_적은_점_두개는_퍼센트가_인코딩되어_상위_경로가_되지_않는다() {
        let url = provider_endpoint(BASE_URL, &["v1", "models", "%2e%2e"], &[]).unwrap();

        assert_eq!(url.path(), "/v1/models/%252e%252e");
    }

    #[test]
    fn 쿼리_값은_form_인코딩되고_쿼리가_없으면_물음표도_없다() {
        let url = provider_endpoint(BASE_URL, &["v1", "models"], &[("limit", "1000"), ("after_id", "a&b=c#d")]).unwrap();
        assert_eq!(url.path(), "/v1/models");
        assert_eq!(url.query(), Some("limit=1000&after_id=a%26b%3Dc%23d"));

        let bare = provider_endpoint(BASE_URL, &["v1", "models"], &[]).unwrap();
        assert_eq!(bare.as_str(), "http://127.0.0.1:9/v1/models");
    }

    #[test]
    fn 기본_주소의_끝_슬래시와_기존_경로는_한번만_이어진다() {
        let trailing = provider_endpoint("https://api.example.test/", &["v1", "messages"], &[]).unwrap();
        assert_eq!(trailing.as_str(), "https://api.example.test/v1/messages");

        let nested = provider_endpoint("http://127.0.0.1:9/proxy/", &["v1"], &[]).unwrap();
        assert_eq!(nested.as_str(), "http://127.0.0.1:9/proxy/v1");
    }

    #[test]
    fn api_key_헤더_값은_민감_표시되고_오류에_키가_남지_않는다() {
        let key = format!("{}{}", "fixture-", "header-key");
        let value = api_key_header_value("anthropic", &key).unwrap();
        assert!(value.is_sensitive());
        assert!(!format!("{value:?}").contains(&key));

        let broken = format!("{key}\n");
        let error = api_key_header_value("anthropic", &broken).unwrap_err();
        assert!(matches!(error, AppError::InvalidArgument(_)));
        assert!(!format!("{error:?}").contains(&key));
    }

    #[test]
    fn 권한_오류는_실제_상태_코드를_args에_남긴다() {
        let AppError::Localized(localized) = unauthorized_error("gemini", 400, "detail") else {
            panic!("localized 에러여야 한다");
        };
        assert_eq!(localized.key, "error.ai.unauthorized");
        assert_eq!(localized.args["status"], "400");
        assert_eq!(localized.args["provider"], "gemini");
    }
}
