use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use egui::{Context, Event, Key, Ui};
use serde_json::{Value, json};
use taide_model::ai::{AiInlineCompleteRequest, AiInlineEditRequest, AiTextResponse};
use taide_model::error::AppError;
use taide_model::ids::{PaneId, ProjectId};
use taide_model::locale::ResolvedLocale;
use taide_model::theme::ResolvedTheme;
use taide_native_editor::completion::{Command, PartialAccept, partial_accept_length};
use taide_native_editor::completion_preview::{GhostText, Mode, Options, compute};
use taide_native_editor::diagnostics::{Marker, MarkerSet, Message as DiagnosticMessage, Severity};
use taide_native_editor::document::{DocumentId, DocumentKey, DocumentSnapshot, EditorError};
use taide_native_editor::editing::{line_content_range, paste};
use taide_native_editor::line_tokens::{LineTokens, TokenStyleTable};
use taide_native_editor::lsp::{Position, position_to_byte};
use taide_native_editor::store::EditorStore;
use taide_native_editor::view::ViewId;
use taide_native_syntax::{
    DocumentTokens, LineState, TextmateTokenizer, TokenTheme, TokenizerLimits, bundled_grammar_set,
    is_too_large_for_tokenization,
};
use taide_native_ui::editor_completion::{Provider, Trigger, Widget};
use taide_native_ui::editor_surface::EditorTokens;
use taide_native_ui::intents::editor::Intent;
use taide_native_ui::snapshot::ShellSnapshot;

use crate::channels::ChannelId;
use crate::remote_surfaces::{RemoteActions, Strings};
use crate::shell::Call;

#[derive(Default)]
pub struct State {}

pub struct HighlightedDocument {
    document: DocumentId,
    revision: u64,
    language: String,
    theme: ResolvedTheme,
    lines: LineTokens,
    styles: TokenStyleTable,
}

impl HighlightedDocument {
    pub fn build(document: &DocumentSnapshot, theme: &ResolvedTheme) -> Option<Self> {
        if is_too_large_for_tokenization(document.rope.len_utf16_cu(), document.rope.len_lines()) {
            return None;
        }
        let language = document.metadata.language_id.as_str();
        let grammars = bundled_grammar_set(&[language]).ok()?;
        let token_theme = TokenTheme::from_resolved(theme).ok()?;
        let mut tokenizer = TextmateTokenizer::new(
            &grammars,
            token_theme.settings(),
            TokenizerLimits::default(),
        )
        .ok()?;
        let styles = token_theme.style_table(&tokenizer).ok()?;
        let line_count = document.rope.len_lines();
        let mut tokens = DocumentTokens::new(line_count);
        let mut state: Option<LineState> = None;
        let mut text = String::new();
        for line in 0..line_count {
            text.clear();
            text.extend(
                document
                    .rope
                    .byte_slice(line_content_range(document, line))
                    .chunks(),
            );
            let tokenized = tokenizer
                .try_tokenize_line(language, &text, state.as_ref())
                .ok()?;
            state = Some(tokenized.end_state.clone());
            tokens.accept(line, vec![tokenized]);
        }
        Some(Self {
            document: document.id,
            revision: document.revision,
            language: language.into(),
            theme: theme.clone(),
            lines: tokens.tokens().clone(),
            styles,
        })
    }

    pub fn matches(&self, document: &DocumentSnapshot, theme: &ResolvedTheme) -> bool {
        self.document == document.id
            && self.revision == document.revision
            && self.language == document.metadata.language_id
            && &self.theme == theme
    }

    pub fn frame(&self) -> EditorTokens<'_> {
        EditorTokens {
            revision: self.revision,
            lines: &self.lines,
            styles: &self.styles,
        }
    }
}

pub fn new_untitled_call(project: &ProjectId, pane: &PaneId) -> Call {
    Call {
        command: "layout_open_untitled",
        args: json!({"projectId": project, "target": pane}),
    }
}

const AI_DEBOUNCE_SECONDS: f64 = 0.3;
const AI_PREFIX_CHARS: usize = 4_000;
const AI_SUFFIX_CHARS: usize = 2_000;
const AI_COMPLETION_BYTES: usize = 32 * 1024;
const AI_OWNER: &str = "remote";
const LSP_OWNER: &str = "remote";

