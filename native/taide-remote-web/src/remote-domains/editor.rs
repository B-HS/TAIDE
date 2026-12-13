use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use egui::{Context, Event, Key, Ui};
use serde_json::{Value, json};
use taide_model::ai::{AiInlineCompleteRequest, AiInlineEditRequest, AiTextResponse};
use taide_model::error::AppError;
use taide_model::ids::{PaneId, ProjectId};
use taide_model::locale::ResolvedLocale;
use taide_model::theme::ResolvedTheme;
use taide_native_editor::completion::{Candidates, Command, PartialAccept, partial_accept_length};
use taide_native_editor::completion_model::Model;
use taide_native_editor::completion_preview::{GhostText, Mode, Options, compute};
use taide_native_editor::diagnostics::{Marker, MarkerSet, Message as DiagnosticMessage, Severity};
use taide_native_editor::document::{DocumentId, DocumentKey, DocumentSnapshot, EditorError};
use taide_native_editor::editing::{
    line_content_range, mouse_word_range, paste, replace_selections,
};
use taide_native_editor::language_configuration::is_js_whitespace;
use taide_native_editor::line_tokens::{LineTokens, TokenStyleTable};
use taide_native_editor::lsp::{LspRange, Position, byte_to_position, position_to_byte};
use taide_native_editor::store::EditorStore;
use taide_native_editor::symbol_locations::{Kind, Locations, Mode as LocationMode, Target};
use taide_native_editor::view::{Selection, SelectionSet, ViewId};
use taide_native_syntax::{
    DocumentTokens, LineState, TextmateTokenizer, TokenTheme, TokenizerLimits, bundled_grammar_set,
    is_too_large_for_tokenization,
};
use taide_native_ui::editor_completion::{Provider, Trigger, Widget};
use taide_native_ui::editor_surface::EditorTokens;
use taide_native_ui::intents::editor::Intent;
use taide_native_ui::snapshot::ShellSnapshot;

use crate::channels::{ChannelEvent, ChannelId, ChannelMessage, ChannelRegistry};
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
const INLINE_EDIT_CONTEXT_CHARS: usize = 2_000;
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
    failed: bool,
    opened: BTreeMap<DocumentId, OpenDocument>,
    diagnostics: HashMap<String, Vec<Value>>,
}

struct DesiredSession {
    project: ProjectId,
    server: String,
    root: String,
}

struct PendingLspCompletion {
    view: ViewId,
    document: DocumentId,
    revision: u64,
    cursor: usize,
    automatic: bool,
}

pub struct CompletionCompleted {
    pub view: ViewId,
    pub document: DocumentId,
    pub revision: u64,
    pub cursor: usize,
    pub automatic: bool,
    pub id: i64,
    pub result: Value,
}

struct CompletionWidget {
    document: DocumentId,
    revision: u64,
    cursor: usize,
    token: String,
    automatic: bool,
    model: Rc<RefCell<Model>>,
}

pub struct Completions {
    next_id: i64,
    pending: BTreeMap<(String, i64), PendingLspCompletion>,
    completed: Vec<CompletionCompleted>,
    widgets: HashMap<ViewId, CompletionWidget>,
}

impl Completions {
    fn new() -> Self {
        Self {
            next_id: 1_000_000,
            pending: BTreeMap::new(),
            completed: Vec::new(),
            widgets: HashMap::new(),
        }
    }

    fn begin(
        &mut self,
        key: String,
        view: ViewId,
        document: DocumentId,
        revision: u64,
        cursor: usize,
        automatic: bool,
    ) -> i64 {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        self.pending.insert(
            (key, id),
            PendingLspCompletion {
                view,
                document,
                revision,
                cursor,
                automatic,
            },
        );
        id
    }

    fn response(&mut self, key: &str, id: i64, result: Value) -> Option<CompletionCompleted> {
        let pending = self.pending.remove(&(key.to_owned(), id))?;
        Some(CompletionCompleted {
            view: pending.view,
            document: pending.document,
            revision: pending.revision,
            cursor: pending.cursor,
            automatic: pending.automatic,
            id,
            result,
        })
    }

    fn show(&mut self, view: ViewId, widget: CompletionWidget) {
        self.widgets.insert(view, widget);
    }

    fn clear(&mut self, view: ViewId) {
        self.widgets.remove(&view);
    }
}

impl Default for Completions {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone)]
pub struct CompletionHandle {
    state: Rc<RefCell<Completions>>,
    key: String,
    session_id: Option<String>,
    initialized: bool,
    calls: Rc<RefCell<Vec<Call>>>,
}

impl CompletionHandle {
    pub fn available(&self) -> bool {
        self.session_id.is_some() && self.initialized
    }

