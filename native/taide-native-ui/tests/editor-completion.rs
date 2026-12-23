#![cfg(all(feature = "native-host", feature = "inspection"))]

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use egui::{
    Color32, Context, Event, FontId, Id, Key, Modifiers, RawInput, Rect, Ui, Vec2, pos2, vec2,
};
use serde_json::json;
use taide_model::ids::{PaneId, TabId};
use taide_native_editor::completion::{Candidate, Command, PreparationOptions};
use taide_native_editor::completion_model::Model;
use taide_native_editor::document::{DocumentId, Edit, EditorError, UndoGroup};
use taide_native_editor::documentation::{Block, Inline, RichDocument, Span};
use taide_native_editor::indent::IndentOptions;
use taide_native_editor::lsp::{LspRange, Position};
use taide_native_editor::snippet_syntax::ParseLimits;
use taide_native_editor::store::{EditorLimits, EditorStore, Transaction};
use taide_native_editor::view::{ScrollPosition, Selection, SelectionSet, ViewId, ViewKey};
use taide_native_ui::editor_completion::{Colors, Geometry, Provider, Trigger, Widget};
use taide_native_ui::editor_markup;
use taide_native_ui::editor_surface::{
    EditorAppearance, EditorPresentation, EditorRequest, NativeEditor,
};

const SCREEN: Vec2 = vec2(800.0, 600.0);
const FONT_SIZE: f32 = 14.0;
const LINE_HEIGHT: f32 = 20.0;
const BYTE_LIMIT: usize = 4096;
const NESTING_LIMIT: usize = 32;
const MARKER_LIMIT: usize = 128;
const VIEW_CAPACITY: usize = 2;
const TAB_SIZE: u32 = 4;
const LARGE_LIST: usize = 5000;
const PREVIEW_OPACITY: f32 = 0.7;
const RESIZE_DISTANCE: f32 = 100.0;
const FRAME_STEP: f64 = 0.1;
const TOP_PADDING: f32 = 450.0;
const MINIMUM_SUGGEST_ROWS: f32 = 4.3;
const SMALL_RESIZE_DISTANCE: f32 = 6.0;
const DETAILS_RESIZE_DISTANCE: f32 = 50.0;
const HORIZONTAL_SCREEN_MARGIN: f32 = 14.0;
const SWATCH_SIZE_EM: f32 = 0.7;
const SWATCH_LEFT_EM: f32 = 0.3;
const SWATCH_ROOM_LEFT: f32 = 2.0;
const SWATCH_BORDER_EM: f32 = 0.1;
const GEOMETRY_EPSILON: f32 = 0.01;
const FORMATTING_DETAILS_TIMES: [f64; 4] = [0.3, 0.4, 0.5, 0.6];
const ROW_HOVER: Color32 = Color32::from_rgb(40, 50, 60);
const DETAILS_FOCUS: Color32 = Color32::from_rgb(90, 80, 200);
const EDIT_FONT_SIZE: f32 = 23.0;
const EDIT_LINE_HEIGHT: f32 = 32.0;
const EDIT_SCROLL: f32 = 12.0;
const EDIT_SOURCE_LINES: usize = 40;
const EDIT_PREVIEW: &str = "generated\nsecond";
const EDIT_REMOVED: Color32 = Color32::from_rgb(140, 20, 30);
const EDIT_PRIMARY: Color32 = Color32::from_rgb(20, 80, 160);
const EDIT_PLACEHOLDER: Color32 = Color32::from_rgb(120, 130, 140);
const EDIT_CANCEL: &str = "\u{d7}";
const EDIT_TOLERANCE: f32 = 0.51;
const INLINE_SUGGESTION_COUNT: usize = 1;
const INLINE_GHOST: &str = "obar baz\nqux";
const TOOLBAR_SHOW_DELAY: f64 = 0.3;
const GHOST_HOVER_OFFSET: f32 = 4.0;
const ROW_LEFT_INSET: f32 = 4.0;

fn limits() -> ParseLimits {
    ParseLimits {
        max_bytes: BYTE_LIMIT,
        max_nesting: NESTING_LIMIT,
        max_markers: MARKER_LIMIT,
    }
}

struct Completions {
    widget: Option<Widget>,
    labels: Vec<String>,
    preselected: Vec<String>,
    swatch: Option<Color32>,
    requests: Vec<Trigger>,
    accepted: Vec<(String, String, bool)>,
    pending: bool,
    automatic: bool,
    allow_accept: bool,
    deprecated: bool,
    preview_text: Option<String>,
    preview_calls: usize,
    preview_tokens: Option<Arc<taide_native_editor::line_tokens::PreviewTokens>>,
    embedded: bool,
    has_documentation: bool,
    detail: Option<String>,
    edit: Option<taide_native_ui::editor_ai_edit::Session>,
    edit_submissions: Vec<String>,
    edit_closes: usize,
    inline: Option<String>,
    inline_commands: Vec<Command>,
}

impl Default for Completions {
    fn default() -> Self {
        Self {
            widget: None,
            labels: vec!["foo".into(), "format".into(), "forEach".into()],
            preselected: Vec::new(),
            swatch: None,
            requests: Vec::new(),
            accepted: Vec::new(),
            pending: false,
            automatic: true,
            allow_accept: true,
            deprecated: false,
            preview_text: None,
            preview_calls: 0,
            preview_tokens: None,
            embedded: false,
            has_documentation: true,
            detail: Some("function\r\ndetail".into()),
            edit: None,
            edit_submissions: Vec::new(),
            edit_closes: 0,
            inline: None,
            inline_commands: Vec::new(),
        }
    }
}

impl Completions {
    fn build(&mut self, store: &EditorStore, view: ViewId) {
        let current = store.views().get(view).unwrap();
        let document = store.documents().snapshot(current.document).unwrap();
        let byte = current.selection.selections[current.selection.primary].head;
        let leading = document.rope.byte_slice(..byte).to_string();
        let position = Position::new(0, leading.encode_utf16().count().try_into().unwrap());
        let range = LspRange::new(Position::new(0, 0), position);
        let candidates = self
            .labels
            .iter()
            .filter_map(|label| {
                Candidate::new(
                    &document,
                    position,
                    range,
                    serde_json::from_value(
                        json!({ "label": label, "insertText": self.preview_text.as_ref().unwrap_or(label), "kind": if self.swatch.is_some() { 16 } else { 3 }, "detail": self.detail, "preselect": self.preselected.contains(label), "tags": if self.deprecated { Some(vec![1]) } else { None } }),
                    )
                    .unwrap(),
                )
            })
            .collect();
        let model = Rc::new(RefCell::new(Model::new(&document, candidates).unwrap()));
        let token = self.requests.len().to_string();
        self.widget = Some(Widget {
            token,
            byte,
            automatic: self.requests.last() != Some(&Trigger::Manual),
            pending: self.pending,
            model: (!self.pending).then_some(model),
            leading,
            delta: 0,
        });
    }
}

impl editor_markup::Provider for Completions {
    fn open_link(&mut self, _: &Ui, _: &str) -> bool {
        true
    }
}

impl Provider for Completions {
    fn inline_preview(
        &mut self,
        store: &EditorStore,
        view: ViewId,
    ) -> Vec<taide_native_editor::completion_preview::GhostText> {
        let Some(text) = self.inline.clone() else {
            return Vec::new();
        };
        let current = store.views().get(view).unwrap();
        let byte = current.selection.selections[current.selection.primary].head;
        vec![taide_native_editor::completion_preview::GhostText {
            line: 0,
            parts: vec![taide_native_editor::completion_preview::Part {
                byte,
                text,
                is_preview: false,
            }],
        }]
    }
    fn inline_command(
        &mut self,
        _: &mut EditorStore,
        _: ViewId,
        command: Command,
    ) -> Result<bool, EditorError> {
        self.inline_commands.push(command);
        Ok(true)
    }
    fn inline_suggestion_count(&self, _: ViewId) -> Option<usize> {
        self.inline.as_ref().map(|_| INLINE_SUGGESTION_COUNT)
    }
    fn inline_event(
        &mut self,
        store: &mut EditorStore,
        view: ViewId,
        event: &Event,
    ) -> Result<bool, EditorError> {
        if !matches!(event, Event::Key { key: Key::Tab, pressed: true, modifiers, .. } if modifiers.is_none())
        {
            return Ok(false);
        }
        let Some(text) = self.inline.take() else {
            return Ok(false);
        };
        let source = store.views().get(view).unwrap().clone();
        let revision = store.documents().snapshot(source.document)?.revision;
        let head = source.selection.selections[source.selection.primary].head;
        store.apply_separate(
            source.document,
            Transaction {
                revision,
                edits: vec![Edit {
                    bytes: head..head,
                    text,
                }],
                group: UndoGroup(revision),
                origin: Some(view),
                selection_after: None,
            },
        )?;
        Ok(true)
    }
    fn inline_edit(
        &mut self,
        _: &EditorStore,
        _: ViewId,
    ) -> Option<taide_native_ui::editor_ai_edit::Session> {
        self.edit.clone()
    }
    fn set_inline_edit_instruction(&mut self, _: ViewId, instruction: String) {
        if let Some(edit) = self.edit.as_mut() {
            edit.instruction = instruction;
        }
    }
    fn submit_inline_edit(&mut self, _: &EditorStore, _: ViewId) {
        let edit = self.edit.as_mut().unwrap();
        self.edit_submissions.push(edit.instruction.clone());
        edit.is_loading = true;
    }
    fn accept_inline_edit(
        &mut self,
        store: &mut EditorStore,
        view: ViewId,
    ) -> Result<bool, EditorError> {
        let edit = self.edit.take().unwrap();
        let document = store.views().get(view).unwrap().document;
        let revision = store.documents().snapshot(document).unwrap().revision;
        store.apply_separate(
            document,
            Transaction {
                revision,
                edits: vec![Edit {
                    bytes: edit.range,
                    text: edit.preview.unwrap().to_string(),
                }],
                group: UndoGroup(revision),
                origin: Some(view),
                selection_after: None,
            },
        )?;
        Ok(true)
    }
    fn close_inline_edit(&mut self, _: ViewId) {
        self.edit = None;
        self.edit_closes += 1;
    }
    fn inline_edit_colors(&self) -> Option<taide_native_ui::editor_ai_edit::Colors> {
        Some(taide_native_ui::editor_ai_edit::Colors {
            background: Color32::DARK_GRAY,
            foreground: Color32::WHITE,
            border: Color32::GRAY,
            removed: EDIT_REMOVED,
            placeholder: EDIT_PLACEHOLDER,
            primary: EDIT_PRIMARY,
            primary_foreground: Color32::WHITE,
        })
    }
    fn swatch(&mut self, _: &EditorStore, _: ViewId, _: &str, _: usize) -> Option<Color32> {
        self.swatch
    }
    fn is_embedded(&self, _: ViewId) -> bool {
        self.embedded
    }
    fn preview_tokens(
        &self,
        _view: ViewId,
        _line: usize,
    ) -> Option<Arc<taide_native_editor::line_tokens::PreviewTokens>> {
        self.preview_tokens.clone()
    }
    fn available(&self, _: &EditorStore, _: ViewId) -> bool {
        true
    }
    fn request(
        &mut self,
        store: &EditorStore,
        view: ViewId,
        trigger: Trigger,
    ) -> Result<bool, EditorError> {
        self.requests.push(trigger);
        self.build(store, view);
        Ok(true)
    }
    fn current(&self, _: &EditorStore, _: ViewId) -> Option<Widget> {
        self.widget.clone()
    }
    fn preview(
        &mut self,
        store: &EditorStore,
        view: ViewId,
        token: &str,
        candidate: usize,
        alternate: bool,
    ) -> Vec<taide_native_editor::completion_preview::GhostText> {
        self.preview_calls += 1;
        let widget = self.widget.as_ref().unwrap();
        assert_eq!(widget.token, token);
        let model = widget.model.as_ref().unwrap().borrow();
        let candidate = model.candidate(candidate).unwrap();
        let source = store.views().get(view).unwrap();
        let snapshot = store.documents().snapshot(source.document).unwrap();
        let primary = source.selection.selections[source.selection.primary].head;
        let range = if alternate {
            candidate.replace.clone()
        } else {
            candidate.insert.clone()
        };
        taide_native_editor::completion_preview::compute(
            &snapshot,
            range,
            candidate.text(),
            primary,
            taide_native_editor::completion_preview::Options {
                mode: taide_native_editor::completion_preview::Mode::SubwordSmart,
                preview_suffix_utf16: 0,
            },
        )
        .unwrap()
        .into_iter()
        .collect()
    }
    fn close(&mut self, _: ViewId) {
        self.widget = None;
    }
    fn triggers(&self, _: &EditorStore, _: ViewId) -> Vec<String> {
        vec![".".into()]
    }
    fn should_auto_trigger(&self, _: &EditorStore, _: ViewId) -> bool {
        self.automatic
    }
    fn after_event(
        &mut self,
        store: &EditorStore,
        view: ViewId,
        _: &Event,
    ) -> Result<(), EditorError> {
        let should_rebuild = self.widget.as_ref().is_some_and(|widget| {
            let source = store.views().get(view).unwrap();
            let document = store.documents().snapshot(source.document).unwrap();
            source.selection.selections[source.selection.primary].head != widget.byte
                || widget.model.as_ref().is_some_and(|model| {
                    model
                        .borrow()
                        .candidate(0)
                        .is_some_and(|candidate| candidate.revision != document.revision)
                })
        });
        if should_rebuild {
            self.build(store, view);
        }
        Ok(())
    }
    fn accept(
        &mut self,
        store: &mut EditorStore,
        view: ViewId,
        token: &str,
        index: usize,
        alternate: bool,
    ) -> Result<bool, EditorError> {
        if !self.allow_accept {
            return Ok(false);
        }
        let widget = self.widget.as_ref().ok_or(EditorError::NotFound)?;
        if widget.token != token {
            return Err(EditorError::StaleRevision);
        }
        let model = widget.model.as_ref().ok_or(EditorError::NotFound)?.borrow();
        let candidate = model.candidate(index).ok_or(EditorError::NotFound)?;
        let owner = store.views().get(view).unwrap().clone();
        let document = store.documents().snapshot(owner.document)?;
        let prepared = candidate.prepare(
            &document,
            &owner.selection,
            PreparationOptions {
                alternate,
                indent: IndentOptions {
                    tab_size: TAB_SIZE,
                    insert_spaces: true,
                },
                limits: limits(),
            },
            |_, _| None,
            |_, _| Ok(None),
            |_, _, _| Ok(String::new()),
        )?;
        self.accepted.push((
            document.rope.to_string(),
            candidate.item.label.clone(),
            alternate,
        ));
        taide_native_editor::snippet_insertion::insert(
            store,
            &owner,
            document.revision,
            prepared,
            limits(),
        )?;
        Ok(true)
    }
    fn documentation(
        &mut self,
        _: &EditorStore,
        _: ViewId,
        _: &str,
        index: usize,
    ) -> Option<Arc<RichDocument>> {
        if !self.has_documentation {
            return None;
        }
        Some(Arc::new(RichDocument {
            blocks: vec![Block::Paragraph(vec![Inline::Text(Span {
                text: format!("documentation for {}", self.labels[index]),
                ..Default::default()
            })])],
        }))
    }
    fn detail(&self, _: &EditorStore, _: ViewId, _: &str, _: usize) -> Option<String> {
        self.detail
            .as_ref()
            .map(|detail| detail.replace("\r\n", "\n"))
    }
}

fn collect_rectangles(shape: &egui::Shape, rectangles: &mut Vec<egui::epaint::RectShape>) {
    match shape {
        egui::Shape::Rect(rectangle) => rectangles.push(rectangle.clone()),
        egui::Shape::Vec(shapes) => shapes
            .iter()
            .for_each(|shape| collect_rectangles(shape, rectangles)),
        _ => {}
    }
}