struct OpenDocument {
    uri: String,
    version: u64,
    revision: u64,
}

struct LspSession {
    project: ProjectId,
    server: String,
    root: String,
    channel: ChannelId,
    channel_argument: String,
    session_id: Option<String>,
    initialized: bool,
    opened: BTreeMap<DocumentId, OpenDocument>,
    diagnostics: HashMap<String, Vec<Value>>,
}

struct DesiredSession {
    project: ProjectId,
    server: String,
    root: String,
}

#[derive(Default)]
pub struct LspState {
    sessions: BTreeMap<String, LspSession>,
    desired: BTreeMap<String, DesiredSession>,
}

pub fn lsp_server_for_language(language: &str) -> Option<&'static str> {
    match language {
        "rust" => Some("rustAnalyzer"),
        "typescript" | "typescriptreact" | "javascript" | "javascriptreact" => Some("vtsls"),
        "python" => Some("basedPyright"),
        "markdown" => Some("marksman"),
        "json" | "jsonc" => Some("vscodeJsonLanguageServer"),
        "css" | "scss" | "less" => Some("vscodeCssLanguageServer"),
        "html" => Some("vscodeHtmlLanguageServer"),
        _ => None,
    }
}

impl LspState {
    pub fn key(project: &ProjectId, server: &str) -> String {
        format!("{project}/{server}")
    }

    pub fn begin(
        &mut self,
        project: ProjectId,
        server: String,
        root: String,
        channel: ChannelId,
        channel_argument: String,
    ) -> String {
        let key = Self::key(&project, &server);
        self.desired.insert(
            key.clone(),
            DesiredSession {
                project: project.clone(),
                server: server.clone(),
                root: root.clone(),
            },
        );
        self.sessions.insert(
            key.clone(),
            LspSession {
                project,
                server,
                root,
                channel,
                channel_argument,
                session_id: None,
                initialized: false,
                opened: BTreeMap::new(),
                diagnostics: HashMap::new(),
            },
        );
        key
    }

    pub fn spawn_call(&self, key: &str) -> Option<Call> {
        let session = self.sessions.get(key)?;
        Some(Call {
            command: "lsp_spawn",
            args: json!({
                "request": {
                    "projectId": session.project,
                    "serverId": session.server,
                    "root": session.root,
                    "owner": LSP_OWNER,
                },
                "onMessage": session.channel_argument,
            }),
        })
    }

