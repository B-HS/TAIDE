#![cfg(feature = "native-host")]

use egui::epaint::ClippedShape;
use egui::{
    Color32, Context, CursorIcon, Event, FontId, Id, Key, Modifiers, PointerButton, Pos2, RawInput,
    Rect, Shape, pos2, vec2,
};
use taide_model::file::{EditorConfigOptions, FileSizeTier, OpenedFile};
use taide_model::ids::{PaneId, TabId};
use taide_native_editor::store::{EditorLimits, EditorStore};
use taide_native_editor::view::{Selection, SelectionSet, ViewId, ViewKey};
use taide_native_ui::editor_geometry::EditorGeometry;
use taide_native_ui::editor_surface::{
    EditorAppearance, EditorPresentation, EditorRequest, ExtraZone, NativeEditor, SurfaceExtras,
};

const TEXT: &str = "abc def\nghi jkl\nmno pqr";
const DEF: (usize, usize) = (4, 7);
const JKL: (usize, usize) = (12, 15);
const INSIDE_DEF: usize = 5;
const PQR: usize = 20;
const THIRD_LINE: usize = 16;
const SCREEN: egui::Vec2 = vec2(800.0, 400.0);
const FONT_SIZE: f32 = 14.0;
const LINE_HEIGHT: f32 = 20.0;
const PADDING: f32 = 8.0;
const DOCUMENT_LIMIT: usize = 1;
const VIEW_LIMIT: usize = 1;
const HISTORY_LIMIT: usize = 16;
const BYTE_LIMIT: usize = 64 * 1024;
const FRAME_STEP: f64 = 1.0 / 60.0;
const DOUBLE_CLICK_GAP: f64 = 1.0;
const CHARACTER_INSET: f32 = 1.0;
const GUTTER_INSET: f32 = 4.0;
const OUTSIDE: f32 = 50.0;
const MARKER_WIDTH: f32 = 2.0;
const MARKER_DARK: Color32 = Color32::from_rgb(0xAE, 0xAF, 0xAD);
const OVERLAY: &str = "drag-drop-overlay";
const OVERLAY_SIZE: egui::Vec2 = vec2(60.0, 30.0);
const LONG_LINE: usize = 200;
const TALL_LINE_COUNT: usize = 40;
const SCROLLBAR_INSET: f32 = 6.0;
const ZONE_LINES: f32 = 2.0;
const FADE_FRAMES: usize = 30;

struct Fixture {
    context: Context,
    store: EditorStore,
    view: ViewId,
    editor: NativeEditor,
    presentation: EditorPresentation,
    extras: SurfaceExtras,
    body: Option<Id>,
    time: f64,
    geometry: Option<EditorGeometry>,
    shapes: Vec<ClippedShape>,
    cursor: CursorIcon,
    overlay: Option<Rect>,
}

fn tall_text() -> String {
    ["abc def".to_owned(), "x".repeat(LONG_LINE)]
        .into_iter()
        .chain((2..TALL_LINE_COUNT).map(|line| format!("row {line:02}")))
        .collect::<Vec<_>>()
        .join("\n")
}

fn line_end(text: &str, line: usize) -> usize {
    text.split('\n')
        .take(line + 1)
        .map(|line| line.len() + 1)
        .sum::<usize>()
        - 1
}

impl Fixture {
    fn new(read_only: bool) -> Self {
        Self::with(
            TEXT,
            read_only,
            EditorPresentation::default(),
            SurfaceExtras::default(),
        )
    }

