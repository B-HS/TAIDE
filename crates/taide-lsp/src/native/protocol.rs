use lsp_types::{
    ApplyWorkspaceEditParams, ApplyWorkspaceEditResponse, CancelParams, ConfigurationItem,
    ConfigurationParams, Diagnostic, DiagnosticRelatedInformation, Location, LogMessageParams,
    MessageActionItem, NumberOrString, Position, PublishDiagnosticsParams, Range,
    RegistrationParams, ShowMessageParams, ShowMessageRequestParams, UnregistrationParams,
    WorkDoneProgress, WorkDoneProgressCreateParams, WorkspaceFolder,
};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};

use super::Failure;

pub use lsp_types;

const INVALID_REQUEST: i32 = -32600;
const METHOD_NOT_FOUND: i32 = -32601;
const INVALID_PARAMS: i32 = -32602;
const REQUEST_FAILED: i32 = -32803;
const REQUEST_CANCELLED: i32 = -32800;
const MAX_PERCENTAGE: u64 = 100;
const MAX_SEVERITY: u64 = 4;
const MAX_OFFSET: u32 = i32::MAX as u32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefreshKind {
    SemanticTokens,
    CodeLens,
    InlayHint,
    Diagnostics,
    FoldingRange,
    InlineValue,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ServerRequestKind {
    Register(RegistrationParams),
    Unregister(UnregistrationParams),
    Configuration(ConfigurationParams),
    ApplyEdit(ApplyWorkspaceEditParams),
    CreateProgress(WorkDoneProgressCreateParams),
    Refresh(RefreshKind),
    WorkspaceFolders,
    ShowMessage(ShowMessageRequestParams),
}

#[derive(Debug, PartialEq)]
pub enum ServerNotification {
    Diagnostics(PublishDiagnosticsParams),
    Log(LogMessageParams),
    ShowMessage(ShowMessageParams),
    Progress {
        token: NumberOrString,
        value: ProgressValue,
    },
    Cancel(CancelParams),
    Extension,
}

#[derive(Debug, PartialEq)]
pub enum ProgressValue {
    WorkDone(WorkDoneProgress),
    Partial(Value),
}

#[derive(Debug, PartialEq)]
pub enum ServerReply {
    Configuration(Vec<Value>),
    ApplyEdit(ApplyWorkspaceEditResponse),
    Acknowledged,
    WorkspaceFolders(Option<Vec<WorkspaceFolder>>),
    ShowMessage(Option<MessageActionItem>),
    Rejected(Rejection),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rejection {
    InvalidRequest,
    Unsupported,
    InvalidParams,
    Unavailable,
    Cancelled,
}

impl Rejection {
    pub(crate) fn response(self, id: &NumberOrString) -> Value {
        let (code, message) = match self {
            Self::InvalidRequest => (INVALID_REQUEST, "invalid request"),
            Self::Unsupported => (METHOD_NOT_FOUND, "unsupported request"),
            Self::InvalidParams => (INVALID_PARAMS, "invalid request parameters"),
            Self::Unavailable => (REQUEST_FAILED, "request unavailable"),
            Self::Cancelled => (REQUEST_CANCELLED, "request cancelled"),
        };
        json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}})
    }
}