    pub fn spawned(&mut self, key: &str, session_id: String) -> Vec<Call> {
        let Some(session) = self.sessions.get_mut(key) else {
            return Vec::new();
        };
        if session.session_id.is_some() {
            return Vec::new();
        }
        session.session_id = Some(session_id.clone());
        session.initialized = false;
        vec![lsp_send_call(
            &session_id,
            json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "initialize",
                "params": {
                    "processId": Value::Null,
                    "rootUri": format!("file://{}", session.root),
                    "capabilities": {},
                },
            }),
        )]
    }

    pub fn message(&mut self, key: &str, message: &Value) -> Vec<Call> {
        let Some(session) = self.sessions.get_mut(key) else {
            return Vec::new();
        };
        if message.get("method").and_then(Value::as_str) == Some("textDocument/publishDiagnostics")
            && let Some(params) = message.get("params")
            && let Some(uri) = params.get("uri").and_then(Value::as_str)
        {
            if let Some(diagnostics) = params.get("diagnostics").and_then(Value::as_array) {
                session
                    .diagnostics
                    .insert(uri.to_string(), diagnostics.clone());
            }
            return Vec::new();
        }
        if !session.initialized
            && message.get("id").and_then(Value::as_i64) == Some(1)
            && message.get("result").is_some()
        {
            session.initialized = true;
            let Some(session_id) = session.session_id.clone() else {
                return Vec::new();
            };
            return vec![lsp_send_call(
                &session_id,
                json!({"jsonrpc": "2.0", "method": "initialized", "params": {}}),
            )];
        }
        Vec::new()
    }

    pub fn open_document(&mut self, key: &str, document: &DocumentSnapshot) -> Option<Call> {
        let session = self.sessions.get_mut(key)?;
        if !session.initialized || session.opened.contains_key(&document.id) {
            return None;
        }
        let uri = document_uri(document)?;
        let call = did_open_call(session, document, &uri)?;
        session.opened.insert(
            document.id,
            OpenDocument {
                uri,
                version: 1,
                revision: document.revision,
            },
        );
        Some(call)
    }

    pub fn change_document(&mut self, key: &str, document: &DocumentSnapshot) -> Option<Call> {
        let session = self.sessions.get_mut(key)?;
        let open = session.opened.get_mut(&document.id)?;
        if open.revision == document.revision {
            return None;
        }
        open.version = open.version.saturating_add(1);
        open.revision = document.revision;
        let version = open.version;
        let uri = open.uri.clone();
        let session_id = session.session_id.clone()?;
        Some(did_change_call(&session_id, &uri, version, document))
    }

    pub fn close_document(&mut self, key: &str, document: DocumentId) -> Option<Call> {
        let session = self.sessions.get_mut(key)?;
        let open = session.opened.remove(&document)?;
        let session_id = session.session_id.clone()?;
        Some(did_close_call(&session_id, &open.uri))
    }

    pub fn diagnostics(&self, key: &str, document: &DocumentSnapshot) -> Option<Arc<MarkerSet>> {
        let session = self.sessions.get(key)?;
        let uri = document_uri(document)?;
        let values = session.diagnostics.get(&uri)?;
        let mut markers = Vec::new();
        for value in values {
            let range = value.get("range")?;
            let start = range.get("start")?;
            let end = range.get("end")?;
            let start = Position {
                line: u32::try_from(start.get("line")?.as_u64()?).ok()?,
                character: u32::try_from(start.get("character")?.as_u64()?).ok()?,
            };
            let end = Position {
                line: u32::try_from(end.get("line")?.as_u64()?).ok()?,
                character: u32::try_from(end.get("character")?.as_u64()?).ok()?,
            };
            let start = position_to_byte(document, start).ok()?;
            let end = position_to_byte(document, end).ok()?;
            let severity = match value.get("severity").and_then(Value::as_u64) {
                Some(2) => Severity::Warning,
                Some(3) => Severity::Information,
                Some(4) => Severity::Hint,
                _ => Severity::Error,
            };
            markers.push(Marker {
                bytes: start..end,
                message: Arc::new(DiagnosticMessage {
                    severity,
                    text: value.get("message")?.as_str()?.into(),
                    source: value.get("source").and_then(Value::as_str).map(Into::into),
                    code: value.get("code").and_then(Value::as_str).map(Into::into),
                }),
            });
        }
        MarkerSet::new(document, markers).ok().map(Arc::new)
    }

    pub fn keys(&self) -> Vec<(String, ChannelId)> {
        self.sessions
            .iter()
            .map(|(key, session)| (key.clone(), session.channel))
            .collect()
    }

    pub fn detach_connections(&mut self) {
        self.sessions.clear();
    }

    pub fn reset_runtime(&mut self) {
        for session in self.sessions.values_mut() {
            session.session_id = None;
            session.initialized = false;
            session.opened.clear();
            session.diagnostics.clear();
        }
    }

    pub fn stop_calls(&mut self) -> Vec<Call> {
        let keys = self.sessions.keys().cloned().collect::<Vec<_>>();
        let mut calls = Vec::new();
        for key in keys {
            calls.extend(self.stop_session(&key));
        }
        self.desired.clear();
        calls
    }

    pub fn stop_session(&mut self, key: &str) -> Vec<Call> {
        let Some(session) = self.sessions.remove(key) else {
            return Vec::new();
        };
        self.desired.remove(key);
        let Some(session_id) = session.session_id else {
            return Vec::new();
        };
        vec![stop_call(&session_id, &session.root)]
    }

    pub fn desired_sessions(&self) -> Vec<(ProjectId, String, String)> {
        self.desired
            .values()
            .map(|desired| {
                (
                    desired.project.clone(),
                    desired.server.clone(),
                    desired.root.clone(),
                )
            })
            .collect()
    }

    pub fn channel(&self, key: &str) -> Option<ChannelId> {
        self.sessions.get(key).map(|session| session.channel)
    }
}

fn did_open_call(session: &LspSession, document: &DocumentSnapshot, uri: &str) -> Option<Call> {
    let session_id = session.session_id.clone()?;
    Some(lsp_send_call(
        &session_id,
        json!({
            "jsonrpc": "2.0",
            "method": "textDocument/didOpen",
            "params": {
                "textDocument": {
                    "uri": uri,
                    "languageId": document.metadata.language_id,
                    "version": 1,
                    "text": document.rope.to_string(),
                }
            }
        }),
    ))
}

