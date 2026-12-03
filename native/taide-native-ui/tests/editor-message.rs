#![cfg(feature = "native-host")]

use egui::epaint::ClippedShape;
use egui::{
    Color32, Context, Event, FontId, Id, ImeEvent, Key, Modifiers, RawInput, Rect, Shape, pos2,
    vec2,
};
use taide_model::file::{EditorConfigOptions, FileSizeTier, OpenedFile};
use taide_model::ids::{PaneId, TabId};
use taide_native_editor::document::DocumentId;
use taide_native_editor::store::{EditorLimits, EditorStore};
use taide_native_editor::symbol_locations::Kind;
use taide_native_editor::view::{Selection, SelectionSet, ViewId, ViewKey};
use taide_native_ui::editor_message::{Colors, Messages, READ_ONLY_EDITOR};
use taide_native_ui::editor_surface::{EditorAppearance, EditorOutput, NativeEditor};

const LINE: &str = "abcdefghijklmnopqrstuvwxyz";
const LINES: usize = 14;
const ANCHOR_LINE: usize = 5;
const ANCHOR_COLUMN: usize = 20;
const SCREEN: egui::Vec2 = vec2(800.0, 400.0);
const FONT_SIZE: f32 = 14.0;
const LINE_HEIGHT: f32 = 20.0;
const PADDING: f32 = 8.0;
const DOCUMENT_LIMIT: usize = 2;
const VIEW_LIMIT: usize = 2;
const HISTORY_LIMIT: usize = 16;
const BYTE_LIMIT: usize = 64 * 1024;
const FRAME_STEP: f64 = 1.0 / 60.0;
const FADE_IN: f64 = 0.15;
const FADE_OUT: f64 = 0.1;
const MARGIN_LEFT: f32 = 6.0;
const ANCHOR_SIZE: f32 = 8.0;
const ANCHOR_TIP: f32 = 10.0;
const PAGE_LEFT_PADDING: f32 = 15.0;
const POINTER_INSET: f32 = 1.0;
const TOLERANCE: f32 = 0.001;
const ALERT_REPEATS: usize = 3;
const COLORS: Colors = Colors {
    background: Color32::DARK_GRAY,
    foreground: Color32::WHITE,
    border: Color32::BLUE,
};

fn text() -> String {
    vec![LINE; LINES].join("\n")
}

fn byte(line: usize, column: usize) -> usize {
    line * (LINE.len() + 1) + column
}

struct Fixture {
    context: Context,
    store: EditorStore,
    document: DocumentId,
    view: ViewId,
    editor: NativeEditor,
    messages: Messages,
    body: Option<Id>,
    time: f64,
    shapes: Vec<ClippedShape>,
    accesskit: Option<egui::accesskit::TreeUpdate>,
    is_enabled: bool,
}

fn assert_near(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() < TOLERANCE,
        "{actual} != {expected}"
    );
}

fn assert_point(actual: egui::Pos2, expected: egui::Pos2) {
    assert_near(actual.x, expected.x);
    assert_near(actual.y, expected.y);
}

impl Fixture {
    fn new(read_only: bool) -> Self {
        let mut store = EditorStore::new(EditorLimits {
            max_documents: DOCUMENT_LIMIT,
            max_views: VIEW_LIMIT,
            max_undo_groups: HISTORY_LIMIT,
            max_document_bytes: BYTE_LIMIT,
        })
        .unwrap();
        let content = text();
        let document = store
            .open_file(
                "/synthetic/message.rs".into(),
                OpenedFile {
                    path: "/synthetic/message.rs".into(),
                    byte_size: u32::try_from(content.len()).unwrap(),
                    content,
                    language_id: "rust".into(),
                    line_count: u32::try_from(LINES).unwrap(),
                    tier: FileSizeTier::Normal,
                    read_only,
                    encoding_lossy: false,
                    modified_ms: 1.0,
                    editor_config: EditorConfigOptions::default(),
                },
            )
            .unwrap();
        let view = store
            .attach_view(
                ViewKey {
                    window: "main".into(),
                    pane: PaneId::new(),
                    tab: TabId::new(),
                },
                document,
            )
            .unwrap();
        Self {
            context: Context::default(),
            store,
            document,
            view,
            editor: NativeEditor {
                appearance: EditorAppearance {
                    font: FontId::monospace(FONT_SIZE),
                    line_height: LINE_HEIGHT,
                    horizontal_padding: PADDING,
                    background: Color32::BLACK,
                    foreground: Color32::WHITE,
                    muted: Color32::GRAY,
                    selection: Color32::BLUE,
                    cursor: Color32::WHITE,
                    current_line: Color32::TRANSPARENT,
                    line_numbers: true,
                    indent: "    ".into(),
                },
            },
            messages: Messages::default(),
            body: None,
            time: 0.0,
            shapes: Vec::new(),
            accesskit: None,
            is_enabled: true,
        }
    }