    fn with(
        text: &str,
        read_only: bool,
        presentation: EditorPresentation,
        extras: SurfaceExtras,
    ) -> Self {
        let mut store = EditorStore::new(EditorLimits {
            max_documents: DOCUMENT_LIMIT,
            max_views: VIEW_LIMIT,
            max_undo_groups: HISTORY_LIMIT,
            max_document_bytes: BYTE_LIMIT,
        })
        .unwrap();
        let document = store
            .open_file(
                "/synthetic/drag.txt".into(),
                OpenedFile {
                    path: "/synthetic/drag.txt".into(),
                    byte_size: u32::try_from(text.len()).unwrap(),
                    content: text.into(),
                    language_id: "plaintext".into(),
                    line_count: u32::try_from(text.split('\n').count()).unwrap(),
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
        let mut fixture = Self {
            context: Context::default(),
            store,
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
            presentation,
            extras,
            body: None,
            time: 0.0,
            geometry: None,
            shapes: Vec::new(),
            cursor: CursorIcon::Default,
            overlay: None,
        };
        fixture.frame(Vec::new(), Modifiers::NONE);
        fixture
    }

    fn select(&mut self, primary: usize, ranges: &[(usize, usize)]) {
        let current = self.store.views().get(self.view).unwrap().clone();
        self.store
            .set_view_state(
                self.view,
                SelectionSet {
                    primary,
                    selections: ranges
                        .iter()
                        .map(|(anchor, head)| Selection {
                            anchor: *anchor,
                            head: *head,
                        })
                        .collect(),
                },
                current.scroll,
                current.folds,
            )
            .unwrap();
    }

    fn frame(&mut self, events: Vec<Event>, modifiers: Modifiers) {
        self.time += FRAME_STEP;
        let mut geometry = None;
        let mut output = self.context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
                time: Some(self.time),
                events: std::iter::once(Event::ModifiersChanged(modifiers))
                    .chain(events)
                    .collect(),
                ..Default::default()
            },
            |ui| {
                let shown = self
                    .editor
                    .show_request_with_extras(
                        ui,
                        &mut self.store,
                        self.view,
                        EditorRequest {
                            request_focus: self.body.is_none(),
                            keymap: |_: &egui::Ui, _: &Event, _: bool| false,
                            route: |_: &egui::Response| None,
                            presentation: &self.presentation,
                            tokens: |_: &EditorStore| None,
                            language: None,
                            decorations: &[],
                            fold_commands: &[],
                            syntax_folds: None,
                            documentation: None,
                            documentation_commands: &[],
                            completion: None,
                            completion_commands: &[],
                            fold_controls: None,
                            problems: None,
                            locations: None,
                        },
                        |_, _, _, _, _| false,
                        &self.extras,
                    )
                    .unwrap();
                self.body = Some(shown.response.id);
                geometry = Some(shown.geometry);
                if let Some(overlay) = self.overlay {
                    egui::Area::new(Id::new(OVERLAY))
                        .order(egui::Order::Foreground)
                        .fixed_pos(overlay.min)
                        .show(ui.ctx(), |ui| ui.allocate_space(overlay.size()));
                }
            },
        );
        output.textures_delta.clear();
        self.geometry = geometry;
        self.shapes = output.shapes;
        self.cursor = output.platform_output.cursor_icon;
    }

    fn point(&self, byte: usize) -> Pos2 {
        let caret = self.geometry.as_ref().unwrap().caret_rect(byte).unwrap();
        pos2(caret.left() + CHARACTER_INSET, caret.center().y)
    }

    fn row_top(&self, byte: usize) -> f32 {
        self.geometry
            .as_ref()
            .unwrap()
            .caret_rect(byte)
            .unwrap()
            .top()
    }

    fn press(&mut self, position: Pos2, modifiers: Modifiers) {
        self.frame(
            vec![
                Event::PointerMoved(position),
                Event::PointerButton {
                    pos: position,
                    button: PointerButton::Primary,
                    pressed: true,
                    modifiers,
                },
            ],
            modifiers,
        );
    }

    fn move_to(&mut self, position: Pos2, modifiers: Modifiers) {
        self.frame(vec![Event::PointerMoved(position)], modifiers);
    }

    fn grab(&mut self, byte: usize) {
        self.press(self.point(byte), Modifiers::NONE);
        self.move_to(self.point(byte + 1), Modifiers::NONE);
    }

    fn release(&mut self, position: Pos2, modifiers: Modifiers) {
        self.frame(
            vec![Event::PointerButton {
                pos: position,
                button: PointerButton::Primary,
                pressed: false,
                modifiers,
            }],
            modifiers,
        );
    }

    fn key(&mut self, key: Key, modifiers: Modifiers) {
        self.frame(
            [true, false]
                .into_iter()
                .map(|pressed| Event::Key {
                    key,
                    physical_key: Some(key),
                    pressed,
                    repeat: false,
                    modifiers,
                })
                .collect(),
            modifiers,
        );
    }

    fn text(&self) -> String {
        let document = self.store.views().get(self.view).unwrap().document;
        self.store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string()
    }

    fn selections(&self) -> Vec<(usize, usize)> {
        self.store
            .views()
            .get(self.view)
            .unwrap()
            .selection
            .selections
            .iter()
            .map(|selection| (selection.anchor, selection.head))
            .collect()
    }