struct Fixture {
    context: Context,
    store: EditorStore,
    document: DocumentId,
    view: ViewId,
    editor: NativeEditor,
    completion: Completions,
    body: Option<Id>,
    geometry: Geometry,
    painted: Vec<String>,
    intercepted: Option<Key>,
    other: String,
    other_id: Option<Id>,
    jobs: Vec<Arc<egui::text::LayoutJob>>,
    rectangles: Vec<egui::epaint::RectShape>,
    preview: bool,
    editor_geometry: Option<taide_native_ui::editor_geometry::EditorGeometry>,
    preview_colors: taide_native_ui::editor_completion::PreviewColors,
    top_padding: f32,
    screen: Vec2,
    pane: Option<Rect>,
    formatting_inputs: Vec<taide_native_ui::editor_formatting_input::Input>,
    shapes: Vec<egui::epaint::ClippedShape>,
    color_decorations: Option<taide_native_ui::editor_color_decorators::ColorDecorations>,
    cursor: egui::CursorIcon,
}

impl Fixture {
    fn new() -> Self {
        let context = Context::default();
        context.set_os(egui::os::OperatingSystem::Mac);
        let mut fonts = egui::FontDefinitions::default();
        fonts.families.insert(
            egui::FontFamily::Name(taide_native_ui::font_families::EDITOR_BOLD_FAMILY.into()),
            fonts.families[&egui::FontFamily::Monospace].clone(),
        );
        context.set_fonts(fonts);
        let mut store = EditorStore::new(EditorLimits {
            max_documents: 1,
            max_views: VIEW_CAPACITY,
            max_undo_groups: 4,
            max_document_bytes: BYTE_LIMIT,
        })
        .unwrap();
        let document = store
            .open_untitled(TabId::new(), "fo", "rust".into())
            .unwrap();
        let view = store
            .attach_view(
                ViewKey {
                    window: "completion".into(),
                    pane: PaneId::new(),
                    tab: TabId::new(),
                },
                document,
            )
            .unwrap();
        store
            .set_view_state(
                view,
                SelectionSet {
                    primary: 0,
                    selections: vec![Selection { anchor: 2, head: 2 }],
                },
                ScrollPosition::default(),
                Vec::new(),
            )
            .unwrap();
        Self {
            context,
            store,
            document,
            view,
            editor: NativeEditor {
                appearance: EditorAppearance {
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
                },
            },
            completion: Completions::default(),
            body: None,
            geometry: Geometry::default(),
            painted: Vec::new(),
            intercepted: None,
            other: String::new(),
            other_id: None,
            jobs: Vec::new(),
            rectangles: Vec::new(),
            preview: false,
            preview_colors: taide_native_ui::editor_completion::PreviewColors::for_dark_mode(true),
            editor_geometry: None,
            top_padding: 0.0,
            screen: SCREEN,
            pane: None,
            formatting_inputs: Vec::new(),
            shapes: Vec::new(),
            color_decorations: None,
            cursor: egui::CursorIcon::Default,
        }
    }

    fn text(&self) -> String {
        self.store
            .documents()
            .snapshot(self.document)
            .unwrap()
            .rope
            .to_string()
    }

    fn selected_label(&self) -> Option<String> {
        let widget = self.completion.widget.as_ref()?;
        let model = widget.model.as_ref()?.borrow();
        Some(model.candidate(self.geometry.selected?)?.item.label.clone())
    }

    fn frame(&mut self, time: f64, events: Vec<Event>, commands: &[Command]) -> bool {
        let mut presentation = EditorPresentation::default();
        let markup = editor_markup::Colors {
            background: Color32::DARK_GRAY,
            foreground: Color32::WHITE,
            border: Color32::GRAY,
            highlight: Color32::YELLOW,
            link: Color32::LIGHT_BLUE,
            code_background: Color32::BLACK,
            shadow: Color32::BLACK,
        };
        presentation.options.suggest_preview = self.preview;
        presentation.options.color_decorations = self.color_decorations.clone();
        presentation.options.completion_colors = Some(Colors {
            background: Color32::DARK_GRAY,
            foreground: Color32::WHITE,
            border: Color32::GRAY,
            selected_background: Color32::BLUE,
            hover_background: ROW_HOVER,
            selected_foreground: Color32::WHITE,
            selected_icon: Color32::LIGHT_BLUE,
            highlight: Color32::YELLOW,
            selected_highlight: Color32::YELLOW,
            resize: Color32::LIGHT_BLUE,
            focus: DETAILS_FOCUS,
            documentation: markup,
            preview: self.preview_colors,
        });
        let mut rendered = None;
        let mut output = self.context.run_ui(RawInput { screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), self.screen)), time: Some(time), events, ..Default::default() }, |ui| {
            self.other_id = Some(ui.text_edit_singleline(&mut self.other).id);
            ui.add_space(self.top_padding);
            let mut pane = self.pane.map(|rect| ui.new_child(egui::UiBuilder::new().max_rect(rect)));
            let ui = pane.as_mut().unwrap_or(ui);
            rendered = Some(self.editor.show_request(ui, &mut self.store, self.view, EditorRequest { request_focus: self.body.is_none(), keymap: |_: &Ui, event: &Event, _: bool| matches!(event, Event::Key { key, pressed: true, .. } if Some(*key) == self.intercepted), route: |response: &egui::Response| response.ctx.keyboard_input_route(response.id), presentation: &presentation, tokens: |_: &EditorStore| None, language: None, decorations: &[], fold_commands: &[], fold_controls: None, problems: None, locations: None, documentation: None, documentation_commands: &[], completion: Some(&mut self.completion), completion_commands: commands, syntax_folds: None }).unwrap());
        });
        self.shapes = output.shapes.clone();
        self.cursor = output.platform_output.cursor_icon;
        self.rectangles.clear();
        for shape in &output.shapes {
            collect_rectangles(&shape.shape, &mut self.rectangles);
        }
        self.jobs = output
            .shapes
            .iter()
            .filter_map(|shape| {
                if let egui::Shape::Text(text) = &shape.shape {
                    Some(text.galley.job.clone())
                } else {
                    None
                }
            })
            .collect();
        self.painted = output
            .shapes
            .iter()
            .filter_map(|shape| {
                if let egui::Shape::Text(text) = &shape.shape {
                    Some(text.galley.job.text.clone())
                } else {
                    None
                }
            })
            .collect();
        output.textures_delta.clear();
        let rendered = rendered.unwrap();
        assert!(rendered.errors.is_empty(), "{:?}", rendered.errors);
        self.body = Some(rendered.response.id);
        self.editor_geometry = Some(rendered.geometry.clone());
        self.geometry = rendered.completion_geometry;
        self.formatting_inputs = rendered.formatting_inputs;
        rendered.changed
    }

    fn open(&mut self) {
        self.frame(0.0, Vec::new(), &[]);
        self.frame(0.1, vec![key(Key::Space, Modifiers::CTRL)], &[]);
        self.frame(0.2, Vec::new(), &[]);
    }

    fn hover(&mut self, time: f64, position: egui::Pos2) -> egui::CursorIcon {
        self.frame(time, vec![Event::PointerMoved(position)], &[]);
        self.frame(time + FRAME_STEP, Vec::new(), &[]);
        self.cursor
    }

    fn drag(&mut self, time: f64, start: egui::Pos2, delta: Vec2) {
        self.frame(
            time,
            vec![
                Event::PointerMoved(start),
                Event::PointerButton {
                    pos: start,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: Modifiers::NONE,
                },
            ],
            &[],
        );
        let end = start + delta;
        self.frame(time + FRAME_STEP, vec![Event::PointerMoved(end)], &[]);
        self.frame(
            time + FRAME_STEP * 2.0,
            vec![Event::PointerButton {
                pos: end,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            }],
            &[],
        );
        self.frame(time + FRAME_STEP * 3.0, Vec::new(), &[]);
    }
}

#[test]
fn 색_후보는_원본_크기의_검정_테두리와_반투명_견본으로_일반_아이콘을_대체한다() {
    let mut fixture = Fixture::new();
    let color = Color32::from_rgba_unmultiplied(255, 0, 0, 128);
    fixture.completion.swatch = Some(color);
    fixture.open();
    fixture.frame(0.3, Vec::new(), &[]);
    let content = fixture
        .rectangles
        .iter()
        .find(|shape| shape.fill == color)
        .expect("visible color swatch after popup animation");
    let outer = content.rect.expand(FONT_SIZE * SWATCH_BORDER_EM);
    assert!((outer.width() - FONT_SIZE * SWATCH_SIZE_EM).abs() < GEOMETRY_EPSILON);
    assert!((outer.height() - FONT_SIZE * SWATCH_SIZE_EM).abs() < GEOMETRY_EPSILON);
    let row = fixture.geometry.rows[0].1;
    assert_near(
        outer.left(),
        row.left() + SWATCH_ROOM_LEFT + FONT_SIZE * SWATCH_LEFT_EM,
    );
    let label = text_rect(&painted_text(&fixture, |text| text == "foo"));
    assert_near(
        label.left(),
        row.left() + SWATCH_ROOM_LEFT * 2.0 + LINE_HEIGHT,
    );
    assert!(fixture.rectangles.iter().any(|shape| {
        shape.fill == Color32::TRANSPARENT
            && shape.stroke.color == Color32::BLACK
            && (shape.stroke.width - FONT_SIZE * SWATCH_BORDER_EM).abs() < GEOMETRY_EPSILON
            && shape.rect.min.distance(outer.min) < GEOMETRY_EPSILON
            && shape.rect.max.distance(outer.max) < GEOMETRY_EPSILON
    }));
    assert!(!fixture.painted.iter().any(|text| text == "\u{eb5c}"));
    assert_eq!(fixture.selected_label().as_deref(), Some("foo"));
    fixture.completion.swatch = None;
    fixture.frame(0.4, Vec::new(), &[]);
    assert!(!fixture.rectangles.iter().any(|shape| shape.fill == color));
    assert!(fixture.painted.iter().any(|text| text == "\u{eb5c}"));
    assert_eq!(fixture.selected_label().as_deref(), Some("foo"));
}

#[test]
fn 동일_요청의_모델_교체는_이전_인덱스의_다른_후보를_유지하지_않고_우선_후보를_재선택한다() {
    let mut fixture = Fixture::new();
    fixture.open();
    fixture.frame(0.3, Vec::new(), &[Command::Next]);
    fixture.completion.labels = vec!["foAlpha".into(), "foBeta".into(), "foGamma".into()];
    fixture.completion.preselected = vec!["foGamma".into()];
    fixture.completion.build(&fixture.store, fixture.view);
    fixture.frame(0.4, Vec::new(), &[]);
    assert_eq!(fixture.selected_label().as_deref(), Some("foGamma"));
}

#[test]
fn suggest_최고_점수의_첫_preselect만_선택하고_더_낮은_점수는_우선하지_않는다() {
    let mut fixture = Fixture::new();
    fixture.completion.preselected = vec!["format".into()];
    fixture.open();
    assert_eq!(fixture.selected_label().as_deref(), Some("format"));
    fixture.frame(0.3, vec![key(Key::Enter, Modifiers::NONE)], &[]);
    assert_eq!(fixture.text(), "format");

    let mut fixture = Fixture::new();
    fixture.completion.labels = vec!["fo".into(), "foo".into()];
    fixture.completion.preselected = vec!["foo".into()];
    fixture.open();
    assert_eq!(fixture.selected_label().as_deref(), Some("fo"));
}

#[test]
fn suggest_재입력은_first로_재선택하고_방향키와_새_요청의_선택을_구분한다() {
    let mut fixture = Fixture::new();
    fixture.completion.preselected = vec!["format".into(), "forEach".into()];
    fixture.open();
    assert_eq!(fixture.selected_label().as_deref(), Some("forEach"));
    fixture.frame(0.3, vec![key(Key::ArrowDown, Modifiers::NONE)], &[]);
    assert_eq!(fixture.selected_label().as_deref(), Some("format"));
    fixture.frame(0.4, Vec::new(), &[]);
    assert_eq!(fixture.selected_label().as_deref(), Some("format"));
    fixture.frame(0.5, vec![key(Key::Escape, Modifiers::NONE)], &[]);
    fixture.completion.preselected.clear();
    fixture.frame(0.6, vec![key(Key::Space, Modifiers::CTRL)], &[]);
    fixture.frame(0.7, Vec::new(), &[]);
    assert_eq!(fixture.selected_label().as_deref(), Some("foo"));
    fixture.frame(0.8, Vec::new(), &[Command::Next, Command::Next]);
    assert_eq!(fixture.selected_label().as_deref(), Some("format"));
    fixture.frame(0.9, vec![Event::Text("r".into())], &[]);
    fixture.frame(1.0, Vec::new(), &[]);
    assert_eq!(fixture.selected_label().as_deref(), Some("forEach"));
}

#[test]
fn 가상_preview줄만_보이는_geometry는_모델_scroll_anchor를_만들지_않는다() {
    let mut fixture = Fixture::new();
    fixture.preview = true;
    fixture.completion.preview_text = Some("foo(\nargument\n)".into());
    fixture.open();
    fixture.frame(0.3, Vec::new(), &[]);
    let mut geometry = fixture.editor_geometry.as_ref().unwrap().clone();
    assert!(geometry.scroll_anchor().is_some());
    geometry.rect.min.y += LINE_HEIGHT;
    let anchor = geometry.scroll_anchor();
    assert!(
        anchor.is_none(),
        "virtual preview row cannot represent a model row: {anchor:?}"
    );
    assert_eq!(fixture.text(), "fo");
}

#[test]
fn suggest_preview는_설정에_따라_실제_본문과_추가줄을_표시하고_취소하면_문서를_보존하며_회수한다() {
    let mut fixture = Fixture::new();
    fixture.completion.preview_text = Some("foo(\n\targument\n)".into());
    fixture.open();
    assert_eq!(fixture.completion.preview_calls, 0);
    assert!(!fixture.painted.iter().any(|text| text == "foo("));
    fixture.preview = true;
    fixture.frame(0.3, Vec::new(), &[]);
    assert!(fixture.painted.iter().any(|text| text == "foo("));
    assert!(fixture.painted.iter().any(|text| text == "    argument"));
    assert!(fixture.painted.iter().any(|text| text == ")"));
    assert_eq!(fixture.text(), "fo");
    let caret = fixture
        .editor_geometry
        .as_ref()
        .unwrap()
        .caret_rect(2)
        .unwrap();
    fixture.frame(0.4, vec![key(Key::Escape, Modifiers::NONE)], &[]);
    assert_eq!(fixture.text(), "fo");
    assert!(
        !fixture
            .painted
            .iter()
            .any(|text| text == "foo(" || text == "    argument")
    );
    assert_eq!(
        fixture
            .editor_geometry
            .as_ref()
            .unwrap()
            .caret_rect(2)
            .unwrap(),
        caret
    );
}

