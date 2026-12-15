use egui::{Color32, Event, Id, Key, Modifiers, Pos2, RawInput, Rect, Shape, Visuals};

use super::*;
use crate::ui_tokens::{DISABLED_OPACITY, Tokens};

const FRAME_SECONDS: f64 = 1.0 / 60.0;
const SCREEN: f32 = 800.0;
const DESTRUCTIVE: Color32 = Color32::from_rgb(220, 40, 40);
const ITEM_HOVER: Color32 = Color32::from_rgb(30, 60, 90);
const SEPARATOR: Color32 = Color32::from_rgb(70, 80, 90);
const FOREGROUND: Color32 = Color32::from_rgb(240, 240, 240);
const MUTED: Color32 = Color32::from_rgb(150, 150, 150);

struct Harness {
    context: egui::Context,
    time: f64,
    tokens: Tokens,
    screen: Vec2,
}

impl Harness {
    fn new() -> Self {
        let context = egui::Context::default();
        let mut tokens = Tokens::from_visuals(&Visuals::dark());
        tokens.destructive = DESTRUCTIVE;
        tokens.menu_item_hover = ITEM_HOVER;
        tokens.menu_separator = SEPARATOR;
        tokens.foreground = FOREGROUND;
        tokens.muted_foreground = MUTED;
        tokens.store(&context);
        Self {
            context,
            time: 0.0,
            tokens,
            screen: Vec2::splat(SCREEN),
        }
    }

    fn frame(&mut self, events: Vec<Event>, add: impl FnMut(&mut Ui)) -> egui::FullOutput {
        self.time += FRAME_SECONDS;
        let mut output = self.context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.screen)),
                time: Some(self.time),
                focused: true,
                events,
                ..Default::default()
            },
            add,
        );
        output.textures_delta.clear();
        output
    }

    fn focused(&self) -> Option<Id> {
        self.context.memory(|memory| memory.focused())
    }
}

fn key(key: Key) -> Vec<Event> {
    [true, false]
        .map(|pressed| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        })
        .into()
}

fn typed(character: &str, key: Key) -> Vec<Event> {
    let mut events = vec![Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }];
    events.push(Event::Text(character.into()));
    events.push(Event::Key {
        key,
        physical_key: None,
        pressed: false,
        repeat: false,
        modifiers: Modifiers::NONE,
    });
    events
}

fn rects(output: &egui::FullOutput) -> Vec<(Rect, Color32)> {
    output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            Shape::Rect(rect) => Some((rect.rect, rect.fill)),
            _ => None,
        })
        .collect()
}

fn texts(output: &egui::FullOutput) -> Vec<(String, Rect, Color32)> {
    output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            Shape::Text(text) => Some((
                text.galley.text().to_owned(),
                Rect::from_min_size(text.pos, text.galley.size()),
                text.fallback_color,
            )),
            _ => None,
        })
        .collect()
}

#[test]
fn 메뉴_항목은_원본_크기와_destructive_focus_배경_10퍼센트와_오른쪽_shortcut과_비활성_50퍼센트로_그린다()
 {
    let mut harness = Harness::new();
    let mut responses = Vec::new();
    let draw = |ui: &mut Ui, responses: &mut Vec<Response>| {
        responses.clear();
        ui.vertical(|ui| {
            ui.set_width(MIN_WIDTH * 2.0);
            responses.push(item(ui, Item::new("Open").shortcut("⌘O")));
            responses.push(item(ui, Item::new("Delete").destructive()));
            responses.push(item(ui, Item::new("Paste").enabled(false)));
            responses.push(item(ui, Item::new("Inset").inset()));
        });
    };
    harness.frame(Vec::new(), |ui| draw(ui, &mut responses));
    let delete = responses[1].id;
    harness
        .context
        .memory_mut(|memory| memory.request_focus(delete));
    let output = harness.frame(Vec::new(), |ui| draw(ui, &mut responses));
    let open = responses[0].rect;
    assert_eq!(open.height(), ITEM_PADDING.y * 2.0 + LINE_HEIGHT);
    assert!(rects(&output).contains(&(
        responses[1].rect,
        DESTRUCTIVE.gamma_multiply(DESTRUCTIVE_FOCUS_OPACITY)
    )));
    assert!(!rects(&output).iter().any(|(rect, _)| *rect == open));
    let texts = texts(&output);
    let find = |label: &str| texts.iter().find(|(text, _, _)| text == label).unwrap();
    assert_eq!(find("Delete").2, DESTRUCTIVE);
    assert_eq!(find("Open").2, FOREGROUND);
    assert_eq!(find("Paste").2, FOREGROUND.gamma_multiply(DISABLED_OPACITY));
    let shortcut = find("⌘O");
    assert_eq!(shortcut.2, MUTED);
    assert!((shortcut.1.right() - (open.right() - ITEM_PADDING.x)).abs() <= 1.0);
    for (index, label) in ["Open", "Delete", "Paste"].into_iter().enumerate() {
        let row = responses[index].rect;
        assert!(
            (find(label).1.left() - (row.left() + ITEM_PADDING.x)).abs() <= 1.0,
            "{label}"
        );
    }
    assert!((find("Inset").1.left() - (responses[3].rect.left() + INSET)).abs() <= 1.0);
    assert!(!responses[2].enabled());
    assert!(
        !output
            .shapes
            .iter()
            .any(|clipped| matches!(clipped.shape, Shape::Mesh(_))),
        "menu items paint no icon"
    );
}

