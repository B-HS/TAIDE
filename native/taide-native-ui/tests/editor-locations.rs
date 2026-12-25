#![cfg(feature = "native-host")]

use std::sync::Arc;

use egui::{
    Color32, Context, Event, FontId, Id, Key, Modifiers, RawInput, Rect, Ui, Vec2, pos2, vec2,
};
use taide_model::file::{EditorConfigOptions, FileSizeTier, OpenedFile};
use taide_model::ids::{PaneId, TabId};
use taide_native_editor::document::{DocumentId, EditorError};
use taide_native_editor::lsp::{LspRange as Range, Position};
use taide_native_editor::sticky_model::{StickyModel, StickyScope};
use taide_native_editor::store::{EditorLimits, EditorStore};
use taide_native_editor::symbol_locations::{Command, Locations, Mode, Target};
use taide_native_editor::view::{ViewId, ViewKey};
use taide_native_ui::editor_geometry::EditorGeometry;
use taide_native_ui::editor_locations::{Colors, Provider, Widget};
use taide_native_ui::editor_surface::{
    EditorAppearance, EditorPresentation, EditorRequest, NativeEditor,
};

const SCREEN: Vec2 = vec2(640.0, 480.0);
const LINE_HEIGHT: f32 = 20.0;
const FONT_SIZE: f32 = 14.0;
const BYTES: usize = 4096;
const SOURCE: &str = "/synthetic/source.rs";
const TARGET: &str = "/synthetic/target.rs";
const TARGET_TEXT: &str = "def\n  \u{1f600}target\nend";
const STICKY_BODY_LINES: usize = 30;
const STICKY_SCROLL_TOP: f32 = 100.0;
const STICKY_COLUMN: usize = 2;
const STICKY_POINTER_OFFSET: f32 = 5.0;
const UNDERLINE_TOLERANCE: f32 = 0.1;
const FRAME_SECONDS: f64 = 1.0;
const PEEK_BORDER: f32 = 1.0;
const SASH_HOVER: Color32 = Color32::from_rgb(12, 34, 56);
const TITLE_META: Color32 = Color32::from_rgb(200, 210, 220);
const ROW_HOVER: Color32 = Color32::from_rgb(40, 50, 60);
const FOCUS: Color32 = Color32::from_rgb(90, 80, 200);
const BADGE: Color32 = Color32::from_rgb(150, 160, 170);

struct Preview {
    editor: NativeEditor,
    widget: Option<Widget>,
    document: DocumentId,
    view: ViewId,
    focus: Option<Id>,
    opened: Vec<(usize, bool)>,
    available: bool,
    requested: Vec<(usize, Mode)>,
    reads: std::cell::Cell<usize>,
    keyboard: Option<(String, usize)>,
    hovered: Option<usize>,
}

impl Provider for Preview {
    fn keyboard_link(&self, _: &EditorStore, _: ViewId) -> Option<(String, usize)> {
        self.keyboard.clone()
    }
    fn clear_link(&mut self, _: ViewId) {
        self.keyboard = None;
        self.hovered = None;
    }
    fn link_preview(
        &mut self,
        _: &EditorStore,
        _: ViewId,
        _: usize,
    ) -> Option<taide_native_ui::editor_locations::LinkPreview> {
        if self.keyboard.is_none() && self.hovered.is_none() {
            return None;
        }
        let mut code = egui::text::LayoutJob::default();
        code.append(
            "styled definition",
            0.0,
            egui::TextFormat {
                font_id: FontId::monospace(FONT_SIZE),
                color: Color32::RED,
                ..Default::default()
            },
        );
        Some(taide_native_ui::editor_locations::LinkPreview {
            bytes: 0.."source".len(),
            text: "fallback definition".into(),
            code: Some(code),
        })
    }
    fn preserve_focus(&mut self, _: ViewId, focus: taide_native_ui::editor_locations::Focus) {
        if let Some(widget) = &mut self.widget {
            widget.focus = Some((
                widget.focus.map_or(0, |(generation, _)| generation + 1),
                focus,
            ));
        }
    }
    fn definition_available(&self, _: &EditorStore, _: ViewId) -> bool {
        self.available
    }
    fn source_word(
        &self,
        store: &EditorStore,
        view: ViewId,
        byte: usize,
    ) -> Option<std::ops::Range<usize>> {
        let document = store
            .documents()
            .snapshot(store.views().get(view)?.document)
            .ok()?;
        let line = document.rope.byte_to_line(byte);
        let start = document.rope.line_to_byte(line);
        let end = start + document.rope.line(line).len_bytes();
        (byte < end
            && !document
                .rope
                .byte_slice(byte..)
                .chars()
                .next()?
                .is_whitespace())
        .then_some(start..end)
    }
    fn request_at(
        &mut self,
        _: &mut EditorStore,
        _: ViewId,
        byte: usize,
        mode: Mode,
    ) -> Result<bool, EditorError> {
        if mode == Mode::Hover {
            self.hovered = Some(byte);
        }
        self.requested.push((byte, mode));
        Ok(true)
    }

    fn current(&mut self, _: &EditorStore, _: ViewId) -> Option<Widget> {
        self.widget.clone()
    }
    fn execute(
        &mut self,
        _: &mut EditorStore,
        _: ViewId,
        command: Command,
    ) -> Result<bool, EditorError> {
        match command {
            Command::Close => self.widget = None,
            Command::Next | Command::Previous => {
                let widget = self.widget.as_mut().unwrap();
                widget.selected = widget
                    .model
                    .next(widget.selected.unwrap(), command == Command::Next);
            }
            Command::Select { index, .. } => self.widget.as_mut().unwrap().selected = Some(index),
            Command::OpenSelected { side } => self
                .opened
                .push((self.widget.as_ref().unwrap().selected.unwrap(), side)),
            Command::GotoSelected => self
                .opened
                .push((self.widget.as_ref().unwrap().selected.unwrap(), false)),
            _ => return Ok(false),
        }
        Ok(true)
    }
    fn render_preview(
        &mut self,
        ui: &mut Ui,
        store: &mut EditorStore,
        _: ViewId,
        rect: Rect,
        focus: bool,
        _: Option<taide_native_ui::editor_surface::JoinedBoundary>,
    ) -> Result<Vec<Id>, EditorError> {
        let mut ui = ui.new_child(
            egui::UiBuilder::new()
                .id_salt("synthetic-preview")
                .max_rect(rect),
        );
        ui.set_clip_rect(rect.intersect(ui.clip_rect()));
        let output = self.editor.show_with_input_route(
            &mut ui,
            store,
            self.view,
            focus,
            |_, _, _| false,
            |response| response.ctx.keyboard_input_route(response.id),
        )?;
        self.focus = Some(output.response.id);
        Ok(vec![output.response.id])
    }
    fn preview_document(&self, _: &EditorStore, _: &Target) -> Option<DocumentId> {
        self.reads.set(self.reads.get() + 1);
        Some(self.document)
    }
    fn file_label(&self, _: &Target) -> String {
        "target.rs".into()
    }
    fn file_description(&self, _: &Target) -> String {
        "/synthetic".into()
    }
    fn word_start(&self, _: &EditorStore, _: DocumentId, byte: usize) -> usize {
        byte
    }
}

struct Fixture {
    context: Context,
    editor: NativeEditor,
    store: EditorStore,
    source: ViewId,
    provider: Preview,
    presentation: EditorPresentation,
    body: Option<Id>,
    screen: Vec2,
    time: f64,
    frame_seconds: f64,
    underlines: Vec<[egui::Pos2; 2]>,
    cursor: egui::CursorIcon,
    fills: Vec<(Rect, Color32)>,
    shapes: Vec<egui::epaint::ClippedShape>,
}

impl Fixture {
    fn new(read_only: bool) -> Self {
        Self::with_content(read_only, "source\nsecond\nthird\nend")
    }