    fn marker(&self) -> Option<Pos2> {
        self.shapes.iter().find_map(|clipped| match &clipped.shape {
            Shape::Rect(rect) if rect.fill == MARKER_DARK && rect.rect.width() == MARKER_WIDTH => {
                Some(rect.rect.min)
            }
            _ => None,
        })
    }

    fn trigger(&self) -> Modifiers {
        if self.context.os().is_mac() {
            Modifiers::ALT
        } else {
            Modifiers::CTRL
        }
    }
}

#[test]
fn 선택_안을_눌러_끌면_선택은_그대로_두고_표식을_그리며_놓으면_옮긴_뒤_한_번에_되돌린다() {
    let mut fixture = Fixture::new(false);
    fixture.select(0, &[DEF]);
    fixture.frame(Vec::new(), Modifiers::NONE);
    let target = fixture.point(PQR);
    let caret_left = target.x - CHARACTER_INSET;
    fixture.press(fixture.point(INSIDE_DEF), Modifiers::NONE);
    assert_eq!(fixture.selections(), vec![DEF]);
    assert_eq!(fixture.marker(), None);

    fixture.move_to(fixture.point(INSIDE_DEF + 1), Modifiers::NONE);
    assert_eq!(fixture.selections(), vec![DEF]);
    assert_eq!(fixture.marker(), None);
    fixture.move_to(target, Modifiers::NONE);
    fixture.frame(Vec::new(), Modifiers::NONE);
    assert_eq!(fixture.selections(), vec![DEF]);
    assert_eq!(
        fixture.marker(),
        Some(pos2(caret_left, fixture.row_top(PQR)))
    );
    assert_eq!(fixture.cursor, CursorIcon::Default);
    let trigger = fixture.trigger();
    fixture.frame(Vec::new(), trigger);
    assert_eq!(fixture.cursor, CursorIcon::Copy);

    fixture.release(target, Modifiers::NONE);
    assert_eq!(fixture.text(), "abc \nghi jkl\nmno defpqr");
    assert_eq!(fixture.selections(), vec![(PQR - 3, PQR)]);
    fixture.frame(Vec::new(), Modifiers::NONE);
    assert_eq!(fixture.marker(), None);
    assert_eq!(fixture.cursor, CursorIcon::Text);

    fixture.key(Key::Z, Modifiers::COMMAND);
    assert_eq!(fixture.text(), TEXT);
    assert_eq!(fixture.selections(), vec![DEF]);
}

#[test]
fn 트리거_수정키로_놓으면_복사하고_선택_끝_바로_옆에도_놓을_수_있다() {
    let mut fixture = Fixture::new(false);
    fixture.select(0, &[DEF]);
    fixture.frame(Vec::new(), Modifiers::NONE);
    let trigger = fixture.trigger();
    fixture.press(fixture.point(INSIDE_DEF), Modifiers::NONE);
    let end = fixture.point(DEF.1);
    fixture.move_to(end, trigger);
    assert_eq!(fixture.marker(), None);
    assert_eq!(fixture.cursor, CursorIcon::Copy);
    fixture.release(end, trigger);
    assert_eq!(fixture.text(), "abc defdef\nghi jkl\nmno pqr");
    assert_eq!(fixture.selections(), vec![(DEF.1, DEF.1 + 3)]);
}

#[test]
fn 끌지_않고_떼면_그_자리_커서로_접고_shift면_주_선택_anchor부터_넓힌다() {
    let mut fixture = Fixture::new(false);
    fixture.select(0, &[DEF]);
    fixture.frame(Vec::new(), Modifiers::NONE);
    let inside = fixture.point(INSIDE_DEF);
    fixture.press(inside, Modifiers::NONE);
    assert_eq!(fixture.selections(), vec![DEF]);
    fixture.release(inside, Modifiers::NONE);
    assert_eq!(fixture.selections(), vec![(INSIDE_DEF, INSIDE_DEF)]);

    fixture.time += DOUBLE_CLICK_GAP;
    fixture.select(0, &[(DEF.1, DEF.0)]);
    fixture.frame(Vec::new(), Modifiers::NONE);
    fixture.press(inside, Modifiers::SHIFT);
    fixture.release(inside, Modifiers::SHIFT);
    assert_eq!(fixture.selections(), vec![(DEF.1, INSIDE_DEF)]);
    assert_eq!(fixture.text(), TEXT);
}