impl ServerReply {
    pub(crate) fn response(
        self,
        id: &NumberOrString,
        request: &ServerRequestKind,
    ) -> Result<Value, Failure> {
        let result = match (self, request) {
            (Self::Rejected(rejection), _) => return Ok(rejection.response(id)),
            (Self::Configuration(values), ServerRequestKind::Configuration(params))
                if values.len() == params.items.len() =>
            {
                json!(values)
            }
            (Self::ApplyEdit(mut reply), ServerRequestKind::ApplyEdit(_)) => {
                if reply
                    .failed_change
                    .is_some_and(|index| index > i32::MAX as u32)
                    || (reply.applied
                        && (reply.failed_change.is_some() || reply.failure_reason.is_some()))
                {
                    return Err(Failure::MalformedResponse);
                }
                if !reply.applied {
                    reply.failure_reason = Some("edit rejected".into());
                }
                json!(reply)
            }
            (
                Self::Acknowledged,
                ServerRequestKind::CreateProgress(_) | ServerRequestKind::Refresh(_),
            ) => Value::Null,
            (Self::WorkspaceFolders(folders), ServerRequestKind::WorkspaceFolders) => {
                json!(folders)
            }
            (Self::ShowMessage(item), ServerRequestKind::ShowMessage(params))
                if item.as_ref().is_none_or(|item| {
                    params
                        .actions
                        .as_ref()
                        .is_some_and(|actions| actions.contains(item))
                }) =>
            {
                json!(item)
            }
            _ => return Err(Failure::MalformedResponse),
        };
        Ok(json!({"jsonrpc":"2.0","id":id,"result":result}))
    }
}

#[derive(Debug, PartialEq)]
pub enum IncomingMessage {
    Request {
        id: NumberOrString,
        request: Result<ServerRequestKind, Rejection>,
    },
    Notification(ServerNotification),
    Response,
}

macro_rules! params {
    ($value:expr, $type:ty, $variant:path) => {
        serde_json::from_value::<$type>($value.clone())
            .map($variant)
            .map_err(|_| Rejection::InvalidParams)
    };
}

fn has_nonnull_fields(value: &Value, fields: &[&str]) -> bool {
    fields
        .iter()
        .all(|field| value.get(field).is_none_or(|value| !value.is_null()))
}

fn is_range(value: &Value) -> bool {
    let position = |name| {
        let value = value.get(name)?;
        let line = value.get("line")?.as_u64()?;
        let character = value.get("character")?.as_u64()?;
        (line <= i32::MAX as u64 && character <= i32::MAX as u64).then_some((line, character))
    };
    matches!((position("start"), position("end")), (Some(start), Some(end)) if start <= end)
}

fn is_text_edits(value: &Value) -> bool {
    value.as_array().is_some_and(|edits| {
        edits
            .iter()
            .all(|edit| edit.get("range").is_some_and(is_range))
    })
}

fn decode_request(method: &str, params: &Value) -> Result<ServerRequestKind, Rejection> {
    if params.is_array() {
        return Err(Rejection::InvalidParams);
    }
    match method {
        "client/registerCapability" => {
            params!(params, RegistrationParams, ServerRequestKind::Register)
        }
        "client/unregisterCapability" => {
            params!(params, UnregistrationParams, ServerRequestKind::Unregister)
        }
        "workspace/configuration" => {
            let items = params
                .get("items")
                .and_then(Value::as_array)
                .ok_or(Rejection::InvalidParams)?
                .iter()
                .map(|item| ConfigurationItem {
                    scope_uri: decode_field(item, "scopeUri"),
                    section: decode_field(item, "section"),
                })
                .collect();
            Ok(ServerRequestKind::Configuration(ConfigurationParams {
                items,
            }))
        }
        "workspace/applyEdit" => {
            let edit = params.get("edit").ok_or(Rejection::InvalidParams)?;
            if !has_nonnull_fields(params, &["label"])
                || !has_nonnull_fields(edit, &["changes", "documentChanges", "changeAnnotations"])
                || edit.get("changes").is_some_and(|changes| {
                    !changes
                        .as_object()
                        .is_some_and(|changes| changes.values().all(is_text_edits))
                })
                || edit.get("documentChanges").is_some_and(|changes| {
                    !changes.as_array().is_some_and(|changes| {
                        changes
                            .iter()
                            .all(|change| change.get("edits").is_none_or(is_text_edits))
                    })
                })
            {
                return Err(Rejection::InvalidParams);
            }
            params!(
                params,
                ApplyWorkspaceEditParams,
                ServerRequestKind::ApplyEdit
            )
        }
        "window/workDoneProgress/create" => params!(
            params,
            WorkDoneProgressCreateParams,
            ServerRequestKind::CreateProgress
        ),
        "window/showMessageRequest" => {
            if !is_message(params) || !has_nonnull_fields(params, &["actions"]) {
                return Err(Rejection::InvalidParams);
            }
            params!(
                params,
                ShowMessageRequestParams,
                ServerRequestKind::ShowMessage
            )
        }
        "workspace/workspaceFolders" => {
            if !params.is_null() {
                return Err(Rejection::InvalidParams);
            }
            Ok(ServerRequestKind::WorkspaceFolders)
        }
        "workspace/semanticTokens/refresh"
        | "workspace/codeLens/refresh"
        | "workspace/inlayHint/refresh"
        | "workspace/diagnostic/refresh"
        | "workspace/foldingRange/refresh"
        | "workspace/inlineValue/refresh" => {
            if !params.is_null() {
                return Err(Rejection::InvalidParams);
            }
            let kind = match method {
                "workspace/semanticTokens/refresh" => RefreshKind::SemanticTokens,
                "workspace/codeLens/refresh" => RefreshKind::CodeLens,
                "workspace/inlayHint/refresh" => RefreshKind::InlayHint,
                "workspace/diagnostic/refresh" => RefreshKind::Diagnostics,
                "workspace/foldingRange/refresh" => RefreshKind::FoldingRange,
                _ => RefreshKind::InlineValue,
            };
            Ok(ServerRequestKind::Refresh(kind))
        }
        _ => Err(Rejection::Unsupported),
    }
}