    pub fn request(
        &self,
        store: &EditorStore,
        view: ViewId,
        trigger: taide_native_ui::editor_completion::Trigger,
    ) -> Result<bool, EditorError> {
        if !self.available() {
            return Ok(false);
        }
        let current = store.views().get(view).ok_or(EditorError::NotFound)?;
        let snapshot = store.documents().snapshot(current.document)?;
        let Some(uri) = document_uri(&snapshot) else {
            return Ok(false);
        };
        let Some(selection) = current.selection.selections.get(current.selection.primary) else {
            return Ok(false);
        };
        let cursor = selection.head;
        let position = byte_to_position(&snapshot, cursor)?;
        let Some(session_id) = self.session_id.as_deref() else {
            return Ok(false);
        };
        let automatic = !matches!(trigger, taide_native_ui::editor_completion::Trigger::Manual);
        let id = self.state.borrow_mut().begin(
            self.key.clone(),
            view,
            snapshot.id,
            snapshot.revision,
            cursor,
            automatic,
        );
        let mut context = json!({"triggerKind": 1});
        if let taide_native_ui::editor_completion::Trigger::Character(character) = trigger {
            context = json!({"triggerKind": 2, "triggerCharacter": character});
        }
        self.calls.borrow_mut().push(lsp_send_call(
            session_id,
            json!({
                "jsonrpc": "2.0",
                "id": id,
                "method": "textDocument/completion",
                "params": {
                    "textDocument": {"uri": uri},
                    "position": position,
                    "context": context,
                }
            }),
        ));
        Ok(true)
    }

    pub fn widget(
        &self,
        store: &EditorStore,
        view: ViewId,
    ) -> Option<taide_native_ui::editor_completion::Widget> {
        let state = self.state.borrow();
        let widget = state.widgets.get(&view)?;
        let current = store.views().get(view)?;
        let snapshot = store.documents().snapshot(current.document).ok()?;
        let head = current
            .selection
            .selections
            .get(current.selection.primary)
            .map(|selection| selection.head)?;
        if snapshot.id != widget.document
            || snapshot.revision != widget.revision
            || head != widget.cursor
        {
            return None;
        }
        Some(taide_native_ui::editor_completion::Widget {
            token: widget.token.clone(),
            byte: widget.cursor,
            automatic: widget.automatic,
            pending: false,
            model: Some(Rc::clone(&widget.model)),
            leading: String::new(),
            delta: 0,
        })
    }

    fn accept(
        &self,
        store: &mut EditorStore,
        view: ViewId,
        token: &str,
        candidate: usize,
    ) -> Result<bool, EditorError> {
        let (model, cursor, document, revision) = {
            let state = self.state.borrow();
            let Some(widget) = state.widgets.get(&view) else {
                return Ok(false);
            };
            if widget.token != token {
                return Ok(false);
            }
            (
                Rc::clone(&widget.model),
                widget.cursor,
                widget.document,
                widget.revision,
            )
        };
        let current = store
            .views()
            .get(view)
            .ok_or(EditorError::NotFound)?
            .clone();
        let snapshot = store.documents().snapshot(document)?;
        if current.document != document || snapshot.revision != revision {
            return Ok(false);
        }
        let candidate = model
            .borrow()
            .candidate(candidate)
            .cloned()
            .ok_or(EditorError::NotFound)?;
        let replace = candidate.replace.clone();
        store.set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections: vec![Selection {
                    anchor: replace.start,
                    head: replace.end,
                }],
            },
            current.scroll,
            current.folds,
        )?;
        replace_selections(store, view, candidate.text(), None)?;
        self.state.borrow_mut().clear(view);
        let _ = cursor;
        Ok(true)
    }

    pub fn close(&self, view: ViewId) {
        self.state.borrow_mut().clear(view);
    }
}

pub fn completion_model(
    snapshot: &DocumentSnapshot,
    cursor: usize,
    result: Value,
) -> Option<Rc<RefCell<Model>>> {
    let position = byte_to_position(snapshot, cursor).ok()?;
    let word = mouse_word_range(snapshot, cursor, false);
    let start = byte_to_position(snapshot, word.start).ok()?;
    let end = byte_to_position(snapshot, word.end).ok()?;
    let default_range = LspRange { start, end };
    let candidates = Candidates::new(
        snapshot,
        position,
        default_range,
        serde_json::from_value(result).ok(),
    );
    if candidates.items.is_empty() {
        return None;
    }
    Model::new(snapshot, candidates.items)
        .ok()
        .map(|model| Rc::new(RefCell::new(model)))
}

struct PendingDefinition {
    project: ProjectId,
    view: ViewId,
    document: DocumentId,
    revision: u64,
    cursor: usize,
}

pub struct DefinitionCompleted {
    pub view: ViewId,
    pub project: ProjectId,
    pub document: DocumentId,
    pub revision: u64,
    pub cursor: usize,
    pub id: i64,
    pub model: Arc<Locations>,
}

struct DefinitionWidget {
    document: DocumentId,
    revision: u64,
    cursor: usize,
    id: i64,
    model: Arc<Locations>,
    selected: Option<usize>,
}

