use std::sync::Arc;

use egui::{
    Color32, Context, Event, FontId, Key, Modifiers, MouseWheelUnit, PointerButton, Pos2, RawInput,
    Rect, Response, TouchPhase, Ui, Vec2, pos2, vec2,
};
use taide_model::file::{EditorConfigOptions, FileSizeTier, OpenedFile};
use taide_model::ids::{PaneId, TabId};
use taide_native_editor::sticky_model::{StickyModel, StickyScope};
use taide_native_editor::store::{EditorLimits, EditorStore};
use taide_native_editor::view::{Selection, SelectionSet, ViewId, ViewKey};
use taide_native_ui::editor_geometry::EditorGeometry;
use taide_native_ui::editor_sticky_scroll::EditorStickyColors;
use taide_native_ui::editor_surface::{
    EditorAppearance, EditorInput, EditorPresentation, NativeEditor,
};

const FONT_SIZE: f32 = 14.0;
const LINE_HEIGHT: f32 = 20.0;
const SCREEN: Vec2 = vec2(800.0, 400.0);
const FRAME_SECONDS: f64 = 1.0 / 60.0;
const ROWS: usize = 300;
const STICKY_LINES: f32 = 5.0;
const LEFT_MARGIN: f32 = 30.0;
const RIGHT_MARGIN: f32 = 15.0;
const LONG_ROW: usize = 10;
const LONG_COLUMNS: usize = 400;
const INDENT: usize = 4;
const TOLERANCE: f32 = 1.0;
const DRAG_FRAMES: usize = 30;
const IDLE_FRAMES: usize = 5;
const FADED_FRAMES: usize = 120;
const OUTSIDE: f32 = 30.0;
const TEXT_X: f32 = 200.0;
const GUTTER_X: f32 = 12.0;

struct Scene {
    context: Context,
    store: EditorStore,
    view: ViewId,
    presentation: EditorPresentation,
    time: f64,
    geometry: Option<EditorGeometry>,
    is_repaint_requested: bool,
}

fn long_line() -> String {
    format!(
        "{}{}",
        " ".repeat(INDENT),
        "word ".repeat(LONG_COLUMNS / "word ".len())
    )
}