#[test]
fn 선택_안에_놓거나_키를_누르거나_편집기_밖에_놓으면_본문을_바꾸지_않는다() {
    let mut fixture = Fixture::new(false);
    fixture.select(0, &[DEF]);
    fixture.frame(Vec::new(), Modifiers::NONE);
    let target = fixture.point(PQR);
    fixture.grab(INSIDE_DEF);
    fixture.move_to(target, Modifiers::NONE);
    fixture.frame(Vec::new(), Modifiers::NONE);
    assert!(fixture.marker().is_some());
    fixture.move_to(fixture.point(INSIDE_DEF + 1), Modifiers::NONE);
    fixture.frame(Vec::new(), Modifiers::NONE);
    assert_eq!(fixture.marker(), None);
    fixture.release(fixture.point(INSIDE_DEF + 1), Modifiers::NONE);
    assert_eq!(fixture.text(), TEXT);
    assert_eq!(fixture.selections(), vec![DEF]);

    fixture.time += DOUBLE_CLICK_GAP;
    fixture.grab(INSIDE_DEF);
    fixture.move_to(target, Modifiers::NONE);
    assert!(fixture.marker().is_some());
    fixture.key(Key::Escape, Modifiers::NONE);
    assert_eq!(fixture.marker(), None);
    fixture.move_to(fixture.point(THIRD_LINE), Modifiers::NONE);
    fixture.release(fixture.point(THIRD_LINE), Modifiers::NONE);
    assert_eq!(fixture.text(), TEXT);
    assert_eq!(fixture.marker(), None);

    fixture.time += DOUBLE_CLICK_GAP;
    fixture.select(0, &[DEF]);
    fixture.frame(Vec::new(), Modifiers::NONE);
    fixture.grab(INSIDE_DEF);
    fixture.move_to(target, Modifiers::NONE);
    let below = pos2(target.x, SCREEN.y + OUTSIDE);
    fixture.move_to(below, Modifiers::NONE);
    fixture.frame(Vec::new(), Modifiers::NONE);
    assert!(fixture.marker().is_some());
    fixture.release(below, Modifiers::NONE);
    assert_eq!(fixture.text(), TEXT);
    assert_eq!(fixture.selections(), vec![DEF]);
}

#[test]
fn 끌기_중_blur는_표식과_잡은_선택을_풀어_밖에_놓아도_옮기지_않는다() {
    let mut fixture = Fixture::new(false);
    fixture.select(0, &[DEF]);
    fixture.frame(Vec::new(), Modifiers::NONE);
    let target = fixture.point(PQR);
    fixture.grab(INSIDE_DEF);
    fixture.move_to(target, Modifiers::NONE);
    assert!(fixture.marker().is_some());
    let body = fixture.body.unwrap();
    fixture
        .context
        .memory_mut(|memory| memory.surrender_focus(body));
    fixture.frame(Vec::new(), Modifiers::NONE);
    assert_eq!(fixture.marker(), None);
    assert_eq!(fixture.cursor, CursorIcon::Default);
    let next = fixture.point(PQR + 1);
    fixture.move_to(next, Modifiers::NONE);
    assert_eq!(fixture.marker(), None);
    fixture.release(next, Modifiers::NONE);
    assert_eq!(fixture.text(), TEXT);
    assert_eq!(fixture.selections(), vec![DEF]);
}

#[test]
fn 편집기_위_overlay_위젯으로_끌면_표식을_옮기지_않고_놓아도_본문을_바꾸지_않는다() {
    let mut fixture = Fixture::new(false);
    fixture.select(0, &[DEF]);
    let target = fixture.point(PQR);
    fixture.overlay = Some(Rect::from_center_size(target, OVERLAY_SIZE));
    fixture.frame(Vec::new(), Modifiers::NONE);
    fixture.frame(Vec::new(), Modifiers::NONE);
    fixture.grab(INSIDE_DEF);
    fixture.move_to(fixture.point(JKL.0), Modifiers::NONE);
    let marker = fixture.marker();
    assert!(marker.is_some());
    fixture.move_to(target, Modifiers::NONE);
    assert_eq!(fixture.marker(), marker);
    fixture.release(target, Modifiers::NONE);
    assert_eq!(fixture.text(), TEXT);
    assert_eq!(fixture.selections(), vec![DEF]);
}