    fn select(&mut self, anchor: usize, head: usize) {
        let current = self.store.views().get(self.view).unwrap().clone();
        self.store
            .set_view_state(
                self.view,
                SelectionSet {
                    primary: 0,
                    selections: vec![Selection { anchor, head }],
                },
                current.scroll,
                current.folds,
            )
            .unwrap();
    }

    fn open(&mut self, text: &str) {
        self.messages
            .open(&mut self.store, self.view, text.into())
            .unwrap();
    }

    fn frame_at(&mut self, time: f64, events: Vec<Event>, is_shown: bool) -> EditorOutput {
        self.time = time;
        let mut rendered = None;
        let mut output = self.context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
                time: Some(time),
                events,
                ..Default::default()
            },
            |ui| {
                if !self.is_enabled {
                    ui.disable();
                }
                if is_shown {
                    self.messages.close_on_escape(ui, self.view, self.body);
                }
                let shown = self
                    .editor
                    .show(ui, &mut self.store, self.view, self.body.is_none())
                    .unwrap();
                if is_shown {
                    self.messages.show(
                        ui,
                        &self.store,
                        self.view,
                        &shown.geometry,
                        shown.response.has_focus(),
                        COLORS,
                    );
                }
                rendered = Some(shown);
            },
        );
        output.textures_delta.clear();
        self.accesskit = output.platform_output.accesskit_update.take();
        self.shapes = output.shapes;
        let rendered = rendered.unwrap();
        self.body = Some(rendered.response.id);
        rendered
    }

    fn frame(&mut self, events: Vec<Event>) -> EditorOutput {
        self.frame_at(self.time + FRAME_STEP, events, true)
    }

    fn text(&self) -> String {
        self.store
            .documents()
            .snapshot(self.document)
            .unwrap()
            .rope
            .to_string()
    }

    fn visible(&self) -> Option<&str> {
        self.messages.visible_text(self.view)
    }

    fn alert(&self) -> Option<&egui::accesskit::Node> {
        let id = self.messages.alert_id(self.view)?.accesskit_id();
        self.accesskit
            .as_ref()?
            .nodes
            .iter()
            .find_map(|(node_id, node)| (*node_id == id).then_some(node))
    }
}

fn key(key: Key, modifiers: Modifiers) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

fn line_point(output: &EditorOutput, line: usize, column: usize) -> egui::Pos2 {
    let caret = output.geometry.caret_rect(byte(line, column)).unwrap();
    pos2(caret.left() + POINTER_INSET, caret.center().y)
}