#[test]
fn suggest_preview는_가상줄_토큰과_테마를_주입문자에만_적용하고_짧은후보의_전경색을_보존한다() {
    use taide_native_editor::line_tokens::{
        LineTokens, PreviewTokens, TokenStyle, TokenStyleTable,
    };
    let mut fixture = Fixture::new();
    fixture.preview = true;
    fixture.preview_colors.background = Some(Color32::GREEN);
    fixture.preview_colors.border = Some(Color32::YELLOW);
    fixture.completion.preview_text = Some("foo(\nargument\n)".into());
    let style = |color: Color32| TokenStyle {
        foreground: color.to_srgba_unmultiplied(),
        is_italic: false,
        is_bold: false,
        is_underlined: false,
        is_struck_through: false,
        kind: taide_native_editor::syntax::TokenKind::Other,
    };
    let mut lines = LineTokens::new(3);
    for line in 0..3 {
        lines.set_line(line, vec![0, line as u32], false);
    }
    fixture.completion.preview_tokens = Some(Arc::new(PreviewTokens {
        lines,
        styles: TokenStyleTable::new(
            style(Color32::WHITE),
            vec![
                style(Color32::RED),
                style(Color32::BLUE),
                style(Color32::YELLOW),
            ],
        ),
    }));
    fixture.open();
    let first = fixture.jobs.iter().find(|job| job.text == "foo(").unwrap();
    assert_eq!(
        first.sections[0].format.color,
        fixture.editor.appearance.foreground
    );
    assert_eq!(first.sections[0].format.background, Color32::TRANSPARENT);
    assert!(first.sections.iter().any(|section| section.format.color
        == Color32::RED.gamma_multiply(PREVIEW_OPACITY)
        && section.format.background == Color32::GREEN.gamma_multiply(PREVIEW_OPACITY)
        && section.format.italics));
    let additional = fixture
        .jobs
        .iter()
        .find(|job| job.text == "argument")
        .unwrap();
    assert!(
        additional
            .sections
            .iter()
            .all(
                |section| section.format.color == Color32::BLUE.gamma_multiply(PREVIEW_OPACITY)
                    && section.format.italics
            )
    );
    fixture.completion.preview_text = Some("foo".into());
    fixture.completion.build(&fixture.store, fixture.view);
    fixture.frame(0.3, Vec::new(), &[]);
    let short = fixture.jobs.iter().find(|job| job.text == "foo").unwrap();
    assert!(
        short
            .sections
            .iter()
            .any(|section| section.format.color == fixture.preview_colors.foreground)
    );
    assert!(
        !short
            .sections
            .iter()
            .any(|section| section.format.color == Color32::RED.gamma_multiply(PREVIEW_OPACITY))
    );
    assert_eq!(fixture.text(), "fo");
}

#[test]
fn suggest_preview의_숨긴접미사는_추가줄로_옮겨지고_다음_문서줄은_그_아래에_표시된다() {
    let mut fixture = Fixture::new();
    fixture
        .store
        .apply(
            fixture.document,
            taide_native_editor::store::Transaction {
                revision: 0,
                group: taide_native_editor::document::UndoGroup(0),
                origin: None,
                selection_after: None,
                edits: vec![taide_native_editor::document::Edit {
                    bytes: 2..2,
                    text: " tail\nnext".into(),
                }],
            },
        )
        .unwrap();
    fixture
        .store
        .set_view_state(
            fixture.view,
            SelectionSet {
                primary: 0,
                selections: vec![Selection { anchor: 2, head: 2 }],
            },
            ScrollPosition::default(),
            Vec::new(),
        )
        .unwrap();
    fixture.preview = true;
    fixture.completion.preview_text = Some("foo(\n\targument\n)".into());
    fixture.open();
    assert!(fixture.painted.iter().any(|text| text == "foo("));
    assert!(fixture.painted.iter().any(|text| text == ") tail"));
    assert!(fixture.painted.iter().any(|text| text == "next"));
    assert!(!fixture.painted.iter().any(|text| text == "foo( tail"));
    let geometry = fixture.editor_geometry.as_ref().unwrap();
    let head = geometry.caret_rect(2).unwrap();
    let next = geometry.caret_rect(8).unwrap();
    assert_eq!(next.top() - head.top(), LINE_HEIGHT * 3.0);
    assert_eq!(fixture.text(), "fo tail\nnext");
    fixture.frame(0.3, Vec::new(), &[Command::Accept { alternate: false }]);
    assert_eq!(fixture.text(), "foo(\n    argument\n) tail\nnext");
}

fn key(key: Key, modifiers: Modifiers) -> Event {
    Event::Key {
        key,
        physical_key: Some(key),
        pressed: true,
        repeat: false,
        modifiers,
    }
}

#[test]
fn manual_completion_navigation_keeps_document_and_original_dimensions() {
    let mut fixture = Fixture::new();
    fixture.open();
    assert_eq!(fixture.completion.requests, [Trigger::Manual]);
    let rect = fixture.geometry.list.unwrap();
    assert!((rect.width() - 430.0).abs() < 1.0);
    assert_eq!(fixture.text(), "fo");
    let before = fixture.geometry.selected;
    fixture.frame(0.3, vec![key(Key::ArrowDown, Modifiers::NONE)], &[]);
    assert_ne!(fixture.geometry.selected, before);
    assert_eq!(fixture.text(), "fo");
    assert_eq!(
        fixture
            .store
            .views()
            .get(fixture.view)
            .unwrap()
            .selection
            .selections[0]
            .head,
        2
    );
    fixture.frame(0.4, vec![key(Key::Enter, Modifiers::SHIFT)], &[]);
    assert_eq!(fixture.completion.accepted.len(), 1);
    assert!(fixture.completion.accepted[0].2);
    assert_eq!(fixture.text(), fixture.completion.accepted[0].1);
    fixture.store.undo(fixture.document).unwrap();
    assert_eq!(fixture.text(), "fo");
}