pub struct Definitions {
    next_id: i64,
    pending: BTreeMap<(String, i64), PendingDefinition>,
    completed: Vec<DefinitionCompleted>,
    widgets: HashMap<ViewId, DefinitionWidget>,
}

impl Default for Definitions {
    fn default() -> Self {
        Self::new()
    }
}

impl Definitions {
    fn new() -> Self {
        Self {
            next_id: 2,
            pending: BTreeMap::new(),
            completed: Vec::new(),
            widgets: HashMap::new(),
        }
    }

    fn begin(
        &mut self,
        key: String,
        project: ProjectId,
        view: ViewId,
        document: DocumentId,
        revision: u64,
        cursor: usize,
    ) -> i64 {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        self.pending.insert(
            (key, id),
            PendingDefinition {
                project,
                view,
                document,
                revision,
                cursor,
            },
        );
        id
    }

    fn response(
        &mut self,
        key: &str,
        id: i64,
        targets: Vec<Target>,
    ) -> Option<DefinitionCompleted> {
        let pending = self.pending.remove(&(key.to_owned(), id))?;
        Some(DefinitionCompleted {
            view: pending.view,
            project: pending.project,
            document: pending.document,
            revision: pending.revision,
            cursor: pending.cursor,
            id,
            model: Arc::new(Locations::new(targets)),
        })
    }

    fn show(&mut self, completion: DefinitionCompleted) {
        self.widgets.insert(
            completion.view,
            DefinitionWidget {
                document: completion.document,
                revision: completion.revision,
                cursor: completion.cursor,
                id: completion.id,
                selected: completion.model.first(),
                model: completion.model,
            },
        );
    }

    fn clear(&mut self, view: ViewId) {
        self.widgets.remove(&view);
    }
}

#[derive(Clone)]
pub struct DefinitionHandle {
    definitions: Rc<RefCell<Definitions>>,
    key: String,
    project: ProjectId,
    session_id: Option<String>,
    initialized: bool,
    calls: Rc<RefCell<Vec<Call>>>,
}

impl DefinitionHandle {
    pub fn available(&self) -> bool {
        self.session_id.is_some() && self.initialized
    }

    pub fn request_at(
        &self,
        store: &EditorStore,
        view: ViewId,
        byte: usize,
        mode: LocationMode,
    ) -> Result<bool, EditorError> {
        if !self.available() || mode == LocationMode::Hover {
            return Ok(false);
        }
        let current = store.views().get(view).ok_or(EditorError::NotFound)?;
        let snapshot = store.documents().snapshot(current.document)?;
        let Some(uri) = document_uri(&snapshot) else {
            return Ok(false);
        };
        let position = byte_to_position(&snapshot, byte)?;
        let Some(session_id) = self.session_id.as_deref() else {
            return Ok(false);
        };
        let id = self.definitions.borrow_mut().begin(
            self.key.clone(),
            self.project.clone(),
            view,
            snapshot.id,
            snapshot.revision,
            byte,
        );
        self.calls.borrow_mut().push(lsp_send_call(
            session_id,
            json!({
                "jsonrpc": "2.0",
                "id": id,
                "method": "textDocument/definition",
                "params": {
                    "textDocument": {"uri": uri},
                    "position": position,
                }
            }),
        ));
        Ok(true)
    }
}

pub struct RemoteLocations {
    handle: DefinitionHandle,
    opens: Vec<(ViewId, Target)>,
}

impl RemoteLocations {
    pub fn new(handle: DefinitionHandle) -> Self {
        Self {
            handle,
            opens: Vec::new(),
        }
    }

    pub fn take_opens(&mut self) -> Vec<(ViewId, Target)> {
        std::mem::take(&mut self.opens)
    }

    fn target(&self, view: ViewId) -> Option<(DefinitionWidgetView, usize)> {
        let definitions = self.handle.definitions.borrow();
        let widget = definitions.widgets.get(&view)?;
        let selected = match widget
            .selected
            .filter(|index| *index < widget.model.targets().len())
        {
            Some(index) => index,
            None => widget.model.first()?,
        };
        Some((
            DefinitionWidgetView {
                document: widget.document,
                revision: widget.revision,
                cursor: widget.cursor,
                id: widget.id,
                model: Arc::clone(&widget.model),
            },
            selected,
        ))
    }
}

struct DefinitionWidgetView {
    document: DocumentId,
    revision: u64,
    cursor: usize,
    id: i64,
    model: Arc<Locations>,
}

impl taide_native_ui::editor_locations::Provider for RemoteLocations {
    fn definition_available(&self, store: &EditorStore, view: ViewId) -> bool {
        self.handle.available()
            && store
                .views()
                .get(view)
                .and_then(|current| store.documents().snapshot(current.document).ok())
                .is_some_and(|snapshot| document_uri(&snapshot).is_some())
    }

