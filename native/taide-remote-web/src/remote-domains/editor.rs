use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use egui::{Context, Event, Key, Modifiers, Ui};
use serde_json::{Value, json};
use taide_model::ai::{AiInlineCompleteRequest, AiInlineEditRequest, AiTextResponse};
use taide_model::error::AppError;
use taide_model::ids::{PaneId, ProjectId, TabId};
use taide_model::locale::ResolvedLocale;
use taide_model::lsp::LspServerDetection;
use taide_model::theme::ResolvedTheme;
use taide_native_editor::change_journal::ChangesSince;
use taide_native_editor::completion::{Candidates, Command, PartialAccept, partial_accept_length};
use taide_native_editor::completion_model::Model;
use taide_native_editor::completion_preview::{GhostText, Mode, Options, compute};
use taide_native_editor::diagnostics::{Marker, MarkerSet, Message as DiagnosticMessage, Severity};
use taide_native_editor::document::{DocumentId, DocumentKey, DocumentSnapshot, EditorError};
use taide_native_editor::editing::{
    line_content_range, mouse_word_range, paste, replace_selections,
};
use taide_native_editor::language_configuration::{LanguageRules, is_js_whitespace};
use taide_native_editor::line_tokens::TokenStyleTable;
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

use crate::channels::{
    ChannelEvent, ChannelId, ChannelMessage, ChannelRegistry, ChannelSubscription,
};
use crate::remote_surfaces::{RemoteActions, Strings};
use crate::shell::Call;

#[derive(Default)]
pub struct State {}