fn decode_field<T: DeserializeOwned>(value: &Value, field: &str) -> Option<T> {
    serde_json::from_value(value.get(field)?.clone()).ok()
}

fn decode_position(value: &Value) -> Option<Position> {
    let offset = |field| {
        let offset = value.get(field)?.as_u64()?.min(MAX_OFFSET.into());
        u32::try_from(offset).ok()
    };
    Some(Position::new(offset("line")?, offset("character")?))
}

fn decode_range(value: &Value) -> Option<Range> {
    let start = decode_position(value.get("start")?)?;
    let end = decode_position(value.get("end")?)?;
    Some(Range::new(start.min(end), start.max(end)))
}

fn decode_related(value: &Value) -> Option<DiagnosticRelatedInformation> {
    let location = value.get("location")?;
    Some(DiagnosticRelatedInformation {
        location: Location::new(
            decode_field(location, "uri")?,
            decode_range(location.get("range")?)?,
        ),
        message: decode_field(value, "message")?,
    })
}

fn decode_diagnostic(value: &Value) -> Option<Diagnostic> {
    let related = value
        .get("relatedInformation")
        .and_then(Value::as_array)
        .map(|related| {
            related
                .iter()
                .filter_map(decode_related)
                .collect::<Vec<_>>()
        })
        .filter(|related| !related.is_empty());
    Some(Diagnostic {
        range: decode_range(value.get("range")?)?,
        severity: decode_field(value, "severity"),
        code: decode_field(value, "code"),
        code_description: decode_field(value, "codeDescription"),
        source: decode_field(value, "source"),
        message: decode_field(value, "message")?,
        related_information: related,
        tags: decode_field(value, "tags"),
        data: value.get("data").filter(|data| !data.is_null()).cloned(),
    })
}

fn decode_diagnostics(params: &Value) -> Option<PublishDiagnosticsParams> {
    Some(PublishDiagnosticsParams {
        uri: decode_field(params, "uri")?,
        version: decode_field(params, "version"),
        diagnostics: params
            .get("diagnostics")?
            .as_array()?
            .iter()
            .filter_map(decode_diagnostic)
            .collect(),
    })
}

