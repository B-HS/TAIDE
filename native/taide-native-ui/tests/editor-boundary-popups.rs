#![cfg(all(feature = "native-host", feature = "inspection"))]

use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use egui::{
    Color32, Context, Event, FontId, Id, Key, Modifiers, PointerButton, Pos2, RawInput, Rect,
    Response, Ui, UiBuilder, pos2, vec2,
};
use serde_json::json;
use taide_model::file::{EditorConfigOptions, FileSizeTier, OpenedFile};
use taide_model::ids::{PaneId, TabId};
use taide_native_editor::completion::{Candidate, Command as CompletionCommand};
use taide_native_editor::completion_model::Model;
use taide_native_editor::completion_preview::{GhostText, Part as GhostPart};
use taide_native_editor::document::{DocumentId, Edit, EditorError, UndoGroup};
use taide_native_editor::documentation::{
    Block, Command as DocumentationCommand, Inline, Kind, RichDocument, SignatureTriggers, Span,
};
use taide_native_editor::lsp::{LspRange, Position};
use taide_native_editor::store::{EditorLimits, EditorStore, Transaction};
use taide_native_editor::symbol_locations::{Command, Locations, Mode, Target};
use taide_native_editor::view::{ViewId, ViewKey};
use taide_native_ui::editor_geometry::EditorGeometry;
use taide_native_ui::editor_surface::{
    EditorAdditions, EditorAppearance, EditorBoundary, EditorPresentation, EditorRequest,
    JoinedBoundary, NESTED_PAINT_POINT, NativeEditor, SCROLLBAR_PAINT_POINT,
};
use taide_native_ui::error_boundary::{
    FallbackColors, Region, inject_paint_panic_at, is_fallback_shown,
};
use taide_native_ui::{
    editor_ai_edit, editor_code_actions, editor_completion, editor_documentation,
    editor_inline_suggest_toolbar, editor_locations, editor_markup, editor_rename,
};

const SCREEN: egui::Vec2 = vec2(800.0, 600.0);
const FONT_SIZE: f32 = 14.0;
const LINE_HEIGHT: f32 = 20.0;
const BYTE_LIMIT: usize = 4096;
const STORE_LIMIT: usize = 4;
const FRAME_STEP: f64 = 0.1;
const SETTLE_FRAMES: usize = 3;
const SOURCE_PATH: &str = "/synthetic/source.txt";
const TARGET_PATH: &str = "/synthetic/target.txt";
const SOURCE_TEXT: &str = "first\nmethod(x)\nend";
const TARGET_TEXT: &str = "target one\ntarget two";
const NAME_RANGE: Range<usize> = 6..12;
const TOKEN: u128 = 17;
const AI_PREVIEW: &str = "replaced";
const TYPED: &str = "Q";
const LABEL_KEY: &str = "errorBoundary.editorArea";
const RETRY_KEY: &str = "common.retry";
const COLORS: FallbackColors = FallbackColors {
    background: Color32::BLACK,
    foreground: Color32::WHITE,
    muted: Color32::GRAY,
};
const RENAME_COLORS: editor_rename::Colors = editor_rename::Colors {
    widget_background: Color32::BLACK,
    widget_border: Color32::GRAY,
    focus: Color32::LIGHT_BLUE,
    background: Color32::DARK_GRAY,
    foreground: Color32::WHITE,
    border: Color32::GRAY,
    shadow: Color32::BLACK,
};
const ACTION_COLORS: editor_code_actions::Colors = editor_code_actions::Colors {
    background: Color32::DARK_GRAY,
    foreground: Color32::WHITE,
    disabled: Color32::GRAY,
    selected_background: Color32::BLUE,
    selected_foreground: Color32::WHITE,
    header: Color32::LIGHT_GRAY,
    link: Color32::LIGHT_BLUE,
    border: Color32::GRAY,
    lightbulb: Color32::YELLOW,
    lightbulb_auto_fix: Color32::LIGHT_BLUE,
    message_background: Color32::DARK_GRAY,
    message_foreground: Color32::WHITE,
    message_border: Color32::GRAY,
};
const LOCATION_COLORS: editor_locations::Colors = editor_locations::Colors {
    border: Color32::GRAY,
    background: Color32::DARK_GRAY,
    heading_background: Color32::BLACK,
    heading: Color32::WHITE,
    detail: Color32::GRAY,
    foreground: Color32::WHITE,
    tree_background: Color32::DARK_GRAY,
    selection_background: Color32::BLUE,
    selection_foreground: Color32::WHITE,
    hover_background: Color32::DARK_BLUE,
    focus: Color32::LIGHT_BLUE,
    badge: Color32::GRAY,
    badge_foreground: Color32::BLACK,
    highlight: Color32::YELLOW,
    highlight_border: Color32::GOLD,
    link: Color32::LIGHT_BLUE,
};
const MARKUP_COLORS: editor_markup::Colors = editor_markup::Colors {
    background: Color32::DARK_GRAY,
    foreground: Color32::WHITE,
    border: Color32::GRAY,
    highlight: Color32::YELLOW,
    link: Color32::LIGHT_BLUE,
    code_background: Color32::BLACK,
    shadow: Color32::BLACK,
};
const COMPLETION_LABELS: [&str; 2] = ["alpha", "beta"];
const FUNCTION_KIND: u32 = 3;
const INLINE_SUGGESTION_COUNT: usize = 1;
const ACCEPTED: &str = "accepted ";
const INLINE_GHOST: &str = "ghost";
const HOVER_TEXT: &str = "hover documentation";
const LINK_TEXT: &str = "Click to go to definition.";
const LINK_MODIFIERS: Modifiers = Modifiers {
    alt: false,
    ctrl: true,
    shift: false,
    mac_cmd: true,
    command: true,
};