fn document() -> String {
    (0..ROWS)
        .map(|row| {
            if row == LONG_ROW {
                long_line()
            } else {
                format!("row {row}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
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

fn button(position: Pos2, pressed: bool, modifiers: Modifiers) -> Event {
    Event::PointerButton {
        pos: position,
        button: PointerButton::Primary,
        pressed,
        modifiers,
    }
}

impl Scene {
    fn new(is_sticky: bool) -> Self {
        let text = document();
        let mut store = EditorStore::new(EditorLimits {
            max_documents: 1,
            max_views: 1,
            max_undo_groups: 8,
            max_document_bytes: text.len() * 2,
        })
        .unwrap();
        let document = store
            .open_file(
                "/synthetic/reveal.txt".into(),
                OpenedFile {
                    path: "/synthetic/reveal.txt".into(),
                    content: text.clone(),
                    language_id: "plaintext".into(),
                    byte_size: text.len().try_into().unwrap(),
                    line_count: ROWS.try_into().unwrap(),
                    tier: FileSizeTier::Normal,
                    read_only: false,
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
        let mut presentation = EditorPresentation::default();
        presentation.options.sticky_scroll = is_sticky;
        let context = Context::default();
        context.set_os(egui::os::OperatingSystem::Mac);
        let mut scene = Self {
            context,
            store,
            view,
            presentation,
            time: 0.0,
            geometry: None,
            is_repaint_requested: false,
        };
        scene.frame(Vec::new());
        scene.frame(Vec::new());
        scene
    }

    fn show_sticky_header(&mut self) {
        let view = self.store.views().get(self.view).unwrap();
        let document = self.store.documents().snapshot(view.document).unwrap();
        self.presentation.options.sticky_colors = Some(EditorStickyColors {
            background: Color32::DARK_GRAY,
            border: Color32::GRAY,
            hover: Color32::LIGHT_GRAY,
            shadow: Color32::TRANSPARENT,
        });
        self.presentation.options.sticky_model = Some(Arc::new(StickyModel::new(
            &document,
            &[StickyScope {
                start_line: 0,
                end_line: ROWS - 1,
            }],
        )));
        self.frame(Vec::new());
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.time += FRAME_SECONDS;
        let modifiers = events
            .iter()
            .find_map(|event| match event {
                Event::Key { modifiers, .. } | Event::PointerButton { modifiers, .. } => {
                    Some(*modifiers)
                }
                _ => None,
            })
            .unwrap_or_default();
        let mut geometry = None;
        let mut output = self.context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
                time: Some(self.time),
                events: (!events.is_empty())
                    .then_some(Event::ModifiersChanged(modifiers))
                    .into_iter()
                    .chain(events)
                    .collect(),
                ..Default::default()
            },
            |ui| {
                let output = NativeEditor {
                    appearance: EditorAppearance {
                        font: FontId::monospace(FONT_SIZE),
                        line_height: LINE_HEIGHT,
                        horizontal_padding: 0.0,
                        background: Color32::BLACK,
                        foreground: Color32::WHITE,
                        muted: Color32::GRAY,
                        selection: Color32::BLUE,
                        cursor: Color32::WHITE,
                        current_line: Color32::DARK_GRAY,
                        line_numbers: true,
                        indent: " ".repeat(INDENT),
                    },
                }
                .show_presented(
                    ui,
                    &mut self.store,
                    self.view,
                    EditorInput {
                        request_focus: true,
                        keymap: |_: &Ui, _: &Event, _: bool| false,
                        route: |_: &Response| None,
                    },
                    &self.presentation,
                )
                .unwrap();
                assert!(output.errors.is_empty());
                geometry = Some(output.geometry);
            },
        );
        self.is_repaint_requested = output
            .viewport_output
            .values()
            .any(|viewport| viewport.repaint_delay.is_zero());
        output.textures_delta.clear();
        self.geometry = geometry;
    }

    fn press_key(&mut self, pressed: Key, modifiers: Modifiers) {
        self.frame(vec![key(pressed, modifiers)]);
        self.frame(Vec::new());
    }

    fn go_to(&mut self, row: usize, column: usize) {
        let byte = self.byte(row, column);
        self.select(vec![Selection {
            anchor: byte,
            head: byte,
        }]);
    }

    fn select(&mut self, selections: Vec<Selection>) {
        let current = self.store.views().get(self.view).unwrap().clone();
        self.store
            .set_view_state(
                self.view,
                SelectionSet {
                    primary: 0,
                    selections,
                },
                current.scroll,
                current.folds,
            )
            .unwrap();
        self.frame(Vec::new());
    }

    fn wheel(&mut self, delta: Vec2) {
        self.frame(vec![
            Event::PointerMoved(SCREEN.to_pos2() / 2.0),
            Event::MouseWheel {
                unit: MouseWheelUnit::Point,
                delta,
                phase: TouchPhase::Move,
                modifiers: Modifiers::NONE,
            },
        ]);
        self.frame(Vec::new());
    }

    fn byte(&self, row: usize, column: usize) -> usize {
        let view = self.store.views().get(self.view).unwrap();
        let document = self.store.documents().snapshot(view.document).unwrap();
        document.rope.line_to_byte(row) + column
    }

    fn position(&self, byte: usize) -> (usize, usize) {
        let view = self.store.views().get(self.view).unwrap();
        let document = self.store.documents().snapshot(view.document).unwrap();
        let row = document.rope.byte_to_line(byte);
        (row, byte - document.rope.line_to_byte(row))
    }

    fn selection(&self) -> Selection {
        self.selections()[0]
    }

    fn selections(&self) -> Vec<Selection> {
        self.store
            .views()
            .get(self.view)
            .unwrap()
            .selection
            .selections
            .clone()
    }

    fn head(&self) -> (usize, usize) {
        self.position(self.selection().head)
    }

    fn scroll(&self) -> Vec2 {
        let scroll = &self.store.views().get(self.view).unwrap().scroll;
        vec2(scroll.x, scroll.y)
    }

    fn row_top(&self, row: usize) -> f32 {
        row as f32 * LINE_HEIGHT - self.scroll().y
    }

    fn content(&self) -> Rect {
        self.geometry.as_ref().unwrap().content_rect
    }

    fn caret_x(&self, byte: usize) -> f32 {
        self.geometry
            .as_ref()
            .unwrap()
            .caret_rect(byte)
            .unwrap()
            .left()
    }

    fn drag(&mut self, from: Pos2, to: Pos2, modifiers: Modifiers) {
        self.frame(vec![Event::PointerMoved(from)]);
        self.frame(vec![button(from, true, modifiers)]);
        self.frame(vec![Event::PointerMoved(from.lerp(to, 0.5))]);
        self.frame(vec![Event::PointerMoved(to)]);
    }

    fn hold(&mut self) {
        self.wait(DRAG_FRAMES);
    }

    fn wait(&mut self, frames: usize) {
        for _ in 0..frames {
            self.frame(Vec::new());
        }
    }
}

fn near(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() <= TOLERANCE,
        "{actual} {expected}"
    );
}

#[test]
fn 화살표로_옮긴_커서는_원본처럼_고정_줄_최대_개수만큼_위아래에_여유를_두고_드러난다() {
    for (is_sticky, above, below) in [(true, STICKY_LINES, STICKY_LINES), (false, 0.0, 1.0)] {
        let mut scene = Scene::new(is_sticky);
        scene.go_to(ROWS / 2, 0);
        for _ in 0..(SCREEN.y / LINE_HEIGHT) as usize * 2 {
            scene.press_key(Key::ArrowDown, Modifiers::NONE);
        }
        let (row, _) = scene.head();
        near(
            scene.row_top(row) + LINE_HEIGHT,
            SCREEN.y - below * LINE_HEIGHT,
        );
        for _ in 0..(SCREEN.y / LINE_HEIGHT) as usize * 2 {
            scene.press_key(Key::ArrowUp, Modifiers::NONE);
        }
        let (row, _) = scene.head();
        near(scene.row_top(row), above * LINE_HEIGHT);
    }
}

#[test]
fn 입력한_글도_아래에_여유를_두고_드러나_가로_막대에_가리지_않는다() {
    let mut scene = Scene::new(false);
    scene.go_to(ROWS / 2, 0);
    scene.frame(vec![Event::Text("x".into())]);
    scene.frame(Vec::new());
    let (row, _) = scene.head();
    near(scene.row_top(row), SCREEN.y - 2.0 * LINE_HEIGHT);
}

#[test]
fn 움직이지_않는_커서_키도_커서를_드러내고_스크롤_키와_모두_선택은_화면을_그대로_둔다() {
    let command = Modifiers::MAC_CMD | Modifiers::COMMAND;
    for (pressed, modifiers) in [
        (Key::ArrowUp, command),
        (Key::ArrowUp, Modifiers::NONE),
        (Key::ArrowLeft, Modifiers::NONE),
        (Key::ArrowLeft, command),
        (Key::Home, Modifiers::NONE),
        (Key::PageUp, Modifiers::NONE),
        (Key::ArrowUp, Modifiers::SHIFT),
    ] {
        let mut scene = Scene::new(true);
        scene.wheel(vec2(0.0, -SCREEN.y * 4.0));
        assert!(scene.scroll().y > SCREEN.y);
        scene.press_key(pressed, modifiers);
        assert_eq!(scene.scroll().y, 0.0, "{pressed:?} {modifiers:?}");
    }
    for (pressed, modifiers) in [
        (Key::PageDown, Modifiers::CTRL),
        (Key::PageUp, command),
        (Key::A, command),
    ] {
        let mut scene = Scene::new(true);
        scene.wheel(vec2(0.0, -SCREEN.y * 4.0));
        let before = scene.scroll().y;
        scene.press_key(pressed, modifiers);
        assert!(
            (scene.scroll().y - before).abs() <= SCREEN.y,
            "{pressed:?}: {before} {}",
            scene.scroll().y
        );
    }
}

#[test]
fn 줄_앞으로_돌아온_커서는_왼쪽_30px과_오른쪽_15px_여유를_두고_드러난다() {
    let command = Modifiers::MAC_CMD | Modifiers::COMMAND;
    let mut scene = Scene::new(true);
    scene.go_to(LONG_ROW, 0);
    scene.press_key(Key::ArrowRight, command);
    let end = scene.selection().head;
    near(scene.caret_x(end), scene.content().right() - RIGHT_MARGIN);
    scene.press_key(Key::Home, Modifiers::NONE);
    assert_eq!(scene.head(), (LONG_ROW, INDENT));
    let indent = scene.caret_x(scene.selection().head) - scene.content().left() + scene.scroll().x;
    near(scene.scroll().x, (indent - LEFT_MARGIN).max(0.0));
}

#[test]
fn 드러낼_범위가_한_줄이면_시작과_끝이_모두_보이고_여러_줄이면_줄_앞에서_시작한다() {
    let command = Modifiers::MAC_CMD | Modifiers::COMMAND;
    let mut scene = Scene::new(true);
    scene.go_to(LONG_ROW, 0);
    scene.press_key(Key::ArrowRight, command);
    let range = scene.byte(LONG_ROW, 100)..scene.byte(LONG_ROW, 110);
    scene
        .store
        .request_selection_reveal(scene.view, range.clone(), true)
        .unwrap();
    scene.frame(Vec::new());
    scene.frame(Vec::new());
    near(
        scene.caret_x(range.start),
        scene.content().left() + LEFT_MARGIN,
    );
    assert!(scene.caret_x(range.end) < scene.content().right());

    let lines = scene.byte(LONG_ROW, 100)..scene.byte(LONG_ROW + 1, 2);
    scene
        .store
        .request_selection_reveal(scene.view, lines, true)
        .unwrap();
    scene.frame(Vec::new());
    scene.frame(Vec::new());
    assert_eq!(scene.scroll().x, 0.0);
}

#[test]
fn 여러_커서가_한_화면에_들어가지_않으면_입력해도_스크롤하지_않고_들어가면_모두_드러낸다() {
    let mut scene = Scene::new(true);
    let caret = |scene: &Scene, row| {
        let byte = scene.byte(row, 0);
        Selection {
            anchor: byte,
            head: byte,
        }
    };
    let far = [5, 150, 290].map(|row| caret(&scene, row)).to_vec();
    scene.wheel(vec2(0.0, -200.0 * LINE_HEIGHT));
    let before = scene.scroll();
    scene.select(far);
    scene.frame(vec![Event::Text("X".into())]);
    scene.frame(Vec::new());
    assert_eq!(scene.selections().len(), 3);
    assert_eq!(scene.scroll(), before);

    let near_rows = [20, 24].map(|row| caret(&scene, row)).to_vec();
    scene.select(near_rows);
    scene.frame(vec![Event::Text("X".into())]);
    scene.frame(Vec::new());
    near(scene.row_top(20), STICKY_LINES * LINE_HEIGHT);
}

#[test]
fn 누른_자리의_커서는_여유_없이_드러나고_이미_보이는_자리는_화면을_움직이지_않는다() {
    let command = Modifiers::MAC_CMD | Modifiers::COMMAND;
    let mut scene = Scene::new(true);
    scene.go_to(LONG_ROW, 0);
    scene.press_key(Key::ArrowRight, command);
    assert!(scene.scroll().x > SCREEN.x);
    let pressed = pos2(
        SCREEN.x / 2.0,
        scene.row_top(LONG_ROW + 2) + LINE_HEIGHT / 2.0,
    );
    scene.frame(vec![Event::PointerMoved(pressed)]);
    scene.frame(vec![button(pressed, true, Modifiers::NONE)]);
    for _ in 0..IDLE_FRAMES {
        scene.frame(Vec::new());
    }
    let end = "row 12".len();
    assert_eq!(scene.head(), (LONG_ROW + 2, end));
    assert_eq!(scene.selection().anchor, scene.selection().head);
    let caret = scene.caret_x(scene.selection().head);
    near(caret, scene.content().left());
    scene.frame(vec![button(pressed, false, Modifiers::NONE)]);
    scene.frame(Vec::new());
    assert_eq!(scene.head(), (LONG_ROW + 2, end));

    scene.press_key(Key::Home, Modifiers::NONE);
    scene.wheel(vec2(0.0, -LINE_HEIGHT * 100.0));
    let before = scene.scroll();
    for y in [LINE_HEIGHT * 1.5, SCREEN.y - LINE_HEIGHT * 1.5] {
        let visible = pos2(TEXT_X / 2.0, y);
        scene.frame(vec![Event::PointerMoved(visible)]);
        scene.frame(vec![button(visible, true, Modifiers::NONE)]);
        scene.frame(vec![button(visible, false, Modifiers::NONE)]);
        scene.frame(Vec::new());
        assert_eq!(scene.scroll(), before);
    }
}

#[test]
fn 본문이나_줄_번호를_위아래_밖으로_끌면_선택이_늘어나며_스크롤하고_안으로_오거나_놓으면_멈춘다() {
    for from_x in [TEXT_X, GUTTER_X] {
        let mut scene = Scene::new(true);
        scene.drag(
            pos2(from_x, LINE_HEIGHT * 2.5),
            pos2(from_x, SCREEN.y + OUTSIDE),
            Modifiers::NONE,
        );
        scene.hold();
        let first = scene.scroll().y;
        assert!(first > LINE_HEIGHT * 10.0, "{from_x}: {first}");
        scene.hold();
        let second = scene.scroll().y;
        assert!(second > first, "{from_x}: {first} {second}");
        assert!(scene.is_repaint_requested);
        let selection = scene.selection();
        assert_eq!(scene.position(selection.anchor).0, 2);
        let head = scene.head().0;
        assert!(
            scene.row_top(head) > SCREEN.y - LINE_HEIGHT * 4.0,
            "{from_x}: {head}"
        );
        assert!(
            scene.row_top(head) < SCREEN.y + LINE_HEIGHT * 2.0,
            "{from_x}: {head}"
        );

        scene.frame(vec![Event::PointerMoved(pos2(from_x, SCREEN.y / 2.0))]);
        scene.frame(Vec::new());
        let inside = scene.scroll().y;
        scene.hold();
        assert_eq!(scene.scroll().y, inside);

        scene.frame(vec![Event::PointerMoved(pos2(from_x, -OUTSIDE))]);
        scene.hold();
        let above = scene.scroll().y;
        assert!(above < inside, "{from_x}: {inside} {above}");
        let released = pos2(from_x, -OUTSIDE);
        scene.frame(vec![button(released, false, Modifiers::NONE)]);
        scene.frame(Vec::new());
        let stopped = scene.scroll().y;
        let selection = scene.selection();
        scene.wait(FADED_FRAMES);
        assert_eq!(scene.scroll().y, stopped);
        assert_eq!(scene.selection(), selection);
        assert!(!scene.is_repaint_requested);
    }
}

#[test]
fn 끄는_동안_고정_줄이_처음_누른_자리를_덮어도_선택과_스크롤을_잇고_고정_줄을_눌러_끌면_선택하지_않는다()
 {
    for from_x in [TEXT_X, GUTTER_X] {
        let mut scene = Scene::new(true);
        scene.show_sticky_header();
        let origin = pos2(from_x, LINE_HEIGHT / 2.0);
        scene.drag(origin, pos2(from_x, SCREEN.y + OUTSIDE), Modifiers::NONE);
        scene.hold();
        let first = scene.scroll().y;
        scene.hold();
        assert!(
            scene.scroll().y > first && first > LINE_HEIGHT * 10.0,
            "{from_x}: {first}"
        );
        let released = pos2(from_x, SCREEN.y + OUTSIDE);
        scene.frame(vec![button(released, false, Modifiers::NONE)]);
        scene.frame(Vec::new());

        let selection = scene.selection();
        assert_eq!(scene.position(selection.anchor).0, 0);
        scene.frame(vec![Event::PointerMoved(origin)]);
        scene.frame(vec![button(origin, true, Modifiers::NONE)]);
        scene.frame(vec![Event::PointerMoved(pos2(from_x, SCREEN.y / 2.0))]);
        scene.frame(Vec::new());
        assert_eq!(scene.selection(), selection, "{from_x}");
    }
}

#[test]
fn 처음과_끝에_닿은_끌기는_첫_줄과_마지막_줄까지_선택하고_다시_그리기를_요청하지_않는다() {
    let mut scene = Scene::new(true);
    scene.wheel(vec2(0.0, -LINE_HEIGHT * (ROWS as f32 - 40.0)));
    scene.drag(
        pos2(TEXT_X, LINE_HEIGHT * 2.5),
        pos2(TEXT_X, SCREEN.y + OUTSIDE * 10.0),
        Modifiers::NONE,
    );
    scene.wait(FADED_FRAMES * 2);
    assert_eq!(scene.head(), (ROWS - 1, "row 299".len()));
    assert!(!scene.is_repaint_requested);
    scene.frame(vec![Event::PointerMoved(pos2(TEXT_X, -OUTSIDE * 10.0))]);
    scene.wait(FADED_FRAMES * 2);
    assert_eq!(scene.head(), (0, 0));
    assert_eq!(scene.scroll().y, 0.0);
    assert!(!scene.is_repaint_requested);
}

#[test]
fn 긴_줄을_좌우_밖으로_끌면_가로로_스크롤하며_선택이_늘어난다() {
    let mut scene = Scene::new(true);
    let y = (LONG_ROW as f32 + 0.5) * LINE_HEIGHT;
    scene.drag(
        pos2(TEXT_X, y),
        pos2(SCREEN.x + OUTSIDE, y),
        Modifiers::NONE,
    );
    scene.hold();
    let right = scene.scroll().x;
    let head = scene.head();
    assert!(right > LINE_HEIGHT, "{right}");
    assert_eq!(head.0, LONG_ROW);
    scene.hold();
    assert!(scene.scroll().x > right);
    assert!(scene.head().1 > head.1);
    scene.frame(vec![Event::PointerMoved(pos2(0.0, y))]);
    for _ in 0..4 {
        scene.hold();
    }
    assert_eq!(scene.scroll().x, 0.0);
    assert_eq!(scene.head(), (LONG_ROW, 0));
}

#[test]
fn 상자_선택을_아래로_끌어도_스크롤하며_시작한_열을_지킨다() {
    let modifiers = Modifiers::ALT | Modifiers::SHIFT;
    let mut scene = Scene::new(true);
    let start = LONG_ROW + 2;
    scene.go_to(start, 2);
    let from = pos2(
        scene.caret_x(scene.selection().head),
        scene.row_top(start) + LINE_HEIGHT / 2.0,
    );
    scene.drag(from, pos2(TEXT_X, SCREEN.y + OUTSIDE), modifiers);
    scene.hold();
    scene.hold();
    assert!(scene.scroll().y > LINE_HEIGHT * 10.0);
    let selections = scene.selections();
    assert!(selections.len() > (SCREEN.y / LINE_HEIGHT) as usize);
    for selection in &selections {
        let anchor = scene.position(selection.anchor);
        assert_eq!(anchor.1, 2);
        assert_eq!(scene.position(selection.head).0, anchor.0);
    }
}