#[test]
fn 구분선과_label과_틀은_원본_토큰과_간격을_쓴다() {
    let mut harness = Harness::new();
    let mut separator_rect = Rect::NOTHING;
    let mut label_rect = Rect::NOTHING;
    let output = harness.frame(Vec::new(), |ui| {
        ui.vertical(|ui| {
            ui.set_width(MIN_WIDTH);
            separator_rect = separator(ui).rect;
            label_rect = label(ui, "Recent", egui::FontId::proportional(12.0), 16.0).rect;
        });
    });
    assert_eq!(
        separator_rect.height(),
        SEPARATOR_MARGIN * 2.0 + SEPARATOR_HEIGHT
    );
    let line = Rect::from_center_size(
        separator_rect.center(),
        Vec2::new(
            separator_rect.width() + SEPARATOR_MARGIN * 2.0,
            SEPARATOR_HEIGHT,
        ),
    );
    assert!(rects(&output).contains(&(line, SEPARATOR)));
    assert_eq!(label_rect.height(), 16.0 + ITEM_PADDING.y * 2.0);
    let texts = texts(&output);
    let recent = texts.iter().find(|(text, _, _)| text == "Recent").unwrap();
    assert_eq!(recent.2, FOREGROUND);
    let root = frame(&harness.tokens, false);
    assert_eq!(root.fill, harness.tokens.menu_background);
    assert_eq!(root.stroke.color, harness.tokens.menu_border);
    assert_eq!(root.corner_radius, egui::CornerRadius::same(6));
    assert_eq!(root.inner_margin, egui::Margin::same(PADDING));
    assert_eq!((root.shadow.offset, root.shadow.blur), ([0, 2], 8));
    let sub = frame(&harness.tokens, true);
    assert_eq!((sub.shadow.offset, sub.shadow.blur), ([0, 8], 24));
    let mut styled = Style::default();
    style(harness.tokens)(&mut styled);
    assert_eq!(egui::Frame::menu(&styled), sub);
}

struct Labels {
    ids: Vec<(String, Id)>,
}

impl Labels {
    fn id(&self, label: &str) -> Id {
        self.ids
            .iter()
            .find(|(text, _)| text == label)
            .map(|(_, id)| *id)
            .unwrap()
    }
}

fn open_menu(harness: &mut Harness, labels: &mut Labels, events: Vec<Event>, opening: bool) {
    draw_menu(harness, labels, events, opening);
    if opening {
        draw_menu(harness, labels, Vec::new(), false);
    }
}

fn draw_menu(harness: &mut Harness, labels: &mut Labels, events: Vec<Event>, opening: bool) {
    harness.frame(events, |ui| {
        let trigger = ui.button("menu");
        let popup = egui::Popup::menu(&trigger)
            .id(Id::new("test-menu"))
            .open_memory(opening.then_some(egui::SetOpenCommand::Bool(true)));
        labels.ids.clear();
        labels.ids.push(("trigger".into(), trigger.id));
        dropdown(popup, |ui, menu| {
            for (label, enabled) in [
                ("Alpha", true),
                ("Beta", false),
                ("Charlie", true),
                ("Bravo", true),
            ] {
                let response = menu.item(ui, Item::new(label).enabled(enabled));
                labels.ids.push((label.into(), response.id));
            }
            let (trigger, _) = menu.submenu(ui, Item::new("Split"), |ui, menu| {
                for label in ["Left", "Right"] {
                    let response = menu.item(ui, Item::new(label));
                    labels.ids.push((label.into(), response.id));
                }
            });
            labels.ids.push(("Split".into(), trigger.id));
        });
    });
}