#[test]
fn 읽기전용_입력_입력은_편집없이_시도로만_알리고_tab_undo_이동은_시도가_아니다() {
    let undo = Modifiers {
        command: true,
        mac_cmd: true,
        ..Modifiers::NONE
    };
    let attempts = [
        vec![Event::Text("x".into())],
        vec![Event::Paste("pasted".into())],
        vec![Event::Cut],
        vec![key(Key::Backspace, Modifiers::NONE)],
        vec![key(Key::Delete, Modifiers::NONE)],
        vec![key(Key::Enter, Modifiers::NONE)],
        vec![Event::Ime(ImeEvent::Preedit {
            text: "가".into(),
            active_range_chars: None,
        })],
        vec![Event::Ime(ImeEvent::Commit("가".into()))],
    ];
    let others = [
        vec![key(Key::Tab, Modifiers::NONE)],
        vec![key(Key::Z, undo)],
        vec![key(Key::ArrowRight, Modifiers::NONE)],
        vec![Event::Copy],
    ];
    for (events, is_attempt) in attempts
        .into_iter()
        .map(|events| (events, true))
        .chain(others.into_iter().map(|events| (events, false)))
    {
        let mut fixture = Fixture::new(true);
        fixture.select(byte(1, 0), byte(1, 3));
        fixture.frame(Vec::new());
        let output = fixture.frame(events.clone());
        assert_eq!(output.read_only_attempt, is_attempt, "{events:?}");
        if is_attempt {
            assert!(output.errors.is_empty(), "{events:?}: {:?}", output.errors);
        }
        assert_eq!(fixture.text(), text(), "{events:?}");
    }
    let mut writable = Fixture::new(false);
    writable.frame(Vec::new());
    let output = writable.frame(vec![Event::Text("x".into())]);
    assert!(!output.read_only_attempt);
    assert_eq!(writable.text(), format!("x{}", text()));
}

#[test]
fn 말풍선은_커서_줄_위에_화살표로_붙고_위에_자리가_없으면_아래에_붙는다() {
    let mut fixture = Fixture::new(true);
    let anchor = byte(ANCHOR_LINE, ANCHOR_COLUMN);
    fixture.select(anchor, anchor);
    fixture.frame(Vec::new());
    fixture.open(READ_ONLY_EDITOR);
    let output = fixture.frame(Vec::new());
    let caret = output.geometry.caret_rect(anchor).unwrap();
    let painted = fixture.messages.painted(fixture.view).unwrap();
    assert!(caret.left() - MARGIN_LEFT > PAGE_LEFT_PADDING);
    assert!(painted.above);
    assert_point(
        painted.tip,
        pos2(caret.left() - MARGIN_LEFT + ANCHOR_TIP, caret.top()),
    );
    assert_near(painted.message.bottom() + ANCHOR_SIZE, caret.top());
    assert_near(painted.message.left(), caret.left() - MARGIN_LEFT);
    assert_near(painted.node.bottom(), caret.top());
    assert_near(
        painted.node.height(),
        painted.message.height() + ANCHOR_SIZE,
    );

    let top = byte(0, ANCHOR_COLUMN);
    fixture.select(top, top);
    fixture.frame(Vec::new());
    fixture.open(READ_ONLY_EDITOR);
    let output = fixture.frame(Vec::new());
    let caret = output.geometry.caret_rect(top).unwrap();
    let painted = fixture.messages.painted(fixture.view).unwrap();
    assert!(!painted.above);
    assert_point(
        painted.tip,
        pos2(caret.left() - MARGIN_LEFT + ANCHOR_TIP, caret.bottom()),
    );
    assert_near(painted.message.top(), caret.bottom() + ANCHOR_SIZE);
    assert_near(painted.node.top(), caret.bottom());
}