    fn source_word(
        &self,
        store: &EditorStore,
        view: ViewId,
        byte: usize,
    ) -> Option<std::ops::Range<usize>> {
        let current = store.views().get(view)?;
        let snapshot = store.documents().snapshot(current.document).ok()?;
        let word = mouse_word_range(&snapshot, byte, false);
        (word.start < word.end).then_some(word)
    }

    fn request_at(
        &mut self,
        store: &mut EditorStore,
        view: ViewId,
        byte: usize,
        mode: LocationMode,
    ) -> Result<bool, EditorError> {
        self.handle.request_at(store, view, byte, mode)
    }

    fn current(
        &mut self,
        store: &EditorStore,
        view: ViewId,
    ) -> Option<taide_native_ui::editor_locations::Widget> {
        let (widget, selected) = self.target(view)?;
        let current = store.views().get(view)?;
        let snapshot = store.documents().snapshot(current.document).ok()?;
        let head = current
            .selection
            .selections
            .get(current.selection.primary)
            .map(|selection| selection.head)?;
        if snapshot.id != widget.document
            || snapshot.revision != widget.revision
            || head != widget.cursor
        {
            self.handle.definitions.borrow_mut().clear(view);
            return None;
        }
        Some(taide_native_ui::editor_locations::Widget {
            token: format!("remote-definition-{}", widget.id),
            position: widget.cursor,
            title: "Definitions".into(),
            model: widget.model,
            selected: Some(selected),
            focus: None,
        })
    }

    fn execute(
        &mut self,
        store: &mut EditorStore,
        view: ViewId,
        command: taide_native_editor::symbol_locations::Command,
    ) -> Result<bool, EditorError> {
        use taide_native_editor::symbol_locations::Command;
        match command {
            Command::Request { kind, mode } => {
                if kind != Kind::Definition {
                    return Ok(false);
                }
                let current = store.views().get(view).ok_or(EditorError::NotFound)?;
                let Some(selection) = current.selection.selections.get(current.selection.primary)
                else {
                    return Ok(false);
                };
                let byte = selection.head;
                self.handle.request_at(store, view, byte, mode)
            }
            Command::Close => {
                self.handle.definitions.borrow_mut().clear(view);
                Ok(true)
            }
            Command::Select { index, .. } => {
                let mut definitions = self.handle.definitions.borrow_mut();
                let Some(widget) = definitions.widgets.get_mut(&view) else {
                    return Ok(false);
                };
                if index >= widget.model.targets().len() {
                    return Ok(false);
                }
                widget.selected = Some(index);
                Ok(true)
            }
            Command::Next | Command::Previous => {
                let mut definitions = self.handle.definitions.borrow_mut();
                let Some(widget) = definitions.widgets.get_mut(&view) else {
                    return Ok(false);
                };
                let Some(current) = widget.selected else {
                    return Ok(false);
                };
                widget.selected = widget.model.next(current, matches!(command, Command::Next));
                Ok(true)
            }
            Command::OpenSelected { .. } | Command::GotoSelected => {
                let Some((widget, selected)) = self.target(view) else {
                    return Ok(false);
                };
                let Some(target) = widget.model.targets().get(selected).cloned() else {
                    return Ok(false);
                };
                self.opens.push((view, target));
                self.handle.definitions.borrow_mut().clear(view);
                Ok(true)
            }
            Command::ToggleFocus => Ok(true),
        }
    }

    fn render_preview(
        &mut self,
        _ui: &mut Ui,
        _store: &mut EditorStore,
        _view: ViewId,
        _rect: egui::Rect,
        _focus: bool,
        _boundary: Option<taide_native_ui::editor_surface::JoinedBoundary>,
    ) -> Result<Vec<egui::Id>, EditorError> {
        Ok(Vec::new())
    }

    fn preview_document(&self, _store: &EditorStore, _target: &Target) -> Option<DocumentId> {
        None
    }

    fn file_label(&self, target: &Target) -> String {
        let path = target.uri.as_str();
        let path = path.strip_prefix("file://").unwrap_or(path);
        Path::new(path)
            .file_name()
            .map_or_else(|| path.into(), |name| name.to_string_lossy().into_owned())
    }

    fn word_start(&self, store: &EditorStore, document: DocumentId, byte: usize) -> usize {
        store
            .documents()
            .snapshot(document)
            .map(|snapshot| mouse_word_range(&snapshot, byte, false).start)
            .unwrap_or(byte)
    }
}

/// Calls to send and sessions whose channel ended after one channel flush.
#[derive(Default)]
pub struct LspFlush {
    pub calls: Vec<Call>,
    pub ended: Vec<String>,
}