fn instance() -> Id {
    Id::new("synthetic-popup-pane")
}

fn appearance() -> EditorAppearance {
    EditorAppearance {
        font: FontId::monospace(FONT_SIZE),
        line_height: LINE_HEIGHT,
        horizontal_padding: 0.0,
        background: Color32::BLACK,
        foreground: Color32::WHITE,
        muted: Color32::GRAY,
        selection: Color32::BLUE,
        cursor: Color32::WHITE,
        current_line: Color32::TRANSPARENT,
        line_numbers: false,
        indent: "    ".into(),
    }
}

#[derive(Default)]
struct Rename {
    session: Option<editor_rename::Session>,
    accepted: Vec<String>,
    cancelled: usize,
}

impl editor_rename::Provider for Rename {
    fn current(&self, _: &EditorStore, _: ViewId) -> Option<editor_rename::Session> {
        self.session.clone()
    }
    fn accept(&mut self, _: &EditorStore, _: ViewId, _: u128, name: String) {
        self.accepted.push(name);
        self.session = None;
    }
    fn cancel(&mut self, _: ViewId, _: u128) {
        self.cancelled += 1;
        self.session = None;
    }
}

#[derive(Default)]
struct CodeActions {
    session: Option<editor_code_actions::Session>,
    opened: usize,
    selected: Vec<usize>,
    closed: usize,
}

impl editor_code_actions::Provider for CodeActions {
    fn current(&self, _: &EditorStore, _: ViewId) -> Option<editor_code_actions::Session> {
        self.session.clone()
    }
    fn open(&mut self, _: &EditorStore, _: ViewId, _: u128) {
        self.opened += 1;
    }
    fn select(&mut self, _: &EditorStore, _: ViewId, _: u128, index: usize, _: bool) {
        self.selected.push(index);
        self.session = None;
    }
    fn close(&mut self, _: ViewId, _: u128) {
        self.closed += 1;
        self.session = None;
    }
}

#[derive(Default)]
struct Completion {
    edit: Option<editor_ai_edit::Session>,
    effects: Vec<&'static str>,
    widget: Option<editor_completion::Widget>,
    accepted: Vec<(String, usize)>,
    inline: bool,
    inline_commands: Vec<CompletionCommand>,
}

impl Completion {
    fn open(&mut self, store: &EditorStore, view: ViewId) {
        let document = store
            .documents()
            .snapshot(store.views().get(view).unwrap().document)
            .unwrap();
        let position = Position::new(0, 0);
        let candidates = COMPLETION_LABELS
            .iter()
            .filter_map(|label| {
                Candidate::new(
                    &document,
                    position,
                    LspRange::new(position, position),
                    serde_json::from_value(json!({ "label": label, "kind": FUNCTION_KIND }))
                        .unwrap(),
                )
            })
            .collect();
        self.widget = Some(editor_completion::Widget {
            token: TOKEN.to_string(),
            byte: 0,
            automatic: false,
            pending: false,
            model: Some(Rc::new(RefCell::new(
                Model::new(&document, candidates).unwrap(),
            ))),
            leading: String::new(),
            delta: 0,
        });
    }
}

impl editor_markup::Provider for Completion {
    fn open_link(&mut self, _: &Ui, _: &str) -> bool {
        false
    }
}