#[test]
fn 메뉴_키보드는_열면_내용에_focus를_주고_비활성을_건너뛰며_끝에서_순환하지_않는다() {
    let mut harness = Harness::new();
    let mut labels = Labels { ids: Vec::new() };
    open_menu(&mut harness, &mut labels, Vec::new(), true);
    open_menu(&mut harness, &mut labels, Vec::new(), false);
    let owner = harness.focused().unwrap();
    assert!(!labels.ids.iter().any(|(_, id)| *id == owner));
    let steps = [
        (Key::ArrowDown, "Alpha"),
        (Key::ArrowDown, "Charlie"),
        (Key::ArrowDown, "Bravo"),
        (Key::ArrowDown, "Split"),
        (Key::ArrowDown, "Split"),
        (Key::Home, "Alpha"),
        (Key::ArrowUp, "Alpha"),
        (Key::End, "Split"),
    ];
    for (pressed, expected) in steps {
        open_menu(&mut harness, &mut labels, key(pressed), false);
        assert_eq!(harness.focused(), Some(labels.id(expected)), "{pressed:?}");
    }
}

#[test]
fn 메뉴_typeahead는_1초_안의_글자를_누적하고_비활성_항목을_건너뛴다() {
    let mut harness = Harness::new();
    let mut labels = Labels { ids: Vec::new() };
    open_menu(&mut harness, &mut labels, Vec::new(), true);
    open_menu(&mut harness, &mut labels, typed("c", Key::C), false);
    assert_eq!(harness.focused(), Some(labels.id("Charlie")));
    open_menu(&mut harness, &mut labels, typed("h", Key::H), false);
    assert_eq!(harness.focused(), Some(labels.id("Charlie")));
    open_menu(&mut harness, &mut labels, typed("b", Key::B), false);
    assert_eq!(harness.focused(), Some(labels.id("Charlie")));
    harness.time += SEARCH_TIMEOUT.as_secs_f64();
    open_menu(&mut harness, &mut labels, typed("b", Key::B), false);
    assert_eq!(harness.focused(), Some(labels.id("Bravo")));
}

#[test]
fn 하위_메뉴는_오른쪽_화살표로_열어_첫_항목에_focus를_주고_왼쪽_화살표로_닫아_trigger로_돌아온다() {
    let mut harness = Harness::new();
    let mut labels = Labels { ids: Vec::new() };
    open_menu(&mut harness, &mut labels, Vec::new(), true);
    open_menu(&mut harness, &mut labels, key(Key::End), false);
    assert_eq!(harness.focused(), Some(labels.id("Split")));
    open_menu(&mut harness, &mut labels, key(Key::ArrowRight), false);
    open_menu(&mut harness, &mut labels, Vec::new(), false);
    assert_eq!(harness.focused(), Some(labels.id("Left")));
    open_menu(&mut harness, &mut labels, key(Key::ArrowDown), false);
    assert_eq!(harness.focused(), Some(labels.id("Right")));
    open_menu(&mut harness, &mut labels, key(Key::ArrowLeft), false);
    assert_eq!(harness.focused(), Some(labels.id("Split")));
    open_menu(&mut harness, &mut labels, Vec::new(), false);
    assert!(!labels.ids.iter().any(|(label, _)| label == "Left"));
}