fn decode_notification(method: &str, params: &Value) -> Result<ServerNotification, Rejection> {
    match method {
        "textDocument/publishDiagnostics" => decode_diagnostics(params)
            .map(ServerNotification::Diagnostics)
            .ok_or(Rejection::InvalidParams),
        "window/logMessage" => {
            if !is_message(params) {
                return Err(Rejection::InvalidParams);
            }
            params!(params, LogMessageParams, ServerNotification::Log)
        }
        "window/showMessage" => {
            if !is_message(params) {
                return Err(Rejection::InvalidParams);
            }
            params!(params, ShowMessageParams, ServerNotification::ShowMessage)
        }
        "$/cancelRequest" => params!(params, CancelParams, ServerNotification::Cancel),
        "$/progress" => {
            let token = serde_json::from_value::<NumberOrString>(
                params.get("token").ok_or(Rejection::InvalidParams)?.clone(),
            )
            .map_err(|_| Rejection::InvalidParams)?;
            let value = params.get("value").ok_or(Rejection::InvalidParams)?;
            let value = ProgressValue::Partial(value.clone());
            Ok(ServerNotification::Progress { token, value })
        }
        _ => Ok(ServerNotification::Extension),
    }
}

pub fn decode_work_done(value: &Value) -> Result<WorkDoneProgress, Failure> {
    if !value.is_object()
        || !has_nonnull_fields(value, &["message", "cancellable", "percentage"])
        || value
            .get("percentage")
            .is_some_and(|value| !value.as_u64().is_some_and(|value| value <= MAX_PERCENTAGE))
    {
        return Err(Failure::MalformedResponse);
    }
    serde_json::from_value(value.clone()).map_err(|_| Failure::MalformedResponse)
}

fn is_message(params: &Value) -> bool {
    params.is_object()
        && params
            .get("type")
            .and_then(Value::as_u64)
            .is_some_and(|kind| (1..=MAX_SEVERITY).contains(&kind))
}