impl editor_completion::Provider for Completion {
    fn inline_preview(&mut self, store: &EditorStore, view: ViewId) -> Vec<GhostText> {
        if !self.inline {
            return Vec::new();
        }
        let current = store.views().get(view).unwrap();
        vec![GhostText {
            line: 0,
            parts: vec![GhostPart {
                byte: current.selection.selections[current.selection.primary].head,
                text: INLINE_GHOST.into(),
                is_preview: false,
            }],
        }]
    }
    fn inline_command(
        &mut self,
        _: &mut EditorStore,
        _: ViewId,
        command: CompletionCommand,
    ) -> Result<bool, EditorError> {
        self.inline_commands.push(command);
        Ok(true)
    }
    fn inline_suggestion_count(&self, _: ViewId) -> Option<usize> {
        self.inline.then_some(INLINE_SUGGESTION_COUNT)
    }
    fn inline_edit(&mut self, _: &EditorStore, _: ViewId) -> Option<editor_ai_edit::Session> {
        self.edit.clone()
    }
    fn set_inline_edit_instruction(&mut self, _: ViewId, _: String) {
        self.effects.push("instruction");
    }
    fn submit_inline_edit(&mut self, _: &EditorStore, _: ViewId) {
        self.effects.push("submit");
    }
    fn accept_inline_edit(
        &mut self,
        store: &mut EditorStore,
        view: ViewId,
    ) -> Result<bool, EditorError> {
        self.effects.push("accept");
        let edit = self.edit.take().ok_or(EditorError::NotFound)?;
        let document = store
            .views()
            .get(view)
            .ok_or(EditorError::NotFound)?
            .document;
        let revision = store.documents().snapshot(document)?.revision;
        store.apply_separate(
            document,
            Transaction {
                revision,
                edits: vec![Edit {
                    bytes: edit.range,
                    text: AI_PREVIEW.into(),
                }],
                group: UndoGroup(revision),
                origin: Some(view),
                selection_after: None,
            },
        )?;
        Ok(true)
    }
    fn close_inline_edit(&mut self, _: ViewId) {
        self.effects.push("close");
        self.edit = None;
    }
    fn available(&self, _: &EditorStore, _: ViewId) -> bool {
        self.widget.is_some()
    }
    fn request(
        &mut self,
        _: &EditorStore,
        _: ViewId,
        _: editor_completion::Trigger,
    ) -> Result<bool, EditorError> {
        Ok(false)
    }
    fn current(&self, _: &EditorStore, _: ViewId) -> Option<editor_completion::Widget> {
        self.widget.clone()
    }
    fn close(&mut self, _: ViewId) {
        self.widget = None;
    }
    fn triggers(&self, _: &EditorStore, _: ViewId) -> Vec<String> {
        Vec::new()
    }
    fn should_auto_trigger(&self, _: &EditorStore, _: ViewId) -> bool {
        false
    }
    fn after_event(&mut self, _: &EditorStore, _: ViewId, _: &Event) -> Result<(), EditorError> {
        Ok(())
    }
    fn accept(
        &mut self,
        store: &mut EditorStore,
        view: ViewId,
        token: &str,
        candidate: usize,
        _: bool,
    ) -> Result<bool, EditorError> {
        self.accepted.push((token.to_owned(), candidate));
        let document = store
            .views()
            .get(view)
            .ok_or(EditorError::NotFound)?
            .document;
        let revision = store.documents().snapshot(document)?.revision;
        store.apply_separate(
            document,
            Transaction {
                revision,
                edits: vec![Edit {
                    bytes: 0..0,
                    text: ACCEPTED.into(),
                }],
                group: UndoGroup(revision),
                origin: Some(view),
                selection_after: None,
            },
        )?;
        self.widget = None;
        Ok(true)
    }
    fn documentation(
        &mut self,
        _: &EditorStore,
        _: ViewId,
        _: &str,
        _: usize,
    ) -> Option<Arc<RichDocument>> {
        None
    }
}

#[derive(Default)]
struct Documentation {
    available: bool,
    hover: Option<editor_documentation::Widget>,
    requests: usize,
}

impl editor_documentation::Provider for Documentation {
    fn available(&self, _: &EditorStore, _: ViewId, kind: Kind) -> bool {
        self.available && kind == Kind::Hover
    }
    fn version(&self, _: &EditorStore, _: ViewId) -> String {
        String::new()
    }
    fn triggers(&self, _: &EditorStore, _: ViewId) -> SignatureTriggers {
        SignatureTriggers::default()
    }
    fn word(&self, _: &EditorStore, _: ViewId, _: usize) -> Option<Range<usize>> {
        None
    }
    fn request(
        &mut self,
        _: &EditorStore,
        _: ViewId,
        kind: Kind,
        byte: usize,
        keyboard: bool,
    ) -> Result<bool, EditorError> {
        if kind != Kind::Hover {
            return Ok(false);
        }
        self.requests += 1;
        let document = RichDocument {
            blocks: vec![Block::Paragraph(vec![Inline::Text(Span {
                text: HOVER_TEXT.into(),
                ..Default::default()
            })])],
        };
        self.hover = Some(editor_documentation::Widget {
            token: self.requests.to_string(),
            byte,
            keyboard,
            pending: false,
            content: Some(editor_documentation::Content::Hover(vec![
                editor_documentation::Part {
                    range: byte..byte,
                    documents: vec![Arc::new(document)],
                },
            ])),
        });
        Ok(true)
    }
    fn current(
        &self,
        _: &EditorStore,
        _: ViewId,
        kind: Kind,
    ) -> Option<editor_documentation::Widget> {
        self.hover.clone().filter(|_| kind == Kind::Hover)
    }
    fn close(&mut self, _: ViewId, kind: Kind) {
        if kind == Kind::Hover {
            self.hover = None;
        }
    }
    fn cycle(&mut self, _: &EditorStore, _: ViewId, _: bool) -> bool {
        false
    }
    fn open_link(&mut self, _: &Ui, _: &str) -> bool {
        false
    }
}