    fn sticky(read_only: bool) -> Self {
        let text = format!("source\n{}end", "body\n".repeat(STICKY_BODY_LINES));
        let mut fixture = Self::with_content(read_only, &text);
        fixture.provider.widget = None;
        fixture.provider.available = true;
        let mut current = fixture.store.views().get(fixture.source).unwrap().clone();
        current.scroll.y = STICKY_SCROLL_TOP;
        let snapshot = fixture
            .store
            .documents()
            .snapshot(current.document)
            .unwrap();
        fixture.presentation.options.sticky_scroll = true;
        fixture.presentation.options.sticky_colors =
            Some(taide_native_ui::editor_sticky_scroll::EditorStickyColors {
                background: Color32::DARK_GRAY,
                border: Color32::GRAY,
                hover: Color32::LIGHT_GRAY,
                shadow: Color32::TRANSPARENT,
            });
        fixture.presentation.options.sticky_model = Some(Arc::new(StickyModel::new(
            &snapshot,
            &[StickyScope {
                start_line: 0,
                end_line: STICKY_BODY_LINES + 1,
            }],
        )));
        fixture
            .store
            .set_view_state(
                fixture.source,
                current.selection,
                current.scroll,
                current.folds,
            )
            .unwrap();
        fixture
    }

    fn with_content(read_only: bool, content: &str) -> Self {
        Self::with_target(read_only, content, TARGET_TEXT)
    }

    fn with_target(read_only: bool, content: &str, target: &str) -> Self {
        let editor = NativeEditor {
            appearance: EditorAppearance {
                font: FontId::monospace(FONT_SIZE),
                line_height: LINE_HEIGHT,
                horizontal_padding: 8.0,
                background: Color32::BLACK,
                foreground: Color32::WHITE,
                muted: Color32::GRAY,
                selection: Color32::BLUE,
                cursor: Color32::WHITE,
                current_line: Color32::DARK_GRAY,
                line_numbers: true,
                indent: "    ".into(),
            },
        };
        let mut store = EditorStore::new(EditorLimits {
            max_documents: 2,
            max_views: 2,
            max_undo_groups: 8,
            max_document_bytes: BYTES,
        })
        .unwrap();
        let open = |store: &mut EditorStore, path: &str, content: &str, read_only| {
            let document = store
                .open_file(
                    path.into(),
                    OpenedFile {
                        path: path.into(),
                        content: content.into(),
                        language_id: "rust".into(),
                        byte_size: content.len().try_into().unwrap(),
                        line_count: content.lines().count().try_into().unwrap(),
                        tier: FileSizeTier::Normal,
                        read_only,
                        encoding_lossy: false,
                        modified_ms: 0.0,
                        editor_config: EditorConfigOptions::default(),
                    },
                )
                .unwrap();
            let view = store
                .attach_view(
                    ViewKey {
                        window: "synthetic".into(),
                        pane: PaneId::new(),
                        tab: TabId::new(),
                    },
                    document,
                )
                .unwrap();
            (document, view)
        };
        let (_, source) = open(&mut store, SOURCE, content, read_only);
        let (document, view) = open(&mut store, TARGET, target, false);
        let targets = [
            Range::new(Position::new(0, 0), Position::new(0, 3)),
            Range::new(Position::new(1, 4), Position::new(1, 10)),
        ]
        .map(|range| Target {
            uri: "file:///synthetic/target.rs".parse().unwrap(),
            range,
            selection: range,
            origin: None,
        });
        let provider = Preview {
            editor: NativeEditor {
                appearance: editor.appearance.clone(),
            },
            widget: Some(Widget {
                token: "synthetic".into(),
                position: 0,
                title: "Definitions".into(),
                model: Arc::new(Locations::new(targets.to_vec())),
                selected: Some(0),
                focus: None,
            }),
            document,
            view,
            focus: None,
            opened: Vec::new(),
            available: false,
            requested: Vec::new(),
            reads: std::cell::Cell::new(0),
            keyboard: None,
            hovered: None,
        };
        let mut presentation = EditorPresentation::default();
        presentation.options.location_colors = Some(Colors {
            border: Color32::BLUE,
            background: Color32::BLACK,
            heading_background: Color32::DARK_GRAY,
            heading: Color32::WHITE,
            detail: Color32::GRAY,
            foreground: TITLE_META,
            tree_background: Color32::DARK_GRAY,
            selection_background: Color32::BLUE,
            selection_foreground: Color32::WHITE,
            hover_background: ROW_HOVER,
            focus: FOCUS,
            badge: BADGE,
            badge_foreground: Color32::BLACK,
            highlight: Color32::YELLOW,
            highlight_border: Color32::RED,
            link: Color32::LIGHT_BLUE,
        });
        Self {
            context: Context::default(),
            editor,
            store,
            source,
            provider,
            presentation,
            body: None,
            screen: SCREEN,
            time: 0.0,
            frame_seconds: FRAME_SECONDS,
            underlines: Vec::new(),
            cursor: egui::CursorIcon::Default,
            fills: Vec::new(),
            shapes: Vec::new(),
        }
    }
    fn frame(&mut self, events: Vec<Event>, focus: Option<Id>) -> (EditorGeometry, Vec<String>) {
        self.frame_modifiers(events, focus, Modifiers::NONE)
    }
    fn frame_modifiers(
        &mut self,
        events: Vec<Event>,
        focus: Option<Id>,
        modifiers: Modifiers,
    ) -> (EditorGeometry, Vec<String>) {
        if let Some(focus) = focus {
            self.context
                .memory_mut(|memory| memory.request_focus(focus));
        }
        self.time += self.frame_seconds;
        let mut geometry = None;
        let mut output = self.context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), self.screen)),
                time: Some(self.time),
                events: std::iter::once(Event::ModifiersChanged(modifiers))
                    .chain(events)
                    .collect(),
                ..Default::default()
            },
            |ui| {
                let output = self
                    .editor
                    .show_request(
                        ui,
                        &mut self.store,
                        self.source,
                        EditorRequest {
                            request_focus: false,
                            keymap: |_: &Ui, _: &Event, _: bool| false,
                            route: |response: &egui::Response| {
                                response.ctx.keyboard_input_route(response.id)
                            },
                            presentation: &self.presentation,
                            tokens: |_: &EditorStore| None,
                            language: None,
                            decorations: &[],
                            fold_commands: &[],
                            fold_controls: None,
                            syntax_folds: None,
                            #[cfg(feature = "native-host")]
                            documentation: None,
                            #[cfg(feature = "native-host")]
                            documentation_commands: &[],
                            #[cfg(feature = "native-host")]
                            completion: None,
                            #[cfg(feature = "native-host")]
                            completion_commands: &[],
                            problems: None,
                            locations: Some(&mut self.provider),
                        },
                    )
                    .unwrap();
                self.body = Some(output.response.id);
                geometry = Some(output.geometry);
            },
        );
        let mut text = Vec::new();
        self.underlines.clear();
        for shape in &output.shapes {
            text_in(&shape.shape, &mut text);
            definition_underlines(&shape.shape, &mut self.underlines);
        }
        self.fills = output
            .shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                egui::Shape::Rect(rect) => Some((rect.rect, rect.fill)),
                _ => None,
            })
            .collect();
        self.shapes = output.shapes.clone();
        self.cursor = output.platform_output.cursor_icon;
        output.textures_delta.clear();
        (geometry.unwrap(), text)
    }
    fn response(&self, name: &str) -> Option<egui::Response> {
        self.context.read_response(self.body.unwrap().with(name))
    }
    fn shown(&self, name: &str) -> Rect {
        self.response(name)
            .unwrap_or_else(|| panic!("{name} was not shown"))
            .rect
    }
    fn peek_body(&self) -> Rect {
        let frame = self.shown("location-height");
        Rect::from_x_y_ranges(frame.x_range(), self.shown("location-tree").y_range())
    }
    fn sash_fills(&self) -> Vec<Rect> {
        self.fills
            .iter()
            .filter(|(_, fill)| *fill == SASH_HOVER)
            .map(|(rect, _)| *rect)
            .collect()
    }
    fn text(&self, view: ViewId) -> String {
        self.store
            .documents()
            .snapshot(self.store.views().get(view).unwrap().document)
            .unwrap()
            .rope
            .to_string()
    }
}

fn text_in(shape: &egui::epaint::Shape, text: &mut Vec<String>) {
    match shape {
        egui::epaint::Shape::Text(shape) => text.push(shape.galley.text().into()),
        egui::epaint::Shape::Vec(shapes) => {
            for shape in shapes {
                text_in(shape, text);
            }
        }
        _ => {}
    }
}

