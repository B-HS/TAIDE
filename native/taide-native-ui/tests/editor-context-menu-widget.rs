#![cfg(feature = "native-host")]

use std::sync::Arc;

use egui::os::OperatingSystem;
use egui::{
    Color32, Event, FontId, FullOutput, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, pos2,
    vec2,
};
use taide_model::ids::{PaneId, TabId};
use taide_native_editor::sticky_model::{StickyModel, StickyScope};
use taide_native_editor::store::{EditorLimits, EditorStore};
use taide_native_editor::view::{Selection, SelectionSet, ViewId, ViewKey};
use taide_native_ui::editor_context_menu::{self, Action, Context, Output, Request};
use taide_native_ui::editor_sticky_scroll::EditorStickyColors;
use taide_native_ui::editor_surface::{
    EditorAppearance, EditorDisplayOptions, EditorInput, EditorOutput, EditorPresentation,
    NativeEditor,
};

const TEXT: &str = "ab\u{1f600}cd\nword\nlast";
const FONT_SIZE: f32 = 14.0;
const LINE_HEIGHT: f32 = 20.0;
const FRAME_STEP: f64 = 0.1;
const BYTE_LIMIT: usize = 4096;
const UNDO_LIMIT: usize = 4;
const SCREEN: egui::Vec2 = vec2(700.0, 450.0);
const POINTER_OFFSET: f32 = 1.0;
const SCROLL_TEXT_REPEATS: usize = 80;
const RELEASE_GAP_FRAMES: usize = 3;
const KEPT_OPEN_FRAMES: usize = 4;
const DISPLAY_SCALES: [f32; 2] = [1.0, 2.0];
const SUBPIXEL_OFFSETS: [f32; 5] = [0.0, 0.2, 0.4, 0.6, 0.8];
const STICKY_LABEL: &str = "Sticky Scroll";
const STICKY_BODY_LINES: usize = 30;
const STICKY_SCROLLED_LINES: f32 = 5.0;

#[test]
fn 키보드_메뉴_요청_뒤_같은_프레임의_문자와_실행은_본문에_새지_않는다() {
    let mut fixture = Fixture::new();
    fixture.frame(Vec::new(), false);
    let (body, menu, _) = fixture.frame(
        vec![
            Event::Key {
                key: Key::F10,
                physical_key: Some(Key::F10),
                pressed: true,
                repeat: false,
                modifiers: Modifiers {
                    shift: true,
                    ..Modifiers::NONE
                },
            },
            Event::Text("Copy".into()),
            key(Key::Enter),
        ],
        false,
    );
    let document = fixture.store.views().get(fixture.view).unwrap().document;
    assert_eq!(
        menu.invocation.as_ref().map(|invocation| invocation.action),
        Some(Action::Copy),
        "opened={}, body_clicked={}, contents={}, focus={:?}",
        menu.opened,
        body.response.clicked(),
        fixture.store.documents().snapshot(document).unwrap().rope,
        fixture.context.memory(|memory| memory.focused())
    );
    assert_eq!(
        fixture
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string(),
        TEXT
    );
}

struct Fixture {
    context: egui::Context,
    store: EditorStore,
    view: ViewId,
    editor: NativeEditor,
    time: f64,
    menu: Context,
    enabled: bool,
    excluded: Vec<Rect>,
    presentation: EditorPresentation,
}

impl Fixture {
    fn new() -> Self {
        Self::with_text(TEXT)
    }