#[test]
fn 말풍선은_150ms에_나타나고_커서가_움직이면_100ms에_사라진_뒤_없어진다() {
    let mut fixture = Fixture::new(true);
    let anchor = byte(ANCHOR_LINE, ANCHOR_COLUMN);
    fixture.select(anchor, anchor);
    fixture.frame(Vec::new());
    fixture.open(READ_ONLY_EDITOR);
    let opened = fixture.time + FRAME_STEP;
    fixture.frame_at(opened, Vec::new(), true);
    assert_eq!(fixture.messages.painted(fixture.view).unwrap().opacity, 0.0);
    fixture.frame_at(opened + FADE_IN / 2.0, Vec::new(), true);
    let halfway = fixture.messages.painted(fixture.view).unwrap().opacity;
    assert!(0.0 < halfway && halfway < 1.0, "{halfway}");
    fixture.frame_at(opened + FADE_IN, Vec::new(), true);
    assert_eq!(fixture.messages.painted(fixture.view).unwrap().opacity, 1.0);
    assert!(fixture.shapes.iter().any(|shape| matches!(
        &shape.shape,
        Shape::Text(text) if text.galley.text() == READ_ONLY_EDITOR
    )));
    assert_eq!(fixture.visible(), Some(READ_ONLY_EDITOR));

    let closed = fixture.time + FRAME_STEP;
    fixture.frame_at(closed, vec![key(Key::ArrowRight, Modifiers::NONE)], true);
    assert_eq!(fixture.visible(), None);
    assert_eq!(fixture.messages.painted(fixture.view).unwrap().opacity, 1.0);
    fixture.frame_at(closed + FADE_OUT / 2.0, Vec::new(), true);
    let fading = fixture.messages.painted(fixture.view).unwrap().opacity;
    assert!(0.0 < fading && fading < 1.0, "{fading}");
    fixture.frame_at(closed + FADE_OUT, Vec::new(), true);
    assert_eq!(fixture.messages.painted(fixture.view), None);
}

#[test]
fn 말풍선은_본문_blur에_닫히되_포인터가_위에_있으면_남고_escape는_편집기보다_먼저_닫는다() {
    let mut fixture = Fixture::new(true);
    let anchor = byte(ANCHOR_LINE, ANCHOR_COLUMN);
    fixture.select(anchor, anchor);
    fixture.frame(Vec::new());
    fixture.open(READ_ONLY_EDITOR);
    fixture.frame(Vec::new());
    assert_eq!(fixture.visible(), Some(READ_ONLY_EDITOR));
    let body = fixture.body.unwrap();
    fixture
        .context
        .memory_mut(|memory| memory.surrender_focus(body));
    fixture.frame(Vec::new());
    assert_eq!(fixture.visible(), None);

    fixture
        .context
        .memory_mut(|memory| memory.request_focus(body));
    fixture.frame(Vec::new());
    fixture.open(READ_ONLY_EDITOR);
    fixture.frame(Vec::new());
    let over = fixture
        .messages
        .painted(fixture.view)
        .unwrap()
        .node
        .center();
    fixture.frame(vec![Event::PointerMoved(over)]);
    fixture
        .context
        .memory_mut(|memory| memory.surrender_focus(body));
    fixture.frame(Vec::new());
    fixture.frame(Vec::new());
    assert_eq!(fixture.visible(), Some(READ_ONLY_EDITOR));

    let mut fixture = Fixture::new(true);
    fixture.select(byte(ANCHOR_LINE, 0), anchor);
    fixture.frame(Vec::new());
    fixture.open(READ_ONLY_EDITOR);
    fixture.frame(Vec::new());
    fixture.frame(vec![key(Key::Escape, Modifiers::NONE)]);
    assert_eq!(fixture.visible(), None);
    let selection = fixture
        .store
        .views()
        .get(fixture.view)
        .unwrap()
        .selection
        .selections[0];
    assert_eq!(
        (selection.anchor, selection.head),
        (byte(ANCHOR_LINE, 0), anchor)
    );
    fixture.frame(vec![key(Key::Escape, Modifiers::NONE)]);
    let selection = fixture
        .store
        .views()
        .get(fixture.view)
        .unwrap()
        .selection
        .selections[0];
    assert_eq!((selection.anchor, selection.head), (anchor, anchor));
}