#[test]
fn 창보다_긴_메뉴는_창_높이_안에서_세로로_스크롤하고_키보드로_focus한_항목을_보이게_한다() {
    const SHORT_SCREEN: f32 = 240.0;
    const ITEM_COUNT: usize = 12;
    const SETTLE_FRAMES: usize = 30;
    const MENU: &str = "long-menu";
    const WHEEL: f32 = -1000.0;
    let mut harness = Harness::new();
    harness.screen = vec2(SCREEN, SHORT_SCREEN);
    let labels: Vec<String> = (0..ITEM_COUNT)
        .map(|index| format!("Item {index}"))
        .collect();
    let draw = |harness: &mut Harness, events: Vec<Event>, opening: bool| {
        harness.frame(events, |ui| {
            let trigger = ui.button("menu");
            let popup = egui::Popup::menu(&trigger)
                .id(Id::new(MENU))
                .open_memory(opening.then_some(egui::SetOpenCommand::Bool(true)));
            dropdown(popup, |ui, menu| {
                for label in &labels {
                    menu.item(ui, Item::new(label));
                }
            });
        })
    };
    let menu_rect = |harness: &Harness| {
        egui::AreaState::load(&harness.context, Id::new(MENU))
            .map(|state| state.rect())
            .expect("open menu")
    };
    let shown = |output: &egui::FullOutput, label: &str| {
        texts(output)
            .into_iter()
            .find(|(text, _, _)| text == label)
            .map(|(_, rect, _)| rect)
    };
    let last = labels.last().unwrap();
    draw(&mut harness, Vec::new(), true);
    let output = draw(&mut harness, Vec::new(), false);
    let menu = menu_rect(&harness);
    assert!(
        menu.top() >= 0.0 && menu.bottom() <= SHORT_SCREEN,
        "max-h available height: {menu:?}"
    );
    assert!(
        shown(&output, last).is_none_or(|rect| !menu.contains_rect(rect)),
        "the last item starts below the fold"
    );
    let mut output = draw(&mut harness, key(Key::End), false);
    for _ in 0..SETTLE_FRAMES {
        output = draw(&mut harness, Vec::new(), false);
    }
    let menu = menu_rect(&harness);
    let end = shown(&output, last).expect("End scrolls the last item into view");
    assert!(menu.contains_rect(end), "{end:?} {menu:?}");
    let first = &labels[0];
    assert!(shown(&output, first).is_none_or(|rect| !menu.contains_rect(rect)));
    let wheel = vec![
        Event::PointerMoved(menu.center()),
        Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, -WHEEL),
            modifiers: Modifiers::NONE,
            phase: egui::TouchPhase::Move,
        },
    ];
    let mut output = draw(&mut harness, wheel, false);
    for _ in 0..SETTLE_FRAMES {
        output = draw(&mut harness, Vec::new(), false);
    }
    let top = shown(&output, first).expect("the wheel scrolls back to the first item");
    assert!(menu_rect(&harness).contains_rect(top), "{top:?}");
}

#[test]
fn 포인터가_올라간_항목은_focus만_받고_메뉴를_스크롤하지_않는다() {
    const SHORT_SCREEN: f32 = 240.0;
    const ITEM_COUNT: usize = 12;
    const SETTLE_FRAMES: usize = 30;
    const MENU: &str = "hover-menu";
    const FOLD_INSET: f32 = 8.0;
    const POINTER_STEP: f32 = 1.0;
    let mut harness = Harness::new();
    harness.screen = vec2(SCREEN, SHORT_SCREEN);
    let labels: Vec<String> = (0..ITEM_COUNT)
        .map(|index| format!("Item {index}"))
        .collect();
    let draw = |harness: &mut Harness, events: Vec<Event>, opening: bool| {
        harness.frame(events, |ui| {
            let trigger = ui.button("menu");
            let popup = egui::Popup::menu(&trigger)
                .id(Id::new(MENU))
                .open_memory(opening.then_some(egui::SetOpenCommand::Bool(true)));
            dropdown(popup, |ui, menu| {
                for label in &labels {
                    menu.item(ui, Item::new(label));
                }
            });
        })
    };
    let first_top = |output: &egui::FullOutput| {
        texts(output)
            .into_iter()
            .find(|(text, _, _)| *text == labels[0])
            .map(|(_, rect, _)| rect.top())
            .expect("first item")
    };
    draw(&mut harness, Vec::new(), true);
    let output = draw(&mut harness, Vec::new(), false);
    let before = first_top(&output);
    let opened_focus = harness.focused();
    let menu = egui::AreaState::load(&harness.context, Id::new(MENU))
        .map(|state| state.rect())
        .expect("open menu");
    let fold = pos2(menu.center().x, menu.bottom() - FOLD_INSET);
    draw(
        &mut harness,
        vec![Event::PointerMoved(fold - vec2(0.0, POINTER_STEP))],
        false,
    );
    let mut output = draw(&mut harness, vec![Event::PointerMoved(fold)], false);
    for _ in 0..SETTLE_FRAMES {
        output = draw(&mut harness, Vec::new(), false);
    }
    assert_ne!(
        harness.focused(),
        opened_focus,
        "moving over an item focuses it"
    );
    assert_eq!(first_top(&output), before, "pointer focus prevents scroll");
}