#[test]
fn 호출자가_알린_같은_층_위젯_위로_끌면_표식을_옮기지_않고_놓아도_본문을_바꾸지_않는다() {
    let mut fixture = Fixture::new(false);
    fixture.select(0, &[DEF]);
    fixture.frame(Vec::new(), Modifiers::NONE);
    let widget = Rect::from_center_size(fixture.point(PQR), OVERLAY_SIZE);
    fixture.presentation.options.overlay_widgets = vec![widget];
    fixture.grab(INSIDE_DEF);
    fixture.move_to(fixture.point(JKL.0), Modifiers::NONE);
    fixture.frame(Vec::new(), Modifiers::NONE);
    let marker = fixture.marker();
    assert!(marker.is_some());
    fixture.move_to(widget.center(), Modifiers::NONE);
    fixture.frame(Vec::new(), Modifiers::NONE);
    assert_eq!(fixture.marker(), marker);
    fixture.release(widget.center(), Modifiers::NONE);
    assert_eq!(fixture.text(), TEXT);
    assert_eq!(fixture.selections(), vec![DEF]);

    fixture.time += DOUBLE_CLICK_GAP;
    fixture.presentation.options.overlay_widgets.clear();
    fixture.frame(Vec::new(), Modifiers::NONE);
    fixture.grab(INSIDE_DEF);
    fixture.move_to(widget.center(), Modifiers::NONE);
    fixture.frame(Vec::new(), Modifiers::NONE);
    assert_ne!(fixture.marker(), marker);
    fixture.release(widget.center(), Modifiers::NONE);
    assert_ne!(fixture.text(), TEXT);
}

#[test]
fn 호출자가_알린_같은_층_위젯에서_시작한_누름은_커서와_선택과_초점을_바꾸지_않고_스크롤은_본문이_받는다()
 {
    let mut fixture = Fixture::with(
        &tall_text(),
        false,
        EditorPresentation::default(),
        SurfaceExtras::default(),
    );
    fixture.select(0, &[DEF]);
    fixture.frame(Vec::new(), Modifiers::NONE);
    let body = fixture.body.unwrap();
    let widget = Rect::from_center_size(fixture.point(line_end(&tall_text(), 3)), OVERLAY_SIZE);
    fixture.presentation.options.overlay_widgets = vec![widget];
    fixture.frame(Vec::new(), Modifiers::NONE);
    fixture.time += DOUBLE_CLICK_GAP;
    for is_focused in [true, false] {
        if !is_focused {
            fixture
                .context
                .memory_mut(|memory| memory.surrender_focus(body));
        }
        for _ in 0..2 {
            fixture.press(widget.center(), Modifiers::NONE);
            fixture.release(widget.center(), Modifiers::NONE);
        }
        fixture.press(widget.center(), Modifiers::NONE);
        fixture.move_to(fixture.point(0), Modifiers::NONE);
        fixture.release(fixture.point(0), Modifiers::NONE);
        fixture.frame(Vec::new(), Modifiers::NONE);
        assert_eq!(fixture.selections(), vec![DEF], "{is_focused}");
        assert_eq!(
            fixture.context.memory(|memory| memory.has_focus(body)),
            is_focused
        );
    }
    fixture.move_to(widget.center(), Modifiers::NONE);
    fixture.frame(
        vec![Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, -3.0 * LINE_HEIGHT),
            phase: egui::TouchPhase::Move,
            modifiers: Modifiers::NONE,
        }],
        Modifiers::NONE,
    );
    for _ in 0..FADE_FRAMES {
        fixture.frame(Vec::new(), Modifiers::NONE);
    }
    assert!(fixture.store.views().get(fixture.view).unwrap().scroll.y > 0.0);

    fixture.time += DOUBLE_CLICK_GAP;
    fixture.presentation.options.overlay_widgets.clear();
    fixture.frame(Vec::new(), Modifiers::NONE);
    fixture.press(widget.center(), Modifiers::NONE);
    fixture.release(widget.center(), Modifiers::NONE);
    assert_ne!(fixture.selections(), vec![DEF]);
}