struct Peek {
    editor: NativeEditor,
    view: ViewId,
    widget: Option<editor_locations::Widget>,
    request_focus: bool,
    links: bool,
    link_requests: Vec<usize>,
}

impl editor_locations::Provider for Peek {
    fn definition_available(&self, _: &EditorStore, _: ViewId) -> bool {
        self.links
    }
    fn source_word(&self, _: &EditorStore, _: ViewId, byte: usize) -> Option<Range<usize>> {
        NAME_RANGE.contains(&byte).then_some(NAME_RANGE)
    }
    fn request_at(
        &mut self,
        _: &mut EditorStore,
        _: ViewId,
        byte: usize,
        mode: Mode,
    ) -> Result<bool, EditorError> {
        assert_eq!(mode, Mode::Hover);
        self.link_requests.push(byte);
        Ok(true)
    }
    fn link_preview(
        &mut self,
        _: &EditorStore,
        _: ViewId,
        _: usize,
    ) -> Option<editor_locations::LinkPreview> {
        self.links.then(|| editor_locations::LinkPreview {
            bytes: NAME_RANGE,
            text: LINK_TEXT.into(),
            code: None,
        })
    }
    fn current(&mut self, _: &EditorStore, _: ViewId) -> Option<editor_locations::Widget> {
        self.widget.clone()
    }
    fn execute(
        &mut self,
        _: &mut EditorStore,
        _: ViewId,
        command: Command,
    ) -> Result<bool, EditorError> {
        if command == Command::Close {
            self.widget = None;
        }
        Ok(true)
    }
    fn render_preview(
        &mut self,
        ui: &mut Ui,
        store: &mut EditorStore,
        _: ViewId,
        rect: Rect,
        _: bool,
        boundary: Option<JoinedBoundary>,
    ) -> Result<Vec<Id>, EditorError> {
        let mut ui = ui.new_child(UiBuilder::new().id_salt("synthetic-peek").max_rect(rect));
        let presentation = EditorPresentation::default();
        let request_focus = std::mem::take(&mut self.request_focus);
        let output = self.editor.show_request_joined(
            &mut ui,
            store,
            self.view,
            EditorRequest {
                request_focus,
                keymap: |_: &Ui, _: &Event, _: bool| false,
                route: |_: &Response| None,
                presentation: &presentation,
                tokens: |_: &EditorStore| None,
                language: None,
                decorations: &[],
                fold_commands: &[],
                fold_controls: None,
                problems: None,
                locations: None,
                documentation: None,
                documentation_commands: &[],
                completion: None,
                completion_commands: &[],
                syntax_folds: None,
            },
            EditorAdditions::new(|_, _, _, _, _| false),
            boundary,
        )?;
        Ok(output.map_or_else(Vec::new, |output| vec![output.response.id]))
    }
    fn preview_document(&self, store: &EditorStore, _: &Target) -> Option<DocumentId> {
        store.views().get(self.view).map(|view| view.document)
    }
    fn file_label(&self, _: &Target) -> String {
        TARGET_PATH.into()
    }
    fn word_start(&self, _: &EditorStore, _: DocumentId, byte: usize) -> usize {
        byte
    }
}

struct Fixture {
    context: Context,
    store: EditorStore,
    source: ViewId,
    editor: NativeEditor,
    rename: Rename,
    code_actions: CodeActions,
    completion: Completion,
    documentation: Documentation,
    documentation_commands: Vec<DocumentationCommand>,
    peek: Peek,
    time: f64,
    focus_source: bool,
}

struct Shown {
    focus_ids: Vec<Id>,
    body: Id,
    geometry: EditorGeometry,
    completion: editor_completion::Geometry,
    documentation: editor_documentation::Geometry,
}