#[test]
fn 말풍선은_포인터가_처음_움직인_줄_기준_3줄_범위를_벗어나면_닫힌다() {
    let mut fixture = Fixture::new(true);
    let anchor = byte(ANCHOR_LINE, ANCHOR_COLUMN);
    fixture.select(anchor, anchor);
    let output = fixture.frame(Vec::new());
    fixture.open(READ_ONLY_EDITOR);
    fixture.frame(Vec::new());
    let first = ANCHOR_LINE + 1;
    let last = first + 3;
    for (line, column) in [(first, 0), (last - 1, 3), (last, 0), (ANCHOR_LINE - 3, 3)] {
        fixture.frame(vec![Event::PointerMoved(line_point(&output, line, column))]);
        assert_eq!(fixture.visible(), Some(READ_ONLY_EDITOR), "{line}:{column}");
    }
    fixture.frame(vec![Event::PointerMoved(line_point(&output, last, 3))]);
    assert_eq!(fixture.visible(), None);

    fixture.frame(Vec::new());
    fixture.open(READ_ONLY_EDITOR);
    fixture.frame(Vec::new());
    fixture.frame(vec![Event::PointerMoved(line_point(&output, first, 0))]);
    fixture.frame(vec![Event::PointerMoved(line_point(
        &output,
        ANCHOR_LINE - 4,
        0,
    ))]);
    assert_eq!(fixture.visible(), None);
}

#[test]
fn 말풍선은_그려지지_않은_프레임_뒤에_닫히고_새_말풍선이_바로_바꾸며_제거는_즉시_없앤다() {
    let mut fixture = Fixture::new(true);
    let anchor = byte(ANCHOR_LINE, ANCHOR_COLUMN);
    fixture.select(anchor, anchor);
    fixture.frame(Vec::new());
    fixture.open(READ_ONLY_EDITOR);
    fixture.frame(Vec::new());
    fixture.frame_at(fixture.time + FRAME_STEP, Vec::new(), false);
    fixture.frame(Vec::new());
    assert_eq!(fixture.visible(), None);

    fixture.open("first");
    fixture.frame_at(fixture.time + FADE_IN, Vec::new(), true);
    fixture.frame_at(fixture.time + FADE_IN, Vec::new(), true);
    assert_eq!(fixture.messages.painted(fixture.view).unwrap().opacity, 1.0);
    fixture.open("second");
    fixture.frame(Vec::new());
    assert_eq!(fixture.visible(), Some("second"));
    assert_eq!(fixture.messages.painted(fixture.view).unwrap().opacity, 0.0);
    fixture.messages.remove(fixture.view);
    assert_eq!(fixture.visible(), None);
    assert_eq!(fixture.messages.painted(fixture.view), None);
}

#[test]
fn 이동_결과없음_문구는_monaco처럼_단어가_있으면_이름을_넣는다() {
    let expected = [
        (
            Kind::Definition,
            "No definition found for 'name'",
            "No definition found",
        ),
        (
            Kind::Declaration,
            "No declaration found for 'name'",
            "No declaration found",
        ),
        (
            Kind::TypeDefinition,
            "No type definition found for 'name'",
            "No type definition found",
        ),
        (
            Kind::Implementation,
            "No implementation found for 'name'",
            "No implementation found",
        ),
        (
            Kind::References,
            "No references found for 'name'",
            "No references found",
        ),
    ];
    for (kind, named, unnamed) in expected {
        assert_eq!(kind.no_result_message(Some("name")), named);
        assert_eq!(kind.no_result_message(Some("")), unnamed);
        assert_eq!(kind.no_result_message(None), unnamed);
    }
}

#[test]
fn 말풍선은_보이는_동안_문구를_담은_assertive_alert_노드로_알리고_닫히면_내린다() {
    let mut fixture = Fixture::new(true);
    fixture.context.enable_accesskit();
    let anchor = byte(ANCHOR_LINE, ANCHOR_COLUMN);
    fixture.select(anchor, anchor);
    fixture.frame(Vec::new());
    assert!(fixture.alert().is_none());

    fixture.open(READ_ONLY_EDITOR);
    fixture.frame(Vec::new());
    let painted = fixture.messages.painted(fixture.view).unwrap();
    let alert = fixture.alert().expect("message alert");
    assert_eq!(alert.role(), egui::accesskit::Role::Alert);
    assert_eq!(alert.live(), Some(egui::accesskit::Live::Assertive));
    assert_eq!(alert.label(), Some(READ_ONLY_EDITOR));
    let bounds = alert.bounds().unwrap();
    assert_point(
        pos2(bounds.x0 as f32, bounds.y0 as f32),
        painted.message.min,
    );
    assert_point(
        pos2(bounds.x1 as f32, bounds.y1 as f32),
        painted.message.max,
    );

    fixture.frame(vec![key(Key::ArrowRight, Modifiers::NONE)]);
    assert_eq!(fixture.visible(), None);
    assert!(fixture.messages.painted(fixture.view).is_some());
    assert!(fixture.alert().is_none(), "닫히는 동안에는 알리지 않습니다");
}