#[derive(Default)]
pub struct LspState {
    sessions: BTreeMap<String, LspSession>,
    desired: BTreeMap<String, DesiredSession>,
    definitions: Rc<RefCell<Definitions>>,
    completions: Rc<RefCell<Completions>>,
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
                failed: false,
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
        if self.definition_response(key, message) {
            return Vec::new();
        }
        if self.completion_response(key, message) {
            return Vec::new();
        }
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

    /// Handles one LSP channel frame; the server sends each JSON-RPC message as a JSON string.
    pub fn channel_message(&mut self, key: &str, message: &ChannelMessage) -> Vec<Call> {
        let ChannelMessage::Json(Value::String(raw)) = message else {
            return Vec::new();
        };
        let Ok(message) = serde_json::from_str::<Value>(raw) else {
            return Vec::new();
        };
        self.message(key, &message)
    }

    /// Drains every session channel; an ended channel stops its session.
    pub fn flush_channels(&mut self, channels: &mut impl ChannelRegistry) -> LspFlush {
        let mut flush = LspFlush::default();
        for (key, channel) in self.keys() {
            for event in channels.drain_channel(channel) {
                match event {
                    ChannelEvent::Message { message, .. } => {
                        flush.calls.extend(self.channel_message(&key, &message));
                    }
                    ChannelEvent::End { .. } => {
                        flush.calls.extend(self.stop_session(&key));
                        flush.ended.push(key.clone());
                    }
                }
            }
        }
        flush
    }