struct Drawn {
    passes: Vec<Option<Shown>>,
    output: egui::FullOutput,
}

fn open(store: &mut EditorStore, path: &str, text: &str) -> ViewId {
    let document = store
        .open_file(
            path.into(),
            OpenedFile {
                path: path.into(),
                content: text.into(),
                language_id: "plaintext".into(),
                byte_size: u32::try_from(text.len()).unwrap(),
                line_count: u32::try_from(text.lines().count()).unwrap(),
                tier: FileSizeTier::Normal,
                read_only: false,
                encoding_lossy: false,
                modified_ms: 0.0,
                editor_config: EditorConfigOptions::default(),
            },
        )
        .unwrap();
    store
        .attach_view(
            ViewKey {
                window: "synthetic-popups".into(),
                pane: PaneId::new(),
                tab: TabId::new(),
            },
            document,
        )
        .unwrap()
}

impl Fixture {
    fn new() -> Self {
        let mut store = EditorStore::new(EditorLimits {
            max_documents: STORE_LIMIT,
            max_views: STORE_LIMIT,
            max_undo_groups: STORE_LIMIT,
            max_document_bytes: BYTE_LIMIT,
        })
        .unwrap();
        let source = open(&mut store, SOURCE_PATH, SOURCE_TEXT);
        let target = open(&mut store, TARGET_PATH, TARGET_TEXT);
        let context = Context::default();
        context.enable_accesskit();
        let mut fixture = Self {
            context,
            store,
            source,
            editor: NativeEditor {
                appearance: appearance(),
            },
            rename: Rename::default(),
            code_actions: CodeActions::default(),
            completion: Completion::default(),
            documentation: Documentation::default(),
            documentation_commands: Vec::new(),
            peek: Peek {
                editor: NativeEditor {
                    appearance: appearance(),
                },
                view: target,
                widget: None,
                request_focus: false,
                links: false,
                link_requests: Vec::new(),
            },
            time: 0.0,
            focus_source: true,
        };
        fixture.settle();
        fixture
    }

    fn frame(&mut self, events: Vec<Event>) -> Drawn {
        self.time += FRAME_STEP;
        let mut presentation = EditorPresentation::default();
        presentation.options.location_colors = Some(LOCATION_COLORS);
        presentation.options.documentation_colors = Some(MARKUP_COLORS);
        presentation.options.completion_colors = Some(editor_completion::Colors {
            background: Color32::DARK_GRAY,
            foreground: Color32::WHITE,
            border: Color32::GRAY,
            selected_background: Color32::BLUE,
            hover_background: Color32::DARK_BLUE,
            selected_foreground: Color32::WHITE,
            selected_icon: Color32::LIGHT_BLUE,
            highlight: Color32::YELLOW,
            selected_highlight: Color32::YELLOW,
            resize: Color32::LIGHT_BLUE,
            focus: Color32::LIGHT_BLUE,
            documentation: MARKUP_COLORS,
            preview: editor_completion::PreviewColors::for_dark_mode(true),
        });
        let request_focus = std::mem::take(&mut self.focus_source);
        let documentation_commands = std::mem::take(&mut self.documentation_commands);
        let Self {
            context,
            store,
            source,
            editor,
            rename,
            code_actions,
            completion,
            documentation,
            peek,
            time,
            ..
        } = self;
        let mut passes = Vec::new();
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
                time: Some(*time),
                events,
                ..Default::default()
            },
            |ui| {
                let shown = editor
                    .show_request_bounded(
                        ui,
                        store,
                        *source,
                        EditorRequest {
                            request_focus,
                            keymap: |_: &Ui, _: &Event, _: bool| false,
                            route: |_: &Response| None,
                            presentation: &presentation,
                            tokens: |_: &EditorStore| None,
                            language: None,
                            decorations: &[],
                            fold_commands: &[],
                            fold_controls: None,
                            problems: None,
                            locations: Some(&mut *peek as &mut dyn editor_locations::Provider),
                            documentation: Some(
                                &mut *documentation as &mut dyn editor_documentation::Provider,
                            ),
                            documentation_commands: &documentation_commands,
                            completion: Some(
                                &mut *completion as &mut dyn editor_completion::Provider,
                            ),
                            completion_commands: &[],
                            syntax_folds: None,
                        },
                        EditorAdditions {
                            rename: Some((&mut *rename, RENAME_COLORS)),
                            code_actions: Some((&mut *code_actions, ACTION_COLORS)),
                            ..EditorAdditions::new(|_, _, _, _, _| false)
                        },
                        EditorBoundary {
                            instance: instance(),
                            colors: COLORS,
                            text: &|key: &str| key.to_owned(),
                        },
                    )
                    .unwrap();
                passes.push(shown.map(|output| {
                    assert!(output.errors.is_empty(), "{:?}", output.errors);
                    Shown {
                        focus_ids: output.focus_ids,
                        body: output.response.id,
                        geometry: output.geometry,
                        completion: output.completion_geometry,
                        documentation: output.documentation_geometry,
                    }
                }));
            },
        );
        output.textures_delta.clear();
        if is_fallback_shown(context, (Region::EditorArea, instance())) {
            rename.session = None;
            code_actions.session = None;
            completion.edit = None;
            completion.widget = None;
            completion.inline = false;
            documentation.hover = None;
            peek.widget = None;
        }
        Drawn { passes, output }
    }

    fn settle(&mut self) -> Drawn {
        (0..SETTLE_FRAMES)
            .map(|_| self.frame(Vec::new()))
            .last()
            .unwrap()
    }

    fn document(&self, view: ViewId) -> DocumentId {
        self.store.views().get(view).unwrap().document
    }

    fn revision(&self, view: ViewId) -> u64 {
        self.store
            .documents()
            .snapshot(self.document(view))
            .unwrap()
            .revision
    }

    fn text(&self, view: ViewId) -> String {
        self.store
            .documents()
            .snapshot(self.document(view))
            .unwrap()
            .rope
            .to_string()
    }

    fn panic_and_retry(&mut self, point: &'static str, events: Vec<Event>) -> Drawn {
        let revision = self.revision(self.source);
        inject_paint_panic_at(&self.context, Region::EditorArea, instance(), point);
        let drawn = self.frame(events);
        assert!(!drawn.passes.is_empty());
        assert!(
            drawn.passes.last().unwrap().is_none(),
            "fallback this frame"
        );
        assert!(is_fallback_shown(
            &self.context,
            (Region::EditorArea, instance())
        ));
        assert_eq!(self.revision(self.source), revision);
        assert_eq!(self.text(self.source), SOURCE_TEXT);
        let drawn = self.frame(Vec::new());
        assert!(drawn.passes.iter().all(Option::is_none));
        assert!(texts(&drawn.output).iter().any(|text| text == LABEL_KEY));
        let retry = retry_button(&drawn.output);
        self.frame(click(retry.center()));
        let drawn = self.frame(Vec::new());
        assert!(
            drawn.passes.iter().all(Option::is_some),
            "retry mounts the editor"
        );
        let document = self.document(self.source);
        assert!(!self.store.undo(document).unwrap(), "no undo entry");
        drawn
    }
}