#[test]
fn 같은_문구로_바뀐_말풍선은_다른_alert_노드로_옮겨_다시_알린다() {
    let mut fixture = Fixture::new(true);
    fixture.context.enable_accesskit();
    let anchor = byte(ANCHOR_LINE, ANCHOR_COLUMN);
    fixture.select(anchor, anchor);
    fixture.frame(Vec::new());
    let mut announced = Vec::new();
    for _ in 0..ALERT_REPEATS {
        fixture.open(READ_ONLY_EDITOR);
        fixture.frame(Vec::new());
        let id = fixture.messages.alert_id(fixture.view).unwrap();
        assert_eq!(fixture.alert().unwrap().label(), Some(READ_ONLY_EDITOR));
        let nodes = &fixture.accesskit.as_ref().unwrap().nodes;
        let alerts = nodes
            .iter()
            .filter(|(_, node)| node.role() == egui::accesskit::Role::Alert)
            .count();
        assert_eq!(alerts, 1, "알림 노드는 하나만 남습니다");
        announced.push(id);
    }
    assert_ne!(announced[0], announced[1]);
    assert_eq!(announced[0], announced[2]);
}

#[test]
fn 말풍선은_편집기_ui가_비활성화되면_본문_blur처럼_닫힌다() {
    let mut fixture = Fixture::new(true);
    fixture.frame(Vec::new());
    fixture.open(READ_ONLY_EDITOR);
    fixture.frame(Vec::new());
    assert_eq!(fixture.visible(), Some(READ_ONLY_EDITOR));
    fixture.is_enabled = false;
    fixture.frame(Vec::new());
    assert_eq!(fixture.visible(), None);
}

#[test]
fn 소비처가_닫은_말풍선은_바로_보이지_않고_다음_그리기부터_100ms에_사라지며_새_말풍선이_바로_바꾼다()
 {
    let mut fixture = Fixture::new(true);
    let anchor = byte(ANCHOR_LINE, ANCHOR_COLUMN);
    fixture.select(anchor, anchor);
    fixture.frame(Vec::new());
    fixture.open(READ_ONLY_EDITOR);
    fixture.frame(Vec::new());
    fixture.frame_at(fixture.time + FADE_IN, Vec::new(), true);
    assert_eq!(fixture.visible(), Some(READ_ONLY_EDITOR));

    fixture.messages.close(fixture.view);
    assert_eq!(fixture.visible(), None);
    let closed = fixture.time + FRAME_STEP;
    fixture.frame_at(closed, Vec::new(), true);
    assert_eq!(fixture.messages.painted(fixture.view).unwrap().opacity, 1.0);
    assert!(fixture.alert().is_none());
    fixture.frame_at(closed + FADE_OUT / 2.0, Vec::new(), true);
    let fading = fixture.messages.painted(fixture.view).unwrap().opacity;
    assert!(0.0 < fading && fading < 1.0, "{fading}");
    fixture.frame_at(closed + FADE_OUT, Vec::new(), true);
    assert_eq!(fixture.messages.painted(fixture.view), None);

    let unavailable = "No code actions available";
    fixture.open(READ_ONLY_EDITOR);
    fixture.frame(Vec::new());
    fixture.messages.close(fixture.view);
    fixture.open(unavailable);
    assert_eq!(fixture.visible(), Some(unavailable));
    fixture.frame(Vec::new());
    assert_eq!(fixture.visible(), Some(unavailable));
}