pub fn decode(message: &Value) -> Result<IncomingMessage, Failure> {
    if !message.is_object() || message.get("jsonrpc").and_then(Value::as_str) != Some("2.0") {
        return Err(Failure::MalformedResponse);
    }
    let Some(method) = message.get("method") else {
        let id = message.get("id").ok_or(Failure::MalformedResponse)?;
        if !id.is_null() && serde_json::from_value::<NumberOrString>(id.clone()).is_err() {
            return Err(Failure::MalformedResponse);
        }
        if message.get("params").is_some()
            || message.get("result").is_some() == message.get("error").is_some()
        {
            return Err(Failure::MalformedResponse);
        }
        if let Some(error) = message.get("error") {
            if error
                .get("code")
                .and_then(Value::as_i64)
                .and_then(|code| i32::try_from(code).ok())
                .is_none()
                || error.get("message").and_then(Value::as_str).is_none()
            {
                return Err(Failure::MalformedResponse);
            }
        }
        return Ok(IncomingMessage::Response);
    };
    let method = method
        .as_str()
        .filter(|method| !method.is_empty())
        .ok_or(Failure::MalformedResponse)?;
    let params = message.get("params").unwrap_or(&Value::Null);
    let is_valid_envelope = message.get("result").is_none() && message.get("error").is_none();
    let is_valid_params =
        message.get("params").is_none() || params.is_object() || params.is_array();
    if let Some(id) = message.get("id") {
        let id = serde_json::from_value::<NumberOrString>(id.clone())
            .map_err(|_| Failure::MalformedResponse)?;
        let request = if !is_valid_envelope {
            Err(Rejection::InvalidRequest)
        } else if !is_valid_params {
            Err(Rejection::InvalidParams)
        } else {
            decode_request(method, params)
        };
        return Ok(IncomingMessage::Request { id, request });
    }
    if !is_valid_envelope || !is_valid_params {
        return Err(Failure::MalformedResponse);
    }
    Ok(IncomingMessage::Notification(
        decode_notification(method, params).unwrap_or(ServerNotification::Extension),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOCUMENT_URI: &str = "file:///synthetic/protocol.rs";

    fn diagnostics(params: Value) -> PublishDiagnosticsParams {
        let message =
            json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":params});
        match decode(&message) {
            Ok(IncomingMessage::Notification(ServerNotification::Diagnostics(params))) => params,
            other => panic!("diagnostics must decode: {other:?}"),
        }
    }

    #[test]
    fn 진단은_관련위치와_태그를_보존하고_버전은_없어도_된다() {
        let range = json!({"start":{"line":0,"character":0},"end":{"line":0,"character":5}});
        let item = json!({
            "range":range, "severity":1, "code":2322, "source":"ts", "message":"synthetic",
            "tags":[1], "data":{"kept":true},
            "relatedInformation":[{"location":{"uri":DOCUMENT_URI,"range":range},"message":"related"}]
        });
        let versioned = diagnostics(json!({"uri":DOCUMENT_URI,"version":3,"diagnostics":[item]}));
        assert_eq!(versioned.version, Some(3));
        assert_eq!(
            serde_json::to_value(&versioned.diagnostics).unwrap(),
            json!([item])
        );
        let cleared = diagnostics(json!({"uri":DOCUMENT_URI,"diagnostics":[]}));
        assert_eq!(cleared.version, None);
        assert!(cleared.diagnostics.is_empty());
    }

    #[test]
    fn 진단의_null_필드와_뒤집힌_범위와_깨진_항목은_나머지_진단을_버리지_않는다() {
        let decoded = diagnostics(json!({"uri":DOCUMENT_URI,"version":null,"diagnostics":[
            {"range":{"start":{"line":0,"character":5},"end":{"line":0,"character":0}},"message":"reversed",
                "severity":null,"code":null,"codeDescription":null,"source":null,"tags":null,"relatedInformation":null,"data":null},
            {"range":{"start":{"line":3,"character":2},"end":{"line":1,"character":7}},"message":"reversed lines"},
            {"range":{"start":{"line":0,"character":0},"end":{"line":0,"character":u64::MAX}},"message":"line end",
                "relatedInformation":[{"location":{"uri":"not a uri"},"message":"broken"}]},
            {"message":"without range"}
        ]}));
        assert_eq!(decoded.version, None);
        let [reversed, reversed_lines, line_end] = decoded.diagnostics.as_slice() else {
            panic!("only the item without a range is dropped");
        };
        assert_eq!(
            reversed.range,
            Range::new(Position::new(0, 0), Position::new(0, 5))
        );
        assert_eq!(
            reversed_lines.range,
            Range::new(Position::new(1, 7), Position::new(3, 2))
        );
        assert_eq!(
            (&reversed.severity, &reversed.code, &reversed.source),
            (&None, &None, &None)
        );
        assert_eq!(line_end.range.end.character, i32::MAX as u32);
        assert_eq!(line_end.related_information, None);
    }

    #[test]
    fn 읽을_수_없는_알림은_오류가_아니라_무시한다() {
        for (method, params) in [
            (
                "textDocument/publishDiagnostics",
                json!({"uri":"not a uri","diagnostics":[]}),
            ),
            ("window/logMessage", json!({"type":5,"message":"debug"})),
        ] {
            assert_eq!(
                decode(&json!({"jsonrpc":"2.0","method":method,"params":params})),
                Ok(IncomingMessage::Notification(ServerNotification::Extension)),
                "{method}"
            );
        }
    }

    #[test]
    fn 설정_요청은_항목_모양과_무관하게_항목마다_답할_수_있다() {
        let message = json!({"jsonrpc":"2.0","id":1,"method":"workspace/configuration","params":{"items":[
            {"section":"synthetic"}, {}, {"scopeUri":null,"section":null}, {"scopeUri":"","section":"python"}
        ]}});
        let Ok(IncomingMessage::Request {
            request: Ok(ServerRequestKind::Configuration(params)),
            ..
        }) = decode(&message)
        else {
            panic!("configuration must decode");
        };
        assert_eq!(params.items.len(), 4);
    }
}