fn key(key: Key, modifiers: Modifiers) -> Vec<Event> {
    [true, false]
        .map(|pressed| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        })
        .into()
}

fn click(position: Pos2) -> Vec<Event> {
    std::iter::once(Event::PointerMoved(position))
        .chain([true, false].map(|pressed| Event::PointerButton {
            pos: position,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        }))
        .collect()
}

fn texts(output: &egui::FullOutput) -> Vec<String> {
    output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
            _ => None,
        })
        .collect()
}

fn retry_button(output: &egui::FullOutput) -> Rect {
    let update = output.platform_output.accesskit_update.as_ref().unwrap();
    update
        .nodes
        .iter()
        .find_map(|(_, node)| {
            (node.label() == Some(RETRY_KEY)).then(|| {
                node.bounds().map(|bounds| {
                    Rect::from_min_max(
                        pos2(bounds.x0 as f32, bounds.y0 as f32),
                        pos2(bounds.x1 as f32, bounds.y1 as f32),
                    )
                })
            })?
        })
        .expect("retry is a button")
}

fn shown(drawn: &Drawn) -> &Shown {
    drawn.passes.last().unwrap().as_ref().expect("editor shown")
}

fn shown_focus_ids(drawn: &Drawn) -> &[Id] {
    &shown(drawn).focus_ids
}

fn text_rect(output: &egui::FullOutput, text: &str) -> Rect {
    output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(shape) if shape.galley.text() == text => {
                Some(shape.galley.rect.translate(shape.pos.to_vec2()))
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("{text} was not painted: {:?}", texts(output)))
}

fn peek_widget() -> editor_locations::Widget {
    let targets = [0, 1].map(|line| {
        let range = LspRange::new(Position::new(line, 0), Position::new(line, 1));
        Target {
            uri: "file:///synthetic/target.txt".parse().unwrap(),
            range,
            selection: range,
            origin: None,
        }
    });
    editor_locations::Widget {
        token: "synthetic-peek".into(),
        position: 0,
        title: "References".into(),
        model: Arc::new(Locations::new(targets.to_vec())),
        selected: Some(0),
        focus: None,
    }
}