#[test]
fn 메뉴_항목을_고르면_닫고_열기_전_focus로_돌아간다() {
    let mut harness = Harness::new();
    let mut labels = Labels { ids: Vec::new() };
    open_menu(&mut harness, &mut labels, Vec::new(), false);
    let before = labels.id("trigger");
    harness
        .context
        .memory_mut(|memory| memory.request_focus(before));
    open_menu(&mut harness, &mut labels, Vec::new(), true);
    open_menu(&mut harness, &mut labels, key(Key::ArrowDown), false);
    assert_eq!(harness.focused(), Some(labels.id("Alpha")));
    open_menu(&mut harness, &mut labels, key(Key::Enter), false);
    assert_eq!(harness.focused(), Some(before));
    open_menu(&mut harness, &mut labels, Vec::new(), false);
    assert!(!egui::Popup::is_id_open(
        &harness.context,
        Id::new("test-menu")
    ));
}

const PRESS_POSITION: Pos2 = Pos2::new(SCREEN / 2.0, SCREEN / 2.0);
const MENU_OFFSET_FROM_PRESS: Vec2 = Vec2::splat(ITEM_PADDING.y);

fn pointer_button(button: PointerButton, pressed: bool) -> Event {
    Event::PointerButton {
        pos: PRESS_POSITION,
        button,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

fn press_opened_menu(
    harness: &mut Harness,
    press: &mut OpeningPress,
    events: Vec<Event>,
    is_opening: bool,
) -> bool {
    let id = Id::new("press-opened-menu");
    harness.frame(events, |ui| {
        Popup::new(
            id,
            ui.ctx().clone(),
            PRESS_POSITION + MENU_OFFSET_FROM_PRESS,
            ui.layer_id(),
        )
        .kind(egui::PopupKind::Menu)
        .open_memory(is_opening.then_some(egui::SetOpenCommand::Bool(true)))
        .close_behavior(press.close_behavior())
        .show(|ui| ui.label("Item"));
        press.finish_pass(ui.ctx());
    });
    Popup::is_id_open(&harness.context, id)
}

#[test]
fn 누름에_연_메뉴는_그_누름의_놓기를_메뉴_밖_클릭으로_보지_않고_그_뒤의_메뉴_밖_클릭에는_닫힌다() {
    for later in [PointerButton::Primary, PointerButton::Secondary] {
        for is_same_frame in [false, true] {
            let case = format!("{later:?}, release in the same frame: {is_same_frame}");
            let mut harness = Harness::new();
            let mut press = OpeningPress::pressed();
            let mut opening = vec![
                Event::PointerMoved(PRESS_POSITION),
                pointer_button(PointerButton::Secondary, true),
            ];
            if is_same_frame {
                opening.push(pointer_button(PointerButton::Secondary, false));
            }
            assert!(press_opened_menu(&mut harness, &mut press, opening, true));
            if !is_same_frame {
                assert_eq!(press.close_behavior(), PopupCloseBehavior::IgnoreClicks);
                let released = vec![pointer_button(PointerButton::Secondary, false)];
                assert!(
                    press_opened_menu(&mut harness, &mut press, released, false),
                    "{case}: the opening release closed the menu"
                );
            }
            assert_eq!(press, OpeningPress::default(), "{case}");
            assert!(press_opened_menu(
                &mut harness,
                &mut press,
                Vec::new(),
                false
            ));
            let click = vec![pointer_button(later, true), pointer_button(later, false)];
            press_opened_menu(&mut harness, &mut press, click, false);
            assert!(
                !press_opened_menu(&mut harness, &mut press, Vec::new(), false),
                "{case}: a later click outside kept the menu"
            );
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum ReleaseOpened {
    SharedContextMenu,
    RowMenu,
}

const RELEASE_GAP_FRAMES: usize = 3;
const KEPT_OPEN_FRAMES: usize = 4;
const DISPLAY_SCALES: [f32; 2] = [1.0, 2.0];
const SUBPIXEL_OFFSETS: [f32; 5] = [0.0, 0.2, 0.4, 0.6, 0.8];
const EDGE_INSET: f32 = 8.0;

fn release_opened_frame(
    harness: &mut Harness,
    kind: ReleaseOpened,
    trigger: Rect,
    events: Vec<Event>,
) -> bool {
    let tokens = harness.tokens;
    let mut is_open = false;
    harness.frame(events, |ui| {
        let response = ui.interact(trigger, Id::new("release-opened-trigger"), Sense::click());
        match kind {
            ReleaseOpened::SharedContextMenu => {
                context_menu(&response, |ui, entries| entries.item(ui, Item::new("Item")));
                is_open = response.context_menu_opened();
            }
            ReleaseOpened::RowMenu => {
                let id = Id::new("release-opened-row-menu");
                let row_menu = Popup::new(
                    id,
                    ui.ctx().clone(),
                    egui::PopupAnchor::PointerFixed,
                    ui.layer_id(),
                )
                .kind(egui::PopupKind::Menu)
                .open_memory(
                    response
                        .secondary_clicked()
                        .then_some(egui::SetOpenCommand::Bool(true)),
                );
                popup(row_menu, &tokens)
                    .show(|ui| content(ui, |ui, entries| entries.item(ui, Item::new("Item"))));
                is_open = Popup::is_id_open(ui.ctx(), id);
            }
        }
    });
    is_open
}

#[test]
fn 놓을_때_여는_공용_우클릭_메뉴와_행_메뉴는_제자리_우클릭_뒤에도_열려_있다() {
    let mut closed = Vec::new();
    for kind in [ReleaseOpened::SharedContextMenu, ReleaseOpened::RowMenu] {
        for scale in DISPLAY_SCALES {
            for offset in SUBPIXEL_OFFSETS {
                for gap in [None, Some(0), Some(RELEASE_GAP_FRAMES)] {
                    let trigger = Rect::from_min_size(Pos2::ZERO, Vec2::splat(SCREEN));
                    for (place, base) in [
                        ("center", trigger.center()),
                        ("near the top left", trigger.min + Vec2::splat(EDGE_INSET)),
                        (
                            "near the bottom right",
                            trigger.max - Vec2::splat(EDGE_INSET),
                        ),
                    ] {
                        let case = format!(
                            "{kind:?}, {place}, scale {scale}, offset {offset}, gap {gap:?}"
                        );
                        let mut harness = Harness::new();
                        harness.context.set_zoom_factor(scale);
                        release_opened_frame(&mut harness, kind, trigger, Vec::new());
                        let position = base + Vec2::splat(offset);
                        let press = |pressed| Event::PointerButton {
                            pos: position,
                            button: PointerButton::Secondary,
                            pressed,
                            modifiers: Modifiers::NONE,
                        };
                        let mut events = vec![Event::PointerMoved(position), press(true)];
                        if let Some(gap) = gap {
                            release_opened_frame(&mut harness, kind, trigger, events);
                            for _ in 0..gap {
                                release_opened_frame(&mut harness, kind, trigger, Vec::new());
                            }
                            events = Vec::new();
                        }
                        events.push(press(false));
                        let mut is_open = release_opened_frame(&mut harness, kind, trigger, events);
                        let mut kept_frames = 0;
                        while is_open && kept_frames < KEPT_OPEN_FRAMES {
                            is_open = release_opened_frame(&mut harness, kind, trigger, Vec::new());
                            kept_frames += usize::from(is_open);
                        }
                        if kept_frames < KEPT_OPEN_FRAMES {
                            closed.push(format!("{case}: open {kept_frames} frames"));
                        }
                    }
                }
            }
        }
    }
    assert!(
        closed.is_empty(),
        "an in-place right click closed the menu:\n{}",
        closed.join("\n")
    );
}

#[test]
fn 누름_대기_없이_연_메뉴는_같은_누름의_놓기를_메뉴_밖_클릭으로_닫는다() {
    let mut harness = Harness::new();
    let mut press = OpeningPress::default();
    let opening = vec![
        Event::PointerMoved(PRESS_POSITION),
        pointer_button(PointerButton::Secondary, true),
    ];
    assert!(press_opened_menu(&mut harness, &mut press, opening, true));
    let released = vec![pointer_button(PointerButton::Secondary, false)];
    press_opened_menu(&mut harness, &mut press, released, false);
    assert!(!press_opened_menu(
        &mut harness,
        &mut press,
        Vec::new(),
        false
    ));
}