#[test]
fn 거터에_놓으면_그_행_시작에_넣는다() {
    let mut fixture = Fixture::new(false);
    fixture.select(0, &[JKL]);
    fixture.frame(Vec::new(), Modifiers::NONE);
    let gutter = pos2(
        fixture.geometry.as_ref().unwrap().gutter_rect.left() + GUTTER_INSET,
        fixture.point(THIRD_LINE).y,
    );
    fixture.grab(JKL.0 + 1);
    fixture.move_to(gutter, Modifiers::NONE);
    fixture.frame(Vec::new(), Modifiers::NONE);
    assert_eq!(
        fixture.marker().map(|marker| marker.y),
        Some(fixture.row_top(THIRD_LINE))
    );
    fixture.release(gutter, Modifiers::NONE);
    assert_eq!(fixture.text(), "abc def\nghi \njklmno pqr");
    assert_eq!(fixture.selections(), vec![(THIRD_LINE - 3, THIRD_LINE)]);
}

#[test]
fn 주_선택_밖_읽기_전용_alt_두번_클릭_줄끝_뒤_누르기는_끌기를_시작하지_않는다() {
    let mut fixture = Fixture::new(false);
    fixture.select(1, &[DEF, JKL]);
    fixture.frame(Vec::new(), Modifiers::NONE);
    fixture.grab(INSIDE_DEF);
    fixture.move_to(fixture.point(PQR), Modifiers::NONE);
    fixture.release(fixture.point(PQR), Modifiers::NONE);
    assert_eq!(fixture.text(), TEXT);
    assert_eq!(fixture.selections(), vec![(INSIDE_DEF, PQR)]);

    fixture.time += DOUBLE_CLICK_GAP;
    fixture.select(1, &[DEF, JKL]);
    fixture.frame(Vec::new(), Modifiers::NONE);
    fixture.grab(JKL.0 + 1);
    fixture.move_to(fixture.point(0), Modifiers::NONE);
    fixture.release(fixture.point(0), Modifiers::NONE);
    assert_eq!(fixture.text(), "jklabc def\nghi \nmno pqr");
    assert_eq!(fixture.selections(), vec![(0, 3)]);

    let mut fixture = Fixture::new(true);
    fixture.select(0, &[DEF]);
    fixture.frame(Vec::new(), Modifiers::NONE);
    fixture.grab(INSIDE_DEF);
    fixture.move_to(fixture.point(PQR), Modifiers::NONE);
    fixture.release(fixture.point(PQR), Modifiers::NONE);
    assert_eq!(fixture.text(), TEXT);
    assert_eq!(fixture.selections(), vec![(INSIDE_DEF, PQR)]);

    let mut fixture = Fixture::new(false);
    fixture.select(0, &[DEF]);
    fixture.frame(Vec::new(), Modifiers::NONE);
    let inside = fixture.point(INSIDE_DEF);
    fixture.press(inside, Modifiers::ALT);
    fixture.move_to(fixture.point(INSIDE_DEF + 1), Modifiers::ALT);
    fixture.move_to(fixture.point(PQR), Modifiers::ALT);
    fixture.release(fixture.point(PQR), Modifiers::ALT);
    assert_eq!(fixture.text(), TEXT);
    assert_ne!(fixture.selections(), vec![DEF]);

    fixture.time += DOUBLE_CLICK_GAP;
    fixture.select(0, &[(0, 0)]);
    fixture.frame(Vec::new(), Modifiers::NONE);
    fixture.press(inside, Modifiers::NONE);
    fixture.release(inside, Modifiers::NONE);
    fixture.press(inside, Modifiers::NONE);
    fixture.release(inside, Modifiers::NONE);
    assert_eq!(fixture.selections(), vec![DEF]);
    fixture.press(inside, Modifiers::NONE);
    assert_eq!(fixture.selections(), vec![(0, DEF.1 + 1)]);
    fixture.release(inside, Modifiers::NONE);
    assert_eq!(fixture.text(), TEXT);

    fixture.time += DOUBLE_CLICK_GAP;
    fixture.select(0, &[(DEF.0, JKL.1)]);
    fixture.frame(Vec::new(), Modifiers::NONE);
    let after_line = pos2(fixture.point(DEF.1).x + OUTSIDE, inside.y);
    fixture.press(after_line, Modifiers::NONE);
    fixture.move_to(fixture.point(PQR), Modifiers::NONE);
    fixture.release(fixture.point(PQR), Modifiers::NONE);
    assert_eq!(fixture.selections(), vec![(DEF.1, PQR)]);
    assert_eq!(fixture.text(), TEXT);
}