fn did_change_call(session_id: &str, uri: &str, version: u64, document: &DocumentSnapshot) -> Call {
    lsp_send_call(
        session_id,
        json!({
            "jsonrpc": "2.0",
            "method": "textDocument/didChange",
            "params": {
                "textDocument": {
                    "uri": uri,
                    "version": version,
                },
                "contentChanges": [{"text": document.rope.to_string()}],
            }
        }),
    )
}

fn did_close_call(session_id: &str, uri: &str) -> Call {
    lsp_send_call(
        session_id,
        json!({
            "jsonrpc": "2.0",
            "method": "textDocument/didClose",
            "params": {
                "textDocument": {
                    "uri": uri,
                }
            }
        }),
    )
}

fn stop_call(session_id: &str, root: &str) -> Call {
    Call {
        command: "lsp_stop",
        args: json!({
            "sessionId": session_id,
            "root": root,
            "owner": LSP_OWNER,
        }),
    }
}

fn lsp_send_call(session_id: &str, message: Value) -> Call {
    Call {
        command: "lsp_send",
        args: json!({
            "sessionId": session_id,
            "message": serde_json::to_string(&message).unwrap_or_default(),
        }),
    }
}

fn document_uri(document: &DocumentSnapshot) -> Option<String> {
    match &document.key {
        DocumentKey::File(path) => Some(format!("file://{}", path.display())),
        _ => None,
    }
}

pub struct AiCall {
    pub command: &'static str,
    pub args: Value,
    pub request_id: Option<String>,
}

struct PendingCompletion {
    request_id: String,
    view: ViewId,
    document: DocumentId,
    revision: u64,
    cursor: usize,
    seq: Option<u32>,
}

struct Suggestion {
    view: ViewId,
    document: DocumentId,
    revision: u64,
    cursor: usize,
    text: String,
}

#[derive(Default)]
pub struct AiState {
    context: Option<Context>,
    config: Option<(taide_model::ai::AiProviderId, String)>,
    locale: Option<ResolvedLocale>,
    deadline: Option<f64>,
    pending: Option<PendingCompletion>,
    suggestion: Option<Suggestion>,
    calls: Vec<AiCall>,
    next_id: u64,
}

impl AiState {
    pub fn set_context(&mut self, context: &Context) {
        self.context = Some(context.clone());
    }

    pub fn configure(
        &mut self,
        enabled: bool,
        provider: Option<taide_model::ai::AiProviderId>,
        model: Option<String>,
        locale: Option<ResolvedLocale>,
    ) {
        self.config = if enabled {
            provider.zip(model.filter(|model| !model.is_empty()))
        } else {
            None
        };
        self.locale = locale;
    }

    pub fn take_calls(&mut self) -> Vec<AiCall> {
        std::mem::take(&mut self.calls)
    }

    pub fn sent(&mut self, request_id: &str, seq: u32) {
        if self
            .pending
            .as_ref()
            .is_some_and(|pending| pending.request_id == request_id)
        {
            if let Some(pending) = self.pending.as_mut() {
                pending.seq = Some(seq);
            }
        }
    }

    pub fn response(
        &mut self,
        seq: u32,
        result: &Result<crate::ResponsePayload, Value>,
        store: &EditorStore,
    ) -> bool {
        let matches = self
            .pending
            .as_ref()
            .is_some_and(|pending| pending.seq == Some(seq));
        if !matches {
            return false;
        }
        let Some(pending) = self.pending.take() else {
            return true;
        };
        let text = match result {
            Ok(crate::ResponsePayload::Json(value)) => {
                serde_json::from_value::<AiTextResponse>(value.clone())
                    .ok()
                    .filter(|response| response.request_id == pending.request_id)
                    .and_then(|response| response.text)
            }
            _ => None,
        };
        let Some(text) = text.filter(|text| !text.is_empty() && text.len() <= AI_COMPLETION_BYTES)
        else {
            return true;
        };
        let Some(current) = store.views().get(pending.view) else {
            return true;
        };
        let Ok(snapshot) = store.documents().snapshot(current.document) else {
            return true;
        };
        let Some(selection) = current.selection.selections.get(current.selection.primary) else {
            return true;
        };
        if current.document != pending.document
            || snapshot.revision != pending.revision
            || selection.anchor != selection.head
            || selection.head != pending.cursor
            || current.composition.is_some()
            || snapshot.metadata.read_only
        {
            return true;
        }
        self.suggestion = Some(Suggestion {
            view: pending.view,
            document: pending.document,
            revision: pending.revision,
            cursor: pending.cursor,
            text,
        });
        true
    }