    fn with_text(text: &str) -> Self {
        let mut store = EditorStore::new(EditorLimits {
            max_documents: 1,
            max_views: 1,
            max_undo_groups: UNDO_LIMIT,
            max_document_bytes: BYTE_LIMIT,
        })
        .unwrap();
        let tab = TabId::new();
        let document = store
            .open_untitled(tab.clone(), text, "rust".into())
            .unwrap();
        let view = store
            .attach_view(
                ViewKey {
                    window: "menu-widget-fixture".into(),
                    pane: PaneId::new(),
                    tab,
                },
                document,
            )
            .unwrap();
        Self {
            context: egui::Context::default(),
            store,
            view,
            time: 0.0,
            menu: Context::default(),
            enabled: true,
            excluded: Vec::new(),
            presentation: EditorPresentation::default(),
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
                    line_numbers: true,
                    indent: "    ".into(),
                },
            },
        }
    }

    fn frame(&mut self, events: Vec<Event>, keyboard: bool) -> (EditorOutput, Output, FullOutput) {
        self.time += FRAME_STEP;
        let mut shown = None;
        let mut menu = None;
        let mut invocations = Vec::new();
        let mut opened = false;
        let mut selection_changed = false;
        let context = self.context.clone();
        let mut painted = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
                time: Some(self.time),
                events,
                ..Default::default()
            },
            |ui| {
                if !self.enabled {
                    ui.disable();
                }
                let output = self
                    .editor
                    .show_presented(
                        ui,
                        &mut self.store,
                        self.view,
                        EditorInput {
                            request_focus: self.time == FRAME_STEP,
                            keymap: |ui: &egui::Ui, event: &Event, _: bool| {
                                if matches!(event, Event::Key { key: Key::F10, pressed: true, modifiers, .. } if modifiers.shift) {
                                    let index = taide_native_ui::keymap::event_index(ui.ctx(), event, &mut 0);
                                    editor_context_menu::request_keyboard(ui.ctx(), ui.make_persistent_id(("native-code-editor", self.view)), index);
                                    return true;
                                }
                                false
                            },
                            route: |response: &egui::Response| {
                                response.ctx.keyboard_input_route(response.id)
                            },
                        },
                        &self.presentation,
                    )
                    .unwrap();
                let context = self.menu;
                let menu_output = editor_context_menu::show(
                    ui,
                    &mut self.store,
                    Request {
                        source: self.view,
                        owner: self.view,
                        response: &output.response,
                        geometry: &output.geometry,
                        keyboard_open: keyboard,
                        excluded: &self.excluded,
                    },
                    |store, view| {
                        let current = store.views().get(view).unwrap();
                        let context = Context {
                            has_selection: current
                                .selection
                                .selections
                                .iter()
                                .any(|selection| selection.anchor != selection.head),
                            ..context
                        };
                        editor_context_menu::groups(context, "Peek".into(), |_, label| {
                            (label.into(), Some("Test Key".into()))
                        })
                    },
                )
                .unwrap();
                if let Some(invocation) = &menu_output.invocation {
                    invocations.push(invocation.clone());
                }
                opened |= menu_output.opened;
                selection_changed |= menu_output.selection_changed;
                menu = Some(menu_output);
                shown = Some(output);
            },
        );
        painted.textures_delta.clear();
        assert!(
            invocations.len() <= 1,
            "a frame must emit at most one menu command"
        );
        let mut menu = menu.unwrap();
        menu.invocation = invocations.into_iter().next();
        menu.opened |= opened;
        menu.selection_changed |= selection_changed;
        (shown.unwrap(), menu, painted)
    }

    fn selection(&self) -> SelectionSet {
        self.store.views().get(self.view).unwrap().selection.clone()
    }

    fn select(&mut self, selection: SelectionSet) {
        let view = self.store.views().get(self.view).unwrap();
        self.store
            .set_view_state(
                self.view,
                selection,
                view.scroll.clone(),
                view.folds.clone(),
            )
            .unwrap();
    }

    fn open_at(&mut self, position: Pos2) -> Output {
        let (_, menu, _) = self.frame(
            vec![
                Event::PointerMoved(position),
                Event::PointerButton {
                    pos: position,
                    button: PointerButton::Secondary,
                    pressed: true,
                    modifiers: Modifiers::NONE,
                },
            ],
            false,
        );
        menu
    }

    fn text(&self) -> String {
        self.store
            .documents()
            .snapshot(self.store.views().get(self.view).unwrap().document)
            .unwrap()
            .rope
            .to_string()
    }
}