#[test]
fn 가로_스크롤바_위로_끌면_그_행_끝에_표식을_두고_놓아도_본문을_바꾸지_않는다() {
    let text = tall_text();
    let mut fixture = Fixture::with(
        &text,
        false,
        EditorPresentation::default(),
        SurfaceExtras::default(),
    );
    fixture.select(0, &[DEF]);
    fixture.frame(Vec::new(), Modifiers::NONE);
    let rect = fixture.geometry.as_ref().unwrap().rect;
    let over_scrollbar = pos2(fixture.point(INSIDE_DEF).x, rect.bottom() - SCROLLBAR_INSET);
    let end = line_end(
        &text,
        ((over_scrollbar.y - rect.top()) / LINE_HEIGHT).floor() as usize,
    );
    fixture.grab(INSIDE_DEF);
    fixture.move_to(over_scrollbar, Modifiers::NONE);
    fixture.frame(Vec::new(), Modifiers::NONE);
    assert_eq!(
        fixture.marker(),
        Some(pos2(
            fixture.point(end).x - CHARACTER_INSET,
            fixture.row_top(end)
        ))
    );
    fixture.release(over_scrollbar, Modifiers::NONE);
    assert_eq!(fixture.text(), text);
    assert_eq!(fixture.selections(), vec![DEF]);
}

#[test]
fn 부드러운_스크롤이_켜져도_표식_드러내기는_즉시_스크롤한다() {
    let text = tall_text();
    let mut presentation = EditorPresentation::default();
    presentation.options.smooth_scrolling = true;
    let mut fixture = Fixture::with(&text, false, presentation, SurfaceExtras::default());
    fixture.select(0, &[DEF]);
    fixture.frame(Vec::new(), Modifiers::NONE);
    let rect = fixture.geometry.as_ref().unwrap().rect;
    let below = pos2(fixture.point(INSIDE_DEF).x, rect.bottom() + OUTSIDE);
    let revealed_row = ((below.y - rect.top()) / LINE_HEIGHT).floor();
    fixture.grab(INSIDE_DEF);
    fixture.move_to(below, Modifiers::NONE);
    fixture.frame(Vec::new(), Modifiers::NONE);
    let scroll = fixture.geometry.as_ref().unwrap().scroll.y;
    assert_eq!(scroll, (revealed_row + 1.0) * LINE_HEIGHT - rect.height());
    fixture.frame(Vec::new(), Modifiers::NONE);
    assert_eq!(fixture.geometry.as_ref().unwrap().scroll.y, scroll);
    assert!(fixture.marker().is_some());
}

#[test]
fn view_zone_위로_끌면_선택_시작_기준으로_앞뒤_줄에_표식을_두고_놓아도_본문을_바꾸지_않는다() {
    let mut fixture = Fixture::with(
        TEXT,
        false,
        EditorPresentation::default(),
        SurfaceExtras {
            zones: vec![ExtraZone {
                after_line: Some(0),
                height: ZONE_LINES * LINE_HEIGHT,
            }],
            ..Default::default()
        },
    );
    fixture.select(0, &[JKL]);
    fixture.frame(Vec::new(), Modifiers::NONE);
    let zone = pos2(
        fixture.point(INSIDE_DEF).x,
        fixture.row_top(0) + LINE_HEIGHT * (1.0 + ZONE_LINES / 2.0),
    );
    fixture.grab(JKL.0 + 1);
    fixture.move_to(zone, Modifiers::NONE);
    fixture.frame(Vec::new(), Modifiers::NONE);
    assert_eq!(
        fixture.marker(),
        Some(pos2(
            fixture.point(DEF.1).x - CHARACTER_INSET,
            fixture.row_top(DEF.1)
        ))
    );
    fixture.release(zone, Modifiers::NONE);
    assert_eq!(fixture.text(), TEXT);
    assert_eq!(fixture.selections(), vec![JKL]);

    fixture.time += DOUBLE_CLICK_GAP;
    fixture.select(0, &[DEF]);
    fixture.frame(Vec::new(), Modifiers::NONE);
    let next_line = DEF.1 + 1;
    fixture.grab(INSIDE_DEF);
    fixture.move_to(zone, Modifiers::NONE);
    fixture.frame(Vec::new(), Modifiers::NONE);
    assert_eq!(
        fixture.marker(),
        Some(pos2(
            fixture.point(next_line).x - CHARACTER_INSET,
            fixture.row_top(next_line)
        ))
    );
    fixture.release(zone, Modifiers::NONE);
    assert_eq!(fixture.text(), TEXT);
    assert_eq!(fixture.selections(), vec![DEF]);
}