    pub fn after_event(&mut self, store: &EditorStore, view: ViewId, event: &Event) {
        if matches!(
            event,
            Event::Text(_) | Event::Ime(egui::ImeEvent::Commit(_))
        ) {
            if self.available(store, view) {
                self.deadline = Some(self.now() + AI_DEBOUNCE_SECONDS);
                if let Some(context) = &self.context {
                    context.request_repaint_after(std::time::Duration::from_millis(300));
                }
            }
            return;
        }
        if matches!(
            event,
            Event::Key {
                key: Key::Escape,
                pressed: true,
                ..
            }
        ) {
            self.dismiss(view, true);
        }
    }

    pub fn request_manual(&mut self, _view: ViewId) {
        self.deadline = Some(self.now());
        if let Some(context) = &self.context {
            context.request_repaint();
        }
    }

    pub fn poll(&mut self, store: &EditorStore, view: ViewId) {
        let Some(deadline) = self.deadline else {
            return;
        };
        if self.now() < deadline {
            return;
        }
        self.deadline = None;
        if self.pending.is_some() || self.suggestion.is_some() {
            return;
        }
        let Some(current) = store.views().get(view) else {
            return;
        };
        let Ok(snapshot) = store.documents().snapshot(current.document) else {
            return;
        };
        let Some(selection) = current.selection.selections.get(current.selection.primary) else {
            return;
        };
        let document = current.document;
        let revision = snapshot.revision;
        let cursor = selection.head;
        let Some(request) = self.build_completion(store, view) else {
            return;
        };
        let request_id = request.request_id.clone();
        self.pending = Some(PendingCompletion {
            request_id: request_id.clone(),
            view,
            document,
            revision,
            cursor,
            seq: None,
        });
        self.calls.push(AiCall {
            command: "ai_inline_complete",
            args: json!({"request": request}),
            request_id: Some(request_id),
        });
    }

    pub fn ghost(&mut self, store: &EditorStore, view: ViewId) -> Vec<GhostText> {
        let Some(suggestion) = self.suggestion.as_ref() else {
            return Vec::new();
        };
        let Some(current) = store.views().get(view) else {
            self.suggestion = None;
            return Vec::new();
        };
        let Ok(snapshot) = store.documents().snapshot(current.document) else {
            self.suggestion = None;
            return Vec::new();
        };
        let Some(selection) = current.selection.selections.get(current.selection.primary) else {
            self.suggestion = None;
            return Vec::new();
        };
        if suggestion.view != view
            || suggestion.document != current.document
            || suggestion.revision != snapshot.revision
            || selection.anchor != selection.head
            || selection.head != suggestion.cursor
        {
            self.suggestion = None;
            return Vec::new();
        }
        compute(
            &snapshot,
            suggestion.cursor..suggestion.cursor,
            &suggestion.text,
            suggestion.cursor,
            Options {
                mode: Mode::SubwordSmart,
                preview_suffix_utf16: 0,
            },
        )
        .ok()
        .flatten()
        .filter(|ghost| !ghost.parts.is_empty())
        .into_iter()
        .collect()
    }

    pub fn accept(&mut self, store: &mut EditorStore, view: ViewId) -> Result<bool, EditorError> {
        let Some(suggestion) = self.suggestion.take() else {
            return Ok(false);
        };
        let Some(current) = store.views().get(view) else {
            return Ok(false);
        };
        let Ok(snapshot) = store.documents().snapshot(current.document) else {
            return Ok(false);
        };
        let Some(selection) = current.selection.selections.get(current.selection.primary) else {
            return Ok(false);
        };
        if suggestion.view != view
            || suggestion.document != current.document
            || suggestion.revision != snapshot.revision
            || selection.anchor != selection.head
            || selection.head != suggestion.cursor
        {
            return Ok(false);
        }
        paste(store, view, &suggestion.text, None)
    }