fn definition_underlines(shape: &egui::epaint::Shape, underlines: &mut Vec<[egui::Pos2; 2]>) {
    match shape {
        egui::epaint::Shape::LineSegment { points, stroke }
            if stroke.color == Color32::LIGHT_BLUE =>
        {
            underlines.push(*points);
        }
        egui::epaint::Shape::Vec(shapes) => {
            for shape in shapes {
                definition_underlines(shape, underlines);
            }
        }
        _ => {}
    }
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
fn 참조_zone은_원본_제목과_미리보기와_행을_표시하고_다음_본문을_아래로_민다() {
    let mut f = Fixture::new(false);
    let (geometry, text) = f.frame(Vec::new(), None);
    assert!(
        text.iter().any(|text| text.contains("Definitions (2)")),
        "{text:?}"
    );
    assert!(text.iter().any(|text| text.contains("target")), "{text:?}");
    assert!(
        geometry.caret_rect("source\n".len()).unwrap().top()
            >= LINE_HEIGHT * (taide_native_ui::editor_locations::DEFAULT_LINES + 1.0)
    );
    f.provider.widget = None;
    let (geometry, _) = f.frame(Vec::new(), None);
    assert!(geometry.caret_rect("source\n".len()).unwrap().top() < LINE_HEIGHT * 2.0);
}

#[test]
fn 참조_peek의_목록_행과_제목_글자와_닫기는_원본처럼_손가락이고_제목_밖_머리는_화살표이며_분할선과_높이_조절은_mac_크기_조절_커서다()
 {
    const TITLE_PROBE: f32 = 12.0;
    let mut f = Fixture::new(false);
    f.context.set_os(egui::os::OperatingSystem::Mac);
    f.frame(Vec::new(), None);
    f.frame(Vec::new(), None);
    let body = f.body.unwrap();
    let rect = |f: &Fixture, id: Id| {
        f.context
            .read_response(id)
            .unwrap_or_else(|| panic!("{id:?} was not shown"))
            .rect
    };
    let close = rect(&f, body.with("location-close"));
    let title = rect(&f, body.with("location-title"));
    let row = rect(&f, body.with(("location-row", 1_usize)));
    let sash = rect(&f, body.with("location-sash"));
    let height = rect(&f, body.with("location-height"));
    let mut failures = Vec::new();
    for (name, position, expected) in [
        (
            "reference row",
            row.center(),
            egui::CursorIcon::PointingHand,
        ),
        (
            "title text",
            pos2(title.left() + TITLE_PROBE, title.center().y),
            egui::CursorIcon::PointingHand,
        ),
        (
            "header after the title",
            pos2(close.left() - close.width(), close.center().y),
            egui::CursorIcon::Default,
        ),
        ("close", close.center(), egui::CursorIcon::PointingHand),
        ("split sash", sash.center(), egui::CursorIcon::ResizeColumn),
        ("height sash", height.center(), egui::CursorIcon::ResizeRow),
    ] {
        f.frame(vec![Event::PointerMoved(position)], None);
        f.frame(Vec::new(), None);
        if f.cursor != expected {
            failures.push(format!("{name}: {:?}, expected {expected:?}", f.cursor));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 키보드_정의_hover는_포인터_없이_코드를_표시하고_다음_키에서_닫는다() {
    let mut f = Fixture::new(false);
    f.provider.widget = None;
    f.provider.available = true;
    f.frame(Vec::new(), None);
    f.provider.keyboard = Some(("keyboard-request".into(), 0));
    f.frame(Vec::new(), Some(f.body.unwrap()));
    let (_, text) = f.frame(Vec::new(), Some(f.body.unwrap()));
    assert!(
        text.iter().any(|text| text.contains("styled definition")),
        "{text:?}"
    );
    assert!(!text.iter().any(|text| text.contains("fallback definition")));
    assert!(f.provider.requested.is_empty());
    let (_, text) = f.frame(vec![key(Key::ArrowRight, Modifiers::NONE)], None);
    assert!(f.provider.keyboard.is_none());
    assert!(!text.iter().any(|text| text.contains("styled definition")));
    assert_eq!(
        f.store.views().get(f.source).unwrap().selection.selections[0].head,
        1
    );
}

#[test]
fn 참조_순환의_본문과_preview_포커스는_새_widget에서도_인계한다() {
    use taide_native_ui::editor_locations::Focus;
    for preview in [false, true] {
        let mut f = Fixture::new(false);
        f.frame(Vec::new(), None);
        let original = if preview {
            f.provider.focus.unwrap()
        } else {
            f.body.unwrap()
        };
        f.frame(vec![key(Key::F4, Modifiers::NONE)], Some(original));
        assert_eq!(
            f.provider.widget.as_ref().unwrap().focus.unwrap().1,
            if preview { Focus::Preview } else { Focus::Body }
        );
        f.provider.widget.as_mut().unwrap().token = "transferred".into();
        f.frame(Vec::new(), None);
        assert_eq!(f.context.memory(|memory| memory.focused()), Some(original));
        let tree = f.body.unwrap().with("location-tree");
        f.frame(Vec::new(), Some(tree));
        f.frame(Vec::new(), None);
        assert_eq!(f.context.memory(|memory| memory.focused()), Some(tree));
    }
}

#[test]
fn 트리_연속_키와_옆_열기_및_escape_뒤_본문_입력은_순서를_보존한다() {
    let mut f = Fixture::new(false);
    f.frame(Vec::new(), None);
    f.frame(
        vec![
            key(Key::ArrowDown, Modifiers::NONE),
            key(Key::Enter, Modifiers::COMMAND),
        ],
        None,
    );
    assert_eq!(f.provider.opened, vec![(1, true)]);
    f.frame(
        vec![
            key(Key::ArrowUp, Modifiers::NONE),
            key(Key::ArrowDown, Modifiers::NONE),
            Event::Text("ignored".into()),
        ],
        None,
    );
    assert_eq!(f.provider.widget.as_ref().unwrap().selected, Some(1));
    assert_eq!(f.text(f.source), "source\nsecond\nthird\nend");
    f.frame(
        vec![key(Key::Escape, Modifiers::NONE), Event::Text("x".into())],
        None,
    );
    assert!(f.provider.widget.is_none());
    assert_eq!(f.text(f.source), "xsource\nsecond\nthird\nend");
}

#[test]
fn 참조_트리의_접힌_파일은_화살표로_숨은_자식_대신_다음_파일을_선택한다() {
    let mut f = Fixture::new(false);
    let targets = f.provider.widget.as_ref().unwrap().model.targets().to_vec();
    let targets = ["file:///synthetic/a.rs", "file:///synthetic/b.rs"]
        .into_iter()
        .flat_map(|uri| {
            targets.iter().cloned().map(move |mut target| {
                target.uri = uri.parse().unwrap();
                target
            })
        })
        .collect();
    f.provider.widget.as_mut().unwrap().model = Arc::new(Locations::new(targets));
    f.frame(Vec::new(), None);
    f.frame(
        vec![
            key(Key::ArrowLeft, Modifiers::NONE),
            key(Key::ArrowLeft, Modifiers::NONE),
        ],
        None,
    );
    f.frame(vec![key(Key::ArrowDown, Modifiers::NONE)], None);
    assert_eq!(f.provider.widget.as_ref().unwrap().selected, Some(0));
    f.frame(vec![key(Key::ArrowRight, Modifiers::NONE)], None);
    assert_eq!(f.provider.widget.as_ref().unwrap().selected, Some(2));
    f.frame(vec![key(Key::ArrowDown, Modifiers::NONE)], None);
    assert_eq!(f.provider.widget.as_ref().unwrap().selected, Some(3));
    f.frame(vec![key(Key::ArrowDown, Modifiers::NONE)], None);
    assert_eq!(f.provider.widget.as_ref().unwrap().selected, Some(3));
    f.frame(vec![key(Key::F4, Modifiers::NONE)], None);
    assert_eq!(f.provider.widget.as_ref().unwrap().selected, Some(0));
}

#[test]
fn 미리보기_편집은_읽기전용_원본문과_다른_문서를_공유하고_본문으로_새지_않는다() {
    let mut f = Fixture::new(true);
    f.frame(Vec::new(), None);
    let preview = f.provider.focus.unwrap();
    f.frame(vec![Event::Text("x".into())], Some(preview));
    assert_eq!(f.text(f.provider.view), "xdef\n  \u{1f600}target\nend");
    assert_eq!(f.text(f.source), "source\nsecond\nthird\nend");
    assert!(
        f.store
            .documents()
            .snapshot(f.provider.document)
            .unwrap()
            .dirty
    );
    f.frame(vec![key(Key::F12, Modifiers::SHIFT)], Some(preview));
    assert_eq!(f.provider.widget.as_ref().unwrap().selected, Some(1));
}

#[test]
fn 빈_참조는_no_results를_표시하고_외부_본문_키는_위젯에서_소비하지_않는다() {
    let mut f = Fixture::new(false);
    f.provider.widget.as_mut().unwrap().model = Arc::new(Locations::default());
    f.provider.widget.as_mut().unwrap().selected = None;
    let (_, text) = f.frame(Vec::new(), None);
    assert!(text.iter().any(|text| text == "No results"));
    let body = f.body.unwrap();
    f.frame(vec![Event::Text("x".into())], Some(body));
    assert_eq!(f.text(f.source), "xsource\nsecond\nthird\nend");
}

fn pointer(point: egui::Pos2, pressed: bool, modifiers: Modifiers) -> Event {
    Event::PointerButton {
        pos: point,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers,
    }
}

#[test]
fn 참조_peek의_빈_곳을_누르고_끌어도_본문은_누름과_이어_친_글자를_받지_않고_목록이_초점을_받는다() {
    const INSET: f32 = 4.0;
    const DRAG: Vec2 = vec2(0.0, -40.0);
    for place in ["location-tree", "header"] {
        let mut f = Fixture::new(false);
        f.frame(Vec::new(), None);
        let source = f.text(f.source);
        let selection = f.store.views().get(f.source).unwrap().selection.clone();
        let tree = f.response("location-tree").unwrap();
        let point = if place == "header" {
            f.shown("location-close").left_center() - vec2(INSET, 0.0)
        } else {
            tree.rect.right_bottom() - vec2(INSET, 4.0 * INSET)
        };
        f.context
            .memory_mut(|memory| memory.request_focus(f.body.unwrap()));
        f.frame(vec![Event::PointerMoved(point)], None);
        f.frame(vec![pointer(point, true, Modifiers::NONE)], None);
        f.frame(vec![Event::PointerMoved(point + DRAG)], None);
        f.frame(vec![pointer(point + DRAG, false, Modifiers::NONE)], None);
        assert_eq!(
            f.context.memory(|memory| memory.focused()),
            Some(tree.id),
            "{place}"
        );
        f.frame(vec![Event::Text("zz".into())], None);
        assert_eq!(f.text(f.source), source, "{place}");
        assert_eq!(
            f.store.views().get(f.source).unwrap().selection,
            selection,
            "{place}"
        );
        f.frame(vec![key(Key::ArrowDown, Modifiers::NONE)], None);
        assert_eq!(
            f.provider.widget.as_ref().unwrap().selected,
            Some(1),
            "{place}"
        );
        f.frame(vec![key(Key::Enter, Modifiers::NONE)], None);
        assert_eq!(f.text(f.source), source, "{place}");
        assert!(!f.provider.opened.is_empty(), "{place}");
    }
}

fn sticky_point(fixture: &mut Fixture, geometry: &EditorGeometry) -> egui::Pos2 {
    let width = fixture.context.fonts_mut(|fonts| {
        fonts
            .layout_no_wrap("so".into(), FontId::monospace(FONT_SIZE), Color32::WHITE)
            .size()
            .x
    });
    pos2(
        geometry.content_rect.left() + width,
        geometry.rect.top() + STICKY_POINTER_OFFSET,
    )
}

#[test]
fn sticky_definition_고정_줄의_정의_밑줄은_실제_표시_줄에서_그려지고_해제된다() {
    let mut fixture = Fixture::sticky(false);
    fixture.context.set_os(egui::os::OperatingSystem::Mac);
    let (geometry, _) = fixture.frame(Vec::new(), None);
    fixture.frame(Vec::new(), None);
    let point = sticky_point(&mut fixture, &geometry);
    let modifiers = Modifiers::MAC_CMD | Modifiers::COMMAND;
    let (_, text) = fixture.frame_modifiers(vec![Event::PointerMoved(point)], None, modifiers);
    assert_eq!(fixture.underlines.len(), 1);
    let points = fixture.underlines[0];
    let width = fixture.context.fonts_mut(|fonts| {
        fonts
            .layout_no_wrap(
                "source".into(),
                FontId::monospace(FONT_SIZE),
                Color32::WHITE,
            )
            .size()
            .x
    });
    assert!((points[0].x - geometry.content_rect.left()).abs() < UNDERLINE_TOLERANCE);
    assert!((points[1].x - points[0].x - width).abs() < UNDERLINE_TOLERANCE);
    assert!(points[0].y >= geometry.rect.top() && points[0].y < geometry.rect.top() + LINE_HEIGHT);
    assert!(!text.iter().any(|value| value.contains("styled definition")));
    fixture.frame(vec![Event::PointerMoved(point)], None);
    assert!(fixture.underlines.is_empty());
}

#[test]
fn sticky_definition_고정_줄의_정의_클릭은_여백_드래그_미지원과_스크롤_변화를_거절한다() {
    for invalidation in [
        "gutter",
        "margin",
        "outside",
        "drag",
        "unsupported",
        "scroll",
    ] {
        let mut fixture = Fixture::sticky(false);
        fixture.context.set_os(egui::os::OperatingSystem::Mac);
        fixture.provider.available = invalidation != "unsupported";
        let (geometry, _) = fixture.frame(Vec::new(), None);
        fixture.frame(Vec::new(), None);
        let text_point = sticky_point(&mut fixture, &geometry);
        let point = match invalidation {
            "gutter" => pos2(geometry.gutter_rect.center().x, text_point.y),
            "margin" => pos2(
                geometry.content_rect.right() - STICKY_POINTER_OFFSET,
                text_point.y,
            ),
            "outside" => pos2(text_point.x, geometry.rect.top() - STICKY_POINTER_OFFSET),
            _ => text_point,
        };
        let modifiers = Modifiers::MAC_CMD | Modifiers::COMMAND;
        fixture.frame_modifiers(
            vec![Event::PointerMoved(point), pointer(point, true, modifiers)],
            None,
            modifiers,
        );
        let up = if invalidation == "drag" {
            pos2(geometry.content_rect.left(), point.y)
        } else {
            point
        };
        if invalidation == "scroll" {
            let mut current = fixture.store.views().get(fixture.source).unwrap().clone();
            current.scroll.y += LINE_HEIGHT;
            fixture
                .store
                .set_view_state(
                    fixture.source,
                    current.selection,
                    current.scroll,
                    current.folds,
                )
                .unwrap();
        }
        fixture.frame_modifiers(vec![pointer(up, false, modifiers)], None, modifiers);
        assert!(
            !fixture
                .provider
                .requested
                .iter()
                .any(|(_, mode)| *mode != Mode::Hover),
            "{invalidation}"
        );
    }
}

#[test]
fn sticky_definition_고정_줄의_플랫폼_정의_클릭은_가려진_본문이_아닌_원본_열을_요청한다() {
    for os in [
        egui::os::OperatingSystem::Mac,
        egui::os::OperatingSystem::Windows,
        egui::os::OperatingSystem::Nix,
    ] {
        for read_only in [false, true] {
            for side in [false, true] {
                let mut fixture = Fixture::sticky(read_only);
                fixture.context.set_os(os);
                let (geometry, _) = fixture.frame(Vec::new(), None);
                fixture.frame(Vec::new(), None);
                assert_eq!(geometry.scroll.y, STICKY_SCROLL_TOP);
                let point = sticky_point(&mut fixture, &geometry);
                let modifiers = Modifiers {
                    ctrl: !os.is_mac(),
                    mac_cmd: os.is_mac(),
                    command: true,
                    alt: side,
                    ..Modifiers::NONE
                };
                let before = fixture.text(fixture.source);
                let selection = fixture
                    .store
                    .views()
                    .get(fixture.source)
                    .unwrap()
                    .selection
                    .clone();
                fixture.frame_modifiers(
                    vec![Event::PointerMoved(point), pointer(point, true, modifiers)],
                    None,
                    modifiers,
                );
                fixture.frame_modifiers(vec![pointer(point, false, modifiers)], None, modifiers);
                assert_eq!(
                    fixture
                        .provider
                        .requested
                        .iter()
                        .filter(|(_, mode)| *mode != Mode::Hover)
                        .copied()
                        .collect::<Vec<_>>(),
                    vec![(STICKY_COLUMN, if side { Mode::Aside } else { Mode::GoTo })],
                    "{os:?}/{read_only}/{side}"
                );
                assert!(
                    fixture
                        .provider
                        .requested
                        .iter()
                        .any(|(byte, mode)| *byte == STICKY_COLUMN && *mode == Mode::Hover)
                );
                assert_eq!(fixture.text(fixture.source), before);
                assert_eq!(
                    fixture.store.views().get(fixture.source).unwrap().selection,
                    selection
                );
            }
        }
    }
}

#[test]
fn 정의_클릭은_플랫폼_보조키와_눌렀던_본문_줄을_확인한다() {
    for os in [
        egui::os::OperatingSystem::Mac,
        egui::os::OperatingSystem::Windows,
        egui::os::OperatingSystem::Nix,
    ] {
        for side in [false, true] {
            let mut f = Fixture::new(true);
            f.context.set_os(os);
            f.provider.widget = None;
            f.provider.available = true;
            let (geometry, _) = f.frame(Vec::new(), None);
            let point = geometry.caret_rect(2).unwrap().center();
            let modifiers = Modifiers {
                ctrl: !os.is_mac(),
                mac_cmd: os.is_mac(),
                command: true,
                alt: side,
                ..Modifiers::NONE
            };
            f.frame_modifiers(
                vec![Event::PointerMoved(point), pointer(point, true, modifiers)],
                None,
                modifiers,
            );
            assert!(
                !f.provider
                    .requested
                    .iter()
                    .any(|(_, mode)| *mode != Mode::Hover)
            );
            f.frame_modifiers(vec![pointer(point, false, modifiers)], None, modifiers);
            assert_eq!(
                f.provider
                    .requested
                    .iter()
                    .filter(|(_, mode)| *mode != Mode::Hover)
                    .copied()
                    .collect::<Vec<_>>(),
                vec![(2, if side { Mode::Aside } else { Mode::GoTo })]
            );
            assert_eq!(f.text(f.source), "source\nsecond\nthird\nend");
        }
    }
}

#[test]
fn 정의_클릭은_글자를_덮은_위젯_위에서_누르면_정의로_가지_않는다() {
    const COVER: Vec2 = vec2(40.0, 10.0);
    let mut f = Fixture::new(false);
    f.context.set_os(egui::os::OperatingSystem::Mac);
    f.provider.widget = None;
    f.provider.available = true;
    let (geometry, _) = f.frame(Vec::new(), None);
    let point = geometry.caret_rect(2).unwrap().center();
    let modifiers = Modifiers::MAC_CMD | Modifiers::COMMAND;
    for (widgets, expected) in [
        (vec![Rect::from_center_size(point, COVER)], Vec::new()),
        (Vec::new(), vec![(2, Mode::GoTo)]),
    ] {
        f.presentation.options.overlay_widgets = widgets;
        f.frame(Vec::new(), None);
        for pressed in [true, false] {
            f.frame_modifiers(
                vec![
                    Event::PointerMoved(point),
                    pointer(point, pressed, modifiers),
                ],
                None,
                modifiers,
            );
        }
        let requested = f.provider.requested.iter();
        assert_eq!(
            requested
                .filter(|(_, mode)| *mode != Mode::Hover)
                .copied()
                .collect::<Vec<_>>(),
            expected
        );
    }
}

#[test]
fn 정의_클릭은_나중에_누른_보조키_다른줄_여백_미지원과_스크롤_변경을_거절한다() {
    for invalidation in [
        "late-modifier",
        "other-line",
        "margin",
        "unsupported",
        "scroll",
        "edited",
        "selection",
        "wrap",
        "drag",
    ] {
        let mut f = Fixture::new(false);
        f.context.set_os(egui::os::OperatingSystem::Mac);
        f.provider.widget = None;
        f.provider.available = invalidation != "unsupported";
        let (geometry, _) = f.frame(Vec::new(), None);
        let point = if invalidation == "margin" {
            pos2(
                geometry.content_rect.right() - 1.0,
                geometry.caret_rect(2).unwrap().center().y,
            )
        } else {
            geometry.caret_rect(2).unwrap().center()
        };
        let modifiers = Modifiers::MAC_CMD | Modifiers::COMMAND;
        let down = if invalidation == "late-modifier" {
            Modifiers::NONE
        } else {
            modifiers
        };
        f.frame_modifiers(
            vec![Event::PointerMoved(point), pointer(point, true, down)],
            None,
            down,
        );
        let up = if invalidation == "other-line" {
            geometry.caret_rect("source\nse".len()).unwrap().center()
        } else if invalidation == "drag" {
            geometry.caret_rect(4).unwrap().center()
        } else {
            point
        };
        if invalidation == "scroll" {
            let current = f.store.views().get(f.source).unwrap().clone();
            f.store
                .set_view_state(
                    f.source,
                    current.selection,
                    taide_native_editor::view::ScrollPosition { x: 1.0, y: 0.0 },
                    current.folds,
                )
                .unwrap();
        }
        if invalidation == "selection" {
            let current = f.store.views().get(f.source).unwrap().clone();
            f.store
                .set_view_state(
                    f.source,
                    taide_native_editor::view::SelectionSet {
                        primary: 0,
                        selections: vec![taide_native_editor::view::Selection {
                            anchor: 1,
                            head: 1,
                        }],
                    },
                    current.scroll,
                    current.folds,
                )
                .unwrap();
        }
        if invalidation == "wrap" {
            f.presentation.options.word_wrap = true;
        }
        if invalidation == "edited" {
            let document = f.store.views().get(f.source).unwrap().document;
            f.store
                .apply(
                    document,
                    taide_native_editor::store::Transaction {
                        revision: 0,
                        edits: vec![taide_native_editor::document::Edit {
                            bytes: 0..0,
                            text: "x".into(),
                        }],
                        group: taide_native_editor::document::UndoGroup(0),
                        origin: Some(f.source),
                        selection_after: None,
                    },
                )
                .unwrap();
        }
        f.frame_modifiers(
            vec![Event::PointerMoved(up), pointer(up, false, modifiers)],
            None,
            modifiers,
        );
        assert!(
            !f.provider
                .requested
                .iter()
                .any(|(_, mode)| *mode != Mode::Hover),
            "{invalidation}: {:?}",
            f.provider.requested
        );
        if invalidation == "unsupported" {
            assert!(f.provider.requested.is_empty());
        }
    }
}

fn long_source(f: &mut Fixture) {
    const SOURCE_LINES: usize = 100;
    let document = f.store.views().get(f.source).unwrap().document;
    let snapshot = f.store.documents().snapshot(document).unwrap();
    let text = (0..SOURCE_LINES)
        .map(|line| format!("line{line:03}\n"))
        .collect();
    f.store
        .apply(
            document,
            taide_native_editor::store::Transaction {
                revision: snapshot.revision,
                edits: vec![taide_native_editor::document::Edit {
                    bytes: 0..snapshot.rope.len_bytes(),
                    text,
                }],
                group: taide_native_editor::document::UndoGroup(0),
                origin: Some(f.source),
                selection_after: Some(taide_native_editor::view::SelectionSet {
                    primary: 0,
                    selections: vec![taide_native_editor::view::Selection { anchor: 0, head: 0 }],
                }),
            },
        )
        .unwrap();
}

#[test]
fn 이동_reveal은_화면밖_줄을_원본_상단_간격으로_드러내고_이미_보이는_줄은_보존한다() {
    const TARGET_LINE: usize = 60;
    const TOP_LINES: f32 = 5.0;
    const TOP_RATIO: f32 = 0.2;
    let mut f = Fixture::new(false);
    f.provider.widget = None;
    long_source(&mut f);
    f.frame(Vec::new(), None);
    let current = f.store.views().get(f.source).unwrap().clone();
    let document = f.store.documents().snapshot(current.document).unwrap();
    let byte = document.rope.line_to_byte(TARGET_LINE);
    f.store
        .set_view_state(
            f.source,
            taide_native_editor::view::SelectionSet {
                primary: 0,
                selections: vec![taide_native_editor::view::Selection {
                    anchor: byte,
                    head: byte,
                }],
            },
            current.scroll,
            current.folds,
        )
        .unwrap();
    f.store
        .request_selection_reveal_near_top(f.source, byte..byte)
        .unwrap();
    let (geometry, _) = f.frame(Vec::new(), None);
    let gap = (LINE_HEIGHT * TOP_LINES).max(geometry.rect.height() * TOP_RATIO);
    assert!((geometry.caret_rect(byte).unwrap().top() - geometry.rect.top() - gap).abs() < 1.0);
    let scroll = geometry.scroll;
    f.store
        .request_selection_reveal_near_top(f.source, byte..byte)
        .unwrap();
    assert_eq!(f.frame(Vec::new(), None).0.scroll, scroll);
}

#[test]
fn 큰_참조_트리는_보이는_행만_읽고_트리_휠을_원본문에_전달하지_않는다() {
    const REFERENCES: u32 = 1000;
    const WHEEL_DELTA: f32 = -46.0;
    const READ_LIMIT: usize = 24;
    let mut f = Fixture::new(false);
    long_source(&mut f);
    let targets = (0..REFERENCES)
        .map(|index| {
            let range = Range::new(Position::new(index, 0), Position::new(index, 1));
            Target {
                uri: "file:///synthetic/target.rs".parse().unwrap(),
                range,
                selection: range,
                origin: None,
            }
        })
        .collect();
    f.provider.widget.as_mut().unwrap().model = Arc::new(Locations::new(targets));
    let (geometry, _) = f.frame(Vec::new(), None);
    f.provider.reads.set(0);
    let point = pos2(
        geometry.rect.right() - LINE_HEIGHT,
        geometry.rect.top() + LINE_HEIGHT * 4.0,
    );
    let (after, _) = f.frame(
        vec![
            Event::PointerMoved(point),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: vec2(0.0, WHEEL_DELTA),
                modifiers: Modifiers::NONE,
                phase: egui::TouchPhase::Move,
            },
        ],
        None,
    );
    assert_eq!(after.scroll, geometry.scroll);
    assert!(
        f.provider.reads.get() <= READ_LIMIT,
        "{} row reads",
        f.provider.reads.get()
    );
}

#[test]
fn 닫기_버튼의_키_동작은_후속_본문_입력에_포커스를_돌려준다() {
    for key in [Key::Enter, Key::Space] {
        let mut f = Fixture::new(false);
        f.frame(Vec::new(), None);
        let close = f.body.unwrap().with("location-close");
        f.frame(
            vec![
                Event::Key {
                    key,
                    physical_key: Some(key),
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                },
                Event::Text("x".into()),
            ],
            Some(close),
        );
        assert!(f.provider.widget.is_none());
        assert_eq!(f.text(f.source), "xsource\nsecond\nthird\nend");
    }
}

#[test]
fn 참조_peek_분할선은_원본_splitview_sash처럼_최소에서_e_resize_최대에서_w_resize를_끄는_동안과_놓은_뒤_hover에서_내고_그_사이에서는_양방향이다()
 {
    let far_left = pos2(0.0, 0.0);
    let far_right = pos2(SCREEN.x - 1.0, 0.0);
    let mut failures = Vec::new();
    for (os, middle) in [
        (
            egui::os::OperatingSystem::Mac,
            egui::CursorIcon::ResizeColumn,
        ),
        (
            egui::os::OperatingSystem::Windows,
            egui::CursorIcon::ResizeHorizontal,
        ),
    ] {
        let mut f = Fixture::new(false);
        f.context.set_os(os);
        f.frame(Vec::new(), None);
        f.frame(Vec::new(), None);
        let sash_id = f.body.unwrap().with("location-sash");
        let sash = |f: &Fixture| {
            f.context
                .read_response(sash_id)
                .expect("the split sash is shown")
                .rect
        };
        let mut check = |f: &Fixture, name: &str, expected: egui::CursorIcon| {
            if f.cursor != expected {
                failures.push(format!(
                    "{os:?} {name}: {:?}, expected {expected:?}",
                    f.cursor
                ));
            }
        };
        let start = sash(&f).center();
        f.frame(vec![Event::PointerMoved(start)], None);
        f.frame(Vec::new(), None);
        check(&f, "hover between the limits", middle);
        f.frame(vec![pointer(start, true, Modifiers::NONE)], None);
        for (name, x, expected) in [
            (
                "dragged past the minimum",
                far_left.x,
                egui::CursorIcon::ResizeEast,
            ),
            ("dragged back between the limits", start.x, middle),
            (
                "dragged past the maximum",
                far_right.x,
                egui::CursorIcon::ResizeWest,
            ),
        ] {
            f.frame(vec![Event::PointerMoved(pos2(x, start.y))], None);
            check(&f, name, expected);
        }
        let released = pos2(far_right.x, start.y);
        f.frame(vec![pointer(released, false, Modifiers::NONE)], None);
        f.frame(Vec::new(), None);
        let at_maximum = sash(&f).center();
        f.frame(vec![Event::PointerMoved(at_maximum)], None);
        f.frame(Vec::new(), None);
        check(
            &f,
            "hover after a release at the maximum",
            egui::CursorIcon::ResizeWest,
        );
        f.frame(vec![pointer(at_maximum, true, Modifiers::NONE)], None);
        f.frame(vec![Event::PointerMoved(pos2(far_left.x, start.y))], None);
        f.frame(
            vec![pointer(pos2(far_left.x, start.y), false, Modifiers::NONE)],
            None,
        );
        f.frame(Vec::new(), None);
        let at_minimum = sash(&f).center();
        f.frame(vec![Event::PointerMoved(at_minimum)], None);
        f.frame(Vec::new(), None);
        check(
            &f,
            "hover after a release at the minimum",
            egui::CursorIcon::ResizeEast,
        );
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 참조_peek_분할선은_원본_splitview처럼_미리보기_200px과_목록_100px에서_멈추고_폭이_300px_이하면_꺼진다()
 {
    const PREVIEW_MINIMUM: f32 = 200.0;
    const TREE_MINIMUM: f32 = 100.0;
    const PIXEL: f32 = 1.0;
    let mut failures = Vec::new();
    for width in [1000.0, SCREEN.x, 340.0] {
        let mut f = Fixture::new(false);
        f.context.set_os(egui::os::OperatingSystem::Mac);
        f.screen.x = width;
        f.frame(Vec::new(), None);
        f.frame(Vec::new(), None);
        let body = f.peek_body();
        assert!(
            body.width() > PREVIEW_MINIMUM + TREE_MINIMUM,
            "{width}: {body:?}"
        );
        for (name, x, expected, cursor) in [
            (
                "minimum",
                0.0,
                body.left() + PREVIEW_MINIMUM,
                egui::CursorIcon::ResizeEast,
            ),
            (
                "maximum",
                width - PIXEL,
                body.right() - TREE_MINIMUM,
                egui::CursorIcon::ResizeWest,
            ),
        ] {
            let start = f.shown("location-sash").center();
            let end = pos2(x, start.y);
            f.frame(vec![Event::PointerMoved(start)], None);
            f.frame(vec![pointer(start, true, Modifiers::NONE)], None);
            f.frame(vec![Event::PointerMoved(end)], None);
            f.frame(Vec::new(), None);
            f.frame(Vec::new(), None);
            let sash = f.shown("location-sash").center().x;
            if (sash - expected).abs() >= PIXEL {
                failures.push(format!("{width} {name}: {sash}, expected {expected}"));
            }
            if f.cursor != cursor {
                failures.push(format!(
                    "{width} {name}: {:?}, expected {cursor:?}",
                    f.cursor
                ));
            }
            f.frame(vec![pointer(end, false, Modifiers::NONE)], None);
        }
    }
    let mut f = Fixture::new(false);
    f.context.set_os(egui::os::OperatingSystem::Mac);
    f.frame(Vec::new(), None);
    f.frame(Vec::new(), None);
    let before = f.shown("location-sash");
    f.screen.x = PREVIEW_MINIMUM + TREE_MINIMUM;
    f.frame(Vec::new(), None);
    f.frame(Vec::new(), None);
    let body = f.peek_body();
    assert!(
        body.width() <= PREVIEW_MINIMUM + TREE_MINIMUM,
        "{body:?} still fits both minimums"
    );
    let tree = f.shown("location-tree");
    let divider = pos2(body.left() + PREVIEW_MINIMUM, body.center().y);
    if (tree.left() - divider.x).abs() > PIXEL || tree.right() > body.right() {
        failures.push(format!("narrow tree: {tree:?} in {body:?}"));
    }
    if f.response("location-sash").is_some() {
        failures.push("narrow: the split sash is still enabled".into());
    }
    f.frame(vec![Event::PointerMoved(divider)], None);
    f.frame(Vec::new(), None);
    if f.cursor == egui::CursorIcon::ResizeColumn
        || f.cursor == egui::CursorIcon::ResizeEast
        || f.cursor == egui::CursorIcon::ResizeWest
    {
        failures.push(format!("narrow: {:?}", f.cursor));
    }
    f.frame(vec![pointer(divider, true, Modifiers::NONE)], None);
    let end = pos2(body.left(), divider.y);
    f.frame(vec![Event::PointerMoved(end)], None);
    f.frame(vec![pointer(end, false, Modifiers::NONE)], None);
    f.screen.x = SCREEN.x;
    f.frame(Vec::new(), None);
    f.frame(Vec::new(), None);
    f.frame(Vec::new(), None);
    let after = f.shown("location-sash");
    if after != before {
        failures.push(format!(
            "narrow drag moved the ratio: {before:?} -> {after:?}"
        ));
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 참조_peek_높이_조절은_원본_zone_widget처럼_줄_단위로_6줄에서_34줄까지만_바뀐다() {
    const TALL: f32 = 900.0;
    const SHORT_LINES: f32 = 15.0;
    const GROWN_LINES: f32 = 8.0;
    const START: f32 = taide_native_ui::editor_locations::DEFAULT_LINES;
    let lines = |f: &Fixture| f.shown("location-height").bottom() / LINE_HEIGHT - 1.0;
    let mut failures = Vec::new();
    for (name, moves) in [
        ("less than a line", vec![(0.9, START), (-0.9, START)]),
        ("whole lines", vec![(1.5, START + 1.0), (-1.5, START - 1.0)]),
        ("up to 34", vec![(16.0, 34.0), (17.0, 34.0), (40.0, 34.0)]),
        ("down to 6", vec![(-12.0, 6.0), (-13.0, 6.0), (-40.0, 6.0)]),
        ("past the maximum at once", vec![(17.0, START)]),
        ("past the minimum at once", vec![(-13.0, START)]),
    ] {
        let mut f = Fixture::new(false);
        f.screen.y = TALL;
        f.frame(Vec::new(), None);
        f.frame(Vec::new(), None);
        assert_eq!(lines(&f), START);
        let start = f.shown("location-height").center();
        f.frame(vec![Event::PointerMoved(start)], None);
        f.frame(vec![pointer(start, true, Modifiers::NONE)], None);
        for (offset, expected) in moves {
            let to = start + vec2(0.0, offset * LINE_HEIGHT);
            f.frame(vec![Event::PointerMoved(to)], None);
            f.frame(Vec::new(), None);
            f.frame(Vec::new(), None);
            let shown = lines(&f);
            if (shown - expected).abs() > UNDERLINE_TOLERANCE {
                failures.push(format!(
                    "{name}: dragged {offset} lines shows {shown}, expected {expected}"
                ));
            }
        }
    }
    for (editor_lines, opened) in [(20.0, 16.0), (SHORT_LINES, 12.0)] {
        let mut f = Fixture::new(false);
        f.screen.y = editor_lines * LINE_HEIGHT;
        f.frame(Vec::new(), None);
        f.frame(Vec::new(), None);
        let shown = lines(&f);
        if shown != opened {
            failures.push(format!(
                "an editor of {editor_lines} lines opens it with {shown}, expected {opened}"
            ));
        }
        let start = f.shown("location-height").center();
        f.frame(vec![Event::PointerMoved(start)], None);
        f.frame(vec![pointer(start, true, Modifiers::NONE)], None);
        let to = start + vec2(0.0, GROWN_LINES * LINE_HEIGHT);
        f.frame(vec![Event::PointerMoved(to)], None);
        f.frame(Vec::new(), None);
        f.frame(Vec::new(), None);
        let shown = lines(&f);
        if shown != opened + GROWN_LINES {
            failures.push(format!(
                "an editor of {editor_lines} lines: dragged {GROWN_LINES} lines shows {shown}"
            ));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 참조_peek의_분할선과_높이_조절은_원본_sash처럼_300ms_머문_뒤와_끄는_동안에만_hover_색이다() {
    const STEP: f64 = 0.1;
    const SETTLE_FRAMES: usize = 5;
    const NEAR: f32 = 3.0;
    let mut failures = Vec::new();
    for (name, across) in [
        ("location-sash", vec2(1.0, 0.0)),
        ("location-height", vec2(0.0, 1.0)),
    ] {
        let mut f = Fixture::new(false);
        f.presentation.options.sash_hover = Some(SASH_HOVER);
        f.frame_seconds = STEP;
        f.frame(Vec::new(), None);
        f.frame(Vec::new(), None);
        let sash = f.shown(name);
        let away = f.peek_body().left_top() + vec2(4.0, 4.0);
        let mut expect = |f: &Fixture, phase: &str, expected: &[Rect]| {
            let fills = f.sash_fills();
            if fills != expected {
                failures.push(format!("{name} {phase}: {fills:?}, expected {expected:?}"));
            }
        };
        expect(&f, "at rest", &[]);
        f.frame(
            vec![Event::PointerMoved(sash.center() - across * NEAR)],
            None,
        );
        for _ in 0..SETTLE_FRAMES {
            f.frame(Vec::new(), None);
        }
        expect(&f, "beside the sash", &[]);
        f.frame(vec![Event::PointerMoved(sash.center())], None);
        expect(&f, "entered", &[]);
        f.frame(Vec::new(), None);
        f.frame(Vec::new(), None);
        expect(&f, "200ms after entering", &[]);
        for _ in 0..SETTLE_FRAMES {
            f.frame(Vec::new(), None);
        }
        expect(&f, "hovered", &[sash]);
        f.frame(vec![Event::PointerMoved(away)], None);
        f.frame(Vec::new(), None);
        f.frame(Vec::new(), None);
        expect(&f, "left", &[]);
        f.frame(vec![Event::PointerMoved(sash.center())], None);
        f.frame(vec![pointer(sash.center(), true, Modifiers::NONE)], None);
        f.frame(Vec::new(), None);
        expect(&f, "pressed for 100ms", &[f.shown(name)]);
        f.frame(vec![Event::PointerMoved(away)], None);
        f.frame(Vec::new(), None);
        f.frame(Vec::new(), None);
        expect(&f, "dragged past its limit", &[f.shown(name)]);
        f.frame(vec![pointer(away, false, Modifiers::NONE)], None);
        f.frame(Vec::new(), None);
        f.frame(Vec::new(), None);
        expect(&f, "released away from it", &[]);
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

const TITLE_LEFT: f32 = 20.0;
const TITLE_SIZE: f32 = 13.0;
const DESCRIPTION_SIZE: f32 = 11.7;
const ROW_TEXT_LEFT: f32 = 30.0;
const NESTED_TEXT_LEFT: f32 = 38.0;
const TWISTIE_CENTER: f32 = 19.0;
const ROW_HEIGHT: f32 = 23.0;
const BADGE_RIGHT: f32 = 12.0;
const BADGE_SIZE: f32 = 18.0;
const BADGE_RADIUS: u8 = 11;
const TWISTIE_OPEN: &str = "\u{eab4}";
const TWISTIE_CLOSED: &str = "\u{eab6}";

impl Fixture {
    fn texts(&self) -> Vec<egui::epaint::TextShape> {
        fn collect(shape: &egui::epaint::Shape, texts: &mut Vec<egui::epaint::TextShape>) {
            match shape {
                egui::epaint::Shape::Text(text) => texts.push(text.clone()),
                egui::epaint::Shape::Vec(shapes) => {
                    shapes.iter().for_each(|shape| collect(shape, texts));
                }
                _ => {}
            }
        }
        let mut texts = Vec::new();
        for shape in &self.shapes {
            collect(&shape.shape, &mut texts);
        }
        texts
    }

    fn painted(&self, matches: impl Fn(&str) -> bool) -> egui::epaint::TextShape {
        self.texts()
            .into_iter()
            .find(|text| matches(&text.galley.job.text))
            .unwrap_or_else(|| {
                panic!(
                    "text was not painted: {:?}",
                    self.texts()
                        .iter()
                        .map(|text| text.galley.job.text.clone())
                        .collect::<Vec<_>>()
                )
            })
    }

    fn lines(&self, color: Color32) -> Vec<[egui::Pos2; 2]> {
        self.shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                egui::Shape::LineSegment { points, stroke } if stroke.color == color => {
                    Some(*points)
                }
                _ => None,
            })
            .collect()
    }
}

fn text_rect(text: &egui::epaint::TextShape) -> Rect {
    text.galley.rect.translate(text.pos.to_vec2())
}

fn near(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() <= 0.5,
        "actual={actual}, expected={expected}"
    );
}

#[test]
fn 참조_peek의_파란_선은_원본처럼_위와_아래와_제목_아래에만_있다() {
    let mut f = Fixture::new(false);
    f.frame(Vec::new(), None);
    f.frame(Vec::new(), None);
    let bottom = f.shown("location-height");
    let tree = f.shown("location-tree");
    let lines = f.lines(Color32::BLUE);
    assert!(
        lines.iter().all(|[start, end]| start.y == end.y),
        "{lines:?}"
    );
    let mut heights = lines.iter().map(|[start, _]| start.y).collect::<Vec<_>>();
    heights.sort_by(f32::total_cmp);
    assert_eq!(heights.len(), 3, "{lines:?}");
    near(heights[1], tree.top() - PEEK_BORDER / 2.0);
    near(heights[2], bottom.bottom() - PEEK_BORDER / 2.0);
    for [start, end] in lines {
        near(start.x, bottom.left());
        near(end.x, bottom.right());
    }
    assert!(!f.shapes.iter().any(|shape| matches!(
        &shape.shape,
        egui::Shape::Rect(rect) if rect.stroke.color == Color32::BLUE && rect.stroke.width > 0.0
    )));
}

#[test]
fn 참조_peek의_제목은_원본처럼_20px에서_시작하고_붙임표_뒤에_개수를_쓴다() {
    let mut f = Fixture::new(false);
    f.frame(Vec::new(), None);
    f.frame(Vec::new(), None);
    let title = f.painted(|text| text.starts_with("target.rs"));
    near(
        text_rect(&title).left(),
        f.shown("location-height").left() + TITLE_LEFT,
    );
    assert_eq!(title.galley.job.text, "target.rs/synthetic-Definitions (2)");
    let sections = &title.galley.job.sections;
    let sizes = sections
        .iter()
        .map(|section| section.format.font_id.size)
        .collect::<Vec<_>>();
    assert_eq!(
        sizes,
        [TITLE_SIZE, DESCRIPTION_SIZE, TITLE_SIZE, TITLE_SIZE]
    );
    near(sections[1].leading_space, DESCRIPTION_SIZE / 2.0);
    near(sections[2].leading_space, TITLE_SIZE * 0.3);
    near(sections[3].leading_space, TITLE_SIZE * 0.3);
}

#[test]
fn 참조_행은_원본처럼_화면_글꼴_13px로_30px에서_시작하고_여러_줄을_한_줄로_줄인다() {
    let mut f = Fixture::new(false);
    let mut targets = f.provider.widget.as_ref().unwrap().model.targets().to_vec();
    targets[1].range = Range::new(Position::new(0, 1), Position::new(2, 1));
    targets[1].selection = targets[1].range;
    f.provider.widget.as_mut().unwrap().model = Arc::new(Locations::new(targets));
    f.frame(Vec::new(), None);
    f.frame(Vec::new(), None);
    let tree = f.shown("location-tree");
    let first = f.painted(|text| text == "def");
    near(text_rect(&first).left(), tree.left() + ROW_TEXT_LEFT);
    let row = f.painted(|text| text == "def \u{1f600}target end");
    assert!(text_rect(&row).height() < ROW_HEIGHT);
    let font = &row.galley.job.sections[0].format.font_id;
    assert_eq!(*font, FontId::proportional(TITLE_SIZE));
    let highlighted = row
        .galley
        .job
        .sections
        .iter()
        .filter(|section| section.format.background == Color32::YELLOW)
        .map(|section| {
            let bytes = egui::epaint::text::ByteRangeExt::as_usize(&section.byte_range);
            &row.galley.job.text[bytes]
        })
        .collect::<String>();
    assert_eq!(highlighted, "ef \u{1f600}target e");
}

#[test]
fn 칸보다_긴_참조_행은_원본처럼_말줄임표로_끝난다() {
    let text = format!("def\n  \u{1f600}target{}\nend", " long".repeat(40));
    let mut f = Fixture::with_target(false, "first\nsecond\nthird", &text);
    f.frame(Vec::new(), None);
    f.frame(Vec::new(), None);
    let tree = f.shown("location-tree");
    let row = f.painted(|text| text.starts_with("\u{1f600}target long"));
    assert!(row.galley.elided);
    assert!(text_rect(&row).right() <= tree.right());
    assert!(!f.painted(|text| text == "def").galley.elided);
}

#[test]
fn 파일_묶음_행은_원본처럼_펼침_화살표와_흐린_폴더와_오른쪽_개수_배지를_그린다() {
    let mut f = Fixture::new(false);
    let targets = f.provider.widget.as_ref().unwrap().model.targets().to_vec();
    let targets = ["file:///synthetic/a.rs", "file:///synthetic/b.rs"]
        .into_iter()
        .flat_map(|uri| {
            targets.iter().cloned().map(move |mut target| {
                target.uri = uri.parse().unwrap();
                target
            })
        })
        .collect();
    f.provider.widget.as_mut().unwrap().model = Arc::new(Locations::new(targets));
    f.frame(Vec::new(), None);
    f.frame(Vec::new(), None);
    let tree = f.shown("location-tree");
    let row = Rect::from_min_size(tree.min, vec2(tree.width(), ROW_HEIGHT));
    let in_row = |text: &str| {
        f.texts()
            .into_iter()
            .find(|shape| shape.galley.job.text == text && row.contains(text_rect(shape).center()))
            .unwrap_or_else(|| panic!("{text} is not in the first row"))
    };
    near(
        text_rect(&in_row(TWISTIE_OPEN)).center().x,
        row.left() + TWISTIE_CENTER,
    );
    let label = in_row("target.rs/synthetic");
    near(text_rect(&label).left(), row.left() + ROW_TEXT_LEFT);
    let sections = &label.galley.job.sections;
    assert_eq!(sections[0].format.color, Color32::WHITE);
    assert_eq!(sections[1].format.font_id.size, DESCRIPTION_SIZE);
    near(sections[1].leading_space, DESCRIPTION_SIZE / 2.0);
    let count = in_row("2");
    let badge = f
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Rect(rect)
                if rect.corner_radius == egui::CornerRadius::same(BADGE_RADIUS) =>
            {
                Some(rect.rect)
            }
            _ => None,
        })
        .expect("the count badge");
    near(badge.right(), row.right() - BADGE_RIGHT);
    near(badge.width(), BADGE_SIZE);
    near(badge.height(), BADGE_SIZE);
    near(text_rect(&count).center().x, badge.center().x);
    let nested = f.painted(|text| text == "def");
    near(text_rect(&nested).left(), row.left() + NESTED_TEXT_LEFT);
    f.frame(vec![key(Key::ArrowLeft, Modifiers::NONE)], None);
    f.frame(vec![key(Key::ArrowLeft, Modifiers::NONE)], None);
    f.frame(Vec::new(), None);
    assert!(
        f.texts()
            .iter()
            .any(|text| text.galley.job.text == TWISTIE_CLOSED)
    );
}

#[test]
fn 참조_peek_제목의_작은_폴더_글자는_원본처럼_이름과_같은_baseline에_놓인다() {
    let mut f = Fixture::new(false);
    f.frame(Vec::new(), None);
    f.frame(Vec::new(), None);
    let title = f.painted(|text| text.starts_with("target.rs"));
    let baselines = title.galley.rows[0]
        .glyphs
        .iter()
        .map(|glyph| glyph.pos.y)
        .collect::<Vec<_>>();
    assert!(
        baselines.iter().all(|baseline| *baseline == baselines[0]),
        "{baselines:?}"
    );
}