    /// Stops a session and releases its channel subscription.
    pub fn close_session(&mut self, key: &str, channels: &mut impl ChannelRegistry) -> Vec<Call> {
        if let Some(channel) = self.channel(key) {
            channels.close_channel(channel);
        }
        self.stop_session(key)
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

    /// The document revision the session last sent, read before a call so a failed send can rewind.
    pub fn sent_revision(&self, key: &str, document: DocumentId) -> Option<u64> {
        let session = self.sessions.get(key)?;
        session.opened.get(&document).map(|open| open.revision)
    }

    /// Rewinds `open_document`/`change_document` whose call could not be sent, so the next frame
    /// sends it again: no previous revision forgets the open, otherwise the revision goes back.
    pub fn unsent(&mut self, key: &str, document: DocumentId, previous: Option<u64>) {
        let Some(session) = self.sessions.get_mut(key) else {
            return;
        };
        match previous {
            None => {
                session.opened.remove(&document);
            }
            Some(revision) => {
                if let Some(open) = session.opened.get_mut(&document) {
                    open.revision = revision;
                }
            }
        }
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
            session.failed = false;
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

    pub fn failed(&self, key: &str) -> bool {
        self.sessions.get(key).is_some_and(|session| session.failed)
    }

    pub fn spawn_failed(&mut self, key: &str) {
        if let Some(session) = self.sessions.get_mut(key) {
            session.failed = true;
        }
    }

    pub fn definition_handle(
        &self,
        key: &str,
        project: ProjectId,
        calls: Rc<RefCell<Vec<Call>>>,
    ) -> Option<DefinitionHandle> {
        let session = self.sessions.get(key)?;
        Some(DefinitionHandle {
            definitions: Rc::clone(&self.definitions),
            key: key.into(),
            project,
            session_id: session.session_id.clone(),
            initialized: session.initialized,
            calls,
        })
    }

    pub fn definition_response(&self, key: &str, message: &Value) -> bool {
        let Some(id) = message.get("id").and_then(Value::as_i64) else {
            return false;
        };
        let mut definitions = self.definitions.borrow_mut();
        let lookup = (key.to_owned(), id);
        let Some((document, revision)) = definitions
            .pending
            .get(&lookup)
            .map(|pending| (pending.document, pending.revision))
        else {
            return false;
        };
        let current = self
            .sessions
            .get(key)
            .and_then(|session| session.opened.get(&document))
            .map(|open| open.revision);
        if current != Some(revision) {
            definitions.pending.remove(&lookup);
            return true;
        }
        let targets = parse_definition_targets(message.get("result"));
        if let Some(completion) = definitions.response(key, id, targets) {
            definitions.completed.push(completion);
        }
        true
    }

    pub fn take_definition_completions(&self) -> Vec<DefinitionCompleted> {
        std::mem::take(&mut self.definitions.borrow_mut().completed)
    }

    pub fn show_definition(&self, completion: DefinitionCompleted) {
        self.definitions.borrow_mut().show(completion);
    }

    pub fn clear_definition(&self, view: ViewId) {
        self.definitions.borrow_mut().clear(view);
    }

    pub fn completion_handle(
        &self,
        key: &str,
        calls: Rc<RefCell<Vec<Call>>>,
    ) -> Option<CompletionHandle> {
        let session = self.sessions.get(key)?;
        Some(CompletionHandle {
            state: Rc::clone(&self.completions),
            key: key.into(),
            session_id: session.session_id.clone(),
            initialized: session.initialized,
            calls,
        })
    }

    pub fn completion_response(&self, key: &str, message: &Value) -> bool {
        let Some(id) = message.get("id").and_then(Value::as_i64) else {
            return false;
        };
        let mut completions = self.completions.borrow_mut();
        let lookup = (key.to_owned(), id);
        let Some((document, revision)) = completions
            .pending
            .get(&lookup)
            .map(|pending| (pending.document, pending.revision))
        else {
            return false;
        };
        let current = self
            .sessions
            .get(key)
            .and_then(|session| session.opened.get(&document))
            .map(|open| open.revision);
        if current != Some(revision) {
            completions.pending.remove(&lookup);
            return true;
        }
        let result = message.get("result").cloned().unwrap_or(Value::Null);
        if let Some(completion) = completions.response(key, id, result) {
            completions.completed.push(completion);
        }
        true
    }

    pub fn take_completion_completions(&self) -> Vec<CompletionCompleted> {
        std::mem::take(&mut self.completions.borrow_mut().completed)
    }

    pub fn store_completion(
        &self,
        view: ViewId,
        document: DocumentId,
        revision: u64,
        cursor: usize,
        token: String,
        automatic: bool,
        model: Rc<RefCell<Model>>,
    ) {
        self.completions.borrow_mut().show(
            view,
            CompletionWidget {
                document,
                revision,
                cursor,
                token,
                automatic,
                model,
            },
        );
    }

    pub fn clear_completion(&self, view: ViewId) {
        self.completions.borrow_mut().clear(view);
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

fn parse_definition_targets(result: Option<&Value>) -> Vec<Target> {
    let Some(result) = result else {
        return Vec::new();
    };
    if result.is_null() {
        return Vec::new();
    }
    match result {
        Value::Array(items) => items.iter().filter_map(parse_definition_target).collect(),
        value => parse_definition_target(value).into_iter().collect(),
    }
}

fn parse_definition_target(value: &Value) -> Option<Target> {
    let (uri, range, selection, origin) = if value.get("targetUri").is_some() {
        (
            value.get("targetUri")?,
            value.get("targetRange")?,
            value.get("targetSelectionRange")?,
            value.get("originSelectionRange"),
        )
    } else {
        let range = value.get("range")?;
        (value.get("uri")?, range, range, None)
    };
    let target = Target {
        uri: uri.as_str()?.parse().ok()?,
        range: parse_definition_range(range)?,
        selection: parse_definition_range(selection)?,
        origin: origin.and_then(parse_definition_range),
    };
    target.is_valid().then_some(target)
}

fn parse_definition_range(value: &Value) -> Option<LspRange> {
    Some(LspRange {
        start: parse_definition_position(value.get("start")?)?,
        end: parse_definition_position(value.get("end")?)?,
    })
}

fn parse_definition_position(value: &Value) -> Option<Position> {
    Some(Position {
        line: u32::try_from(value.get("line")?.as_u64()?).ok()?,
        character: u32::try_from(value.get("character")?.as_u64()?).ok()?,
    })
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

enum InlineEditStatus {
    Idle,
    Loading,
    Preview,
}

struct InlineEditSession {
    view: ViewId,
    document: DocumentId,
    revision: u64,
    range: std::ops::Range<usize>,
    language: String,
    instruction: String,
    token: u128,
    focus: u128,
    status: InlineEditStatus,
    preview: Option<String>,
    request_id: Option<String>,
    seq: Option<u32>,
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
    completion: Option<CompletionHandle>,
    inline_edit: Option<InlineEditSession>,
}

impl AiState {
    pub fn set_context(&mut self, context: &Context) {
        self.context = Some(context.clone());
    }

    pub fn set_completion(&mut self, completion: Option<CompletionHandle>) {
        self.completion = completion;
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

    pub fn request_inline_edit(
        &mut self,
        store: &EditorStore,
        view: ViewId,
    ) -> Result<bool, EditorError> {
        let current = store.views().get(view).ok_or(EditorError::NotFound)?;
        let snapshot = store.documents().snapshot(current.document)?;
        if snapshot.metadata.read_only {
            return Ok(false);
        }
        let selection = current
            .selection
            .selections
            .get(current.selection.primary)
            .ok_or(EditorError::NotFound)?;
        let range = if selection.anchor == selection.head {
            line_content_range(&snapshot, snapshot.rope.byte_to_line(selection.head))
        } else {
            selection.anchor.min(selection.head)..selection.anchor.max(selection.head)
        };
        self.cancel_inline_edit();
        self.next_id = self.next_id.saturating_add(1);
        let token = self.next_id as u128;
        self.inline_edit = Some(InlineEditSession {
            view,
            document: snapshot.id,
            revision: snapshot.revision,
            range,
            language: snapshot.metadata.language_id.clone(),
            instruction: String::new(),
            token,
            focus: token.saturating_add(1),
            status: InlineEditStatus::Idle,
            preview: None,
            request_id: None,
            seq: None,
        });
        Ok(true)
    }

    pub fn set_inline_edit_instruction(&mut self, view: ViewId, instruction: String) {
        if let Some(session) = self.inline_edit.as_mut()
            && session.view == view
        {
            session.instruction = instruction;
        }
    }

    pub fn submit_inline_edit(
        &mut self,
        store: &EditorStore,
        view: ViewId,
    ) -> Result<(), EditorError> {
        let Some(session) = self.inline_edit.as_ref() else {
            return Ok(());
        };
        if session.view != view || !matches!(session.status, InlineEditStatus::Idle) {
            return Ok(());
        }
        let instruction = session.instruction.trim().to_string();
        if instruction.is_empty() {
            return Ok(());
        }
        let snapshot = store.documents().snapshot(session.document)?;
        if snapshot.revision != session.revision {
            self.cancel_inline_edit();
            return Ok(());
        }
        let selection = snapshot.rope.byte_slice(session.range.clone()).to_string();
        let prefix = text_before(&snapshot, session.range.start, INLINE_EDIT_CONTEXT_CHARS);
        let suffix = text_after(&snapshot, session.range.end, INLINE_EDIT_CONTEXT_CHARS);
        let (provider, model) = self
            .config
            .clone()
            .map_or((None, None), |(provider, model)| {
                (Some(provider), Some(model))
            });
        self.next_id = self.next_id.saturating_add(1);
        let request_id = format!("remote-edit-{}", self.next_id);
        let request = AiInlineEditRequest {
            request_id: request_id.clone(),
            owner: AI_OWNER.into(),
            provider,
            model,
            selection,
            instruction,
            language: snapshot.metadata.language_id.clone(),
            file_path: document_path(&snapshot),
            prefix,
            suffix,
        };
        if let Some(session) = self.inline_edit.as_mut() {
            session.status = InlineEditStatus::Loading;
            session.request_id = Some(request_id.clone());
            session.seq = None;
            session.preview = None;
        }
        self.calls.push(AiCall {
            command: "ai_inline_edit",
            args: json!({"request": request}),
            request_id: Some(request_id),
        });
        Ok(())
    }

    pub fn accept_inline_edit(
        &mut self,
        store: &mut EditorStore,
        view: ViewId,
    ) -> Result<bool, EditorError> {
        let Some(session) = self.inline_edit.as_ref() else {
            return Ok(false);
        };
        if session.view != view || !matches!(session.status, InlineEditStatus::Preview) {
            return Ok(false);
        }
        let Some(preview) = session.preview.clone() else {
            return Ok(false);
        };
        let current = store
            .views()
            .get(view)
            .ok_or(EditorError::NotFound)?
            .clone();
        let snapshot = store.documents().snapshot(session.document)?;
        if snapshot.revision != session.revision {
            self.cancel_inline_edit();
            return Ok(false);
        }
        let text = taide_native_editor::editing::normalize_line_breaks(
            &preview,
            snapshot.metadata.line_ending.as_str(),
        );
        let range = session.range.clone();
        store.set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections: vec![Selection {
                    anchor: range.start,
                    head: range.end,
                }],
            },
            current.scroll,
            current.folds,
        )?;
        replace_selections(store, view, &text, None)?;
        self.close_inline_edit(view);
        Ok(true)
    }

    pub fn close_inline_edit(&mut self, view: ViewId) {
        if self
            .inline_edit
            .as_ref()
            .is_some_and(|session| session.view == view)
        {
            self.cancel_inline_edit();
        }
    }

    fn cancel_inline_edit(&mut self) {
        let Some(session) = self.inline_edit.take() else {
            return;
        };
        if matches!(session.status, InlineEditStatus::Loading)
            && let Some(request_id) = session.request_id
        {
            self.calls.push(AiCall {
                command: "ai_request_cancel",
                args: json!({"owner": AI_OWNER, "requestId": request_id}),
                request_id: None,
            });
        }
    }

    fn inline_edit_response(
        &mut self,
        seq: u32,
        result: &Result<crate::ResponsePayload, Value>,
        store: &EditorStore,
    ) -> bool {
        let Some(session) = self.inline_edit.as_ref() else {
            return false;
        };
        if session.seq != Some(seq) {
            return false;
        }
        let request_id = session.request_id.clone();
        let document = session.document;
        let revision = session.revision;
        let text = match result {
            Ok(crate::ResponsePayload::Json(value)) => {
                serde_json::from_value::<AiTextResponse>(value.clone())
                    .ok()
                    .filter(|response| Some(&response.request_id) == request_id.as_ref())
                    .and_then(|response| response.text)
            }
            _ => None,
        };
        let current_revision = store
            .documents()
            .snapshot(document)
            .map(|snapshot| snapshot.revision);
        if current_revision != Ok(revision) {
            self.inline_edit = None;
            return true;
        }
        let preview = text
            .map(|text| strip_code_fence(&text))
            .filter(|text| !text.is_empty());
        match preview {
            Some(preview) => {
                if let Some(session) = self.inline_edit.as_mut() {
                    session.status = InlineEditStatus::Preview;
                    session.preview = Some(preview);
                }
            }
            None => self.inline_edit = None,
        }
        true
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
        if self
            .inline_edit
            .as_ref()
            .is_some_and(|session| session.request_id.as_deref() == Some(request_id))
            && let Some(session) = self.inline_edit.as_mut()
        {
            session.seq = Some(seq);
        }
    }

    pub fn response(
        &mut self,
        seq: u32,
        result: &Result<crate::ResponsePayload, Value>,
        store: &EditorStore,
    ) -> bool {
        if self.inline_edit_response(seq, result, store) {
            return true;
        }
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
        if cancel {
            if let Some(pending) = self.pending.take() {
                self.calls.push(AiCall {
                    command: "ai_request_cancel",
                    args: json!({"owner": AI_OWNER, "requestId": pending.request_id}),
                    request_id: None,
                });
            }
            self.cancel_inline_edit();
        } else {
            self.inline_edit = None;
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
        if self
            .completion
            .as_ref()
            .is_some_and(CompletionHandle::available)
        {
            return true;
        }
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
        store: &EditorStore,
        view: ViewId,
        trigger: Trigger,
    ) -> Result<bool, EditorError> {
        if let Some(completion) = self.completion.as_ref()
            && completion.request(store, view, trigger.clone())?
        {
            return Ok(true);
        }
        self.request_manual(view);
        Ok(true)
    }

    fn current(&self, store: &EditorStore, view: ViewId) -> Option<Widget> {
        self.completion
            .as_ref()
            .and_then(|completion| completion.widget(store, view))
    }

    fn close(&mut self, view: ViewId) {
        if let Some(completion) = self.completion.as_ref() {
            completion.close(view);
        }
    }

    fn triggers(&self, _store: &EditorStore, _view: ViewId) -> Vec<String> {
        if self
            .completion
            .as_ref()
            .is_some_and(CompletionHandle::available)
        {
            [".", ":", "\"", "'", "/"]
                .into_iter()
                .map(String::from)
                .collect()
        } else {
            Vec::new()
        }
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
        store: &mut EditorStore,
        view: ViewId,
        token: &str,
        candidate: usize,
        _alternate: bool,
    ) -> Result<bool, EditorError> {
        if let Some(completion) = self.completion.as_ref() {
            return completion.accept(store, view, token, candidate);
        }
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

    fn request_inline_edit(
        &mut self,
        store: &EditorStore,
        view: ViewId,
    ) -> Result<bool, EditorError> {
        AiState::request_inline_edit(self, store, view)
    }

    fn inline_edit(
        &mut self,
        store: &EditorStore,
        view: ViewId,
    ) -> Option<taide_native_ui::editor_ai_edit::Session> {
        let session = self.inline_edit.as_ref()?;
        if session.view != view {
            return None;
        }
        let Ok(snapshot) = store.documents().snapshot(session.document) else {
            self.inline_edit = None;
            return None;
        };
        if snapshot.revision != session.revision {
            self.inline_edit = None;
            return None;
        }
        Some(taide_native_ui::editor_ai_edit::Session {
            token: session.token,
            focus: session.focus,
            range: session.range.clone(),
            language: session.language.clone(),
            instruction: session.instruction.clone(),
            is_loading: matches!(session.status, InlineEditStatus::Loading),
            preview: session
                .preview
                .as_ref()
                .map(|preview| Arc::from(preview.as_str())),
        })
    }

    fn set_inline_edit_instruction(&mut self, view: ViewId, instruction: String) {
        AiState::set_inline_edit_instruction(self, view, instruction);
    }

    fn submit_inline_edit(&mut self, store: &EditorStore, view: ViewId) {
        let _ = AiState::submit_inline_edit(self, store, view);
    }

    fn accept_inline_edit(
        &mut self,
        store: &mut EditorStore,
        view: ViewId,
    ) -> Result<bool, EditorError> {
        AiState::accept_inline_edit(self, store, view)
    }

    fn close_inline_edit(&mut self, view: ViewId) {
        AiState::close_inline_edit(self, view);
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

fn strip_code_fence(text: &str) -> String {
    let trimmed = text.trim_matches(is_js_whitespace);
    let Some(open) = trimmed.find("```") else {
        return trimmed.into();
    };
    let Some(close) = trimmed.rfind("```").filter(|close| *close > open) else {
        return trimmed.into();
    };
    let start = trimmed[open..]
        .find('\n')
        .map(|offset| open + offset)
        .filter(|line| *line < close)
        .map_or(open + 3, |line| line + 1);
    let content = trimmed[start..close].replace("\r\n", "\n");
    content.strip_suffix('\n').unwrap_or(&content).into()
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