    pub fn dismiss(&mut self, _view: ViewId, cancel: bool) {
        if cancel && let Some(pending) = self.pending.take() {
            self.calls.push(AiCall {
                command: "ai_request_cancel",
                args: json!({"owner": AI_OWNER, "requestId": pending.request_id}),
                request_id: None,
            });
        }
        self.pending = None;
        self.suggestion = None;
        self.deadline = None;
    }

    fn build_completion(
        &mut self,
        store: &EditorStore,
        view: ViewId,
    ) -> Option<AiInlineCompleteRequest> {
        let (provider, model) = self.config.clone()?;
        let current = store.views().get(view)?;
        let snapshot = store.documents().snapshot(current.document).ok()?;
        if snapshot.metadata.read_only || current.composition.is_some() {
            return None;
        }
        let selection = current
            .selection
            .selections
            .get(current.selection.primary)?;
        if selection.anchor != selection.head {
            return None;
        }
        let cursor = selection.head.min(snapshot.rope.len_bytes());
        let prefix = text_before(&snapshot, cursor, AI_PREFIX_CHARS);
        let suffix = text_after(&snapshot, cursor, AI_SUFFIX_CHARS);
        self.next_id = self.next_id.saturating_add(1);
        Some(AiInlineCompleteRequest {
            request_id: format!("remote-{}", self.next_id),
            owner: AI_OWNER.into(),
            provider,
            model,
            prefix,
            suffix,
            language: snapshot.metadata.language_id.clone(),
            file_path: document_path(&snapshot),
        })
    }

    fn now(&self) -> f64 {
        self.context
            .as_ref()
            .map_or(0.0, |context| context.input(|input| input.time))
    }

    fn available(&self, store: &EditorStore, view: ViewId) -> bool {
        if self.config.is_none() {
            return false;
        }
        store.views().get(view).is_some_and(|current| {
            store
                .documents()
                .snapshot(current.document)
                .is_ok_and(|snapshot| !snapshot.metadata.read_only)
        })
    }
}

impl taide_native_ui::editor_markup::Provider for AiState {
    fn open_link(&mut self, _ui: &Ui, _target: &str) -> bool {
        false
    }
}

impl Provider for AiState {
    fn available(&self, store: &EditorStore, view: ViewId) -> bool {
        self.available(store, view)
    }

    fn request(
        &mut self,
        _store: &EditorStore,
        view: ViewId,
        _trigger: Trigger,
    ) -> Result<bool, EditorError> {
        self.request_manual(view);
        Ok(true)
    }

    fn current(&self, _store: &EditorStore, _view: ViewId) -> Option<Widget> {
        None
    }

    fn close(&mut self, _view: ViewId) {}

    fn triggers(&self, _store: &EditorStore, _view: ViewId) -> Vec<String> {
        Vec::new()
    }

    fn should_auto_trigger(&self, _store: &EditorStore, _view: ViewId) -> bool {
        false
    }

    fn after_event(
        &mut self,
        store: &EditorStore,
        view: ViewId,
        event: &Event,
    ) -> Result<(), EditorError> {
        self.after_event(store, view, event);
        Ok(())
    }

    fn accept(
        &mut self,
        _store: &mut EditorStore,
        _view: ViewId,
        _token: &str,
        _candidate: usize,
        _alternate: bool,
    ) -> Result<bool, EditorError> {
        Ok(false)
    }

    fn documentation(
        &mut self,
        _store: &EditorStore,
        _view: ViewId,
        _token: &str,
        _candidate: usize,
    ) -> Option<std::sync::Arc<taide_native_editor::documentation::RichDocument>> {
        None
    }

    fn request_inline(&mut self, _store: &EditorStore, view: ViewId) -> Result<bool, EditorError> {
        self.request_manual(view);
        Ok(true)
    }

    fn dismiss_inline(&mut self, view: ViewId) {
        self.dismiss(view, true);
    }

    fn inline_preview(&mut self, store: &EditorStore, view: ViewId) -> Vec<GhostText> {
        self.poll(store, view);
        self.ghost(store, view)
    }