pub struct HighlightedDocument {
    document: DocumentId,
    revision: u64,
    language: String,
    theme: ResolvedTheme,
    tokenizer: TextmateTokenizer,
    tokens: DocumentTokens,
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
        let tokenizer = TextmateTokenizer::new(
            &grammars,
            token_theme.settings(),
            TokenizerLimits::default(),
        )
        .ok()?;
        let styles = token_theme.style_table(&tokenizer).ok()?;
        let mut highlighted = Self {
            document: document.id,
            revision: document.revision,
            language: language.into(),
            theme: theme.clone(),
            tokenizer,
            tokens: DocumentTokens::new(document.rope.len_lines()),
            styles,
        };
        highlighted.tokenize(document)?;
        Some(highlighted)
    }

    fn tokenize(&mut self, document: &DocumentSnapshot) -> Option<usize> {
        let line_count = document.rope.len_lines();
        if self.tokens.tokens().line_count() != line_count {
            self.tokens.reset(line_count);
        }
        let mut tokenized_lines = 0;
        let mut text = String::new();
        while let Some(plan) = self.tokens.plan() {
            let mut state: Option<LineState> = plan.start_state.clone();
            for line in plan.start_line..line_count {
                text.clear();
                text.extend(
                    document
                        .rope
                        .byte_slice(line_content_range(document, line))
                        .chunks(),
                );
                let tokenized = self
                    .tokenizer
                    .try_tokenize_line(&self.language, &text, state.as_ref())
                    .ok()?;
                tokenized_lines += 1;
                let is_settled = plan
                    .known_end_state(line)
                    .is_some_and(|known| known.is_same(&tokenized.end_state));
                state = Some(tokenized.end_state.clone());
                self.tokens.accept(line, vec![tokenized]);
                if is_settled {
                    break;
                }
            }
        }
        Some(tokenized_lines)
    }

    /// Catches the tokens up with the document's current revision in `store`, re-tokenizing only
    /// the lines the edits since the last revision invalidated, and returns how many lines it
    /// tokenized.
    pub fn follow(&mut self, store: &EditorStore) -> usize {
        let Ok(document) = store.documents().snapshot(self.document) else {
            return 0;
        };
        if document.revision == self.revision {
            return 0;
        }
        let is_tracked = match store.changes_since(self.document, self.revision) {
            Ok(ChangesSince::Tracked(mut changes)) => {
                changes.all(|change| self.tokens.apply(change))
            }
            _ => false,
        };
        self.revision = document.revision;
        if !is_tracked {
            self.tokens.reset(document.rope.len_lines());
        }
        if is_too_large_for_tokenization(document.rope.len_utf16_cu(), document.rope.len_lines()) {
            self.tokens.reset(document.rope.len_lines());
            return 0;
        }
        self.tokenize(&document).unwrap_or(0)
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
            lines: self.tokens.tokens(),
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
const CODE_FENCE: &str = "```";
const AI_OWNER: &str = "remote";
const AI_INLINE_EDIT_COMMAND: &str = "ai_inline_edit";
const LSP_OWNER: &str = "remote";
const FILE_URI_SCHEME: &str = "file://";
const INITIALIZE_ID: i64 = 1;
const JSON_RPC_METHOD_NOT_FOUND: i64 = -32601;
const PLAINTEXT_LANGUAGE: &str = "plaintext";
const ACKNOWLEDGED_SERVER_REQUESTS: &[&str] = &[
    "client/registerCapability",
    "client/unregisterCapability",
    "window/workDoneProgress/create",
    "workspace/semanticTokens/refresh",
    "workspace/codeLens/refresh",
];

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

struct LspTab {
    keys: Vec<String>,
    document: DocumentId,
}

struct PendingSpawn {
    key: String,
    channel: ChannelId,
    root: String,
}

#[derive(Default)]
enum Servers {
    #[default]
    Unknown,
    Pending(u32),
    Loaded(Vec<LspServerDetection>),
    Failed,
}

/// The browser editor's transport for LSP commands and session channel frames.
pub trait LspHost: ChannelRegistry {
    fn send(&mut self, call: Call) -> Option<u32>;
    fn open_channel(&mut self) -> Option<ChannelSubscription>;
}

/// A single-result definition the editor should open in `view`.
pub struct DefinitionOpen {
    pub project: ProjectId,
    pub view: ViewId,
    pub target: Target,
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
        let (model, document, revision) = {
            let state = self.state.borrow();
            let Some(widget) = state.widgets.get(&view) else {
                return Ok(false);
            };
            if widget.token != token {
                return Ok(false);
            }
            (Rc::clone(&widget.model), widget.document, widget.revision)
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
    let word = completion_word(snapshot, cursor);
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

fn completion_word(snapshot: &DocumentSnapshot, cursor: usize) -> std::ops::Range<usize> {
    let line = line_content_range(snapshot, snapshot.rope.byte_to_line(cursor));
    let text = snapshot.rope.byte_slice(line.clone()).to_string();
    let language = taide_native_syntax::monaco_language(&snapshot.metadata.language_id)
        .ok()
        .flatten()
        .or_else(|| {
            taide_native_syntax::monaco_language(PLAINTEXT_LANGUAGE)
                .ok()
                .flatten()
        });
    language
        .and_then(|language| language.word_range(&text, cursor - line.start))
        .map_or(cursor..cursor, |word| {
            line.start + word.start..line.start + word.end
        })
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
        if mode != LocationMode::Hover {
            let current = store
                .views()
                .get(view)
                .ok_or(EditorError::NotFound)?
                .clone();
            store.set_view_state(
                view,
                SelectionSet {
                    primary: 0,
                    selections: vec![Selection {
                        anchor: byte,
                        head: byte,
                    }],
                },
                current.scroll,
                current.folds,
            )?;
        }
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
        let path = percent_decode(path.strip_prefix(FILE_URI_SCHEME).unwrap_or(path));
        Path::new(&path)
            .file_name()
            .map_or_else(|| path.clone(), |name| name.to_string_lossy().into_owned())
    }

    fn word_start(&self, store: &EditorStore, document: DocumentId, byte: usize) -> usize {
        store
            .documents()
            .snapshot(document)
            .map(|snapshot| mouse_word_range(&snapshot, byte, false).start)
            .unwrap_or(byte)
    }
}

#[derive(Default)]
pub struct LspState {
    sessions: BTreeMap<String, LspSession>,
    tabs: HashMap<TabId, LspTab>,
    spawns: BTreeMap<u32, PendingSpawn>,
    servers: Servers,
    definitions: Rc<RefCell<Definitions>>,
    completions: Rc<RefCell<Completions>>,
}

impl LspState {
    pub fn key(project: &ProjectId, server: &str) -> String {
        format!("{project}/{server}")
    }

    /// Attaches the tab's document to its language servers: starts missing sessions and sends
    /// `didOpen`/`didChange` once a session is initialized, like `useLspSession` on mount.
    pub fn ensure(
        &mut self,
        host: &mut impl LspHost,
        project: &ProjectId,
        tab: &TabId,
        document: &DocumentSnapshot,
        root: &str,
    ) {
        let Some(servers) = self.servers_for(host, &document.metadata.language_id) else {
            return;
        };
        let keys = servers
            .iter()
            .map(|server| Self::key(project, server))
            .collect::<Vec<_>>();
        let is_current = self
            .tabs
            .get(tab)
            .is_some_and(|current| current.keys == keys && current.document == document.id);
        if !is_current {
            let previous = if keys.is_empty() {
                self.tabs.remove(tab)
            } else {
                self.tabs.insert(
                    tab.clone(),
                    LspTab {
                        keys: keys.clone(),
                        document: document.id,
                    },
                )
            };
            if let Some(previous) = previous {
                self.release(host, previous);
            }
        }
        for (server, key) in servers.into_iter().zip(&keys) {
            if !self.sessions.contains_key(key) {
                self.start_session(host, project, server, root);
            }
        }
        for key in &keys {
            self.sync_document(host, key, document);
        }
    }

    fn servers_for(&mut self, host: &mut impl LspHost, language: &str) -> Option<Vec<String>> {
        match &self.servers {
            Servers::Loaded(servers) => Some(
                servers
                    .iter()
                    .filter(|server| {
                        server.available && server.language_ids.iter().any(|id| id == language)
                    })
                    .map(|server| server.id.as_str().to_owned())
                    .collect(),
            ),
            Servers::Unknown => {
                if let Some(seq) = host.send(Call {
                    command: "lsp_detect_servers",
                    args: Value::Null,
                }) {
                    self.servers = Servers::Pending(seq);
                }
                None
            }
            Servers::Pending(_) | Servers::Failed => None,
        }
    }

    fn initialization_options(&self, server: &str) -> Option<Value> {
        let Servers::Loaded(servers) = &self.servers else {
            return None;
        };
        servers
            .iter()
            .find(|detection| detection.id == server)
            .and_then(|detection| detection.initialization_options.clone())
    }

    fn start_session(
        &mut self,
        host: &mut impl LspHost,
        project: &ProjectId,
        server: String,
        root: &str,
    ) {
        let Some(subscription) = host.open_channel() else {
            return;
        };
        let channel = subscription.id();
        let key = self.begin(
            project.clone(),
            server,
            root.into(),
            channel,
            subscription.argument().into(),
        );
        let Some(call) = self.spawn_call(&key) else {
            return;
        };
        match host.send(call) {
            Some(seq) => {
                self.spawns.insert(
                    seq,
                    PendingSpawn {
                        key,
                        channel,
                        root: root.into(),
                    },
                );
            }
            None => {
                self.close_session(&key, host);
            }
        }
    }

    fn sync_document(&mut self, host: &mut impl LspHost, key: &str, document: &DocumentSnapshot) {
        let previous = self.sent_revision(key, document.id);
        if let Some(call) = self
            .open_document(key, document)
            .or_else(|| self.change_document(key, document))
            && host.send(call).is_none()
        {
            self.unsent(key, document.id, previous);
        }
    }

    fn release(&mut self, host: &mut impl LspHost, previous: LspTab) {
        for key in previous.keys {
            let document_shared = self
                .tabs
                .values()
                .any(|open| open.document == previous.document && open.keys.contains(&key));
            if !document_shared && let Some(call) = self.close_document(&key, previous.document) {
                host.send(call);
            }
            if !self.tabs.values().any(|open| open.keys.contains(&key)) {
                for call in self.close_session(&key, host) {
                    host.send(call);
                }
            }
        }
    }

    /// Detaches every tab that is no longer in any layout.
    pub fn reconcile(&mut self, host: &mut impl LspHost, active: &HashSet<TabId>) {
        let closed = self
            .tabs
            .keys()
            .filter(|tab| !active.contains(*tab))
            .cloned()
            .collect::<Vec<_>>();
        for tab in closed {
            if let Some(previous) = self.tabs.remove(&tab) {
                self.release(host, previous);
            }
        }
    }

    /// The session the tab's completion and definition requests go to: the first initialized
    /// server, otherwise the first server.
    pub fn tab_key(&self, tab: &TabId) -> Option<String> {
        let keys = &self.tabs.get(tab)?.keys;
        keys.iter()
            .find(|key| {
                self.sessions
                    .get(*key)
                    .is_some_and(|session| session.initialized)
            })
            .or_else(|| keys.first())
            .cloned()
    }

    /// Sends the requests a frame queued (completion, definition) after the tab's document
    /// changes, so a request never reaches the server before the edit it was made on, like
    /// monaco's synchronous `onDidChangeContent` → `didChange`.
    pub fn send_queued(
        &mut self,
        host: &mut impl LspHost,
        tab: &TabId,
        document: Option<&DocumentSnapshot>,
        calls: Vec<Call>,
    ) {
        if let Some(document) = document
            && let Some(keys) = self
                .tabs
                .get(tab)
                .filter(|entry| entry.document == document.id)
                .map(|entry| entry.keys.clone())
        {
            for key in &keys {
                self.sync_document(host, key, document);
            }
        }
        for call in calls {
            host.send(call);
        }
    }

    /// Handles a response to `lsp_detect_servers` or `lsp_spawn`; false when the seq is not ours.
    pub fn response(
        &mut self,
        host: &mut impl LspHost,
        seq: u32,
        result: &Result<crate::ResponsePayload, Value>,
    ) -> bool {
        if matches!(self.servers, Servers::Pending(pending) if pending == seq) {
            self.servers = match result {
                Ok(crate::ResponsePayload::Json(value)) => {
                    serde_json::from_value::<Vec<LspServerDetection>>(value.clone())
                        .map_or(Servers::Failed, Servers::Loaded)
                }
                _ => Servers::Failed,
            };
            return true;
        }
        let Some(pending) = self.spawns.remove(&seq) else {
            return false;
        };
        let session_id = match result {
            Ok(crate::ResponsePayload::Json(value)) => {
                serde_json::from_value::<String>(value.clone()).ok()
            }
            _ => None,
        };
        let is_awaited = self.sessions.get(&pending.key).is_some_and(|session| {
            session.channel == pending.channel && session.session_id.is_none() && !session.failed
        });
        let Some(session_id) = session_id else {
            if is_awaited {
                self.spawn_failed(&pending.key);
            }
            return true;
        };
        if !is_awaited {
            host.send(stop_call(&session_id, &pending.root));
            return true;
        }
        let mut is_sent = true;
        for call in self.spawned(&pending.key, session_id) {
            is_sent &= host.send(call).is_some();
        }
        if !is_sent {
            self.spawn_failed(&pending.key);
        }
        true
    }

    /// Drains every session channel and sends what the frames produced.
    pub fn flush(&mut self, host: &mut impl LspHost) {
        for call in self.flush_channels(host) {
            host.send(call);
        }
    }

    /// Stops every session when the connection drops; the next frame starts them again.
    pub fn disconnected(&mut self, host: &mut impl LspHost) {
        for call in self.stop_calls() {
            host.send(call);
        }
    }

    /// Single definition results to open, after showing multi-result widgets; results for a
    /// moved cursor or an edited document are dropped.
    pub fn take_definition_opens(&self, store: &EditorStore) -> Vec<DefinitionOpen> {
        let mut opens = Vec::new();
        for completion in self.take_definition_completions() {
            if !is_current_cursor(
                store,
                completion.view,
                completion.document,
                completion.revision,
                completion.cursor,
            ) {
                continue;
            }
            let model = Arc::clone(&completion.model);
            match model.targets() {
                [] => {}
                [target] => opens.push(DefinitionOpen {
                    project: completion.project.clone(),
                    view: completion.view,
                    target: target.clone(),
                }),
                _ => self.show_definition(completion),
            }
        }
        opens
    }

    /// Turns completion responses for the current cursor into suggest widgets.
    pub fn show_completion_results(&self, store: &EditorStore) {
        for completed in self.take_completion_completions() {
            if !is_current_cursor(
                store,
                completed.view,
                completed.document,
                completed.revision,
                completed.cursor,
            ) {
                continue;
            }
            let Some(snapshot) = store.documents().snapshot(completed.document).ok() else {
                continue;
            };
            if let Some(model) = completion_model(&snapshot, completed.cursor, completed.result) {
                self.store_completion(
                    completed.view,
                    completed.document,
                    completed.revision,
                    completed.cursor,
                    format!("remote-completion-{}", completed.id),
                    completed.automatic,
                    model,
                );
            }
        }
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
        let initialization_options = self
            .sessions
            .get(key)
            .and_then(|session| self.initialization_options(&session.server));
        let Some(session) = self.sessions.get_mut(key) else {
            return Vec::new();
        };
        if session.session_id.is_some() {
            return Vec::new();
        }
        session.session_id = Some(session_id.clone());
        session.initialized = false;
        let mut params = json!({
            "processId": Value::Null,
            "rootUri": file_uri(&session.root),
            "capabilities": {},
        });
        if let Some(options) = initialization_options {
            params["initializationOptions"] = options;
        }
        vec![lsp_send_call(
            &session_id,
            json!({
                "jsonrpc": "2.0",
                "id": INITIALIZE_ID,
                "method": "initialize",
                "params": params,
            }),
        )]
    }

    /// Handles one server message: a server request (it has `method` and `id`) is answered like
    /// the original client and never matched against our pending requests.
    pub fn message(&mut self, key: &str, message: &Value) -> Vec<Call> {
        if let Some(method) = message.get("method").and_then(Value::as_str) {
            return match message.get("id") {
                Some(id) => self.server_request(key, id, method, message.get("params")),
                None => {
                    self.notification(key, method, message.get("params"));
                    Vec::new()
                }
            };
        }
        if self.definition_response(key, message) {
            return Vec::new();
        }
        if self.completion_response(key, message) {
            return Vec::new();
        }
        let Some(session) = self.sessions.get_mut(key) else {
            return Vec::new();
        };
        if !session.initialized
            && message.get("id").and_then(Value::as_i64) == Some(INITIALIZE_ID)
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

    fn notification(&mut self, key: &str, method: &str, params: Option<&Value>) {
        if method != "textDocument/publishDiagnostics" {
            return;
        }
        let Some(session) = self.sessions.get_mut(key) else {
            return;
        };
        if let Some(params) = params
            && let Some(uri) = params.get("uri").and_then(Value::as_str)
            && let Some(diagnostics) = params.get("diagnostics").and_then(Value::as_array)
        {
            session
                .diagnostics
                .insert(normalized_uri(uri), diagnostics.clone());
        }
    }

    fn server_request(
        &self,
        key: &str,
        id: &Value,
        method: &str,
        params: Option<&Value>,
    ) -> Vec<Call> {
        let Some(session_id) = self
            .sessions
            .get(key)
            .and_then(|session| session.session_id.as_deref())
        else {
            return Vec::new();
        };
        let reply = match server_request_result(method, params) {
            Some(result) => json!({"jsonrpc": "2.0", "id": id, "result": result}),
            None => json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": {
                    "code": JSON_RPC_METHOD_NOT_FOUND,
                    "message": format!("method not found: {method}"),
                },
            }),
        };
        vec![lsp_send_call(session_id, reply)]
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

    /// Drains every session channel and returns the calls the frames produced. An ended channel
    /// stops its session and leaves it failed, so it is not respawned until every tab using it
    /// closes or the connection drops.
    pub fn flush_channels(&mut self, channels: &mut impl ChannelRegistry) -> Vec<Call> {
        let mut calls = Vec::new();
        for (key, channel) in self.keys() {
            for event in channels.drain_channel(channel) {
                match event {
                    ChannelEvent::Message { message, .. } => {
                        calls.extend(self.channel_message(&key, &message));
                    }
                    ChannelEvent::End { .. } => calls.extend(self.end_session(&key)),
                }
            }
        }
        calls
    }

    fn end_session(&mut self, key: &str) -> Vec<Call> {
        let Some(session) = self.sessions.get_mut(key) else {
            return Vec::new();
        };
        session.failed = true;
        session.initialized = false;
        session.opened.clear();
        session.diagnostics.clear();
        let Some(session_id) = session.session_id.take() else {
            return Vec::new();
        };
        vec![stop_call(&session_id, &session.root)]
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

    /// The markers every server attached to the tab published for its document.
    pub fn diagnostics(&self, tab: &TabId, document: &DocumentSnapshot) -> Option<Arc<MarkerSet>> {
        let keys = &self.tabs.get(tab)?.keys;
        let mut markers = Vec::new();
        let mut is_published = false;
        for key in keys {
            if let Some(published) = self.markers(key, document) {
                is_published = true;
                markers.extend(published);
            }
        }
        if !is_published {
            return None;
        }
        MarkerSet::new(document, markers).ok().map(Arc::new)
    }

    fn markers(&self, key: &str, document: &DocumentSnapshot) -> Option<Vec<Marker>> {
        let session = self.sessions.get(key)?;
        let uri = document_uri(document)?;
        let values = session.diagnostics.get(&uri)?;
        Some(
            values
                .iter()
                .filter_map(|value| diagnostic_marker(document, value))
                .collect(),
        )
    }

    pub fn keys(&self) -> Vec<(String, ChannelId)> {
        self.sessions
            .iter()
            .map(|(key, session)| (key.clone(), session.channel))
            .collect()
    }

    /// Forgets every session, tab and server scan and returns the `lsp_stop` calls.
    pub fn stop_calls(&mut self) -> Vec<Call> {
        let keys = self.sessions.keys().cloned().collect::<Vec<_>>();
        let mut calls = Vec::new();
        for key in keys {
            calls.extend(self.stop_session(&key));
        }
        self.tabs.clear();
        self.spawns.clear();
        self.servers = Servers::Unknown;
        calls
    }

    pub fn stop_session(&mut self, key: &str) -> Vec<Call> {
        let Some(session) = self.sessions.remove(key) else {
            return Vec::new();
        };
        let Some(session_id) = session.session_id else {
            return Vec::new();
        };
        vec![stop_call(&session_id, &session.root)]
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

fn diagnostic_marker(document: &DocumentSnapshot, value: &Value) -> Option<Marker> {
    let range = parse_definition_range(value.get("range")?)?;
    let start = position_to_byte(document, range.start).ok()?;
    let end = position_to_byte(document, range.end).ok()?;
    if start > end {
        return None;
    }
    let severity = match value.get("severity").and_then(Value::as_u64) {
        Some(2) => Severity::Warning,
        Some(3) => Severity::Information,
        Some(4) => Severity::Hint,
        _ => Severity::Error,
    };
    let code = match value.get("code") {
        Some(Value::String(code)) => Some(code.clone()),
        Some(Value::Number(code)) => Some(code.to_string()),
        _ => None,
    };
    Some(Marker {
        bytes: start..end,
        message: Arc::new(DiagnosticMessage {
            severity,
            text: value.get("message")?.as_str()?.into(),
            source: value.get("source").and_then(Value::as_str).map(Into::into),
            code,
        }),
    })
}

fn server_request_result(method: &str, params: Option<&Value>) -> Option<Value> {
    if method == "workspace/configuration" {
        let items = params
            .and_then(|params| params.get("items"))
            .and_then(Value::as_array)
            .map_or(0, Vec::len);
        return Some(Value::Array(vec![Value::Null; items]));
    }
    ACKNOWLEDGED_SERVER_REQUESTS
        .contains(&method)
        .then_some(Value::Null)
}

fn file_uri(path: &str) -> String {
    let mut uri = String::from(FILE_URI_SCHEME);
    if !path.starts_with('/') {
        uri.push('/');
    }
    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~' | b'/') {
            uri.push(char::from(byte));
        } else {
            uri.push_str(&format!("%{byte:02X}"));
        }
    }
    uri
}

fn normalized_uri(uri: &str) -> String {
    match uri.strip_prefix(FILE_URI_SCHEME) {
        Some(path) => file_uri(&percent_decode(path)),
        None => uri.to_owned(),
    }
}

fn document_uri(document: &DocumentSnapshot) -> Option<String> {
    match &document.key {
        DocumentKey::File(path) => Some(file_uri(&path.to_string_lossy())),
        _ => None,
    }
}

/// The absolute local path a `file://` definition target points at.
pub fn definition_path(target: &Target) -> Option<PathBuf> {
    let raw = target.uri.as_str().strip_prefix(FILE_URI_SCHEME)?;
    let path = PathBuf::from(percent_decode(raw));
    if !path.is_absolute() || path.to_string_lossy().contains('\0') {
        return None;
    }
    Some(path)
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%'
            && index + 2 < bytes.len()
            && let (Some(high), Some(low)) = (hex(bytes[index + 1]), hex(bytes[index + 2]))
        {
            decoded.push(high * 16 + low);
            index += 3;
        } else {
            decoded.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8_lossy(&decoded).into_owned()
}

fn hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn is_current_cursor(
    store: &EditorStore,
    view: ViewId,
    document: DocumentId,
    revision: u64,
    cursor: usize,
) -> bool {
    let Some(current) = store.views().get(view) else {
        return false;
    };
    let Ok(snapshot) = store.documents().snapshot(current.document) else {
        return false;
    };
    current
        .selection
        .selections
        .get(current.selection.primary)
        .is_some_and(|selection| {
            snapshot.id == document
                && snapshot.revision == revision
                && selection.anchor == selection.head
                && selection.head == cursor
        })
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

impl AiCall {
    pub fn reports_failure(&self) -> bool {
        self.command == AI_INLINE_EDIT_COMMAND
    }
}

pub type EditorKeymap = Box<dyn FnMut(&Ui, &mut EditorStore, ViewId, &Event, bool) -> bool>;

#[derive(Clone, Copy, PartialEq, Eq)]
struct CompletionOrigin {
    document: DocumentId,
    revision: u64,
    cursor: usize,
}

impl CompletionOrigin {
    fn current(store: &EditorStore, view: ViewId) -> Option<Self> {
        let current = store.views().get(view)?;
        let snapshot = store.documents().snapshot(current.document).ok()?;
        let selection = current
            .selection
            .selections
            .get(current.selection.primary)?;
        (selection.anchor == selection.head
            && current.composition.is_none()
            && !snapshot.metadata.read_only)
            .then_some(Self {
                document: current.document,
                revision: snapshot.revision,
                cursor: selection.head,
            })
    }
}

enum CompletionStage {
    Waiting {
        due: f64,
    },
    Requested {
        request_id: String,
        seq: Option<u32>,
    },
    Suggested {
        text: String,
    },
}

struct CompletionEntry {
    origin: CompletionOrigin,
    stage: CompletionStage,
}

enum InlineEditStatus {
    Idle,
    Loading,
    Preview,
}

struct InlineEditSession {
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
    completions: HashMap<ViewId, CompletionEntry>,
    calls: Vec<AiCall>,
    next_id: u64,
    completion: Option<CompletionHandle>,
    inline_edits: HashMap<ViewId, InlineEditSession>,
    inline_edit_requests: Rc<RefCell<Vec<ViewId>>>,
}

impl AiState {
    pub fn set_context(&mut self, context: &Context) {
        self.context = Some(context.clone());
    }

    pub fn set_completion(&mut self, completion: Option<CompletionHandle>) {
        self.completion = completion;
    }

    /// Builds the file tab keymap that queues the inline edit command and resolves F12 definitions.
    pub fn editor_keymap(&self, definition: Option<DefinitionHandle>) -> EditorKeymap {
        let requests = Rc::clone(&self.inline_edit_requests);
        Box::new(move |ui, store, view, event, composing| {
            if composing {
                return false;
            }
            let Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } = event
            else {
                return false;
            };
            if is_inline_edit_shortcut(*key, *modifiers, ui.ctx().os().is_mac()) {
                requests.borrow_mut().push(view);
                return true;
            }
            if *key != Key::F12
                || modifiers.alt
                || modifiers.shift
                || modifiers.command
                || modifiers.ctrl
                || modifiers.mac_cmd
            {
                return false;
            }
            let Some(handle) = definition.as_ref() else {
                return false;
            };
            let Some(selection) = store
                .views()
                .get(view)
                .and_then(|current| current.selection.selections.get(current.selection.primary))
            else {
                return false;
            };
            handle
                .request_at(store, view, selection.head, LocationMode::GoTo)
                .unwrap_or(false)
        })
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
        self.close_inline_edit(view);
        self.next_id = self.next_id.saturating_add(1);
        let token = self.next_id as u128;
        self.inline_edits.insert(
            view,
            InlineEditSession {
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
            },
        );
        Ok(true)
    }

    pub fn set_inline_edit_instruction(&mut self, view: ViewId, instruction: String) {
        if let Some(session) = self.inline_edits.get_mut(&view) {
            session.instruction = instruction;
        }
    }

    pub fn submit_inline_edit(
        &mut self,
        store: &EditorStore,
        view: ViewId,
    ) -> Result<(), EditorError> {
        let Some(session) = self.inline_edits.get(&view) else {
            return Ok(());
        };
        if !matches!(session.status, InlineEditStatus::Idle) {
            return Ok(());
        }
        let instruction = session.instruction.trim().to_string();
        if instruction.is_empty() {
            return Ok(());
        }
        let snapshot = store.documents().snapshot(session.document)?;
        if snapshot.revision != session.revision {
            self.close_inline_edit(view);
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
        if let Some(session) = self.inline_edits.get_mut(&view) {
            session.status = InlineEditStatus::Loading;
            session.request_id = Some(request_id.clone());
            session.seq = None;
            session.preview = None;
        }
        self.calls.push(AiCall {
            command: AI_INLINE_EDIT_COMMAND,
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
        let Some(session) = self.inline_edits.get(&view) else {
            return Ok(false);
        };
        if !matches!(session.status, InlineEditStatus::Preview) {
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
            self.close_inline_edit(view);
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
        let Some(session) = self.inline_edits.remove(&view) else {
            return;
        };
        if matches!(session.status, InlineEditStatus::Loading)
            && let Some(request_id) = session.request_id
        {
            self.calls.push(cancel_call(request_id));
        }
    }

    fn inline_edit_response(
        &mut self,
        seq: u32,
        result: &Result<crate::ResponsePayload, Value>,
        store: &EditorStore,
    ) -> bool {
        let Some((view, session)) = self
            .inline_edits
            .iter()
            .find(|(_, session)| session.seq == Some(seq))
        else {
            return false;
        };
        let view = *view;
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
            self.inline_edits.remove(&view);
            return true;
        }
        let preview = text
            .map(|text| strip_code_fence(&text))
            .filter(|text| !text.is_empty());
        match preview {
            Some(preview) => {
                if let Some(session) = self.inline_edits.get_mut(&view) {
                    session.status = InlineEditStatus::Preview;
                    session.preview = Some(preview);
                }
            }
            None => {
                self.inline_edits.remove(&view);
            }
        }
        true
    }

    pub fn take_calls(&mut self) -> Vec<AiCall> {
        std::mem::take(&mut self.calls)
    }

    pub fn sent(&mut self, request_id: &str, seq: u32) {
        for entry in self.completions.values_mut() {
            if let CompletionStage::Requested {
                request_id: requested,
                seq: sent,
            } = &mut entry.stage
                && requested == request_id
            {
                *sent = Some(seq);
            }
        }
        for session in self.inline_edits.values_mut() {
            if session.request_id.as_deref() == Some(request_id) {
                session.seq = Some(seq);
            }
        }
    }

    /// Forgets a request whose invocation failed before it reached the host.
    pub fn invoke_failed(&mut self, request_id: &str) {
        self.completions.retain(|_, entry| {
            !matches!(
                &entry.stage,
                CompletionStage::Requested { request_id: requested, .. } if requested == request_id
            )
        });
        self.inline_edits
            .retain(|_, session| session.request_id.as_deref() != Some(request_id));
    }

    /// Forgets requests whose responses the closed connection rejected.
    pub fn disconnected(&mut self, rejected: &[u32]) {
        let is_rejected = |seq: Option<u32>| seq.is_some_and(|seq| rejected.contains(&seq));
        self.completions.retain(|_, entry| {
            !matches!(
                entry.stage,
                CompletionStage::Requested { seq, .. } if is_rejected(seq)
            )
        });
        self.inline_edits
            .retain(|_, session| !is_rejected(session.seq));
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
        let Some(view) = self.completions.iter().find_map(|(view, entry)| {
            matches!(
                entry.stage,
                CompletionStage::Requested { seq: Some(sent), .. } if sent == seq
            )
            .then_some(*view)
        }) else {
            return false;
        };
        let Some(CompletionEntry {
            origin,
            stage: CompletionStage::Requested { request_id, .. },
        }) = self.completions.remove(&view)
        else {
            return true;
        };
        let text = match result {
            Ok(crate::ResponsePayload::Json(value)) => {
                serde_json::from_value::<AiTextResponse>(value.clone())
                    .ok()
                    .filter(|response| response.request_id == request_id)
                    .and_then(|response| response.text)
            }
            _ => None,
        };
        if let Some(text) =
            text.filter(|text| !text.is_empty() && text.len() <= AI_COMPLETION_BYTES)
            && CompletionOrigin::current(store, view) == Some(origin)
        {
            self.completions.insert(
                view,
                CompletionEntry {
                    origin,
                    stage: CompletionStage::Suggested { text },
                },
            );
        }
        true
    }

    pub fn after_event(&mut self, store: &EditorStore, view: ViewId, event: &Event) {
        if triggers_inline_completion(event) {
            self.observe(store, view);
            return;
        }
        if self
            .completions
            .get(&view)
            .is_some_and(|entry| CompletionOrigin::current(store, view) != Some(entry.origin))
        {
            self.remove_completion(view);
        }
    }

    pub fn request_manual(&mut self, store: &EditorStore, view: ViewId) {
        self.remove_completion(view);
        let now = self.now();
        if self.wait(store, view, now)
            && let Some(context) = &self.context
        {
            context.request_repaint();
        }
    }

    pub fn poll(&mut self, store: &EditorStore, view: ViewId) {
        let Some(entry) = self.completions.get(&view) else {
            return;
        };
        if CompletionOrigin::current(store, view) != Some(entry.origin) {
            self.remove_completion(view);
            return;
        }
        let CompletionStage::Waiting { due } = entry.stage else {
            return;
        };
        if self.now() < due {
            return;
        }
        let Some(request) = self.build_completion(store, view) else {
            self.completions.remove(&view);
            return;
        };
        let request_id = request.request_id.clone();
        if let Some(entry) = self.completions.get_mut(&view) {
            entry.stage = CompletionStage::Requested {
                request_id: request_id.clone(),
                seq: None,
            };
        }
        self.calls.push(AiCall {
            command: "ai_inline_complete",
            args: json!({"request": request}),
            request_id: Some(request_id),
        });
    }

    pub fn ghost(&mut self, store: &EditorStore, view: ViewId) -> Vec<GhostText> {
        let Some((origin, text)) = self.suggested(store, view) else {
            return Vec::new();
        };
        let Ok(snapshot) = store.documents().snapshot(origin.document) else {
            return Vec::new();
        };
        compute(
            &snapshot,
            origin.cursor..origin.cursor,
            &text,
            origin.cursor,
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
        let Some((_, text)) = self.suggested(store, view) else {
            return Ok(false);
        };
        self.completions.remove(&view);
        paste(store, view, &text, None)
    }

    fn suggested(
        &mut self,
        store: &EditorStore,
        view: ViewId,
    ) -> Option<(CompletionOrigin, String)> {
        let entry = self.completions.get(&view)?;
        if CompletionOrigin::current(store, view) != Some(entry.origin) {
            self.remove_completion(view);
            return None;
        }
        let CompletionStage::Suggested { text } = &entry.stage else {
            return None;
        };
        Some((entry.origin, text.clone()))
    }

    fn observe(&mut self, store: &EditorStore, view: ViewId) {
        let origin = CompletionOrigin::current(store, view);
        if self.config.is_some()
            && origin.is_some()
            && self
                .completions
                .get(&view)
                .is_some_and(|entry| Some(entry.origin) == origin)
        {
            return;
        }
        self.remove_completion(view);
        let due = self.now() + AI_DEBOUNCE_SECONDS;
        if self.wait(store, view, due)
            && let Some(context) = &self.context
        {
            context.request_repaint_after(Duration::from_secs_f64(AI_DEBOUNCE_SECONDS));
        }
    }

    fn wait(&mut self, store: &EditorStore, view: ViewId, due: f64) -> bool {
        let Some(origin) = CompletionOrigin::current(store, view).filter(|_| self.config.is_some())
        else {
            return false;
        };
        self.completions.insert(
            view,
            CompletionEntry {
                origin,
                stage: CompletionStage::Waiting { due },
            },
        );
        true
    }

    fn remove_completion(&mut self, view: ViewId) {
        if let Some(CompletionEntry {
            stage: CompletionStage::Requested { request_id, .. },
            ..
        }) = self.completions.remove(&view)
        {
            self.calls.push(cancel_call(request_id));
        }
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
        self.request_manual(store, view);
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

    fn request_inline(&mut self, store: &EditorStore, view: ViewId) -> Result<bool, EditorError> {
        self.request_manual(store, view);
        Ok(true)
    }

    fn dismiss_inline(&mut self, view: ViewId) {
        self.remove_completion(view);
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
        let Event::Key {
            key: key @ (Key::Tab | Key::Escape),
            pressed: true,
            modifiers,
            ..
        } = event
        else {
            return Ok(false);
        };
        if !modifiers.is_none() || self.ghost(store, view).is_empty() {
            return Ok(false);
        }
        if *key == Key::Escape {
            self.completions.remove(&view);
            return Ok(true);
        }
        self.accept(store, view)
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
                let Some((origin, text)) = self.suggested(store, view) else {
                    return Ok(false);
                };
                let kind = if command == Command::AcceptNextWord {
                    PartialAccept::Word
                } else {
                    PartialAccept::Line
                };
                let length = partial_accept_length(kind, &text, None);
                if length == 0 || length >= text.len() {
                    return self.accept(store, view);
                }
                paste(store, view, &text[..length], None)?;
                let revision = store
                    .documents()
                    .snapshot(origin.document)
                    .map_or(origin.revision, |snapshot| snapshot.revision);
                self.completions.insert(
                    view,
                    CompletionEntry {
                        origin: CompletionOrigin {
                            revision,
                            cursor: origin.cursor + length,
                            ..origin
                        },
                        stage: CompletionStage::Suggested {
                            text: text[length..].to_string(),
                        },
                    },
                );
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    fn take_commands(&mut self, view: ViewId) -> Vec<Command> {
        let mut requests = self.inline_edit_requests.borrow_mut();
        let requested = requests.contains(&view);
        requests.retain(|requested| *requested != view);
        if requested {
            vec![Command::TriggerEdit]
        } else {
            Vec::new()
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
        let session = self.inline_edits.get(&view)?;
        let revision = store
            .documents()
            .snapshot(session.document)
            .map(|snapshot| snapshot.revision);
        if revision != Ok(session.revision) {
            self.close_inline_edit(view);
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
        if AiState::submit_inline_edit(self, store, view).is_err() {
            self.inline_edits.remove(&view);
        }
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

fn strip_code_fence(text: &str) -> String {
    let trimmed = text.trim_matches(is_js_whitespace);
    let Some(open) = trimmed.find(CODE_FENCE) else {
        return trimmed.into();
    };
    let Some(close) = trimmed.rfind(CODE_FENCE).filter(|close| *close > open) else {
        return trimmed.into();
    };
    let start = trimmed[open..]
        .find('\n')
        .map(|offset| open + offset)
        .filter(|line| *line < close)
        .map_or(open + CODE_FENCE.len(), |line| line + 1);
    let Some(content) = trimmed.get(start..close) else {
        return String::new();
    };
    let content = content.replace("\r\n", "\n");
    content.strip_suffix('\n').unwrap_or(&content).into()
}

fn cancel_call(request_id: String) -> AiCall {
    AiCall {
        command: "ai_request_cancel",
        args: json!({"owner": AI_OWNER, "requestId": request_id}),
        request_id: None,
    }
}

fn triggers_inline_completion(event: &Event) -> bool {
    matches!(
        event,
        Event::Text(_) | Event::Paste(_) | Event::Ime(egui::ImeEvent::Commit(_))
    ) || matches!(
        event,
        Event::Key {
            key: Key::Backspace | Key::Delete | Key::Tab | Key::Enter,
            pressed: true,
            ..
        }
    )
}

fn is_inline_edit_shortcut(key: Key, modifiers: Modifiers, mac: bool) -> bool {
    let primary = if mac {
        modifiers.mac_cmd && !modifiers.ctrl
    } else {
        modifiers.ctrl && !modifiers.mac_cmd
    };
    key == Key::I && primary && !modifiers.alt && !modifiers.shift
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