#[test]
fn 이름_바꾸기_입력_그리기_panic은_경계를_fallback으로_바꾸고_그_pass의_수락을_버리며_재시도_뒤_입력이_없다()
 {
    let mut fixture = Fixture::new();
    fixture.rename.session = Some(editor_rename::Session {
        token: TOKEN,
        range: NAME_RANGE,
        name: "method".into(),
        selection: 0.."method".len(),
        columns: "method".len(),
    });
    assert!(!shown_focus_ids(&fixture.settle()).is_empty());

    let drawn =
        fixture.panic_and_retry(editor_rename::PAINT_POINT, key(Key::Enter, Modifiers::NONE));
    assert!(fixture.rename.accepted.is_empty());
    assert_eq!(fixture.rename.cancelled, 0);
    assert!(shown_focus_ids(&drawn).is_empty());
}

#[test]
fn 코드_동작_메뉴_그리기_panic은_경계를_fallback으로_바꾸고_그_pass의_선택을_버리며_재시도_뒤_메뉴가_없다()
 {
    let mut fixture = Fixture::new();
    fixture.code_actions.session = Some(editor_code_actions::Session {
        token: TOKEN,
        anchor: NAME_RANGE.start,
        menu_anchor: None,
        menu_open: true,
        include_disabled: false,
        show_headers: false,
        actions: ["first fix", "second fix"]
            .map(|title| editor_code_actions::Action {
                title: title.into(),
                kind: Some("quickfix".into()),
                preferred: false,
                disabled: None,
            })
            .into(),
        bulb: None,
        labels: editor_code_actions::Labels::default(),
    });
    assert!(!shown_focus_ids(&fixture.settle()).is_empty());

    let drawn = fixture.panic_and_retry(
        editor_code_actions::PAINT_POINT,
        key(Key::Enter, Modifiers::NONE),
    );
    assert!(fixture.code_actions.selected.is_empty());
    assert_eq!(fixture.code_actions.closed, 0);
    assert!(shown_focus_ids(&drawn).is_empty());
}

#[test]
fn ai_편집_그리기_panic은_경계를_fallback으로_바꾸고_그_pass의_수락_편집을_버리며_재시도_뒤_위젯이_없다()
 {
    let mut fixture = Fixture::new();
    fixture.completion.edit = Some(editor_ai_edit::Session {
        token: TOKEN,
        focus: TOKEN,
        range: NAME_RANGE,
        language: "plaintext".into(),
        instruction: "rename".into(),
        is_loading: false,
        preview: Some(Arc::from(AI_PREVIEW)),
    });
    assert!(!shown_focus_ids(&fixture.settle()).is_empty());
    fixture.completion.effects.clear();

    let drawn = fixture.panic_and_retry(
        editor_ai_edit::PAINT_POINT,
        key(Key::Enter, Modifiers::COMMAND),
    );
    assert!(
        fixture.completion.effects.is_empty(),
        "{:?}",
        fixture.completion.effects
    );
    assert!(shown_focus_ids(&drawn).is_empty());
}

#[test]
fn peek_그리기_panic은_경계를_fallback으로_바꾸고_재시도_뒤_peek가_없다() {
    let mut fixture = Fixture::new();
    fixture.peek.widget = Some(peek_widget());
    assert!(!shown_focus_ids(&fixture.settle()).is_empty());

    let drawn = fixture.panic_and_retry(editor_locations::PAINT_POINT, Vec::new());
    assert!(shown_focus_ids(&drawn).is_empty());
    assert_eq!(fixture.text(fixture.peek.view), TARGET_TEXT);
}

#[test]
fn peek_내장_편집기의_입력은_경계_밖에서_끝나고_그리기_panic은_바깥_편집기_경계를_fallback으로_바꾼다()
 {
    let mut fixture = Fixture::new();
    fixture.peek.widget = Some(peek_widget());
    fixture.settle();
    fixture.peek.request_focus = true;
    fixture.settle();
    let target = fixture.revision(fixture.peek.view);

    let drawn = fixture.panic_and_retry(NESTED_PAINT_POINT, vec![Event::Text(TYPED.into())]);
    assert_eq!(
        fixture.text(fixture.peek.view),
        format!("{TYPED}{TARGET_TEXT}"),
        "the preview editor's input stage edit stays"
    );
    assert!(fixture.revision(fixture.peek.view) > target);
    assert!(shown_focus_ids(&drawn).is_empty());
}