    fn inline_event(
        &mut self,
        store: &mut EditorStore,
        view: ViewId,
        event: &Event,
    ) -> Result<bool, EditorError> {
        match event {
            Event::Key {
                key: Key::Tab,
                pressed: true,
                modifiers,
                ..
            } if !modifiers.shift && !modifiers.command && !modifiers.ctrl => {
                self.accept(store, view)
            }
            Event::Key {
                key: Key::Escape,
                pressed: true,
                ..
            } => {
                self.dismiss(view, true);
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    fn inline_command(
        &mut self,
        store: &mut EditorStore,
        view: ViewId,
        command: Command,
    ) -> Result<bool, EditorError> {
        match command {
            Command::CommitInline => self.accept(store, view),
            Command::AcceptNextWord | Command::AcceptNextLine => {
                let Some(suggestion) = self.suggestion.as_ref() else {
                    return Ok(false);
                };
                let kind = if command == Command::AcceptNextWord {
                    PartialAccept::Word
                } else {
                    PartialAccept::Line
                };
                let length = partial_accept_length(kind, &suggestion.text, None);
                if length == 0 || length >= suggestion.text.len() {
                    return self.accept(store, view);
                }
                let prefix = suggestion.text[..length].to_string();
                paste(store, view, &prefix, None)?;
                if let Some(suggestion) = self.suggestion.as_mut() {
                    suggestion.text = suggestion.text[length..].to_string();
                    suggestion.cursor += length;
                    suggestion.revision = store
                        .views()
                        .get(view)
                        .and_then(|current| store.documents().snapshot(current.document).ok())
                        .map_or(suggestion.revision, |snapshot| snapshot.revision);
                }
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    fn inline_edit_label(&self, key: &str) -> String {
        self.locale.as_ref().map_or_else(
            || key.into(),
            |locale| taide_native_ui::presentation::message(locale, key, &[]),
        )
    }
}

pub fn complete_call(request: &AiInlineCompleteRequest) -> Call {
    Call {
        command: "ai_inline_complete",
        args: json!({"request": request}),
    }
}

pub fn inline_edit_call(request: &AiInlineEditRequest) -> Call {
    Call {
        command: "ai_inline_edit",
        args: json!({"request": request}),
    }
}

pub fn request_cancel_call(owner: &str, request_id: &str) -> Call {
    Call {
        command: "ai_request_cancel",
        args: json!({"owner": owner, "requestId": request_id}),
    }
}

fn document_path(document: &DocumentSnapshot) -> String {
    match &document.key {
        DocumentKey::File(path) => path.display().to_string(),
        DocumentKey::Untitled(tab) => format!("untitled:{tab}"),
        DocumentKey::AppFile(target) => format!("app-file:{target:?}"),
        DocumentKey::Virtual(key) => format!("virtual:{key:?}"),
    }
}

fn text_before(document: &DocumentSnapshot, byte: usize, limit: usize) -> String {
    let text = document.rope.byte_slice(0..byte).to_string();
    let mut chars = text.chars().rev().take(limit).collect::<Vec<_>>();
    chars.reverse();
    chars.into_iter().collect()
}

fn text_after(document: &DocumentSnapshot, byte: usize, limit: usize) -> String {
    document
        .rope
        .byte_slice(byte..document.rope.len_bytes())
        .chars()
        .take(limit)
        .collect()
}

pub fn apply_intent(
    _state: &mut State,
    actions: &mut dyn RemoteActions,
    _strings: &Strings,
    _snapshot: &ShellSnapshot,
    _context: &Context,
    intent: Intent,
) {
    match intent {
        Intent::NewUntitled { project, pane } => {
            let call = new_untitled_call(&project, &pane);
            if let Err(error) = actions.invoke(call.command, call.args) {
                actions.notify_error(AppError::Internal(format!(
                    "layout_open_untitled failed: {error:?}"
                )));
            }
        }
        Intent::ChooseIndentation { .. } => {}
        Intent::FormatEditor { .. } => {}
        Intent::RenameEditor { .. } => {}
        Intent::CodeActions { .. } => {}
        Intent::ToggleEditorStickyScroll => {}
        Intent::RequestSaveTab(_) => {}
        Intent::EditDocument { .. } => {}
        Intent::FoldDocument { .. } => {}
        Intent::UnicodeHighlight(_) => {}
        Intent::FontZoom(_) => {}
        Intent::ToggleInlineSuggestToolbar => {}
        Intent::ToggleTabFocusMode => {}
        Intent::ShowOrFocusStandaloneColorPicker { .. } => {}
    }
}