fn key(key: Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

#[test]
fn 실제_우클릭_메뉴는_다중_선택과_주_선택_및_키_표시를_보존한다() {
    let mut fixture = Fixture::new();
    let selection = SelectionSet {
        primary: 1,
        selections: vec![
            Selection { anchor: 2, head: 0 },
            Selection {
                anchor: 13,
                head: 9,
            },
        ],
    };
    fixture.select(selection.clone());
    let (shown, _, _) = fixture.frame(Vec::new(), false);
    let point = shown.geometry.caret_rect(11).unwrap().center() + vec2(POINTER_OFFSET, 0.0);
    let opened = fixture.open_at(point);
    assert!(opened.opened);
    assert!(opened.geometry.rect.is_some());
    assert_eq!(fixture.selection(), selection);
    let (_, menu, painted) = fixture.frame(Vec::new(), false);
    assert!(
        menu.geometry
            .items
            .iter()
            .any(|(action, _)| *action == Action::Copy)
    );
    assert!(painted.shapes.iter().any(
        |shape| matches!(&shape.shape, egui::Shape::Text(text) if text.galley.text() == "Test Key")
    ));
    assert_eq!(fixture.text(), TEXT);
}

#[test]
fn 본문_밖_선택과_빈_본문_우클릭은_정확한_문자_위치와_eof를_선택한다() {
    let mut fixture = Fixture::new();
    let (shown, _, _) = fixture.frame(Vec::new(), false);
    let point = shown.geometry.caret_rect(6).unwrap().center();
    let opened = fixture.open_at(point);
    assert!(opened.selection_changed);
    assert_eq!(
        fixture.selection().selections,
        [Selection { anchor: 6, head: 6 }]
    );
    fixture.frame(vec![key(Key::Escape)], false);
    fixture.frame(
        vec![Event::PointerButton {
            pos: point,
            button: PointerButton::Secondary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
        false,
    );
    let (shown, _, _) = fixture.frame(Vec::new(), false);
    let point = pos2(
        shown.geometry.content_rect.center().x,
        shown.geometry.content_rect.bottom() - LINE_HEIGHT,
    );
    let opened = fixture.open_at(point);
    assert!(opened.opened);
    assert_eq!(
        fixture.selection().selections,
        [Selection {
            anchor: TEXT.len(),
            head: TEXT.len()
        }]
    );
}

#[test]
fn gutter와_명시한_위젯_영역은_메뉴와_선택을_열지_않는다() {
    for excluded in [false, true] {
        let mut fixture = Fixture::new();
        let (shown, _, _) = fixture.frame(Vec::new(), false);
        let before = fixture.selection();
        let point = if excluded {
            shown.geometry.caret_rect(6).unwrap().center()
        } else {
            pos2(
                shown.geometry.gutter_rect.center().x,
                shown.geometry.caret_rect(0).unwrap().center().y,
            )
        };
        if excluded {
            fixture.excluded = vec![Rect::from_center_size(
                point,
                vec2(LINE_HEIGHT, LINE_HEIGHT),
            )];
        }
        let opened = fixture.open_at(point);
        assert!(!opened.opened);
        assert!(opened.geometry.rect.is_none());
        assert_eq!(fixture.selection(), before);
        fixture.frame(vec![Event::Text("x".into())], false);
        assert_eq!(fixture.text(), format!("x{TEXT}"), "excluded={excluded}");
    }
}

#[test]
fn 키보드_메뉴의_같은_프레임_방향과_실행은_본문에_줄바꿈을_넣지_않는다() {
    let mut fixture = Fixture::new();
    fixture.frame(Vec::new(), false);
    let (_, opened, _) = fixture.frame(Vec::new(), true);
    assert!(opened.opened);
    let (_, menu, _) = fixture.frame(
        vec![key(Key::ArrowDown), key(Key::ArrowDown), key(Key::Enter)],
        false,
    );
    assert_eq!(
        menu.invocation.as_ref().map(|invocation| invocation.action),
        Some(Action::Command("editor.action.changeAll"))
    );
    assert_eq!(fixture.text(), TEXT);
    let (_, closed, _) = fixture.frame(Vec::new(), false);
    assert!(closed.geometry.rect.is_none());
}

#[test]
fn peek_하위_메뉴는_오른쪽_끝_실행을_보존한다() {
    let mut fixture = Fixture::new();
    fixture.menu.definition = true;
    fixture.menu.type_definition = true;
    fixture.frame(Vec::new(), false);
    fixture.frame(Vec::new(), true);
    fixture.frame(
        vec![
            key(Key::ArrowDown),
            key(Key::ArrowDown),
            key(Key::ArrowDown),
            key(Key::ArrowDown),
        ],
        false,
    );
    let (_, submenu, _) = fixture.frame(vec![key(Key::ArrowRight)], false);
    assert!(
        submenu
            .geometry
            .items
            .iter()
            .any(|(action, _)| *action == Action::Command("editor.action.peekTypeDefinition"))
    );
    let (_, selected, _) = fixture.frame(vec![key(Key::End), key(Key::Enter)], false);
    assert_eq!(
        selected
            .invocation
            .as_ref()
            .map(|invocation| invocation.action),
        Some(Action::Command("editor.action.peekTypeDefinition"))
    );
    assert_eq!(fixture.text(), TEXT);
}

#[test]
fn 문자_검색과_반복_문자는_메뉴_항목을_순환하고_escape는_본문_포커스를_돌린다() {
    let mut fixture = Fixture::new();
    fixture.frame(Vec::new(), false);
    fixture.frame(Vec::new(), true);
    fixture.frame(vec![Event::Text("c".into())], false);
    fixture.frame(vec![Event::Text("c".into())], false);
    let (_, selected, _) = fixture.frame(vec![key(Key::Enter)], false);
    assert_eq!(
        selected
            .invocation
            .as_ref()
            .map(|invocation| invocation.action),
        Some(Action::Cut)
    );
    fixture.frame(Vec::new(), true);
    let (shown, menu, _) = fixture.frame(vec![key(Key::Escape)], false);
    assert!(menu.invocation.is_none());
    let (next, closed, _) = fixture.frame(Vec::new(), false);
    assert!(closed.geometry.rect.is_none());
    assert!(shown.response.has_focus() || next.response.has_focus());
    assert_eq!(fixture.text(), TEXT);
}

#[test]
fn 스크롤과_공급_조건_변경과_비활성은_이전_메뉴를_회수한다() {
    for mutation in ["scroll", "provider", "disabled"] {
        let mut fixture = if mutation == "scroll" {
            Fixture::with_text(&TEXT.repeat(SCROLL_TEXT_REPEATS))
        } else {
            Fixture::new()
        };
        let before = fixture.text();
        fixture.frame(Vec::new(), false);
        fixture.frame(Vec::new(), true);
        match mutation {
            "scroll" => {
                let view = fixture.store.views().get(fixture.view).unwrap();
                let mut scroll = view.scroll.clone();
                scroll.y = LINE_HEIGHT;
                fixture
                    .store
                    .set_view_state(
                        fixture.view,
                        view.selection.clone(),
                        scroll,
                        view.folds.clone(),
                    )
                    .unwrap();
            }
            "provider" => fixture.menu.definition = true,
            "disabled" => fixture.enabled = false,
            _ => unreachable!(),
        }
        let (_, menu, _) = fixture.frame(Vec::new(), false);
        assert!(menu.geometry.rect.is_none(), "{mutation}");
        assert!(menu.invocation.is_none());
        assert_eq!(fixture.text(), before);
    }
}

#[test]
fn 직렬_문자_검색과_enter는_같은_프레임에서_선택한_항목을_한_번_실행한다() {
    let mut fixture = Fixture::new();
    fixture.frame(Vec::new(), false);
    fixture.frame(Vec::new(), true);
    let (_, output, _) = fixture.frame(vec![Event::Text("p".into()), key(Key::Enter)], false);
    assert_eq!(
        output
            .invocation
            .as_ref()
            .map(|invocation| invocation.action),
        Some(Action::Paste)
    );
    assert_eq!(fixture.text(), TEXT);
}

#[test]
fn 직렬_방향_하위_메뉴_선택과_enter는_같은_프레임_순서를_보존한다() {
    let mut fixture = Fixture::new();
    fixture.menu.definition = true;
    fixture.menu.type_definition = true;
    fixture.frame(Vec::new(), false);
    fixture.frame(Vec::new(), true);
    let (_, output, _) = fixture.frame(
        vec![
            key(Key::ArrowDown),
            key(Key::ArrowDown),
            key(Key::ArrowDown),
            key(Key::ArrowDown),
            key(Key::ArrowRight),
            key(Key::End),
            key(Key::Enter),
        ],
        false,
    );
    assert_eq!(
        output
            .invocation
            .as_ref()
            .map(|invocation| invocation.action),
        Some(Action::Command("editor.action.peekTypeDefinition"))
    );
    assert_eq!(fixture.text(), TEXT);
}

#[test]
fn 왼쪽과_escape는_하위_메뉴만_닫고_루트_포커스를_보존한다() {
    for close_key in [Key::ArrowLeft, Key::Escape] {
        let mut fixture = Fixture::new();
        fixture.menu.definition = true;
        fixture.frame(Vec::new(), false);
        fixture.frame(Vec::new(), true);
        fixture.frame(
            vec![
                key(Key::ArrowDown),
                key(Key::ArrowDown),
                key(Key::ArrowDown),
                key(Key::ArrowRight),
            ],
            false,
        );
        let (_, output, _) = fixture.frame(vec![key(close_key)], false);
        assert!(output.geometry.rect.is_some());
        assert!(
            !output
                .geometry
                .items
                .iter()
                .any(|(action, _)| *action == Action::Command("editor.action.peekDefinition"))
        );
        assert!(output.invocation.is_none());
        let (_, selected, _) = fixture.frame(vec![key(Key::ArrowUp), key(Key::Enter)], false);
        assert_eq!(
            selected
                .invocation
                .as_ref()
                .map(|invocation| invocation.action),
            Some(Action::ToggleMinimap)
        );
        assert_eq!(fixture.text(), TEXT);
    }
}

#[test]
fn 실제_항목_클릭은_메뉴_소유_선택을_보존하고_명령을_한_번만_반환한다() {
    let mut fixture = Fixture::new();
    fixture.frame(Vec::new(), false);
    let (_, menu, _) = fixture.frame(Vec::new(), true);
    let position = menu
        .geometry
        .items
        .iter()
        .find(|(action, _)| *action == Action::Copy)
        .unwrap()
        .1
        .center();
    let (_, pressed, _) = fixture.frame(
        vec![
            Event::PointerMoved(position),
            Event::PointerButton {
                pos: position,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ],
        false,
    );
    assert!(pressed.invocation.is_none());
    let (_, selected, _) = fixture.frame(
        vec![Event::PointerButton {
            pos: position,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
        false,
    );
    let invocation = selected.invocation.unwrap();
    assert_eq!(invocation.action, Action::Copy);
    assert_eq!(invocation.session.source, fixture.view);
    assert!(invocation.session.matches(
        &fixture.store,
        fixture.view,
        fixture.view,
        egui::ViewportId::ROOT
    ));
    let (_, closed, _) = fixture.frame(Vec::new(), false);
    assert!(closed.invocation.is_none());
    assert!(closed.geometry.rect.is_none());
    assert_eq!(fixture.text(), TEXT);
}

#[test]
fn 우클릭과_메뉴_키가_같은_프레임에_와도_본문_입력으로_새지_않는다() {
    let mut fixture = Fixture::new();
    let (shown, _, _) = fixture.frame(Vec::new(), false);
    let position = shown.geometry.caret_rect(9).unwrap().center();
    let (_, output, _) = fixture.frame(
        vec![
            Event::PointerMoved(position),
            Event::PointerButton {
                pos: position,
                button: PointerButton::Secondary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
            key(Key::ArrowDown),
            key(Key::ArrowDown),
            key(Key::Enter),
        ],
        false,
    );
    assert_eq!(
        fixture.text(),
        TEXT,
        "opened={}, rect={:?}, selection={:?}",
        output.opened,
        output.geometry.rect,
        fixture.selection()
    );
    assert_eq!(
        output
            .invocation
            .as_ref()
            .map(|invocation| invocation.action),
        Some(Action::Command("editor.action.changeAll")),
        "opened={}, rect={:?}, selection={:?}, remaining={:?}",
        output.opened,
        output.geometry.rect,
        fixture.selection(),
        fixture.context.input(|input| input.events.clone())
    );
    assert_eq!(fixture.text(), TEXT);
    assert_eq!(
        fixture.selection().selections,
        [Selection { anchor: 9, head: 9 }]
    );
}

#[derive(Clone, Copy, Debug)]
enum Release {
    SameFrame,
    NextFrame,
    AfterFrames,
}

const RELEASES: [Release; 3] = [Release::SameFrame, Release::NextFrame, Release::AfterFrames];

fn pointer(position: Pos2, button: PointerButton, pressed: bool) -> Event {
    Event::PointerButton {
        pos: position,
        button,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

const IN_PLACE_TARGETS: usize = 3;

fn in_place_targets(shown: &EditorOutput) -> [(&'static str, Pos2, usize); IN_PLACE_TARGETS] {
    let content = shown.geometry.content_rect;
    let first_line = shown.geometry.caret_rect(0).unwrap().center().y;
    [
        (
            "below the last line",
            pos2(content.center().x, content.bottom() - LINE_HEIGHT),
            TEXT.len(),
        ),
        (
            "right of the first line end",
            pos2(content.right() - LINE_HEIGHT, first_line),
            TEXT.find('\n').unwrap(),
        ),
        ("on text", shown.geometry.caret_rect(6).unwrap().center(), 6),
    ]
}

impl Fixture {
    fn right_click_in_place(&mut self, position: Pos2, release: Release) -> (bool, Output) {
        let mut press = vec![
            Event::PointerMoved(position),
            pointer(position, PointerButton::Secondary, true),
        ];
        let up = pointer(position, PointerButton::Secondary, false);
        if let Release::SameFrame = release {
            press.push(up);
            let (_, both, _) = self.frame(press, false);
            return (both.opened, both);
        }
        let (_, opened, _) = self.frame(press, false);
        if let Release::AfterFrames = release {
            for _ in 0..RELEASE_GAP_FRAMES {
                self.frame(Vec::new(), false);
            }
        }
        let (_, released, _) = self.frame(vec![up], false);
        (opened.opened, released)
    }
}

#[test]
fn 제자리_우클릭의_놓기는_빈_부분과_줄_끝_오른쪽과_글자_위의_메뉴를_닫지_않는다() {
    let mut closed = Vec::new();
    for scale in DISPLAY_SCALES {
        for offset in SUBPIXEL_OFFSETS {
            for release in RELEASES {
                for target in 0..IN_PLACE_TARGETS {
                    let mut fixture = Fixture::new();
                    fixture.context.set_zoom_factor(scale);
                    fixture.frame(Vec::new(), false);
                    let (shown, _, _) = fixture.frame(Vec::new(), false);
                    let (place, base, caret) = in_place_targets(&shown)[target];
                    let position = base + vec2(offset, offset);
                    let case = format!("{place}, scale {scale}, offset {offset}, {release:?}");
                    let (opened, released) = fixture.right_click_in_place(position, release);
                    assert!(opened, "{case}: the menu did not open");
                    let mut kept_frames = usize::from(released.geometry.rect.is_some());
                    for _ in 0..KEPT_OPEN_FRAMES {
                        let (_, kept, _) = fixture.frame(Vec::new(), false);
                        if kept_frames == 0 || kept.geometry.rect.is_none() {
                            break;
                        }
                        kept_frames += 1;
                    }
                    if kept_frames <= KEPT_OPEN_FRAMES {
                        closed.push(format!("{case}: open {kept_frames} frames"));
                    }
                    assert_eq!(
                        fixture.selection().selections,
                        [Selection {
                            anchor: caret,
                            head: caret
                        }],
                        "{case}"
                    );
                    assert_eq!(fixture.text(), TEXT);
                }
            }
        }
    }
    assert!(
        closed.is_empty(),
        "the release of the opening right click closed the menu:\n{}",
        closed.join("\n")
    );
}

#[test]
fn 제자리_우클릭_뒤_다른_자리_우클릭은_그_자리에_다시_열고_메뉴_밖_누름과_escape는_닫는다() {
    for closing in ["primary outside", "secondary outside", "escape"] {
        let mut fixture = Fixture::new();
        let (shown, _, _) = fixture.frame(Vec::new(), false);
        let [(_, below, _), _, (_, on_text, text_caret)] = in_place_targets(&shown);
        let (_, first) = fixture.right_click_in_place(below, Release::NextFrame);
        let first_rect = first.geometry.rect.unwrap();
        let (reopened, released) = fixture.right_click_in_place(on_text, Release::NextFrame);
        assert!(
            reopened,
            "{closing}: a right click elsewhere did not reopen"
        );
        let second_rect = released.geometry.rect.unwrap();
        assert_ne!(first_rect.min, second_rect.min, "{closing}");
        assert!(
            second_rect.expand(POINTER_OFFSET).contains(on_text),
            "{closing}: {second_rect:?} is not anchored at {on_text:?}"
        );
        assert_eq!(
            fixture.selection().selections,
            [Selection {
                anchor: text_caret,
                head: text_caret
            }]
        );
        let (_, kept, _) = fixture.frame(Vec::new(), false);
        assert!(kept.geometry.rect.is_some(), "{closing}");
        let elsewhere = pos2(
            shown.geometry.gutter_rect.center().x,
            shown.geometry.caret_rect(0).unwrap().center().y,
        );
        assert!(!first_rect.contains(elsewhere) && !second_rect.contains(elsewhere));
        let events = match closing {
            "primary outside" => vec![
                Event::PointerMoved(elsewhere),
                pointer(elsewhere, PointerButton::Primary, true),
                pointer(elsewhere, PointerButton::Primary, false),
            ],
            "secondary outside" => vec![
                Event::PointerMoved(elsewhere),
                pointer(elsewhere, PointerButton::Secondary, true),
                pointer(elsewhere, PointerButton::Secondary, false),
            ],
            _ => vec![key(Key::Escape)],
        };
        fixture.frame(events, false);
        let (_, closed, _) = fixture.frame(Vec::new(), false);
        assert!(closed.geometry.rect.is_none(), "{closing}");
        assert!(closed.invocation.is_none(), "{closing}");
        assert_eq!(fixture.text(), TEXT);
    }
}

#[test]
fn 편집기_메뉴_항목은_아이콘_없이_같은_왼쪽에서_글자를_시작한다() {
    let mut fixture = Fixture::new();
    fixture.menu.definition = true;
    fixture.frame(Vec::new(), false);
    fixture.frame(Vec::new(), true);
    let (_, menu, painted) = fixture.frame(Vec::new(), false);
    let rows = menu
        .geometry
        .items
        .iter()
        .map(|(_, rect)| *rect)
        .chain(menu.geometry.submenus.iter().copied())
        .collect::<Vec<_>>();
    assert!(rows.len() > 1);
    let lefts = rows
        .iter()
        .map(|row| {
            painted
                .shapes
                .iter()
                .filter_map(|clipped| match &clipped.shape {
                    egui::Shape::Text(text) if row.contains(text.pos) => Some(text.pos.x),
                    _ => None,
                })
                .fold(f32::INFINITY, f32::min)
        })
        .collect::<Vec<_>>();
    for (row, left) in rows.iter().zip(&lefts) {
        assert_eq!(*left, lefts[0], "{row:?}");
        let before_label = Rect::from_x_y_ranges(row.left()..=*left, row.y_range());
        assert!(!painted.shapes.iter().any(|clipped| matches!(
            &clipped.shape,
            egui::Shape::Mesh(mesh) if before_label.contains_rect(mesh.calc_bounds())
        )));
    }
}

#[test]
fn 누름으로_연_편집기_메뉴는_누른_채_항목에서_놓으면_그_명령을_고르고_제자리_놓기는_고르지_않는다()
{
    let mut fixture = Fixture::new();
    fixture.context.set_os(egui::os::OperatingSystem::Mac);
    let (shown, _, _) = fixture.frame(Vec::new(), false);
    let [(_, below, _), _, _] = in_place_targets(&shown);
    let (opened, in_place) = fixture.right_click_in_place(below, Release::NextFrame);
    assert!(opened && in_place.invocation.is_none() && in_place.geometry.rect.is_some());
    fixture.frame(vec![key(Key::Escape)], false);
    fixture.frame(
        vec![
            Event::PointerMoved(below),
            pointer(below, PointerButton::Secondary, true),
        ],
        false,
    );
    let (_, held, _) = fixture.frame(Vec::new(), false);
    let copy = held
        .geometry
        .items
        .iter()
        .find(|(action, _)| *action == Action::Copy)
        .expect("the held menu shows Copy")
        .1
        .center();
    let (_, moved, _) = fixture.frame(vec![Event::PointerMoved(copy)], false);
    assert!(moved.invocation.is_none(), "chosen before the release");
    let (_, released, _) =
        fixture.frame(vec![pointer(copy, PointerButton::Secondary, false)], false);
    assert_eq!(
        released.invocation.map(|invocation| invocation.action),
        Some(Action::Copy)
    );
    let (_, closed, _) = fixture.frame(Vec::new(), false);
    assert!(closed.geometry.rect.is_none() && closed.invocation.is_none());
    assert_eq!(fixture.text(), TEXT);
}

#[test]
fn 제자리_우클릭으로_연_메뉴의_항목_클릭은_그_명령을_한_번_실행하고_닫는다() {
    for release in RELEASES {
        let mut fixture = Fixture::new();
        let (shown, _, _) = fixture.frame(Vec::new(), false);
        let [(_, below, _), _, _] = in_place_targets(&shown);
        fixture.right_click_in_place(below, release);
        let (_, menu, _) = fixture.frame(Vec::new(), false);
        let copy = menu
            .geometry
            .items
            .iter()
            .find(|(action, _)| *action == Action::Copy)
            .unwrap_or_else(|| panic!("{release:?}: the menu closed before the click"))
            .1
            .center();
        let (_, selected, _) = fixture.frame(
            vec![
                Event::PointerMoved(copy),
                pointer(copy, PointerButton::Primary, true),
                pointer(copy, PointerButton::Primary, false),
            ],
            false,
        );
        assert_eq!(
            selected
                .invocation
                .as_ref()
                .map(|invocation| invocation.action),
            Some(Action::Copy),
            "{release:?}"
        );
        let (_, closed, _) = fixture.frame(Vec::new(), false);
        assert!(closed.geometry.rect.is_none(), "{release:?}");
        assert!(closed.invocation.is_none(), "{release:?}");
    }
}

fn sticky_text() -> String {
    format!(
        "outer\n{}\nlast",
        (1..STICKY_BODY_LINES)
            .map(|line| format!("    body{line}"))
            .collect::<Vec<_>>()
            .join("\n")
    )
}

fn sticky_fixture(os: OperatingSystem) -> (Fixture, Pos2) {
    let mut fixture = Fixture::with_text(&sticky_text());
    fixture.context.set_os(os);
    let view = fixture.store.views().get(fixture.view).unwrap().clone();
    let snapshot = fixture.store.documents().snapshot(view.document).unwrap();
    fixture.presentation.options = EditorDisplayOptions {
        sticky_scroll: true,
        sticky_colors: Some(EditorStickyColors {
            background: Color32::BLACK,
            border: Color32::GRAY,
            hover: Color32::DARK_GRAY,
            shadow: Color32::TRANSPARENT,
        }),
        sticky_model: Some(Arc::new(StickyModel::new(
            &snapshot,
            &[StickyScope {
                start_line: 0,
                end_line: STICKY_BODY_LINES,
            }],
        ))),
        sticky_toggle_label: Some(STICKY_LABEL.into()),
        ..EditorDisplayOptions::default()
    };
    let mut scroll = view.scroll.clone();
    scroll.y = LINE_HEIGHT * STICKY_SCROLLED_LINES;
    fixture
        .store
        .set_view_state(fixture.view, view.selection.clone(), scroll, view.folds)
        .unwrap();
    fixture.frame(Vec::new(), false);
    let (shown, _, painted) = fixture.frame(Vec::new(), false);
    let band = Rect::from_min_size(
        shown.geometry.content_rect.left_top(),
        vec2(shown.geometry.content_rect.width(), LINE_HEIGHT),
    );
    assert!(
        painted.shapes.iter().any(|clipped| matches!(
            &clipped.shape,
            egui::Shape::Text(text) if text.galley.job.text == "outer" && band.contains(text.pos)
        )),
        "{os:?}: the sticky line is not shown"
    );
    (fixture, band.left_center() + vec2(LINE_HEIGHT, 0.0))
}

fn sticky_label(painted: &FullOutput) -> Option<Pos2> {
    painted
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if text.galley.job.text == STICKY_LABEL => {
                Some(Rect::from_min_size(text.pos, text.galley.size()).center())
            }
            _ => None,
        })
}

#[test]
fn 고정_줄_우클릭은_macos에서_누를_때_다른_os에서_놓을_때_고정_줄_메뉴만_열고_편집기_메뉴와_선택은_그대로다()
 {
    let mut failures = Vec::new();
    for os in [OperatingSystem::Mac, OperatingSystem::Windows] {
        let (mut fixture, band) = sticky_fixture(os);
        let before = fixture.selection();
        let (_, pressed, _) = fixture.frame(
            vec![
                Event::PointerMoved(band),
                pointer(band, PointerButton::Secondary, true),
            ],
            false,
        );
        let (_, held, held_painted) = fixture.frame(Vec::new(), false);
        if sticky_label(&held_painted).is_some() != (os == OperatingSystem::Mac) {
            failures.push(format!(
                "{os:?}: the sticky line menu open after the press is {}",
                sticky_label(&held_painted).is_some()
            ));
        }
        let (released_editor, released, _) =
            fixture.frame(vec![pointer(band, PointerButton::Secondary, false)], false);
        let (kept_editor, kept, kept_painted) = fixture.frame(Vec::new(), false);
        if sticky_label(&kept_painted).is_none() {
            failures.push(format!(
                "{os:?}: the sticky line menu is closed after the release"
            ));
        }
        for (stage, menu) in [
            ("press", &pressed),
            ("held", &held),
            ("release", &released),
            ("after the release", &kept),
        ] {
            if menu.opened || menu.geometry.rect.is_some() {
                failures.push(format!(
                    "{os:?}, {stage}: the editor menu opened over the sticky line"
                ));
            }
        }
        if fixture.selection() != before {
            failures.push(format!(
                "{os:?}: the right click moved the selection to {:?}",
                fixture.selection().selections
            ));
        }
        assert!(!released_editor.toggle_sticky_scroll && !kept_editor.toggle_sticky_scroll);
        assert_eq!(fixture.text(), sticky_text());
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn 고정_줄_메뉴는_메뉴_밖_누름에_놓기_전에_닫고_누른_채_항목에서_놓으면_토글을_한번_요청한다() {
    let (mut fixture, band) = sticky_fixture(OperatingSystem::Mac);
    let (shown, _, _) = fixture.frame(Vec::new(), false);
    let outside = pos2(
        shown.geometry.content_rect.center().x,
        shown.geometry.content_rect.bottom() - LINE_HEIGHT,
    );
    fixture.frame(
        vec![
            Event::PointerMoved(band),
            pointer(band, PointerButton::Secondary, true),
        ],
        false,
    );
    fixture.frame(vec![pointer(band, PointerButton::Secondary, false)], false);
    let (_, _, opened) = fixture.frame(Vec::new(), false);
    let label = sticky_label(&opened).expect("the sticky line menu is open");
    assert!(outside.y > label.y + LINE_HEIGHT);
    fixture.frame(
        vec![
            Event::PointerMoved(outside),
            pointer(outside, PointerButton::Primary, true),
        ],
        false,
    );
    let (held_editor, _, held) = fixture.frame(Vec::new(), false);
    assert!(
        sticky_label(&held).is_none(),
        "a press outside the sticky line menu kept it open until the release"
    );
    let (released_editor, _, _) =
        fixture.frame(vec![pointer(outside, PointerButton::Primary, false)], false);
    assert!(!held_editor.toggle_sticky_scroll && !released_editor.toggle_sticky_scroll);
    fixture.frame(
        vec![
            Event::PointerMoved(band),
            pointer(band, PointerButton::Secondary, true),
        ],
        false,
    );
    let (_, _, held_open) = fixture.frame(Vec::new(), false);
    let item = sticky_label(&held_open).expect("the held press opened the sticky line menu");
    let (moved, _, _) = fixture.frame(vec![Event::PointerMoved(item)], false);
    assert!(!moved.toggle_sticky_scroll, "chosen before the release");
    let (released, _, _) =
        fixture.frame(vec![pointer(item, PointerButton::Secondary, false)], false);
    assert!(
        released.toggle_sticky_scroll,
        "the release over the item did not choose it"
    );
    let (after, _, closed) = fixture.frame(Vec::new(), false);
    assert!(!after.toggle_sticky_scroll);
    assert!(
        sticky_label(&closed).is_none(),
        "the chosen item left the menu open"
    );
    assert_eq!(fixture.text(), sticky_text());
}