#[test]
fn 완성_목록_그리기_panic은_경계를_fallback으로_바꾸고_그_pass의_클릭_수락을_버리며_재시도_뒤_목록이_없다()
 {
    let mut fixture = Fixture::new();
    fixture.completion.open(&fixture.store, fixture.source);
    let drawn = fixture.settle();
    assert!(shown(&drawn).completion.list.is_some());
    let (_, row) = *shown(&drawn)
        .completion
        .rows
        .first()
        .expect("listed candidate");

    let drawn = fixture.panic_and_retry(editor_completion::PAINT_POINT, click(row.center()));
    assert!(fixture.completion.accepted.is_empty());
    assert!(shown(&drawn).completion.list.is_none());
    assert!(shown_focus_ids(&drawn).is_empty());

    fixture.focus_source = true;
    fixture.completion.open(&fixture.store, fixture.source);
    let drawn = fixture.settle();
    let (candidate, row) = *shown(&drawn)
        .completion
        .rows
        .first()
        .expect("listed candidate");
    fixture.frame(click(row.center()));
    assert_eq!(
        fixture.completion.accepted,
        [(TOKEN.to_string(), candidate)],
        "the same click without a panic accepts"
    );
    assert_eq!(
        fixture.text(fixture.source),
        format!("{ACCEPTED}{SOURCE_TEXT}")
    );
}

#[test]
fn hover_그리기_panic은_경계를_fallback으로_바꾸고_재시도_뒤_hover가_없다() {
    let mut fixture = Fixture::new();
    fixture.documentation.available = true;
    fixture.documentation_commands = vec![DocumentationCommand::ShowHover];
    fixture.frame(Vec::new());
    let drawn = fixture.frame(Vec::new());
    assert!(shown(&drawn).documentation.hover.is_some());
    assert!(texts(&drawn.output).iter().any(|text| text == HOVER_TEXT));
    let requests = fixture.documentation.requests;

    let drawn = fixture.panic_and_retry(editor_documentation::PAINT_POINT, Vec::new());
    assert!(fixture.documentation.hover.is_none());
    assert!(shown(&drawn).documentation.hover.is_none());
    assert!(!texts(&drawn.output).iter().any(|text| text == HOVER_TEXT));
    assert_eq!(fixture.documentation.requests, requests);
}

#[test]
fn 정의_링크_그리기_panic은_경계를_fallback으로_바꾸고_그_hover_요청은_입력처럼_남는다() {
    let mut fixture = Fixture::new();
    fixture.peek.links = true;
    let drawn = fixture.settle();
    let word = shown(&drawn)
        .geometry
        .caret_rect(NAME_RANGE.start + 1)
        .expect("visible name")
        .center();
    fixture.frame(vec![Event::PointerMoved(word)]);
    let hold = |modifiers| {
        vec![
            Event::ModifiersChanged(modifiers),
            Event::PointerMoved(word),
        ]
    };

    fixture.panic_and_retry(editor_locations::LINK_PAINT_POINT, hold(LINK_MODIFIERS));
    assert_eq!(
        fixture.peek.link_requests.len(),
        1,
        "the modifier hover is input settled before the widgets paint"
    );
    assert!(NAME_RANGE.contains(&fixture.peek.link_requests[0]));
    fixture.frame(hold(Modifiers::NONE));
    assert_eq!(fixture.peek.link_requests.len(), 1);
}

#[test]
fn inline_suggest_toolbar_그리기_panic은_경계를_fallback으로_바꾸고_그_pass의_명령을_버리며_재시도_뒤_toolbar가_없다()
 {
    let mut fixture = Fixture::new();
    editor_inline_suggest_toolbar::toggle_always_shown(&fixture.context);
    fixture.completion.inline = true;
    let drawn = fixture.settle();
    assert!(editor_inline_suggest_toolbar::inspect(&fixture.context, shown(&drawn).body).is_some());
    let accept = text_rect(&drawn.output, editor_inline_suggest_toolbar::ACCEPT).center();

    let drawn = fixture.panic_and_retry(editor_inline_suggest_toolbar::PAINT_POINT, click(accept));
    assert!(fixture.completion.inline_commands.is_empty());
    assert!(editor_inline_suggest_toolbar::inspect(&fixture.context, shown(&drawn).body).is_none());

    fixture.completion.inline = true;
    let drawn = fixture.settle();
    let accept = text_rect(&drawn.output, editor_inline_suggest_toolbar::ACCEPT).center();
    fixture.frame(click(accept));
    assert_eq!(
        fixture.completion.inline_commands,
        [CompletionCommand::CommitInline],
        "the same click without a panic runs the command"
    );
}

#[test]
fn 편집기_본문의_스크롤바_조각_panic은_경계를_fallback으로_바꾸고_재시도로_본문을_다시_그린다() {
    let mut fixture = Fixture::new();
    assert!(fixture.settle().passes.iter().all(Option::is_some));

    let drawn = fixture.panic_and_retry(SCROLLBAR_PAINT_POINT, Vec::new());
    assert!(texts(&drawn.output).iter().all(|text| text != LABEL_KEY));
}