#[test]
fn completion_오른쪽_크기조절은_문서와_본문포커스를_보존하고_재개해도_폭을_유지한다() {
    let mut fixture = Fixture::new();
    fixture.open();
    let initial = fixture.geometry.list.unwrap();
    let start = initial.right_center();
    fixture.frame(
        0.3,
        vec![
            Event::PointerMoved(start),
            Event::PointerButton {
                pos: start,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ],
        &[],
    );
    let end = start + vec2(RESIZE_DISTANCE, 0.0);
    fixture.frame(0.4, vec![Event::PointerMoved(end)], &[]);
    fixture.frame(
        0.5,
        vec![Event::PointerButton {
            pos: end,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
        &[],
    );
    fixture.frame(0.6, Vec::new(), &[]);
    assert!(
        (fixture.geometry.list.unwrap().width() - initial.width() - RESIZE_DISTANCE).abs() < 1.0
    );
    assert_eq!(fixture.text(), "fo");
    assert!(fixture.completion.accepted.is_empty());
    assert_eq!(
        fixture.context.memory(|memory| memory.focused()),
        fixture.body
    );
    fixture.frame(0.7, vec![key(Key::Escape, Modifiers::NONE)], &[]);
    fixture.frame(0.8, Vec::new(), &[Command::Trigger]);
    fixture.frame(0.9, Vec::new(), &[]);
    assert!(
        (fixture.geometry.list.unwrap().width() - initial.width() - RESIZE_DISTANCE).abs() < 1.0
    );
}

#[test]
fn completion_세로크기를_줄이면_페이지키는_현재_보이는_행부터_이동한다() {
    let mut fixture = Fixture::new();
    fixture.completion.labels = (0..LARGE_LIST)
        .map(|index| format!("foo{index:04}"))
        .collect();
    fixture.open();
    let initial = fixture.geometry.list.unwrap();
    fixture.drag(0.3, initial.center_bottom(), vec2(0.0, -RESIZE_DISTANCE));
    assert!(
        (fixture.geometry.list.unwrap().height() - initial.height() + RESIZE_DISTANCE).abs() < 1.0
    );
    fixture.frame(0.7, vec![key(Key::PageDown, Modifiers::NONE)], &[]);
    assert_eq!(fixture.geometry.selected, Some(6));
    fixture.frame(0.8, vec![key(Key::PageDown, Modifiers::NONE)], &[]);
    assert_eq!(fixture.geometry.selected, Some(13));
    fixture.frame(0.9, vec![key(Key::PageUp, Modifiers::NONE)], &[]);
    assert_eq!(fixture.geometry.selected, Some(7));
    fixture.frame(1.0, vec![key(Key::PageUp, Modifiers::NONE)], &[]);
    assert_eq!(fixture.geometry.selected, Some(0));
    assert_eq!(fixture.text(), "fo");
    assert_eq!(
        fixture.context.memory(|memory| memory.focused()),
        fixture.body
    );
}

#[test]
fn completion_위쪽_크기조절과_화면상한은_커서쪽_테두리를_보존한다() {
    let mut fixture = Fixture::new();
    fixture.top_padding = TOP_PADDING;
    fixture.completion.labels = (0..LARGE_LIST)
        .map(|index| format!("foo{index:04}"))
        .collect();
    fixture.open();
    let initial = fixture.geometry.list.unwrap();
    let caret = fixture
        .editor_geometry
        .as_ref()
        .unwrap()
        .caret_rect(2)
        .unwrap();
    assert!((initial.bottom() - caret.top()).abs() < 1.0);
    fixture.drag(0.3, initial.center_top(), vec2(0.0, -RESIZE_DISTANCE));
    let resized = fixture.geometry.list.unwrap();
    assert!(
        (resized.height() - initial.height() - RESIZE_DISTANCE).abs() < 1.0,
        "initial={initial:?}, resized={resized:?}, caret={caret:?}"
    );
    assert!((resized.bottom() - caret.top()).abs() < 1.0);
    fixture.drag(
        0.7,
        resized.left_top() + vec2(resized.width() / 2.0, 0.0),
        vec2(0.0, -SCREEN.y),
    );
    let clamped = fixture.geometry.list.unwrap();
    assert!(clamped.top() >= 0.0);
    assert!((clamped.bottom() - caret.top()).abs() < 1.0);
    assert_eq!(fixture.text(), "fo");
}

#[test]
fn completion_작은드래그와_축별저장_내장뷰_초기화는_원하는크기를_보존한다() {
    let mut fixture = Fixture::new();
    fixture.completion.labels = (0..LARGE_LIST)
        .map(|index| format!("foo{index:04}"))
        .collect();
    fixture.open();
    let initial = fixture.geometry.list.unwrap();
    let start = initial.right_center();
    let end = start + vec2(SMALL_RESIZE_DISTANCE, 0.0);
    fixture.frame(
        0.3,
        vec![
            Event::PointerMoved(start),
            Event::PointerButton {
                pos: start,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ],
        &[],
    );
    assert!(
        fixture.geometry.list.is_some(),
        "press: accepted={:?}, focus={:?}",
        fixture.completion.accepted,
        fixture.context.memory(|memory| memory.focused())
    );
    fixture.frame(0.4, vec![Event::PointerMoved(end)], &[]);
    assert!(
        fixture.geometry.list.is_some(),
        "move: accepted={:?}, focus={:?}",
        fixture.completion.accepted,
        fixture.context.memory(|memory| memory.focused())
    );
    fixture.frame(
        0.5,
        vec![Event::PointerButton {
            pos: end,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
        &[],
    );
    assert!(
        fixture.geometry.list.is_some(),
        "release: accepted={:?}, focus={:?}",
        fixture.completion.accepted,
        fixture.context.memory(|memory| memory.focused())
    );
    fixture.frame(0.6, Vec::new(), &[]);
    assert!((fixture.geometry.list.unwrap().width() - initial.width()).abs() < 1.0);
    fixture.drag(
        0.9,
        fixture.geometry.list.unwrap().right_center(),
        vec2(RESIZE_DISTANCE, 0.0),
    );
    fixture.frame(1.3, Vec::new(), &[Command::Hide]);
    fixture.completion.embedded = true;
    fixture.frame(1.4, Vec::new(), &[Command::Trigger]);
    fixture.frame(1.5, Vec::new(), &[]);
    assert!((fixture.geometry.list.unwrap().width() - initial.width()).abs() < 1.0);
    fixture.drag(
        1.6,
        fixture.geometry.list.unwrap().right_center(),
        vec2(-RESIZE_DISTANCE, 0.0),
    );
    fixture.frame(2.0, Vec::new(), &[Command::Hide]);
    fixture.frame(2.1, Vec::new(), &[Command::ResetSize]);
    fixture.frame(2.2, Vec::new(), &[Command::Trigger]);
    fixture.frame(2.3, Vec::new(), &[]);
    assert!((fixture.geometry.list.unwrap().width() - initial.width()).abs() < 1.0);
    fixture.frame(2.4, Vec::new(), &[Command::Hide]);
    fixture.completion.embedded = false;
    fixture.frame(2.5, Vec::new(), &[Command::Trigger]);
    fixture.frame(2.6, Vec::new(), &[]);
    assert!(
        (fixture.geometry.list.unwrap().width() - initial.width() - RESIZE_DISTANCE).abs() < 1.0
    );
    fixture.frame(2.7, Vec::new(), &[Command::ResetSize]);
    fixture.frame(2.8, Vec::new(), &[]);
    assert!((fixture.geometry.list.unwrap().width() - initial.width()).abs() < 1.0);
}

#[test]
fn completion_후보필터는_저장한높이를_보존하고_닫을때_최소높이를_회복한다() {
    let mut fixture = Fixture::new();
    fixture.completion.labels = (0..LARGE_LIST)
        .map(|index| format!("foo{index:04}"))
        .collect();
    fixture.open();
    let initial = fixture.geometry.list.unwrap();
    fixture.drag(0.3, initial.center_bottom(), vec2(0.0, -RESIZE_DISTANCE));
    let wanted = fixture.geometry.list.unwrap().height();
    fixture.frame(0.7, Vec::new(), &[Command::Hide]);
    let labels = fixture.completion.labels.clone();
    fixture.completion.labels = vec!["foo".into()];
    fixture.frame(0.8, Vec::new(), &[Command::Trigger]);
    fixture.frame(0.9, Vec::new(), &[]);
    assert!(fixture.geometry.list.unwrap().height() < wanted);
    fixture.frame(1.0, Vec::new(), &[Command::Hide]);
    fixture.completion.labels = labels;
    fixture.frame(1.1, Vec::new(), &[Command::Trigger]);
    fixture.frame(1.2, Vec::new(), &[]);
    assert!(
        (fixture.geometry.list.unwrap().height() - wanted).abs() < 1.0,
        "wanted={wanted}, restored={:?}",
        fixture.geometry.list
    );
    fixture.drag(
        1.3,
        fixture.geometry.list.unwrap().center_bottom(),
        vec2(0.0, -SCREEN.y),
    );
    assert!(fixture.geometry.list.unwrap().height() < LINE_HEIGHT * MINIMUM_SUGGEST_ROWS);
    fixture.frame(1.7, Vec::new(), &[Command::Hide]);
    fixture.frame(1.8, Vec::new(), &[Command::Trigger]);
    fixture.frame(1.9, Vec::new(), &[]);
    assert!(
        (fixture.geometry.list.unwrap().height() - (LINE_HEIGHT * MINIMUM_SUGGEST_ROWS).ceil())
            .abs()
            < 1.0
    );
}

#[test]
fn completion_상세창은_타입만_있는_후보도_열고_크기와_포커스를_보존한다() {
    let mut fixture = Fixture::new();
    fixture.completion.has_documentation = false;
    fixture.open();
    fixture.frame(0.3, Vec::new(), &[Command::ToggleDetails]);
    fixture.frame(0.4, Vec::new(), &[]);
    let initial = fixture.geometry.details.expect("type-only details");
    assert!(
        fixture
            .painted
            .iter()
            .any(|text| text.contains("function\ndetail"))
    );
    fixture.drag(
        0.5,
        initial.left_center(),
        vec2(-DETAILS_RESIZE_DISTANCE, 0.0),
    );
    let resized = fixture.geometry.details.unwrap();
    let expected =
        (initial.width() + DETAILS_RESIZE_DISTANCE).min(initial.right() - HORIZONTAL_SCREEN_MARGIN);
    assert!(
        (resized.width() - expected).abs() < 1.0,
        "initial={initial:?}, resized={resized:?}"
    );
    assert!((resized.right() - initial.right()).abs() < 1.0);
    assert_eq!(
        fixture.context.memory(|memory| memory.focused()),
        fixture.body
    );
    assert_eq!(fixture.text(), "fo");
    fixture.frame(0.9, Vec::new(), &[Command::Next]);
    fixture.frame(1.0, Vec::new(), &[]);
    assert!((fixture.geometry.details.unwrap().width() - resized.width()).abs() < 1.0);
    fixture.frame(1.1, Vec::new(), &[Command::ToggleDetails]);
    assert!(fixture.geometry.details.is_none());
    fixture.frame(1.2, Vec::new(), &[Command::ToggleDetails]);
    fixture.frame(1.3, Vec::new(), &[]);
    assert!((fixture.geometry.details.unwrap().width() - resized.width()).abs() < 1.0);
}

#[test]
fn completion_위쪽_상세창은_북쪽테두리로_늘리고_닫기버튼은_후보와_본문을_보존한다() {
    let mut fixture = Fixture::new();
    fixture.top_padding = TOP_PADDING;
    fixture.completion.labels = (0..LARGE_LIST)
        .map(|index| format!("foo{index:04}"))
        .collect();
    fixture.open();
    fixture.frame(0.3, Vec::new(), &[Command::ToggleDetails]);
    fixture.frame(0.4, Vec::new(), &[]);
    let initial = fixture.geometry.details.unwrap();
    assert!(initial.bottom() <= fixture.geometry.list.unwrap().top() + 1.0);
    fixture.drag(
        0.5,
        initial.center_top(),
        vec2(0.0, -DETAILS_RESIZE_DISTANCE),
    );
    let resized = fixture.geometry.details.unwrap();
    assert!(
        (resized.height() - initial.height() - DETAILS_RESIZE_DISTANCE).abs() < 1.0,
        "initial={initial:?}, resized={resized:?}"
    );
    assert!((resized.bottom() - initial.bottom()).abs() < 1.0);
    let close = fixture.geometry.details_close.unwrap().center();
    fixture.frame(
        0.9,
        vec![
            Event::PointerMoved(close),
            Event::PointerButton {
                pos: close,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ],
        &[],
    );
    fixture.frame(
        1.0,
        vec![Event::PointerButton {
            pos: close,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
        &[],
    );
    fixture.frame(1.1, Vec::new(), &[]);
    assert!(fixture.geometry.details.is_none());
    assert!(fixture.geometry.list.is_some());
    assert_eq!(
        fixture.context.memory(|memory| memory.focused()),
        fixture.body
    );
    assert_eq!(fixture.text(), "fo");
    assert!(fixture.completion.accepted.is_empty());
}

#[test]
fn completion_모서리크기조절은_화면에_제한되고_테두리두번클릭은_내용폭으로_초기화한다() {
    let mut fixture = Fixture::new();
    fixture.completion.labels = (0..LARGE_LIST)
        .map(|index| format!("foo{index:04}"))
        .collect();
    fixture.open();
    let initial = fixture.geometry.list.unwrap();
    fixture.drag(0.3, initial.right_bottom(), SCREEN);
    let expanded = fixture.geometry.list.unwrap();
    assert!(expanded.right() <= SCREEN.x);
    assert!(expanded.bottom() <= SCREEN.y);
    assert!(expanded.width() > initial.width());
    assert!(expanded.height() > initial.height());
    let right = expanded.right_center();
    for (time, pressed) in [(0.9, true), (1.0, false), (1.1, true), (1.2, false)] {
        fixture.frame(
            time,
            vec![
                Event::PointerMoved(right),
                Event::PointerButton {
                    pos: right,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ],
            &[],
        );
    }
    fixture.frame(1.3, Vec::new(), &[]);
    let reset = fixture.geometry.list.unwrap();
    assert!(reset.width() < initial.width());
    assert!((reset.height() - expanded.height()).abs() < 1.0);
    assert_eq!(fixture.text(), "fo");
    assert_eq!(
        fixture.context.memory(|memory| memory.focused()),
        fixture.body
    );
}

#[test]
fn completion_accept_runs_after_prior_text_in_same_frame() {
    let mut fixture = Fixture::new();
    fixture.open();
    let changed = fixture.frame(
        0.3,
        vec![Event::Text("r".into()), key(Key::Tab, Modifiers::NONE)],
        &[],
    );
    assert!(changed);
    assert_eq!(fixture.completion.accepted[0].0, "for");
    assert!(fixture.text().starts_with("for"));
    assert!(fixture.geometry.list.is_none());
    fixture.frame(0.4, vec![Event::Text("!".into())], &[]);
    assert!(fixture.text().ends_with('!'));
}

#[test]
fn quick_completion_waits_ten_ms_and_trigger_character_is_immediate() {
    let mut fixture = Fixture::new();
    fixture.frame(0.0, Vec::new(), &[]);
    fixture.frame(0.1, vec![Event::Text("o".into())], &[]);
    fixture.frame(0.109, Vec::new(), &[]);
    assert!(fixture.completion.requests.is_empty());
    fixture.frame(0.111, Vec::new(), &[]);
    assert_eq!(fixture.completion.requests, [Trigger::Automatic]);
    fixture.frame(0.2, vec![Event::Text(".".into())], &[]);
    assert_eq!(
        fixture.completion.requests.last(),
        Some(&Trigger::Character(".".into()))
    );
}

#[test]
fn manual_loading_and_empty_state_follow_original_delay() {
    let mut fixture = Fixture::new();
    fixture.completion.pending = true;
    fixture.frame(0.0, Vec::new(), &[]);
    fixture.frame(0.1, vec![key(Key::Space, Modifiers::CTRL)], &[]);
    fixture.frame(0.149, Vec::new(), &[]);
    assert!(fixture.geometry.list.is_none());
    fixture.frame(0.151, Vec::new(), &[]);
    fixture.frame(0.16, Vec::new(), &[]);
    assert!(fixture.painted.iter().any(|text| text == "Loading..."));
    fixture.completion.pending = false;
    fixture.completion.labels.clear();
    fixture.completion.build(&fixture.store, fixture.view);
    fixture.frame(0.2, Vec::new(), &[]);
    assert!(fixture.painted.iter().any(|text| text == "No suggestions."));
    fixture.frame(
        0.3,
        vec![key(Key::Escape, Modifiers::SHIFT), Event::Text("!".into())],
        &[],
    );
    assert_eq!(fixture.text(), "fo!");
}

const TAB_INLINE_TEXT: &str = "_inline";

#[derive(Clone, Copy, Debug, PartialEq)]
enum SuggestState {
    Hidden,
    HiddenBeforeLoadingDelay,
    Loading,
    Empty,
    Open,
}

#[derive(Debug, PartialEq)]
enum TabResult {
    AcceptInline,
    AcceptSuggestion,
    DefaultTab,
}

fn tab_result(state: SuggestState, has_inline: bool) -> TabResult {
    let mut fixture = Fixture::new();
    fixture.completion.inline = has_inline.then(|| TAB_INLINE_TEXT.to_string());
    fixture.completion.pending = matches!(
        state,
        SuggestState::HiddenBeforeLoadingDelay | SuggestState::Loading
    );
    if state == SuggestState::Empty {
        fixture.completion.labels.clear();
    }
    fixture.frame(0.0, Vec::new(), &[]);
    if state != SuggestState::Hidden {
        fixture.frame(0.1, vec![key(Key::Space, Modifiers::CTRL)], &[]);
    }
    if state == SuggestState::HiddenBeforeLoadingDelay {
        fixture.frame(0.12, Vec::new(), &[]);
        assert!(fixture.geometry.list.is_none());
    } else if state != SuggestState::Hidden {
        fixture.frame(0.151, Vec::new(), &[]);
        fixture.frame(0.16, Vec::new(), &[]);
        let message = match state {
            SuggestState::Loading => Some("Loading..."),
            SuggestState::Empty => Some("No suggestions."),
            _ => None,
        };
        assert!(message.is_none_or(|message| fixture.painted.iter().any(|text| text == message)));
        assert!(fixture.geometry.list.is_some(), "{state:?}");
    }
    let tab_time = if state == SuggestState::HiddenBeforeLoadingDelay {
        0.13
    } else {
        0.2
    };
    fixture.frame(tab_time, vec![key(Key::Tab, Modifiers::NONE)], &[]);
    let text = fixture.text();
    if text == format!("fo{TAB_INLINE_TEXT}") {
        return TabResult::AcceptInline;
    }
    if !fixture.completion.accepted.is_empty() && !text.contains(TAB_INLINE_TEXT) {
        return TabResult::AcceptSuggestion;
    }
    let inserted = text.strip_prefix("fo").unwrap_or_default();
    assert!(
        !inserted.is_empty()
            && inserted
                .chars()
                .all(|character| character == ' ' || character == '\t'),
        "{state:?} {has_inline} {text:?}"
    );
    assert_eq!(fixture.completion.inline.is_some(), has_inline);
    TabResult::DefaultTab
}

#[test]
fn tab은_원본_suggest_위젯상태_focus항목_인라인제안_우선순위표를_따른다() {
    let table = [
        (SuggestState::Hidden, true, TabResult::AcceptInline),
        (SuggestState::Hidden, false, TabResult::DefaultTab),
        (
            SuggestState::HiddenBeforeLoadingDelay,
            true,
            TabResult::AcceptInline,
        ),
        (
            SuggestState::HiddenBeforeLoadingDelay,
            false,
            TabResult::DefaultTab,
        ),
        (SuggestState::Loading, true, TabResult::DefaultTab),
        (SuggestState::Loading, false, TabResult::DefaultTab),
        (SuggestState::Empty, true, TabResult::DefaultTab),
        (SuggestState::Empty, false, TabResult::DefaultTab),
        (SuggestState::Open, true, TabResult::AcceptSuggestion),
        (SuggestState::Open, false, TabResult::AcceptSuggestion),
    ];
    let mismatches = table
        .into_iter()
        .filter_map(|(state, has_inline, expected)| {
            let actual = tab_result(state, has_inline);
            (actual != expected).then_some((state, has_inline, expected, actual))
        })
        .collect::<Vec<_>>();
    assert!(mismatches.is_empty(), "{mismatches:?}");
}

#[test]
fn 완성_상세창이_소비한_텍스트는_포맷을_시작하지_않고_escape_뒤_본문_입력만_전달한다() {
    let [focus_time, settled_time, consumed_time, body_time] = FORMATTING_DETAILS_TIMES;
    let mut fixture = Fixture::new();
    fixture.open();
    fixture.frame(
        focus_time,
        vec![key(Key::Space, Modifiers::CTRL | Modifiers::ALT)],
        &[],
    );
    fixture.frame(settled_time, Vec::new(), &[]);
    assert_eq!(
        fixture.context.memory(|memory| memory.focused()),
        Some(fixture.body.unwrap().with("completion-details"))
    );
    fixture.frame(consumed_time, vec![Event::Text(";".into())], &[]);
    assert_eq!(fixture.text(), "fo");
    assert!(fixture.formatting_inputs.is_empty());
    fixture.frame(
        body_time,
        vec![key(Key::Escape, Modifiers::NONE), Event::Text(";".into())],
        &[],
    );
    assert_eq!(fixture.text(), "fo;");
    assert_eq!(fixture.formatting_inputs.len(), 1);
    assert!(matches!(
        fixture.formatting_inputs[0].kind,
        taide_native_ui::editor_formatting_input::Kind::Type { character: ';', position }
            if position == Position::new(0, 3)
    ));
}

#[test]
fn completion_details_focus_escape_restores_same_frame_body_text() {
    let mut fixture = Fixture::new();
    fixture.open();
    fixture.frame(
        0.3,
        vec![key(Key::Space, Modifiers::CTRL | Modifiers::ALT)],
        &[],
    );
    assert_eq!(
        fixture.context.memory(|memory| memory.focused()),
        Some(fixture.body.unwrap().with("completion-details")),
        "request pass"
    );
    fixture.frame(0.4, Vec::new(), &[]);
    assert!(fixture.geometry.details.is_some());
    assert_eq!(
        fixture.context.memory(|memory| memory.focused()),
        Some(fixture.body.unwrap().with("completion-details")),
        "response={:?}",
        fixture
            .context
            .read_response(fixture.body.unwrap().with("completion-details"))
            .map(|response| (response.sense, response.enabled(), response.rect))
    );
    let selected = fixture.geometry.selected;
    fixture.frame(0.5, vec![key(Key::ArrowDown, Modifiers::NONE)], &[]);
    assert_eq!(fixture.geometry.selected, selected);
    fixture.frame(
        0.6,
        vec![key(Key::Escape, Modifiers::NONE), Event::Text("!".into())],
        &[],
    );
    assert_eq!(
        fixture.text(),
        "fo!",
        "focused={:?} list={:?} requests={:?}",
        fixture.context.memory(|memory| memory.focused()),
        fixture.geometry.list,
        fixture.completion.requests
    );
    assert_eq!(
        fixture.context.memory(|memory| memory.focused()),
        fixture.body
    );
}

#[test]
fn completion_large_list_virtualizes_and_reveals_last_candidate() {
    let mut fixture = Fixture::new();
    fixture.completion.labels = (0..LARGE_LIST)
        .map(|index| format!("foo{index:04}"))
        .collect();
    fixture.open();
    assert!(fixture.geometry.rows.len() < LARGE_LIST);
    fixture.frame(0.3, Vec::new(), &[Command::Last]);
    fixture.frame(0.4, Vec::new(), &[]);
    assert_eq!(fixture.geometry.selected, Some(LARGE_LIST - 1));
    assert!(
        fixture
            .geometry
            .rows
            .iter()
            .any(|(index, _)| *index == LARGE_LIST - 1)
    );
    fixture.frame(0.5, Vec::new(), &[Command::Accept { alternate: false }]);
    assert_eq!(fixture.text(), format!("foo{:04}", LARGE_LIST - 1));
}

#[test]
fn completion_respects_caller_shortcuts_before_default_navigation() {
    let mut fixture = Fixture::new();
    fixture.frame(0.0, Vec::new(), &[]);
    fixture.intercepted = Some(Key::Space);
    fixture.frame(0.1, vec![key(Key::Space, Modifiers::CTRL)], &[]);
    assert!(fixture.completion.requests.is_empty());
    fixture.intercepted = None;
    fixture.frame(0.2, Vec::new(), &[Command::Trigger]);
    let selected = fixture.geometry.selected;
    fixture.intercepted = Some(Key::ArrowDown);
    fixture.frame(0.3, vec![key(Key::ArrowDown, Modifiers::NONE)], &[]);
    assert_eq!(fixture.geometry.selected, selected);
    assert_eq!(fixture.text(), "fo");
}

#[test]
fn completion_ime_keeps_preedit_and_defers_quick_request_until_commit() {
    let mut fixture = Fixture::new();
    fixture.open();
    fixture.frame(
        0.3,
        vec![Event::Ime(egui::ImeEvent::Preedit {
            text: "한".into(),
            active_range_chars: None,
        })],
        &[],
    );
    assert!(
        fixture
            .store
            .views()
            .get(fixture.view)
            .unwrap()
            .composition
            .is_some()
    );
    assert_eq!(fixture.text(), "fo");
    assert!(fixture.geometry.list.is_none());
    fixture.frame(0.4, vec![key(Key::Space, Modifiers::CTRL)], &[]);
    assert_eq!(fixture.completion.requests, [Trigger::Manual]);
    fixture.frame(
        0.5,
        vec![Event::Ime(egui::ImeEvent::Commit("한".into()))],
        &[],
    );
    assert_eq!(fixture.text(), "fo한");
    assert!(
        fixture
            .store
            .views()
            .get(fixture.view)
            .unwrap()
            .composition
            .is_none()
    );
    fixture.frame(0.511, Vec::new(), &[]);
    assert_eq!(
        fixture.completion.requests.last(),
        Some(&Trigger::Automatic)
    );
}

#[test]
fn completion_pointer_accept_preserves_body_focus_and_reports_change() {
    let mut fixture = Fixture::new();
    fixture.open();
    let position = fixture.geometry.rows[1].1.center();
    fixture.frame(
        0.3,
        vec![
            Event::PointerMoved(position),
            Event::PointerButton {
                pos: position,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ],
        &[],
    );
    let changed = fixture.frame(
        0.4,
        vec![Event::PointerButton {
            pos: position,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
        &[],
    );
    assert!(changed);
    assert_eq!(fixture.completion.accepted.len(), 1);
    fixture.frame(0.5, vec![Event::Text("!".into())], &[]);
    assert!(fixture.text().ends_with('!'));
    assert_eq!(
        fixture.context.memory(|memory| memory.focused()),
        fixture.body
    );
}

#[test]
fn completion_external_focus_cancels_without_stealing_sibling_input() {
    let mut fixture = Fixture::new();
    fixture.open();
    fixture.frame(
        0.3,
        vec![key(Key::Space, Modifiers::CTRL | Modifiers::ALT)],
        &[],
    );
    fixture.frame(0.4, Vec::new(), &[]);
    let other = fixture.other_id.unwrap();
    fixture
        .context
        .memory_mut(|memory| memory.request_focus(other));
    fixture.frame(0.5, vec![Event::Text("other".into())], &[]);
    assert_eq!(fixture.text(), "fo");
    assert_eq!(fixture.other, "other");
    assert!(fixture.geometry.list.is_none());
    assert_eq!(
        fixture.context.memory(|memory| memory.focused()),
        Some(other)
    );
}

#[test]
fn completion_label_escapes_crlf_and_preserves_unicode_highlight_and_deprecation() {
    let mut fixture = Fixture::new();
    fixture.completion.labels = vec!["fo\u{1f642}\r\nx".into()];
    fixture.open();
    let label = "fo\u{1f642}\u{23ce}x";
    let job = fixture.jobs.iter().find(|job| job.text == label).unwrap();
    assert!(
        job.sections
            .iter()
            .any(|section| section.format.color == Color32::YELLOW)
    );
    assert!(
        job.sections
            .iter()
            .any(|section| section.format.font_id.family
                == egui::FontFamily::Name(
                    taide_native_ui::font_families::EDITOR_BOLD_FAMILY.into()
                ))
    );
    assert!(fixture.painted.iter().any(|text| text == "functiondetail"));
    fixture.completion.deprecated = true;
    fixture.completion.build(&fixture.store, fixture.view);
    fixture.frame(0.3, Vec::new(), &[]);
    let job = fixture.jobs.iter().find(|job| job.text == label).unwrap();
    assert!(
        job.sections
            .iter()
            .all(|section| section.format.color != Color32::YELLOW)
    );
    assert!(
        job.sections
            .iter()
            .all(|section| section.format.strikethrough.width > 0.0)
    );
}

#[test]
fn completion_상세열림은_같은창의_본문과_peek에_공유되고_다른창에는_전파되지_않는다() {
    let mut fixture = Fixture::new();
    fixture.open();
    let first = fixture.view;
    fixture.frame(0.3, Vec::new(), &[Command::ToggleDetails]);
    assert!(fixture.geometry.details.is_some());
    fixture.frame(0.4, Vec::new(), &[Command::Hide]);
    let second = fixture
        .store
        .attach_view(
            ViewKey {
                window: "completion".into(),
                pane: PaneId::new(),
                tab: TabId::new(),
            },
            fixture.document,
        )
        .unwrap();
    fixture
        .store
        .set_view_state(
            second,
            SelectionSet {
                primary: 0,
                selections: vec![Selection { anchor: 2, head: 2 }],
            },
            ScrollPosition::default(),
            Vec::new(),
        )
        .unwrap();
    fixture.view = second;
    fixture.body = None;
    fixture.completion.embedded = true;
    fixture.frame(0.5, Vec::new(), &[]);
    fixture.frame(0.6, vec![key(Key::Space, Modifiers::CTRL)], &[]);
    fixture.frame(0.7, Vec::new(), &[]);
    assert!(fixture.geometry.details.is_some());
    fixture.frame(0.8, Vec::new(), &[Command::ToggleDetails]);
    assert!(fixture.geometry.details.is_none());
    fixture.frame(0.9, Vec::new(), &[Command::Hide]);
    fixture.view = first;
    fixture.body = None;
    fixture.completion.embedded = false;
    fixture.frame(1.0, Vec::new(), &[]);
    fixture.frame(1.1, vec![key(Key::Space, Modifiers::CTRL)], &[]);
    fixture.frame(1.2, Vec::new(), &[]);
    assert!(fixture.geometry.details.is_none());
    let mut other_window = Fixture::new();
    other_window.open();
    assert!(other_window.geometry.details.is_none());
    assert_eq!(fixture.text(), "fo");
}

#[test]
fn completion_상세열림은_없는내용과_빈내용과_같은label을_확장하거나_포커스하지_않는다() {
    for detail in [None, Some(""), Some("foo")] {
        let mut fixture = Fixture::new();
        fixture.completion.labels = vec!["foo".into()];
        fixture.completion.detail = detail.map(String::from);
        fixture.completion.has_documentation = false;
        fixture.open();
        fixture.frame(0.3, Vec::new(), &[Command::ToggleDetails]);
        assert!(fixture.geometry.details.is_none());
        fixture.frame(0.4, Vec::new(), &[Command::ToggleDetailsFocus]);
        assert!(fixture.geometry.details.is_none());
        assert_eq!(
            fixture.context.memory(|memory| memory.focused()),
            fixture.body
        );
        fixture.completion.has_documentation = true;
        fixture.frame(0.5, Vec::new(), &[]);
        assert!(fixture.geometry.details.is_none());
        fixture.frame(0.6, Vec::new(), &[Command::ToggleDetails]);
        assert!(fixture.geometry.details.is_some());
        assert_eq!(fixture.text(), "fo");
    }
}

#[test]
fn completion_마우스_상세버튼은_선택한_행에서만_보이고_후보수락_없이_본문포커스를_보존한다() {
    let mut fixture = Fixture::new();
    fixture.open();
    assert!(fixture.geometry.details_toggle.is_none());
    let selected = fixture.geometry.rows[0].1.center();
    fixture.frame(0.3, vec![Event::PointerMoved(selected)], &[]);
    let button = fixture.geometry.details_toggle.expect("Read More button");
    let other = fixture.geometry.rows[1].1.center();
    fixture.frame(0.4, vec![Event::PointerMoved(other)], &[]);
    assert!(fixture.geometry.details_toggle.is_none());
    fixture.frame(0.5, vec![Event::PointerMoved(button.center())], &[]);
    assert!(fixture.geometry.details_toggle.is_some());
    fixture.frame(
        0.6,
        vec![Event::PointerButton {
            pos: button.center(),
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        }],
        &[],
    );
    fixture.frame(
        0.7,
        vec![Event::PointerButton {
            pos: button.center(),
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
        &[],
    );
    fixture.frame(0.8, Vec::new(), &[]);
    assert!(fixture.geometry.details.is_some());
    assert!(fixture.geometry.details_toggle.is_none());
    assert!(fixture.geometry.list.is_some());
    assert_eq!(fixture.geometry.selected, Some(0));
    assert!(fixture.completion.accepted.is_empty());
    assert_eq!(
        fixture.context.memory(|memory| memory.focused()),
        fixture.body
    );
    assert_eq!(fixture.text(), "fo");
    fixture.frame(0.9, Vec::new(), &[Command::ToggleDetails]);
    fixture.completion.has_documentation = false;
    fixture.completion.detail = None;
    fixture.completion.build(&fixture.store, fixture.view);
    fixture.frame(1.0, vec![Event::PointerMoved(selected)], &[]);
    assert!(fixture.geometry.details_toggle.is_none());
}

#[test]
fn completion_목록_행과_더보기와_상세_닫기는_손가락이다() {
    let mut fixture = Fixture::new();
    fixture.open();
    let other = fixture.geometry.rows[1].1;
    assert_eq!(
        fixture.hover(0.3, other.center()),
        egui::CursorIcon::PointingHand
    );
    let selected = fixture.geometry.rows[0].1;
    assert_eq!(
        fixture.hover(0.5, selected.left_center() + vec2(ROW_LEFT_INSET, 0.0)),
        egui::CursorIcon::PointingHand
    );
    let more = fixture.geometry.details_toggle.expect("Read More button");
    assert_eq!(
        fixture.hover(0.7, more.center()),
        egui::CursorIcon::PointingHand
    );
    fixture.frame(0.9, Vec::new(), &[Command::ToggleDetails]);
    fixture.frame(1.0, Vec::new(), &[]);
    let close = fixture
        .geometry
        .details_close
        .expect("details close button");
    assert_eq!(
        fixture.hover(1.1, close.center()),
        egui::CursorIcon::PointingHand
    );
}

#[test]
fn completion_상세_본문_글자는_원본_suggest_details처럼_화살표이고_ai_inline_edit_단추는_원본_button처럼_화살표다()
 {
    let mut fixture = Fixture::new();
    fixture.open();
    fixture.frame(0.3, Vec::new(), &[Command::ToggleDetails]);
    fixture.frame(0.4, Vec::new(), &[]);
    let details = fixture.geometry.details.expect("details pane");
    let close = fixture
        .geometry
        .details_close
        .expect("details close button");
    let texts = fixture
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            egui::Shape::Text(text) => {
                let rect = egui::Rect::from_min_size(text.pos, text.galley.size());
                (details.contains_rect(rect)
                    && !close.intersects(rect)
                    && !text.galley.job.text.trim().is_empty())
                .then_some(rect)
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    assert!(!texts.is_empty(), "details text");
    let mut failures = Vec::new();
    for (index, text) in texts.iter().enumerate() {
        let cursor = fixture.hover(0.5 + index as f64, text.center());
        if cursor != egui::CursorIcon::Default {
            failures.push(format!("details text {text:?} shows {cursor:?}"));
        }
    }
    for (loading, labels) in [
        (
            false,
            ["ai.inlineEditReject", "ai.inlineEditAccept"].as_slice(),
        ),
        (true, [EDIT_CANCEL].as_slice()),
    ] {
        let mut fixture = Fixture::new();
        open_ai_edit(&mut fixture, (!loading).then_some(EDIT_PREVIEW), loading);
        for (index, label) in labels.iter().enumerate() {
            let text = fixture
                .shapes
                .iter()
                .find_map(|shape| match &shape.shape {
                    egui::Shape::Text(text) if text.galley.job.text == *label => {
                        Some(text.pos + text.galley.size() * 0.5)
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("visible AI edit button: {label}"));
            let cursor = fixture.hover(0.3 + index as f64, text);
            if cursor != egui::CursorIcon::Default {
                failures.push(format!("AI edit {label} button shows {cursor:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

fn open_ai_edit(fixture: &mut Fixture, preview: Option<&str>, loading: bool) {
    fixture.completion.edit = Some(taide_native_ui::editor_ai_edit::Session {
        token: 1,
        focus: 1,
        range: 0.."fo".len(),
        language: "rust".into(),
        instruction: String::new(),
        is_loading: loading,
        preview: preview.map(Arc::from),
    });
    for time in [0.0, FRAME_STEP, FRAME_STEP * 2.0] {
        fixture.frame(time, Vec::new(), &[]);
    }
}

fn click_ai_edit(fixture: &mut Fixture, label: &str, time: f64) -> bool {
    let text = fixture
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.job.text == label => Some(text),
            _ => None,
        })
        .unwrap_or_else(|| panic!("visible AI edit button: {label}"));
    let position = text.pos + text.galley.size() * 0.5;
    let pointer = |pressed| Event::PointerButton {
        pos: position,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    fixture.frame(
        time,
        vec![Event::PointerMoved(position), pointer(true)],
        &[],
    );
    fixture.frame(time + FRAME_STEP, vec![pointer(false)], &[])
}

struct EditWidget {
    rect: Rect,
    line: Rect,
}

fn edit_widget(fixture: &Fixture) -> EditWidget {
    let rect = fixture
        .shapes
        .iter()
        .flat_map(|clipped| match &clipped.shape {
            egui::Shape::Vec(shapes) => shapes.as_slice(),
            shape => std::slice::from_ref(shape),
        })
        .find_map(|shape| match shape {
            egui::Shape::Rect(shape)
                if shape.fill == Color32::DARK_GRAY && shape.stroke.color == Color32::GRAY =>
            {
                Some(shape.rect)
            }
            _ => None,
        })
        .expect("visible AI edit widget");
    let line = fixture
        .editor_geometry
        .as_ref()
        .unwrap()
        .caret_rect(0)
        .unwrap();
    EditWidget { rect, line }
}

fn edit_text(fixture: &Fixture, text: &str) -> (Rect, f32, Color32) {
    fixture
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(shape) if shape.galley.job.text == text => {
                let format = &shape.galley.job.sections[0].format;
                let color = if format.color == Color32::PLACEHOLDER {
                    shape.fallback_color
                } else {
                    format.color
                };
                Some((
                    shape.galley.rect.translate(shape.pos.to_vec2()),
                    format.font_id.size,
                    color,
                ))
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("{text} was not painted: {:?}", fixture.painted))
}

fn near(left: f32, right: f32) -> bool {
    (left - right).abs() <= EDIT_TOLERANCE
}

#[test]
fn ai_edit의_지시_입력은_원본처럼_칸_하나에_글자만_있고_폭은_306px이다() {
    const WIDTH: f32 = 306.0;
    const HEIGHT: f32 = 33.5;
    const TEXT_INSET: f32 = 9.0;
    const INPUT_FONT: f32 = 13.0;
    let mut fixture = Fixture::new();
    open_ai_edit(&mut fixture, None, false);
    let widget = edit_widget(&fixture).rect;
    assert!(near(widget.width(), WIDTH), "{widget:?}");
    assert!(near(widget.height(), HEIGHT), "{widget:?}");
    let boxes = fixture
        .rectangles
        .iter()
        .filter(|shape| {
            widget.shrink(1.0).contains_rect(shape.rect)
                && shape.rect.width() > TEXT_INSET
                && (shape.fill != Color32::TRANSPARENT || !shape.stroke.is_empty())
        })
        .collect::<Vec<_>>();
    assert!(boxes.is_empty(), "{boxes:?}");
    let (hint, size, color) = edit_text(&fixture, "ai.inlineEditPlaceholder");
    assert!(near(hint.left(), widget.left() + TEXT_INSET), "{hint:?}");
    assert!(near(hint.center().y, widget.center().y), "{hint:?}");
    assert_eq!((size, color), (INPUT_FONT, EDIT_PLACEHOLDER));
}

#[test]
fn ai_edit의_칸은_모든_상태에서_원본_content_widget처럼_대상_줄에_맞닿고_줄을_덮지_않는다() {
    for (name, preview, loading) in [
        ("input", None, false),
        ("loading", None, true),
        ("preview", Some(EDIT_PREVIEW), false),
    ] {
        let mut fixture = Fixture::new();
        fixture.top_padding = TOP_PADDING;
        open_ai_edit(&mut fixture, preview, loading);
        let EditWidget { rect, line } = edit_widget(&fixture);
        assert!(
            near(rect.bottom(), line.top()),
            "{name}: {rect:?} is not on top of {line:?}"
        );
        let mut fixture = Fixture::new();
        open_ai_edit(&mut fixture, preview, loading);
        let EditWidget { rect, line } = edit_widget(&fixture);
        assert!(
            near(rect.top(), line.bottom()),
            "{name}: {rect:?} is not right under {line:?}"
        );
    }
}

#[test]
fn ai_edit의_칸은_원본_content_widget처럼_편집기_왼쪽_끝을_제_폭까지만_벗어난다() {
    const PANE_LEFT: f32 = 500.0;
    const LINE_CHARS: usize = 300;
    const SCROLL: f32 = 400.0;
    let mut fixture = Fixture::new();
    fixture.pane = Some(Rect::from_min_max(
        pos2(PANE_LEFT, SCREEN.y / 2.0),
        SCREEN.to_pos2(),
    ));
    let state = fixture.store.views().get(fixture.view).unwrap().clone();
    let revision = fixture
        .store
        .documents()
        .snapshot(fixture.document)
        .unwrap()
        .revision;
    fixture
        .store
        .apply_separate(
            fixture.document,
            Transaction {
                revision,
                edits: vec![Edit {
                    bytes: 2..2,
                    text: "x".repeat(LINE_CHARS),
                }],
                group: UndoGroup(revision),
                origin: Some(fixture.view),
                selection_after: None,
            },
        )
        .unwrap();
    open_ai_edit(&mut fixture, None, false);
    fixture
        .store
        .set_view_state(
            fixture.view,
            state.selection,
            ScrollPosition { x: SCROLL, y: 0.0 },
            state.folds,
        )
        .unwrap();
    for time in [0.4, 0.5] {
        fixture.frame(time, Vec::new(), &[]);
    }
    let EditWidget { rect, line } = edit_widget(&fixture);
    assert!(line.left() < PANE_LEFT - rect.width(), "{line:?}");
    assert!(near(rect.right(), PANE_LEFT), "{rect:?}");
    assert!(near(rect.bottom(), line.top()), "{rect:?} {line:?}");
}

#[test]
fn ai_edit의_칸은_위아래_모두_모자라면_원본처럼_대상_줄_위에_그대로_둔다() {
    const LOW_SCREEN: Vec2 = vec2(800.0, 90.0);
    let mut fixture = Fixture::new();
    fixture.screen = LOW_SCREEN;
    fixture.pane = Some(Rect::from_min_max(pos2(0.0, 30.0), LOW_SCREEN.to_pos2()));
    open_ai_edit(&mut fixture, None, false);
    let EditWidget { rect, line } = edit_widget(&fixture);
    assert!(near(rect.bottom(), line.top()), "{rect:?} {line:?}");
}

#[test]
fn ai_edit의_생성중은_원본처럼_고리와_옅은_글과_오른쪽_끝의_바탕없는_취소_글자를_그린다() {
    const HEIGHT: f32 = 36.0;
    const EDGE: f32 = 9.0;
    const RING_RADIUS: f32 = 6.0;
    const RING_WIDTH: f32 = 2.0;
    const RING_SIDE: f32 = 14.0;
    const GAP: f32 = 8.0;
    const CANCEL_PADDING: f32 = 6.0;
    const SMALL_FONT: f32 = 12.0;
    let mut fixture = Fixture::new();
    open_ai_edit(&mut fixture, None, true);
    let widget = edit_widget(&fixture).rect;
    assert!(near(widget.width(), 288.0), "{widget:?}");
    assert!(near(widget.height(), HEIGHT), "{widget:?}");
    let ring = fixture
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Circle(circle) => Some(*circle),
            _ => None,
        })
        .expect("visible spinner ring");
    assert_eq!(ring.radius, RING_RADIUS);
    assert_eq!(ring.stroke.width, RING_WIDTH);
    assert_eq!(ring.stroke.color, Color32::WHITE.gamma_multiply(0.3));
    assert!(near(ring.center.x, widget.left() + EDGE + RING_SIDE / 2.0));
    assert!(near(ring.center.y, widget.center().y));
    let arc = fixture
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Path(path)
                if widget.contains_rect(egui::Rect::from_points(&path.points)) =>
            {
                Some(path.clone())
            }
            _ => None,
        })
        .expect("visible spinner arc");
    assert!(!arc.closed);
    let first = arc.points[0] - ring.center;
    let last = arc.points[arc.points.len() - 1] - ring.center;
    assert!((first.length() - RING_RADIUS).abs() < GEOMETRY_EPSILON);
    assert!(
        first.dot(last).abs() < GEOMETRY_EPSILON,
        "the arc covers one side of the ring"
    );
    let (label, size, color) = edit_text(&fixture, "ai.inlineEditGenerating");
    assert!(near(label.left(), widget.left() + EDGE + RING_SIDE + GAP));
    assert_eq!(
        (size, color),
        (SMALL_FONT, Color32::WHITE.gamma_multiply(0.8))
    );
    let (cancel, size, color) = edit_text(&fixture, EDIT_CANCEL);
    assert!(near(cancel.right(), widget.right() - EDGE - CANCEL_PADDING));
    assert_eq!(
        (size, color),
        (SMALL_FONT, Color32::WHITE.gamma_multiply(0.7))
    );
    assert!(!fixture.painted.iter().any(|text| text == "common.cancel"));
}

#[test]
fn ai_edit의_미리보기는_원본처럼_바탕없는_거절과_강조색_적용을_그리고_제안을_12px_들여쓴다() {
    const HEIGHT: f32 = 36.0;
    const EDGE: f32 = 9.0;
    const GAP: f32 = 8.0;
    const PADDING: f32 = 8.0;
    const BUTTON_HEIGHT: f32 = 22.0;
    const BUTTON_RADIUS: u8 = 4;
    const SMALL_FONT: f32 = 12.0;
    const PREVIEW_INDENT: f32 = 12.0;
    let mut fixture = Fixture::new();
    fixture.top_padding = TOP_PADDING;
    open_ai_edit(&mut fixture, Some(EDIT_PREVIEW), false);
    let widget = edit_widget(&fixture).rect;
    assert!(near(widget.width(), 288.0), "{widget:?}");
    assert!(near(widget.height(), HEIGHT), "{widget:?}");
    let accept = fixture
        .rectangles
        .iter()
        .find(|shape| shape.fill == EDIT_PRIMARY)
        .unwrap();
    let (label, size, color) = edit_text(&fixture, "ai.inlineEditAccept");
    assert!(near(accept.rect.height(), BUTTON_HEIGHT), "{accept:?}");
    assert!(
        near(accept.rect.right(), widget.right() - EDGE),
        "{accept:?}"
    );
    assert!(near(accept.rect.width(), label.width() + PADDING * 2.0));
    assert_eq!(
        accept.corner_radius,
        egui::CornerRadius::same(BUTTON_RADIUS)
    );
    assert_eq!((size, color), (SMALL_FONT, Color32::WHITE));
    let (reject, size, color) = edit_text(&fixture, "ai.inlineEditReject");
    assert!(near(reject.right(), accept.rect.left() - GAP - PADDING));
    assert_eq!(
        (size, color),
        (SMALL_FONT, Color32::WHITE.gamma_multiply(0.8))
    );
    let boxes = fixture
        .rectangles
        .iter()
        .filter(|shape| {
            shape.rect.contains_rect(reject)
                && widget.shrink(1.0).contains_rect(shape.rect)
                && (shape.fill != Color32::TRANSPARENT || !shape.stroke.is_empty())
        })
        .collect::<Vec<_>>();
    assert!(boxes.is_empty(), "{boxes:?}");
    let (preview, _, _) = edit_text(&fixture, EDIT_PREVIEW);
    let line = edit_widget(&fixture).line;
    assert!(near(preview.left(), line.left() + PREVIEW_INDENT));
    let visible = taide_native_ui::button_audit::visible_texts(
        &fixture.shapes,
        fixture.editor_geometry.as_ref().unwrap().rect,
    );
    assert!(
        visible.iter().any(|text| text == EDIT_PREVIEW),
        "{visible:?}"
    );
}

#[test]
fn ai_edit의_마우스_수락은_단일_undo이고_거절과_생성취소는_원문을_보존한다() {
    let mut fixture = Fixture::new();
    open_ai_edit(&mut fixture, Some(EDIT_PREVIEW), false);
    assert_eq!(fixture.text(), "fo");
    assert!(
        fixture
            .rectangles
            .iter()
            .any(|shape| shape.fill == EDIT_PRIMARY)
    );
    assert!(click_ai_edit(&mut fixture, "ai.inlineEditAccept", 0.3));
    assert_eq!(fixture.text(), EDIT_PREVIEW);
    assert!(fixture.completion.edit.is_none());
    assert_eq!(
        fixture.context.memory(|memory| memory.focused()),
        fixture.body
    );
    assert!(fixture.store.undo(fixture.document).unwrap());
    assert_eq!(fixture.text(), "fo");
    assert!(!fixture.store.undo(fixture.document).unwrap());

    for (loading, label) in [(false, "ai.inlineEditReject"), (true, EDIT_CANCEL)] {
        let mut fixture = Fixture::new();
        open_ai_edit(&mut fixture, (!loading).then_some(EDIT_PREVIEW), loading);
        assert!(!click_ai_edit(&mut fixture, label, 0.3));
        assert!(fixture.completion.edit.is_none());
        assert_eq!(fixture.completion.edit_closes, 1);
        assert_eq!(fixture.text(), "fo");
        assert_eq!(
            fixture.context.memory(|memory| memory.focused()),
            fixture.body
        );
        fixture.frame(0.5, Vec::new(), &[]);
        assert!(!fixture.painted.iter().any(|text| text == EDIT_PREVIEW));
    }
}

#[test]
fn ai_edit의_지시_ime는_조합중_enter_escape를_제출_취소하지않고_확정문자만_제출한다() {
    let mut fixture = Fixture::new();
    open_ai_edit(&mut fixture, None, false);
    let focus = taide_native_ui::editor_ai_edit::focus_id(fixture.body.unwrap(), 1);
    assert_eq!(
        fixture.context.memory(|memory| memory.focused()),
        Some(focus),
        "AI input initially focused"
    );
    fixture.frame(
        0.3,
        vec![Event::Ime(egui::ImeEvent::Preedit {
            text: "한".into(),
            active_range_chars: None,
        })],
        &[],
    );
    fixture.frame(
        0.4,
        vec![
            key(Key::Enter, Modifiers::NONE),
            key(Key::Escape, Modifiers::NONE),
        ],
        &[],
    );
    assert_eq!(
        fixture.context.memory(|memory| memory.focused()),
        Some(focus),
        "AI input after composition keys"
    );
    assert!(fixture.completion.edit.is_some());
    assert!(fixture.completion.edit_submissions.is_empty());
    assert_eq!(fixture.completion.edit_closes, 0);
    assert_eq!(fixture.text(), "fo");
    fixture.frame(
        0.5,
        vec![Event::Ime(egui::ImeEvent::Commit("한글 수정".into()))],
        &[],
    );
    assert_eq!(
        fixture.completion.edit.as_ref().unwrap().instruction,
        "한글 수정"
    );
    fixture.frame(0.6, vec![key(Key::Enter, Modifiers::NONE)], &[]);
    assert_eq!(fixture.completion.edit_submissions, ["한글 수정"]);
    assert!(fixture.completion.edit.as_ref().unwrap().is_loading);
    assert_eq!(fixture.text(), "fo");
}

#[test]
fn ai_edit의_미리보기는_삭제범위와_현재_font_lineheight_scroll을_따르고_본문을_밀어낸다() {
    let mut fixture = Fixture::new();
    let source = format!(
        "fo{}{}",
        "x".repeat(BYTE_LIMIT / 2),
        "\nkeep".repeat(EDIT_SOURCE_LINES)
    );
    let revision = fixture
        .store
        .documents()
        .snapshot(fixture.document)
        .unwrap()
        .revision;
    fixture
        .store
        .apply_separate(
            fixture.document,
            Transaction {
                revision,
                edits: vec![Edit {
                    bytes: 0.."fo".len(),
                    text: source.clone(),
                }],
                group: UndoGroup(revision),
                origin: Some(fixture.view),
                selection_after: Some(SelectionSet {
                    primary: 0,
                    selections: vec![Selection { anchor: 0, head: 0 }],
                }),
            },
        )
        .unwrap();
    fixture.editor.appearance.font = FontId::monospace(EDIT_FONT_SIZE);
    fixture.editor.appearance.line_height = EDIT_LINE_HEIGHT;
    open_ai_edit(&mut fixture, Some(EDIT_PREVIEW), false);
    let geometry = fixture.editor_geometry.as_ref().unwrap();
    let start = geometry.caret_rect(0).unwrap();
    let end = geometry.caret_rect("fo".len()).unwrap();
    let removed = fixture
        .rectangles
        .iter()
        .find(|shape| shape.fill == EDIT_REMOVED)
        .unwrap();
    assert!((removed.rect.left() - start.left()).abs() < GEOMETRY_EPSILON);
    assert!((removed.rect.right() - end.left()).abs() < GEOMETRY_EPSILON);
    let next = geometry.caret_rect(source.find('\n').unwrap() + 1).unwrap();
    assert!((next.top() - start.top() - EDIT_LINE_HEIGHT * 3.0).abs() < GEOMETRY_EPSILON);
    let preview = fixture
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.job.text == EDIT_PREVIEW => {
                Some((shape.clip_rect, text))
            }
            _ => None,
        })
        .unwrap();
    assert!(
        preview
            .1
            .galley
            .job
            .sections
            .iter()
            .all(
                |section| section.format.font_id == fixture.editor.appearance.font
                    && section.format.line_height == Some(EDIT_LINE_HEIGHT)
            )
    );
    assert!((preview.1.pos.y - start.top() - EDIT_LINE_HEIGHT).abs() < GEOMETRY_EPSILON);
    let initial_x = preview.1.pos.x;
    let current = fixture.store.views().get(fixture.view).unwrap().clone();
    fixture
        .store
        .set_view_state(
            fixture.view,
            current.selection,
            ScrollPosition {
                x: EDIT_SCROLL,
                y: EDIT_SCROLL,
            },
            current.folds,
        )
        .unwrap();
    fixture.frame(0.3, Vec::new(), &[]);
    let geometry = fixture.editor_geometry.as_ref().unwrap();
    assert!((geometry.scroll.x - EDIT_SCROLL).abs() < GEOMETRY_EPSILON);
    assert!((geometry.scroll.y - EDIT_SCROLL).abs() < GEOMETRY_EPSILON);
    let (clip, text) = fixture
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.job.text == EDIT_PREVIEW => {
                Some((shape.clip_rect, text))
            }
            _ => None,
        })
        .unwrap();
    assert!((text.pos.x - initial_x + EDIT_SCROLL).abs() < GEOMETRY_EPSILON);
    assert!(
        (text.pos.y - geometry.caret_rect(0).unwrap().top() - EDIT_LINE_HEIGHT).abs()
            < GEOMETRY_EPSILON
    );
    assert!(clip.left() >= geometry.content_rect.left());
    fixture.editor.appearance.font = FontId::monospace(FONT_SIZE);
    fixture.editor.appearance.line_height = LINE_HEIGHT;
    fixture.frame(0.4, Vec::new(), &[]);
    let preview = fixture
        .jobs
        .iter()
        .find(|job| job.text == EDIT_PREVIEW)
        .unwrap();
    assert!(preview.sections.iter().all(|section| section.format.font_id
        == fixture.editor.appearance.font
        && section.format.line_height == Some(LINE_HEIGHT)));
    let geometry = fixture.editor_geometry.as_ref().unwrap();
    let start = geometry.caret_rect(0).unwrap();
    let next = geometry.caret_rect(source.find('\n').unwrap() + 1).unwrap();
    assert!((next.top() - start.top() - LINE_HEIGHT * 3.0).abs() < GEOMETRY_EPSILON);
    fixture.completion.edit = None;
    fixture.frame(0.5, Vec::new(), &[]);
    let geometry = fixture.editor_geometry.as_ref().unwrap();
    let start = geometry.caret_rect(0).unwrap();
    let next = geometry.caret_rect(source.find('\n').unwrap() + 1).unwrap();
    assert!((next.top() - start.top() - LINE_HEIGHT).abs() < GEOMETRY_EPSILON);
    assert!(
        !fixture
            .rectangles
            .iter()
            .any(|shape| shape.fill == EDIT_REMOVED)
    );
    assert!(!fixture.painted.iter().any(|text| text == EDIT_PREVIEW));
    assert_eq!(fixture.text(), source);
}

fn painted_text_rect(fixture: &Fixture, text: &str) -> Rect {
    fixture
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(shape) if shape.galley.job.text == text => {
                Some(shape.galley.rect.translate(shape.pos.to_vec2()))
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("{text} was not painted: {:?}", fixture.painted))
}

fn click(fixture: &mut Fixture, time: f64, position: egui::Pos2) {
    let button = |pressed| Event::PointerButton {
        pos: position,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    fixture.frame(time, vec![Event::PointerMoved(position), button(true)], &[]);
    fixture.frame(time + FRAME_STEP / 2.0, vec![button(false)], &[]);
}

#[test]
fn inline_suggest_toolbar는_hover_지연_뒤_표시하고_항목을_inline_명령으로_보낸다() {
    use taide_native_ui::editor_inline_suggest_toolbar::{
        ACCEPT, ACCEPT_LINE, ACCEPT_WORD, ALWAYS_SHOW_TOOLBAR, inspect, is_always_shown,
        toggle_always_shown,
    };
    const MORE_BUTTON_OFFSET: f32 = 12.0;
    const AWAY: egui::Pos2 = pos2(700.0, 500.0);
    let mut fixture = Fixture::new();
    fixture.completion.inline = Some(INLINE_GHOST.into());
    fixture.frame(0.0, Vec::new(), &[]);
    fixture.frame(FRAME_STEP, Vec::new(), &[]);
    let body = fixture.body.unwrap();
    assert!(inspect(&fixture.context, body).is_none());
    let caret = fixture
        .editor_geometry
        .as_ref()
        .unwrap()
        .caret_rect(2)
        .unwrap();
    let ghost = pos2(caret.right() + GHOST_HOVER_OFFSET, caret.center().y);
    fixture.frame(1.0, vec![Event::PointerMoved(ghost)], &[]);
    fixture.frame(1.0 + TOOLBAR_SHOW_DELAY / 2.0, Vec::new(), &[]);
    assert!(inspect(&fixture.context, body).is_none());
    fixture.frame(1.0 + TOOLBAR_SHOW_DELAY + FRAME_STEP, Vec::new(), &[]);
    fixture.frame(1.0 + TOOLBAR_SHOW_DELAY + FRAME_STEP * 2.0, Vec::new(), &[]);
    let (toolbar, menu) = inspect(&fixture.context, body).unwrap();
    assert!(menu.is_none());
    assert!(toolbar.top() >= caret.bottom() || toolbar.bottom() <= caret.top());
    for text in ["1/1", ACCEPT, "Tab", ACCEPT_WORD, "\u{2318}", "\u{2192}"] {
        assert!(
            fixture.painted.iter().any(|painted| painted == text),
            "{text}"
        );
    }
    click(
        &mut fixture,
        2.0,
        pos2(toolbar.left() + MORE_BUTTON_OFFSET, toolbar.center().y),
    );
    assert!(fixture.completion.inline_commands.is_empty());
    let word = painted_text_rect(&fixture, ACCEPT_WORD).center();
    click(&mut fixture, 2.2, word);
    assert_eq!(
        fixture.completion.inline_commands,
        vec![Command::AcceptNextWord]
    );
    assert_eq!(fixture.text(), "fo");
    let more = pos2(toolbar.right() - MORE_BUTTON_OFFSET, toolbar.center().y);
    click(&mut fixture, 2.4, more);
    fixture.frame(2.5, Vec::new(), &[]);
    assert!(inspect(&fixture.context, body).unwrap().1.is_some());
    let line = painted_text_rect(&fixture, ACCEPT_LINE).center();
    click(&mut fixture, 2.6, line);
    assert_eq!(
        fixture.completion.inline_commands,
        vec![Command::AcceptNextWord, Command::AcceptNextLine]
    );
    assert!(inspect(&fixture.context, body).unwrap().1.is_none());
    click(&mut fixture, 2.8, more);
    fixture.frame(2.9, Vec::new(), &[]);
    let always = painted_text_rect(&fixture, ALWAYS_SHOW_TOOLBAR).center();
    click(&mut fixture, 3.0, always);
    assert!(is_always_shown(&fixture.context));
    fixture.frame(3.2, vec![Event::PointerMoved(AWAY)], &[]);
    fixture.frame(4.0, Vec::new(), &[]);
    assert!(inspect(&fixture.context, body).is_some());
    let accept = painted_text_rect(&fixture, ACCEPT).center();
    click(&mut fixture, 4.2, accept);
    assert_eq!(
        fixture.completion.inline_commands.last(),
        Some(&Command::CommitInline)
    );
    toggle_always_shown(&fixture.context);
    fixture.frame(4.4, vec![Event::PointerMoved(AWAY)], &[]);
    fixture.frame(5.0, Vec::new(), &[]);
    assert!(inspect(&fixture.context, body).is_none());
    fixture.completion.inline = None;
    toggle_always_shown(&fixture.context);
    fixture.frame(5.2, Vec::new(), &[]);
    assert!(inspect(&fixture.context, body).is_none());
    toggle_always_shown(&fixture.context);
    assert_eq!(
        fixture
            .store
            .views()
            .get(fixture.view)
            .unwrap()
            .selection
            .selections,
        vec![Selection { anchor: 2, head: 2 }]
    );
}

#[test]
fn 인라인_제안의_글자와_추가_줄은_편집기_배경에_덮이지_않고_화면에_보인다() {
    let mut fixture = Fixture::new();
    fixture.editor.appearance.current_line = Color32::DARK_GRAY;
    fixture.completion.inline = Some(INLINE_GHOST.into());
    fixture.frame(0.0, Vec::new(), &[]);
    fixture.frame(FRAME_STEP, Vec::new(), &[]);
    let visible = taide_native_ui::button_audit::visible_texts(
        &fixture.shapes,
        fixture.editor_geometry.as_ref().unwrap().rect,
    );
    for line in ["foobar baz", "qux"] {
        assert!(
            visible.iter().any(|text| text == line),
            "{line:?} is not on the screen: {visible:?}"
        );
    }
}

#[test]
fn inline_suggest_toolbar는_조합_중에_제안_글과_함께_숨고_조합이_끝나면_돌아온다() {
    use taide_native_ui::editor_inline_suggest_toolbar::{inspect, toggle_always_shown};
    let preedit = |text: &str| {
        Event::Ime(egui::ImeEvent::Preedit {
            text: text.into(),
            active_range_chars: None,
        })
    };
    let mut fixture = Fixture::new();
    fixture.completion.automatic = false;
    fixture.completion.inline = Some(INLINE_GHOST.into());
    toggle_always_shown(&fixture.context);
    let mut time = 0.0;
    for (text, is_shown) in [(None, true), (Some("한"), false), (Some(""), true)] {
        for events in [
            text.map(preedit).into_iter().collect(),
            Vec::new(),
            Vec::new(),
        ] {
            fixture.frame(time, events, &[]);
            time += FRAME_STEP;
        }
        let has_ghost = fixture
            .painted
            .iter()
            .any(|painted| painted.contains("obar"));
        assert_eq!(has_ghost, is_shown, "{text:?} {:?}", fixture.painted);
        let toolbar = inspect(&fixture.context, fixture.body.unwrap());
        assert_eq!(toolbar.is_some(), is_shown, "{text:?} {toolbar:?}");
    }
}

#[test]
fn inline_suggest_toolbar는_원본_action_label_크기와_단축키_상자와_각진_틀을_쓴다() {
    use taide_native_ui::editor_inline_suggest_toolbar::{
        ACCEPT, ACCEPT_WORD, inspect, toggle_always_shown,
    };
    const FONT: f32 = 11.0;
    const KEY_FONT: f32 = 8.0;
    const KEY_HEIGHT: f32 = 16.0;
    const KEY_MINIMUM: f32 = 12.0;
    const KEY_SIDES: f32 = 8.0;
    const KEY_RADIUS: u8 = 3;
    const KEY_GAP: f32 = 4.0;
    const LABEL_TO_KEY: f32 = 7.0;
    const HEIGHT: f32 = 38.0;
    let mut fixture = Fixture::new();
    fixture.completion.inline = Some(INLINE_GHOST.into());
    toggle_always_shown(&fixture.context);
    for time in [0.0, FRAME_STEP, FRAME_STEP * 2.0] {
        fixture.frame(time, Vec::new(), &[]);
    }
    let (toolbar, _) = inspect(&fixture.context, fixture.body.unwrap()).unwrap();
    assert!(near(toolbar.height(), HEIGHT), "{toolbar:?}");
    let frame = fixture
        .rectangles
        .iter()
        .find(|shape| shape.fill == Color32::DARK_GRAY && near(shape.rect.top(), toolbar.top()))
        .unwrap();
    assert_eq!(frame.corner_radius, egui::CornerRadius::ZERO);
    let key_color = Color32::WHITE.gamma_multiply(0.6);
    let key = |text: &str| {
        let (label, size, color) = edit_text(&fixture, text);
        assert_eq!((size, color), (KEY_FONT, key_color), "{text}");
        let shape = fixture
            .rectangles
            .iter()
            .find(|shape| shape.stroke.color == key_color && shape.rect.contains(label.center()))
            .unwrap_or_else(|| panic!("{text} has no key box"));
        assert_eq!(shape.stroke.width, 1.0, "{text}");
        assert_eq!(shape.corner_radius, egui::CornerRadius::same(KEY_RADIUS));
        assert!(near(shape.rect.height(), KEY_HEIGHT), "{text}: {shape:?}");
        assert!(
            near(
                shape.rect.width(),
                (label.width() + KEY_SIDES).max(KEY_MINIMUM)
            ),
            "{text}: {shape:?}"
        );
        assert!(near(shape.rect.center().x, label.center().x), "{text}");
        assert!(near(shape.rect.center().y, toolbar.center().y), "{text}");
        shape.rect
    };
    let [accept, word] = [ACCEPT, ACCEPT_WORD].map(|text| {
        let (label, size, color) = edit_text(&fixture, text);
        assert_eq!((size, color), (FONT, Color32::WHITE), "{text}");
        label
    });
    assert!(near(key("Tab").left(), accept.right() + LABEL_TO_KEY));
    let command = key("\u{2318}");
    assert!(near(command.left(), word.right() + LABEL_TO_KEY));
    assert!(near(key("\u{2192}").left(), command.right() + KEY_GAP));
}

#[test]
fn inline_suggest_toolbar의_활성_항목과_메뉴_행은_원본_action_item처럼_손가락이고_하나뿐인_제안의_이전_다음과_개수는_화살표다()
 {
    use taide_native_ui::editor_inline_suggest_toolbar::{
        ACCEPT, ACCEPT_LINE, ACCEPT_WORD, ALWAYS_SHOW_TOOLBAR, inspect, toggle_always_shown,
    };
    const MORE_BUTTON_OFFSET: f32 = 12.0;
    const PREVIOUS_BUTTON_OFFSET: f32 = 12.0;
    let mut fixture = Fixture::new();
    fixture.completion.inline = Some(INLINE_GHOST.into());
    toggle_always_shown(&fixture.context);
    for time in [0.0, FRAME_STEP, FRAME_STEP * 2.0] {
        fixture.frame(time, Vec::new(), &[]);
    }
    let body = fixture.body.unwrap();
    let (toolbar, _) = inspect(&fixture.context, body).unwrap();
    let mut failures = Vec::new();
    let mut check = |fixture: &mut Fixture, time: f64, name: &str, position, expected| {
        let cursor = fixture.hover(time, position);
        if cursor != expected {
            failures.push(format!("{name}: {cursor:?}, expected {expected:?}"));
        }
    };
    let accept = painted_text_rect(&fixture, ACCEPT).center();
    check(
        &mut fixture,
        1.0,
        ACCEPT,
        accept,
        egui::CursorIcon::PointingHand,
    );
    let word = painted_text_rect(&fixture, ACCEPT_WORD).center();
    check(
        &mut fixture,
        2.0,
        ACCEPT_WORD,
        word,
        egui::CursorIcon::PointingHand,
    );
    let previous = pos2(toolbar.left() + PREVIOUS_BUTTON_OFFSET, toolbar.center().y);
    check(
        &mut fixture,
        3.0,
        "previous",
        previous,
        egui::CursorIcon::Default,
    );
    let count = painted_text_rect(&fixture, "1/1").center();
    check(&mut fixture, 4.0, "count", count, egui::CursorIcon::Default);
    let more = pos2(toolbar.right() - MORE_BUTTON_OFFSET, toolbar.center().y);
    check(
        &mut fixture,
        5.0,
        "more",
        more,
        egui::CursorIcon::PointingHand,
    );
    click(&mut fixture, 6.0, more);
    fixture.frame(7.0, Vec::new(), &[]);
    let line = painted_text_rect(&fixture, ACCEPT_LINE).center();
    check(
        &mut fixture,
        8.0,
        ACCEPT_LINE,
        line,
        egui::CursorIcon::PointingHand,
    );
    let always = painted_text_rect(&fixture, ALWAYS_SHOW_TOOLBAR).center();
    check(
        &mut fixture,
        9.0,
        ALWAYS_SHOW_TOOLBAR,
        always,
        egui::CursorIcon::PointingHand,
    );
    toggle_always_shown(&fixture.context);
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn inline_suggest_toolbar의_hover_영역은_색_시작_바이트의_견본을_넓혀_포함하지_않는다() {
    use taide_native_editor::decoration::{
        Decoration, DecorationKind, DecorationLayer, InlineStyle, Stickiness,
    };
    use taide_native_ui::editor_color_decorators::ColorDecorations;
    use taide_native_ui::editor_inline_suggest_toolbar::inspect;
    const COLOR_TEXT: &str = "#ff0000";
    const RED: [u8; 4] = [255, 0, 0, 255];
    const SHORT_GHOST: &str = "ab";
    const SWATCH_HOVER_INSET: f32 = 1.0;
    let mut fixture = Fixture::new();
    fixture
        .store
        .apply(
            fixture.document,
            Transaction {
                revision: 0,
                edits: vec![Edit {
                    bytes: 0..2,
                    text: COLOR_TEXT.into(),
                }],
                group: UndoGroup(0),
                origin: None,
                selection_after: None,
            },
        )
        .unwrap();
    fixture
        .store
        .set_view_state(
            fixture.view,
            SelectionSet {
                primary: 0,
                selections: vec![Selection { anchor: 0, head: 0 }],
            },
            ScrollPosition::default(),
            Vec::new(),
        )
        .unwrap();
    let revision = fixture
        .store
        .documents()
        .snapshot(fixture.document)
        .unwrap()
        .revision;
    fixture.color_decorations = Some(ColorDecorations {
        document: fixture.document,
        layer: Arc::new(DecorationLayer::new(
            revision,
            0,
            vec![Decoration {
                bytes: 0..COLOR_TEXT.len(),
                kind: DecorationKind::Inline(InlineStyle {
                    background: Some(RED),
                    ..Default::default()
                }),
                stickiness: Stickiness::AlwaysGrowsWhenTypingAtEdges,
            }],
        )),
    });
    fixture.completion.inline = Some(SHORT_GHOST.into());
    fixture.frame(0.0, Vec::new(), &[]);
    fixture.frame(FRAME_STEP, Vec::new(), &[]);
    let body = fixture.body.unwrap();
    let geometry = fixture.editor_geometry.clone().unwrap();
    let swatches = geometry.color_swatches();
    assert_eq!(swatches.len(), 1);
    let (byte, color, swatch) = swatches[0];
    assert_eq!((byte, color), (0, RED));
    let caret = geometry.caret_rect(0).unwrap();
    assert!(caret.left() < swatch.left());

    let mut time = 1.0;
    for x in [
        swatch.left() + SWATCH_HOVER_INSET,
        swatch.center().x,
        swatch.right() - SWATCH_HOVER_INSET,
    ] {
        fixture.frame(
            time,
            vec![Event::PointerMoved(pos2(x, swatch.center().y))],
            &[],
        );
        fixture.frame(time + TOOLBAR_SHOW_DELAY + FRAME_STEP, Vec::new(), &[]);
        fixture.frame(
            time + TOOLBAR_SHOW_DELAY + FRAME_STEP * 2.0,
            Vec::new(),
            &[],
        );
        assert!(inspect(&fixture.context, body).is_none(), "{x}");
        time += 1.0;
    }

    let ghost = pos2((caret.left() + swatch.left()) / 2.0, swatch.center().y);
    fixture.frame(time, vec![Event::PointerMoved(ghost)], &[]);
    fixture.frame(time + TOOLBAR_SHOW_DELAY + FRAME_STEP, Vec::new(), &[]);
    fixture.frame(
        time + TOOLBAR_SHOW_DELAY + FRAME_STEP * 2.0,
        Vec::new(),
        &[],
    );
    assert!(inspect(&fixture.context, body).is_some());
}

#[test]
fn completion_목록과_상세창의_크기조절_가장자리는_monaco_sash처럼_mac에서_col_row_resize_그밖에서_ew_ns_resize이고_모서리는_대각선이며_모서리를_끄는_동안_all_scroll이다()
 {
    const HANDLE_COUNT: usize = 6;
    const CORNER_DRAG: Vec2 = vec2(12.0, 12.0);
    const AWAY: Vec2 = vec2(60.0, 40.0);
    let diagonal = |rect: Rect, corner: egui::Pos2| {
        let is_left = (corner.x - rect.left()).abs() < (corner.x - rect.right()).abs();
        let is_top = (corner.y - rect.top()).abs() < (corner.y - rect.bottom()).abs();
        if is_left == is_top {
            egui::CursorIcon::ResizeNwSe
        } else {
            egui::CursorIcon::ResizeNeSw
        }
    };
    let mut failures = Vec::new();
    for (os, column, row) in [
        (
            egui::os::OperatingSystem::Mac,
            egui::CursorIcon::ResizeColumn,
            egui::CursorIcon::ResizeRow,
        ),
        (
            egui::os::OperatingSystem::Windows,
            egui::CursorIcon::ResizeHorizontal,
            egui::CursorIcon::ResizeVertical,
        ),
    ] {
        let mut fixture = Fixture::new();
        fixture.context.set_os(os);
        fixture.open();
        fixture.frame(0.3, Vec::new(), &[Command::ToggleDetails]);
        fixture.frame(0.4, Vec::new(), &[]);
        let list = fixture.geometry.list.unwrap();
        let details = fixture.geometry.details.expect("details are open");
        let handles = fixture.geometry.resize_handles.clone();
        assert_eq!(handles.len(), HANDLE_COUNT, "{os:?}: {handles:?}");
        let mut time = 1.0;
        for (name, handle, expected) in [
            ("list side", handles[0], column),
            ("list top or bottom", handles[1], row),
            (
                "list corner",
                handles[2],
                diagonal(list, handles[2].center()),
            ),
            ("details side", handles[3], column),
            ("details top or bottom", handles[4], row),
            (
                "details corner",
                handles[5],
                diagonal(details, handles[5].center()),
            ),
        ] {
            let cursor = fixture.hover(time, handle.center());
            if cursor != expected {
                failures.push(format!("{os:?} {name}: {cursor:?}, expected {expected:?}"));
            }
            time += 1.0;
        }
        let corner = handles[2].center();
        let hover = diagonal(list, corner);
        fixture.hover(time, corner);
        fixture.frame(
            time + FRAME_STEP * 2.0,
            vec![Event::PointerButton {
                pos: corner,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            }],
            &[],
        );
        for (step, offset) in [CORNER_DRAG, CORNER_DRAG + AWAY].into_iter().enumerate() {
            fixture.frame(
                time + FRAME_STEP * (3.0 + step as f64),
                vec![Event::PointerMoved(corner + offset)],
                &[],
            );
            if fixture.cursor != egui::CursorIcon::AllScroll {
                failures.push(format!(
                    "{os:?} dragging the list corner by {offset:?}: {:?}, expected AllScroll",
                    fixture.cursor
                ));
            }
        }
        fixture.frame(
            time + FRAME_STEP * 5.0,
            vec![Event::PointerButton {
                pos: corner + CORNER_DRAG + AWAY,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            }],
            &[],
        );
        let resized = fixture.geometry.resize_handles[2].center();
        let cursor = fixture.hover(time + 1.0, resized);
        if cursor != hover {
            failures.push(format!(
                "{os:?} list corner after the drag: {cursor:?}, expected {hover:?}"
            ));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn completion_목록과_상세창의_sash는_원본처럼_300ms_머문_뒤와_누른_동안에만_hover_색이고_모서리에서는_두_변이_함께_물든다()
 {
    const RESIZE_COLOR: Color32 = Color32::LIGHT_BLUE;
    const SIDE: usize = 0;
    const END: usize = 1;
    const CORNER: usize = 2;
    let mut fixture = Fixture::new();
    fixture.open();
    fixture.frame(0.3, Vec::new(), &[Command::ToggleDetails]);
    fixture.frame(0.4, Vec::new(), &[]);
    let center = fixture.geometry.details.expect("details are open").center();
    let handles = fixture.geometry.resize_handles.clone();
    let mut failures = Vec::new();
    let mut time = 1.0;
    let fills = |fixture: &Fixture| {
        fixture
            .rectangles
            .iter()
            .filter(|shape| shape.fill == RESIZE_COLOR)
            .map(|shape| shape.rect)
            .collect::<Vec<_>>()
    };
    for (widget, handles) in [("list", &handles[..3]), ("details", &handles[3..])] {
        for (name, handle, expected) in [
            ("side", SIDE, vec![handles[SIDE]]),
            ("end", END, vec![handles[END]]),
            ("corner", CORNER, vec![handles[SIDE], handles[END]]),
        ] {
            let mut expect = |fixture: &Fixture, phase: &str, expected: &[Rect]| {
                let fills = fills(fixture);
                if fills != expected {
                    failures.push(format!(
                        "{widget} {name} {phase}: {fills:?}, expected {expected:?}"
                    ));
                }
            };
            let position = handles[handle].center();
            fixture.hover(time, position);
            fixture.frame(time + FRAME_STEP * 2.0, Vec::new(), &[]);
            expect(&fixture, "200ms after entering", &[]);
            for step in 3..=6 {
                fixture.frame(time + FRAME_STEP * f64::from(step), Vec::new(), &[]);
            }
            expect(&fixture, "hovered", &expected);
            fixture.hover(time + FRAME_STEP * 7.0, center);
            fixture.frame(time + FRAME_STEP * 9.0, Vec::new(), &[]);
            expect(&fixture, "left", &[]);
            let button = |pressed| Event::PointerButton {
                pos: position,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            fixture.frame(
                time + FRAME_STEP * 10.0,
                vec![Event::PointerMoved(position), button(true)],
                &[],
            );
            fixture.frame(time + FRAME_STEP * 11.0, Vec::new(), &[]);
            expect(&fixture, "pressed for 100ms", &expected);
            fixture.frame(time + FRAME_STEP * 12.0, vec![button(false)], &[]);
            fixture.hover(time + FRAME_STEP * 13.0, center);
            time += 2.0;
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

const LIST_BORDER: f32 = 1.0;
const ICON_CENTER: f32 = 10.0;
const LABEL_LEFT: f32 = 22.0;
const ROW_RIGHT_PADDING: f32 = 10.0;
const DETAIL_MARGIN: f32 = 14.0 * 0.85 * 1.1;
const TYPE_OPACITY: f32 = 0.7;
const DETAILS_LEFT: f32 = 5.0;
const DETAILS_TOP: f32 = 4.0;
const TYPE_BOTTOM_WITH_DOCUMENT: f32 = 12.0;
const CLOSE_TOP: f32 = 6.0;
const CLOSE_RIGHT: f32 = 2.0;
const CLOSE_GLYPH: f32 = 14.0;

fn texts(fixture: &Fixture) -> Vec<egui::epaint::TextShape> {
    fixture
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            egui::Shape::Text(text) => Some(text.clone()),
            _ => None,
        })
        .collect()
}

fn painted_text(fixture: &Fixture, matches: impl Fn(&str) -> bool) -> egui::epaint::TextShape {
    texts(fixture)
        .into_iter()
        .find(|text| matches(&text.galley.job.text))
        .unwrap_or_else(|| panic!("text was not painted: {:?}", fixture.painted))
}

fn text_rect(text: &egui::epaint::TextShape) -> Rect {
    text.galley.rect.translate(text.pos.to_vec2())
}

fn assert_near(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() <= 0.5,
        "actual={actual}, expected={expected}"
    );
}

#[test]
fn 제안_목록의_상자는_원본_css처럼_모서리가_직각이고_그림자가_없다() {
    let mut fixture = Fixture::new();
    fixture.open();
    fixture.frame(0.3, Vec::new(), &[]);
    let list = fixture.geometry.list.unwrap();
    let frame = fixture
        .rectangles
        .iter()
        .find(|shape| {
            shape.fill == Color32::DARK_GRAY && (shape.rect.width() - list.width()).abs() < 2.5
        })
        .expect("the list background");
    assert_eq!(frame.corner_radius, egui::CornerRadius::ZERO);
    assert!(
        fixture
            .rectangles
            .iter()
            .all(|shape| shape.blur_width == 0.0)
    );
}

#[test]
fn 제안_행은_원본_css처럼_아이콘_중심이_10px_이름이_22px이고_설명은_오른쪽_10px에서_끝난다() {
    let mut fixture = Fixture::new();
    fixture.open();
    fixture.frame(0.3, Vec::new(), &[]);
    let row = fixture.geometry.rows[0].1;
    let icon = painted_text(&fixture, |text| text == "\u{ea8c}");
    assert_near(text_rect(&icon).center().x, row.left() + ICON_CENTER);
    let label = text_rect(&painted_text(&fixture, |text| text == "foo"));
    assert_near(label.left(), row.left() + LABEL_LEFT);
    let detail = text_rect(&painted_text(&fixture, |text| text == "functiondetail"));
    assert_near(detail.right(), row.right() - ROW_RIGHT_PADDING);
}

#[test]
fn 긴_제안_설명은_원본_css처럼_이름에서_작은_글자의_1_1em을_띄우고_시작한다() {
    let mut fixture = Fixture::new();
    fixture.completion.detail = Some("detail ".repeat(40));
    fixture.open();
    fixture.frame(0.3, Vec::new(), &[]);
    let row = fixture.geometry.rows[0].1;
    let label = text_rect(&painted_text(&fixture, |text| text == "foo"));
    let detail = text_rect(&painted_text(&fixture, |text| text.starts_with("detail ")));
    assert!(detail.left() >= label.right() + DETAIL_MARGIN - 0.5);
    assert!(detail.left() <= label.right() + DETAIL_MARGIN + 14.0);
    assert!(detail.right() <= row.right() - ROW_RIGHT_PADDING + 0.5);
}

#[test]
fn 제안_설명_칸의_종류_줄은_원본_css처럼_농도_0_7이고_문서와_12px_더_떨어지며_닫기는_14px이다() {
    let mut fixture = Fixture::new();
    fixture.open();
    fixture.frame(0.3, Vec::new(), &[Command::ToggleDetails]);
    fixture.frame(0.4, Vec::new(), &[]);
    fixture.frame(0.5, Vec::new(), &[]);
    let details = fixture.geometry.details.unwrap();
    let kind = painted_text(&fixture, |text| text == "function\ndetail");
    let area = text_rect(&kind);
    let section = &kind.galley.job.sections[0].format;
    assert_eq!(section.color, Color32::WHITE.gamma_multiply(TYPE_OPACITY));
    assert_near(area.left(), details.left() + LIST_BORDER + DETAILS_LEFT);
    assert_near(area.top(), details.top() + LIST_BORDER + DETAILS_TOP);
    assert_near(area.height(), LINE_HEIGHT * 2.0);
    let document = texts(&fixture)
        .iter()
        .map(text_rect)
        .filter(|rect| rect.left() >= details.left() && rect.top() > area.bottom())
        .filter(|rect| details.contains_rect(*rect))
        .map(|rect| rect.top())
        .fold(f32::INFINITY, f32::min);
    assert_near(
        document,
        area.bottom() + TYPE_BOTTOM_WITH_DOCUMENT + DETAILS_TOP,
    );
    let close = painted_text(&fixture, |text| text == "\u{ea76}");
    assert_eq!(
        close.galley.job.sections[0].format.font_id.size,
        CLOSE_GLYPH
    );
    let center = text_rect(&close).center();
    assert_near(
        center.x,
        details.right() - LIST_BORDER - CLOSE_RIGHT - LINE_HEIGHT / 2.0,
    );
    assert_near(
        center.y,
        details.top() + LIST_BORDER + CLOSE_TOP + CLOSE_GLYPH / 2.0,
    );
}

#[test]
fn 포인터를_올린_제안_행은_원본처럼_list_hover_색이고_선택한_행은_그대로다() {
    let mut fixture = Fixture::new();
    fixture.open();
    let [selected, other] = [0, 1].map(|index| fixture.geometry.rows[index].1);
    let fill = |fixture: &Fixture, row: Rect| {
        fixture
            .rectangles
            .iter()
            .filter(|shape| shape.rect == row)
            .map(|shape| shape.fill)
            .collect::<Vec<_>>()
    };
    fixture.hover(0.3, other.center());
    assert_eq!(fill(&fixture, other), [ROW_HOVER]);
    assert_eq!(fill(&fixture, selected), [Color32::BLUE]);
    fixture.hover(0.6, selected.center());
    assert_eq!(fill(&fixture, other), []);
    assert_eq!(fill(&fixture, selected), [Color32::BLUE]);
}

#[test]
fn 제안이_몇_건뿐이면_상자는_원본처럼_항목_수만큼만_높고_아래가_좁으면_줄_위에_맞닿는다() {
    const LABELS: [&str; 5] = ["foo", "fob", "fog", "fop", "fox"];
    const BOTTOM_PADDING: f32 = 535.0;
    for (top_padding, is_above) in [(0.0, false), (BOTTOM_PADDING, true)] {
        for count in 1..=LABELS.len() {
            let mut fixture = Fixture::new();
            fixture.top_padding = top_padding;
            fixture.completion.labels = LABELS[..count]
                .iter()
                .map(|label| (*label).into())
                .collect();
            fixture.open();
            fixture.frame(0.3, Vec::new(), &[]);
            let caret = fixture
                .editor_geometry
                .as_ref()
                .unwrap()
                .caret_rect(2)
                .unwrap();
            let list = fixture.geometry.list.unwrap();
            assert_eq!(fixture.geometry.rows.len(), count);
            assert_near(
                list.height(),
                count as f32 * LINE_HEIGHT + LIST_BORDER * 2.0,
            );
            let painted = fixture
                .rectangles
                .iter()
                .find(|shape| {
                    shape.fill == Color32::DARK_GRAY
                        && (shape.rect.width() - list.width()).abs() < 2.5
                })
                .expect("the list background");
            assert_near(
                painted.visual_bounding_rect().height(),
                count as f32 * LINE_HEIGHT + LIST_BORDER * 2.0,
            );
            if is_above {
                assert_near(list.bottom(), caret.top());
            } else {
                assert_near(list.top(), caret.bottom());
            }
        }
    }
}
