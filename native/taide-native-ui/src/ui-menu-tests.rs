use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use egui::{Color32, Event, Id, Key, Modifiers, Pos2, RawInput, Rect, Shape, ViewportId, Visuals};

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
    assert_eq!((root.shadow.offset, root.shadow.blur), ([0, 2], 10));
    let sub = frame(&harness.tokens, true);
    assert_eq!((sub.shadow.offset, sub.shadow.blur), ([0, 8], 30));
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
        let popup = super::popup(popup.gap(SIDE_OFFSET), &Tokens::resolve(ui.ctx()));
        let draw = |ui: &mut Ui, menu: &mut Menu| {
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
        };
        show_context(popup, opening, |ui| content(ui, draw));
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
            let popup = super::popup(popup.gap(SIDE_OFFSET), &Tokens::resolve(ui.ctx()));
            show_context(popup, opening, |ui| {
                content(ui, |ui, menu| {
                    for label in &labels {
                        menu.item(ui, Item::new(label));
                    }
                })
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
            let popup = super::popup(popup.gap(SIDE_OFFSET), &Tokens::resolve(ui.ctx()));
            show_context(popup, opening, |ui| {
                content(ui, |ui, menu| {
                    for label in &labels {
                        menu.item(ui, Item::new(label));
                    }
                })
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
    for _ in 0..SETTLE_FRAMES {
        draw(&mut harness, Vec::new(), false);
    }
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

fn press_opened_menu(harness: &mut Harness, events: Vec<Event>, is_opening: bool) -> bool {
    let id = Id::new("press-opened-menu");
    harness.frame(events, |ui| {
        let menu = Popup::new(
            id,
            ui.ctx().clone(),
            PRESS_POSITION + MENU_OFFSET_FROM_PRESS,
            ui.layer_id(),
        )
        .kind(egui::PopupKind::Menu)
        .open_memory(is_opening.then_some(egui::SetOpenCommand::Bool(true)));
        show_context(menu, is_opening, |ui| ui.label("Item"));
    });
    Popup::is_id_open(&harness.context, id)
}

fn opening_press(context: &egui::Context) -> OpeningPress {
    context
        .data(|data| data.get_temp::<OpenPressedMenu>(open_pressed_menu_id(context)))
        .unwrap_or_default()
        .press
}

#[test]
fn 누름에_연_메뉴는_그_누름의_놓기를_메뉴_밖_클릭으로_보지_않고_그_뒤의_메뉴_밖_클릭에는_닫힌다() {
    for later in [PointerButton::Primary, PointerButton::Secondary] {
        for is_same_frame in [false, true] {
            let case = format!("{later:?}, release in the same frame: {is_same_frame}");
            let mut harness = Harness::new();
            let mut opening = vec![
                Event::PointerMoved(PRESS_POSITION),
                pointer_button(PointerButton::Secondary, true),
            ];
            if is_same_frame {
                opening.push(pointer_button(PointerButton::Secondary, false));
            }
            assert!(press_opened_menu(&mut harness, opening, true));
            if !is_same_frame {
                assert_eq!(
                    opening_press(&harness.context),
                    OpeningPress::pressed(PointerButton::Secondary, PRESS_POSITION)
                );
                let released = vec![pointer_button(PointerButton::Secondary, false)];
                assert!(
                    press_opened_menu(&mut harness, released, false),
                    "{case}: the opening release closed the menu"
                );
            }
            assert_eq!(
                opening_press(&harness.context),
                OpeningPress::default(),
                "{case}"
            );
            assert!(press_opened_menu(&mut harness, Vec::new(), false));
            let click = vec![pointer_button(later, true), pointer_button(later, false)];
            press_opened_menu(&mut harness, click, false);
            assert!(
                !press_opened_menu(&mut harness, Vec::new(), false),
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

const TRIGGER_COUNT: usize = 2;
const TRIGGERS: [(Rect, &str); TRIGGER_COUNT] = [
    (
        Rect::from_min_max(Pos2::ZERO, Pos2::new(SCREEN / 2.0, SCREEN / 2.0)),
        "Left",
    ),
    (
        Rect::from_min_max(
            Pos2::new(SCREEN / 2.0, 0.0),
            Pos2::new(SCREEN, SCREEN / 2.0),
        ),
        "Right",
    ),
];
const LEFT_PRESS: Pos2 = Pos2::new(SCREEN / 8.0, SCREEN / 8.0);
const RIGHT_PRESS: Pos2 = Pos2::new(SCREEN * 5.0 / 8.0, SCREEN / 8.0);
const RIGHT_AGAIN: Pos2 = Pos2::new(SCREEN * 9.0 / 16.0, SCREEN * 3.0 / 8.0);
const BACKGROUND: Pos2 = Pos2::new(SCREEN / 4.0, SCREEN * 7.0 / 8.0);
const ANCHOR_TOLERANCE: f32 = 1.0;
const INSIDE_FRAME: Vec2 = Vec2::splat(PADDING as f32 / 2.0);
const SECOND_ITEM: &str = "Second";
const SUBMENU_TRIGGER: &str = "More";
const NESTED_ITEM: &str = "Nested";
const HOVER_FRAMES: usize = 3;
const OPERATING_SYSTEMS: [(egui::os::OperatingSystem, bool); 3] = [
    (egui::os::OperatingSystem::Mac, true),
    (egui::os::OperatingSystem::Windows, false),
    (egui::os::OperatingSystem::Nix, false),
];

#[derive(Default)]
struct ContextMenus {
    open: [bool; TRIGGER_COUNT],
    menus: [Option<Rect>; TRIGGER_COUNT],
    items: Vec<(String, Id, Rect)>,
    submenu: Option<Rect>,
    chosen: Vec<String>,
}

impl ContextMenus {
    fn item(&self, label: &str) -> (Id, Rect) {
        self.items
            .iter()
            .rev()
            .find(|(name, _, _)| name == label)
            .map(|(_, id, rect)| (*id, *rect))
            .unwrap_or_else(|| panic!("missing menu item {label}"))
    }
}

fn pointer_at(position: Pos2, button: PointerButton, pressed: bool) -> Event {
    Event::PointerButton {
        pos: position,
        button,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

fn press_at(position: Pos2, button: PointerButton) -> Vec<Event> {
    vec![
        Event::PointerMoved(position),
        pointer_at(position, button, true),
    ]
}

fn record(shown: &mut ContextMenus, name: &str, item: &Response) {
    shown.items.push((name.to_owned(), item.id, item.rect));
    if item.clicked() {
        shown.chosen.push(name.to_owned());
    }
}

fn context_menus(harness: &mut Harness, events: Vec<Event>) -> ContextMenus {
    let mut shown = ContextMenus::default();
    let mut popups = Vec::new();
    harness.frame(events, |ui| {
        for (index, (rect, label)) in TRIGGERS.into_iter().enumerate() {
            let response = ui.interact(rect, Id::new(("context-trigger", index)), Sense::click());
            context_menu(&response, |ui, entries| {
                for name in [label, SECOND_ITEM] {
                    let item = entries.item(ui, Item::new(name));
                    record(&mut shown, name, &item);
                }
                let (trigger, _) =
                    entries.submenu(ui, Item::new(SUBMENU_TRIGGER), |ui, entries| {
                        let item = entries.item(ui, Item::new(NESTED_ITEM));
                        record(&mut shown, NESTED_ITEM, &item);
                    });
                shown
                    .items
                    .push((SUBMENU_TRIGGER.to_owned(), trigger.id, trigger.rect));
                let submenu = SubMenu::id_from_widget_id(trigger.id);
                if MenuState::from_ui(ui, |state, _| state.open_item == Some(submenu)) {
                    shown.submenu = ui
                        .ctx()
                        .read_response(submenu)
                        .map(|response| response.rect);
                }
            });
            popups.push(Popup::default_response_id(&response));
        }
        for (index, popup) in popups.iter().enumerate() {
            shown.open[index] = Popup::is_id_open(ui.ctx(), *popup);
            shown.menus[index] = shown.open[index]
                .then(|| ui.ctx().read_response(*popup).map(|response| response.rect))
                .flatten();
        }
    });
    shown
}

fn open_left(harness: &mut Harness) -> ContextMenus {
    context_menus(harness, Vec::new());
    let mut events = press_at(LEFT_PRESS, PointerButton::Secondary);
    events.push(pointer_at(LEFT_PRESS, PointerButton::Secondary, false));
    context_menus(harness, events);
    let shown = context_menus(harness, Vec::new());
    assert!(shown.open[0], "the left menu did not open");
    shown
}

fn is_anchored_at(menu: Option<Rect>, position: Pos2) -> bool {
    let corner = position + vec2(CONTEXT_SIDE_OFFSET, 0.0);
    menu.is_some_and(|menu| (menu.min - corner).length() <= ANCHOR_TOLERANCE)
}

#[test]
fn 우클릭_메뉴는_macos에서_보조_버튼을_누를_때_열고_다른_os에서는_놓을_때_연다() {
    for (os, opens_on_press) in OPERATING_SYSTEMS {
        let mut harness = Harness::new();
        harness.context.set_os(os);
        context_menus(&mut harness, Vec::new());
        let pressed = context_menus(&mut harness, press_at(LEFT_PRESS, PointerButton::Secondary));
        assert_eq!(
            pressed.open[0], opens_on_press,
            "{os:?}: open after the press"
        );
        let released = context_menus(
            &mut harness,
            vec![pointer_at(LEFT_PRESS, PointerButton::Secondary, false)],
        );
        assert!(released.open[0], "{os:?}: open after the release");
        let kept = context_menus(&mut harness, Vec::new());
        assert!(kept.open[0], "{os:?}: kept open");
        assert!(
            is_anchored_at(kept.menus[0], LEFT_PRESS),
            "{os:?}: {:?} is not at the press {LEFT_PRESS:?}",
            kept.menus[0]
        );
        assert!(kept.chosen.is_empty(), "{os:?}: {:?}", kept.chosen);
    }
}

#[test]
fn 우클릭_메뉴는_메뉴_밖을_누르면_놓기_전에_닫고_메뉴와_열린_하위_메뉴_안을_누르면_닫지_않는다() {
    for (os, _) in OPERATING_SYSTEMS {
        for button in [
            PointerButton::Primary,
            PointerButton::Secondary,
            PointerButton::Middle,
        ] {
            let case = format!("{os:?}, {button:?}");
            let mut harness = Harness::new();
            harness.context.set_os(os);
            let shown = open_left(&mut harness);
            let inside = shown.menus[0].unwrap().min + INSIDE_FRAME;
            context_menus(&mut harness, press_at(inside, button));
            let released = context_menus(&mut harness, vec![pointer_at(inside, button, false)]);
            assert!(
                released.open[0],
                "{case}: a press inside the menu frame closed it"
            );
            let (_, trigger) = released.item(SUBMENU_TRIGGER);
            context_menus(&mut harness, vec![Event::PointerMoved(trigger.center())]);
            let mut hovered = context_menus(&mut harness, Vec::new());
            for _ in 0..HOVER_FRAMES {
                hovered = context_menus(&mut harness, Vec::new());
            }
            let submenu = hovered
                .submenu
                .unwrap_or_else(|| panic!("{case}: the submenu did not open"));
            let inside_submenu = submenu.min + INSIDE_FRAME;
            context_menus(&mut harness, press_at(inside_submenu, button));
            let kept = context_menus(
                &mut harness,
                vec![pointer_at(inside_submenu, button, false)],
            );
            assert!(
                kept.open[0],
                "{case}: a press inside the submenu closed the menu"
            );
            assert!(kept.submenu.is_some(), "{case}: the submenu closed");
            context_menus(&mut harness, press_at(BACKGROUND, button));
            let held = context_menus(&mut harness, Vec::new());
            assert!(
                !held.open[0] && !held.open[1],
                "{case}: the press outside did not close the menu before the release"
            );
            let released = context_menus(&mut harness, vec![pointer_at(BACKGROUND, button, false)]);
            assert!(!released.open[0] && !released.open[1], "{case}");
            assert!(released.chosen.is_empty(), "{case}: {:?}", released.chosen);
        }
    }
}

#[test]
fn 우클릭_메뉴가_열린_채_다른_대상이나_같은_대상의_다른_자리를_보조_누름하면_앞_메뉴를_닫고_그_자리에_새_메뉴를_연다()
 {
    for (os, opens_on_press) in OPERATING_SYSTEMS {
        let mut harness = Harness::new();
        harness.context.set_os(os);
        open_left(&mut harness);
        for (place, position, previous) in [
            ("another target", RIGHT_PRESS, 0),
            ("the same target elsewhere", RIGHT_AGAIN, 1),
        ] {
            let case = format!("{os:?}, {place}");
            let pressed = context_menus(&mut harness, press_at(position, PointerButton::Secondary));
            if previous == 0 {
                assert!(
                    !pressed.open[previous],
                    "{case}: the previous menu stayed open"
                );
            }
            if opens_on_press {
                assert!(
                    pressed.open[1] && !pressed.open[0],
                    "{case}: not reopened on the press"
                );
            } else {
                assert!(
                    !pressed.open[0] && !pressed.open[1],
                    "{case}: open before the release"
                );
            }
            context_menus(
                &mut harness,
                vec![pointer_at(position, PointerButton::Secondary, false)],
            );
            let kept = context_menus(&mut harness, Vec::new());
            assert!(kept.open[1] && !kept.open[0], "{case}: {:?}", kept.open);
            assert!(
                is_anchored_at(kept.menus[1], position),
                "{case}: {:?} is not at {position:?}",
                kept.menus[1]
            );
            assert!(
                kept.items.iter().any(|(name, _, _)| name == TRIGGERS[1].1),
                "{case}"
            );
            assert!(
                !kept.items.iter().any(|(name, _, _)| name == TRIGGERS[0].1),
                "{case}"
            );
            assert!(kept.chosen.is_empty(), "{case}: {:?}", kept.chosen);
        }
    }
}

#[test]
fn macos에서_누름으로_연_우클릭_메뉴는_누른_채_항목에서_놓으면_그_항목을_고르고_제자리에서_놓으면_고르지_않는다()
 {
    let mut harness = Harness::new();
    harness.context.set_os(egui::os::OperatingSystem::Mac);
    context_menus(&mut harness, Vec::new());
    context_menus(&mut harness, press_at(LEFT_PRESS, PointerButton::Secondary));
    context_menus(&mut harness, Vec::new());
    let in_place = context_menus(
        &mut harness,
        vec![pointer_at(LEFT_PRESS, PointerButton::Secondary, false)],
    );
    assert!(in_place.open[0], "the in-place release closed the menu");
    assert!(in_place.chosen.is_empty(), "{:?}", in_place.chosen);
    context_menus(&mut harness, key(Key::Escape));
    assert!(!context_menus(&mut harness, Vec::new()).open[0]);

    for (target, path) in [
        (SECOND_ITEM, vec![SECOND_ITEM]),
        (NESTED_ITEM, vec![SUBMENU_TRIGGER, NESTED_ITEM]),
    ] {
        context_menus(&mut harness, press_at(LEFT_PRESS, PointerButton::Secondary));
        let mut held = context_menus(&mut harness, Vec::new());
        for step in path {
            let (id, rect) = held.item(step);
            context_menus(&mut harness, vec![Event::PointerMoved(rect.center())]);
            for _ in 0..HOVER_FRAMES {
                held = context_menus(&mut harness, Vec::new());
            }
            if step == target {
                assert_eq!(
                    harness.focused(),
                    Some(id),
                    "{target}: the item under the held pointer is not highlighted"
                );
            }
        }
        let (_, rect) = held.item(target);
        assert!(
            held.chosen.is_empty(),
            "{target}: chosen before the release"
        );
        let released = context_menus(
            &mut harness,
            vec![pointer_at(rect.center(), PointerButton::Secondary, false)],
        );
        assert_eq!(
            released.chosen,
            [target],
            "{target}: the release over it did not choose it"
        );
        let closed = context_menus(&mut harness, Vec::new());
        assert!(!closed.open[0], "{target}: the menu stayed open");
        assert!(closed.chosen.is_empty(), "{target}: chosen twice");
    }
}

fn egui_click_outside_menu(harness: &mut Harness, events: Vec<Event>, is_opening: bool) -> bool {
    let id = Id::new("egui-click-outside-menu");
    harness.frame(events, |ui| {
        Popup::new(
            id,
            ui.ctx().clone(),
            PRESS_POSITION + MENU_OFFSET_FROM_PRESS,
            ui.layer_id(),
        )
        .kind(egui::PopupKind::Menu)
        .open_memory(is_opening.then_some(egui::SetOpenCommand::Bool(true)))
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| ui.label("Item"));
    });
    Popup::is_id_open(&harness.context, id)
}

#[test]
fn 누름_대기_없이_연_메뉴는_같은_누름의_놓기를_메뉴_밖_클릭으로_닫는다() {
    let mut harness = Harness::new();
    let opening = vec![
        Event::PointerMoved(PRESS_POSITION),
        pointer_button(PointerButton::Secondary, true),
    ];
    assert!(egui_click_outside_menu(&mut harness, opening, true));
    let released = vec![pointer_button(PointerButton::Secondary, false)];
    egui_click_outside_menu(&mut harness, released, false);
    assert!(!egui_click_outside_menu(&mut harness, Vec::new(), false));
}

#[test]
fn 항목과_단축키와_머리글은_배율과_무관하게_원본_text_sm과_text_xs_줄_상자_가운데에_그린다() {
    const LABEL: &str = "Synthetic item";
    const SHORTCUT: &str = "K";
    const HEADER: &str = "Synthetic header";
    for scale in [1.0, 2.0] {
        let mut harness = Harness::new();
        harness.context.set_pixels_per_point(scale);
        let mut rects = [Rect::NOTHING; 2];
        harness.frame(Vec::new(), |_| ());
        let output = harness.frame(Vec::new(), |ui| {
            rects = [
                item(ui, Item::new(LABEL).shortcut(SHORTCUT)).rect,
                label(ui, HEADER, FontId::proportional(FONT_SIZE), LINE_HEIGHT).rect,
            ];
        });
        for (text, rect) in [(LABEL, rects[0]), (SHORTCUT, rects[0]), (HEADER, rects[1])] {
            let painted = crate::line_text::tests::painted(&output, text).center().y;
            assert!(
                (painted - rect.center().y).abs() <= crate::line_text::tests::HALF_PIXEL / scale,
                "{text} at {scale}: {painted} in {rect:?}"
            );
        }
    }
}

#[test]
fn 우클릭_메뉴는_원본_side_offset_2처럼_포인터_오른쪽_2px에서_시작하고_오른쪽이_좁으면_왼쪽_2px에_열며_아래가_좁으면_위로_민다()
 {
    const LABEL: &str = "Synthetic item";
    const MIDDLE: f32 = 300.0;
    const NEAR_EDGE: f32 = SCREEN - 20.0;
    for (at, is_flipped, is_shifted) in [
        (Pos2::new(MIDDLE, MIDDLE), false, false),
        (Pos2::new(NEAR_EDGE, MIDDLE), true, false),
        (Pos2::new(MIDDLE, NEAR_EDGE), false, true),
    ] {
        let mut harness = Harness::new();
        let mut menu = Rect::NOTHING;
        let button = |pressed| Event::PointerButton {
            pos: at,
            button: PointerButton::Secondary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        for events in [
            Vec::new(),
            vec![Event::PointerMoved(at), button(true)],
            vec![button(false)],
            Vec::new(),
            Vec::new(),
        ] {
            harness.frame(events, |ui| {
                let response = ui.interact(ui.max_rect(), Id::new("page"), Sense::click());
                if let Some(shown) = context_menu(&response, |ui, menu| {
                    menu.item(ui, Item::new(LABEL));
                }) {
                    menu = shown.response.rect;
                }
            });
        }
        if is_flipped {
            assert_eq!(menu.right(), at.x - CONTEXT_SIDE_OFFSET, "{at:?}");
        } else {
            assert_eq!(menu.left(), at.x + CONTEXT_SIDE_OFFSET, "{at:?}");
        }
        if is_shifted {
            assert!(menu.top() < at.y && menu.bottom() > at.y, "{menu:?}");
            assert!(menu.bottom() <= SCREEN, "{menu:?}");
        } else {
            assert_eq!(menu.top(), at.y, "{at:?}");
        }
    }
}

const MOTION_SECONDS: f64 = 0.15;
const MOTION_STEPS: [f64; 3] = [0.03, 0.075, 0.12];
const MOVING_TRIGGER: &str = "moving-menu-trigger";
const MOVING_AT: Pos2 = Pos2::new(SCREEN / 4.0, SCREEN / 4.0);
const COLOR_STEPS: u8 = 1;
const COLOR_SLACK: u8 = 24;
const TRANSFORM_TOLERANCE: f32 = 0.01;

struct Moving {
    fill: Option<Color32>,
    transform: Option<egui::emath::TSTransform>,
    menu: Option<Rect>,
    is_open: bool,
}

fn moving_frame(harness: &mut Harness, time: f64, events: Vec<Event>) -> Moving {
    harness.time = time - FRAME_SECONDS;
    let popup = Id::new(MOVING_TRIGGER).with("popup");
    let background = harness.tokens.menu_background;
    let mut menu = None;
    let output = harness.frame(events, |ui| {
        let response = ui.interact(ui.max_rect(), Id::new(MOVING_TRIGGER), Sense::click());
        assert_eq!(Popup::default_response_id(&response), popup);
        menu = context_menu(&response, |ui, entries| {
            entries.item(ui, Item::new("Item"));
        })
        .map(|shown| shown.response.rect);
    });
    let fill = painted_menu(&output, background).map(|rect| rect.fill);
    let layer = egui::LayerId::new(egui::Order::Foreground, popup);
    Moving {
        fill,
        transform: harness.context.layer_transform_to_global(layer),
        menu,
        is_open: Popup::is_id_open(&harness.context, popup),
    }
}

fn painted_rects(output: &egui::FullOutput) -> Vec<egui::epaint::RectShape> {
    fn collect(shape: &Shape, rects: &mut Vec<egui::epaint::RectShape>) {
        match shape {
            Shape::Rect(rect) if rect.blur_width == 0.0 => rects.push(rect.clone()),
            Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, rects)),
            _ => {}
        }
    }
    let mut rects = Vec::new();
    for clipped in &output.shapes {
        collect(&clipped.shape, &mut rects);
    }
    rects
}

fn painted_menu(output: &egui::FullOutput, background: Color32) -> Option<egui::epaint::RectShape> {
    painted_rects(output)
        .into_iter()
        .filter(|rect| {
            let [red, green, blue, _] = rect.fill.to_srgba_unmultiplied();
            let [wanted_red, wanted_green, wanted_blue, _] = background.to_srgba_unmultiplied();
            rect.stroke.width > 0.0
                && (rect.fill.a() == 0
                    || red.abs_diff(wanted_red) <= COLOR_SLACK
                        && green.abs_diff(wanted_green) <= COLOR_SLACK
                        && blue.abs_diff(wanted_blue) <= COLOR_SLACK)
        })
        .max_by(|a, b| a.rect.area().total_cmp(&b.rect.area()))
}

fn open_moving(harness: &mut Harness, time: f64) -> Moving {
    moving_frame(harness, time - MOTION_SECONDS, Vec::new());
    moving_frame(
        harness,
        time - FRAME_SECONDS,
        vec![
            Event::PointerMoved(MOVING_AT),
            pointer_at(MOVING_AT, PointerButton::Secondary, true),
            pointer_at(MOVING_AT, PointerButton::Secondary, false),
        ],
    );
    moving_frame(harness, time, Vec::new())
}

fn assert_moving(
    moving: &Moving,
    expected: &crate::tooltips::motion::Sample,
    origin: Pos2,
    case: &str,
    background: Color32,
) {
    let fill = moving.fill.unwrap_or_else(|| panic!("{case}: no menu"));
    let wanted = background.gamma_multiply(expected.opacity);
    assert!(
        fill.to_array()
            .into_iter()
            .zip(wanted.to_array())
            .all(|(actual, wanted)| actual.abs_diff(wanted) <= COLOR_STEPS),
        "{case}: {fill:?} instead of {wanted:?}"
    );
    let transform = moving
        .transform
        .unwrap_or_else(|| panic!("{case}: the menu does not move"));
    let wanted = expected.transform(origin);
    assert!(
        (transform.scaling - wanted.scaling).abs() <= TRANSFORM_TOLERANCE
            && (transform.translation - wanted.translation).length() <= TRANSFORM_TOLERANCE,
        "{case}: {transform:?} instead of {wanted:?}"
    );
}

#[test]
fn 메뉴는_원본_animate_in처럼_150ms_동안_95퍼센트에서_커지고_8px_미끄러지며_나타나고_닫히면_150ms_동안_흐려지며_작아진다()
 {
    use crate::tooltips::motion::Motion;
    const OPENED: f64 = 1.0;
    const CLOSED: f64 = 2.0;
    let mut harness = Harness::new();
    let background = harness.tokens.menu_background;
    let opened = open_moving(&mut harness, OPENED);
    assert!(opened.is_open);
    assert!(
        opened.fill.is_none_or(|fill| fill.a() == 0),
        "the first frame is transparent: {:?}",
        opened.fill
    );
    let opening = Motion::new(true, OPENED);
    for elapsed in MOTION_STEPS {
        let now = OPENED + elapsed;
        let moving = moving_frame(&mut harness, now, Vec::new());
        let origin = moving.menu.expect("an open menu").left_top();
        let expected = opening.sample(now, egui::RectAlign::RIGHT);
        assert_moving(
            &moving,
            &expected,
            origin,
            &format!("open {elapsed}"),
            background,
        );
    }
    let settled = moving_frame(&mut harness, OPENED + MOTION_SECONDS * 2.0, Vec::new());
    assert_eq!(settled.fill, Some(background));
    assert!(settled.transform.is_none(), "{:?}", settled.transform);
    let origin = settled.menu.expect("an open menu").left_top();

    let escaped = moving_frame(&mut harness, CLOSED, key(Key::Escape));
    assert!(!escaped.is_open);
    let closing = Motion::new(false, CLOSED);
    for elapsed in MOTION_STEPS {
        let now = CLOSED + elapsed;
        let moving = moving_frame(&mut harness, now, Vec::new());
        assert!(
            moving.menu.is_none(),
            "{elapsed}: a closing menu takes no input"
        );
        let expected = closing.sample(now, egui::RectAlign::RIGHT);
        assert_moving(
            &moving,
            &expected,
            origin,
            &format!("close {elapsed}"),
            background,
        );
        assert!(
            harness
                .context
                .layer_id_at(origin + INSIDE_FRAME)
                .is_none_or(|layer| layer.order != egui::Order::Foreground),
            "{elapsed}: the closing menu still covers the page"
        );
    }
    let gone = moving_frame(&mut harness, CLOSED + MOTION_SECONDS * 2.0, Vec::new());
    assert!(gone.fill.is_none() && gone.transform.is_none());
}

#[test]
fn 메뉴의_전환은_동작_줄이기에서_바로_바뀌고_주인이_사라지면_남지_않는다() {
    const OPENED: f64 = 1.0;
    const CLOSED: f64 = 2.0;
    let mut harness = Harness::new();
    let background = harness.tokens.menu_background;
    crate::css_motion::set_reduced_motion(&harness.context, true);
    let opened = open_moving(&mut harness, OPENED);
    assert_eq!(opened.fill, Some(background));
    assert!(opened.transform.is_none());
    moving_frame(&mut harness, CLOSED, key(Key::Escape));
    let closed = moving_frame(&mut harness, CLOSED + FRAME_SECONDS, Vec::new());
    assert!(closed.fill.is_none() && closed.transform.is_none());

    let mut harness = Harness::new();
    open_moving(&mut harness, OPENED);
    harness.time = CLOSED;
    let output = harness.frame(Vec::new(), |_| ());
    assert!(
        painted_rects(&output).is_empty(),
        "an unmounted menu is gone"
    );
    let layer = egui::LayerId::new(
        egui::Order::Foreground,
        Id::new(MOVING_TRIGGER).with("popup"),
    );
    assert!(harness.context.layer_transform_to_global(layer).is_none());
}

#[test]
fn 하위_메뉴도_옆으로_미끄러지며_나타나고_부모_메뉴와_함께_흐려진다() {
    const SETTLE_FRAMES: usize = 30;
    let mut harness = Harness::new();
    let nested = |shown: &ContextMenus| {
        let trigger = shown.item(SUBMENU_TRIGGER).0;
        egui::LayerId::new(egui::Order::Foreground, SubMenu::id_from_widget_id(trigger))
    };
    open_left(&mut harness);
    let mut shown = ContextMenus::default();
    for _ in 0..SETTLE_FRAMES {
        shown = context_menus(&mut harness, Vec::new());
    }
    let layer = nested(&shown);
    let (_, trigger) = shown.item(SUBMENU_TRIGGER);
    context_menus(&mut harness, vec![Event::PointerMoved(trigger.center())]);
    let mut scales = Vec::new();
    for _ in 0..SETTLE_FRAMES {
        shown = context_menus(&mut harness, Vec::new());
        scales.push(
            harness
                .context
                .layer_transform_to_global(layer)
                .map(|transform| (transform.scaling, transform.translation.x)),
        );
    }
    assert!(shown.submenu.is_some());
    let moving: Vec<_> = scales.iter().flatten().collect();
    assert!(moving.len() > 2, "{scales:?}");
    assert!(moving.windows(2).all(|pair| pair[0].0 <= pair[1].0));
    assert!(scales.last().unwrap().is_none(), "{scales:?}");
    assert_eq!(
        harness.context.global_style().animation_time,
        Style::default().animation_time
    );

    context_menus(&mut harness, press_at(BACKGROUND, PointerButton::Primary));
    let closing = context_menus(&mut harness, Vec::new());
    assert!(!closing.open[0]);
    let root = egui::LayerId::new(
        egui::Order::Foreground,
        Id::new(("context-trigger", 0_usize)).with("popup"),
    );
    for layer in [root, layer] {
        assert!(
            harness
                .context
                .layer_transform_to_global(layer)
                .is_some_and(|transform| transform.scaling < 1.0),
            "{layer:?} does not close with its menu"
        );
    }
    for _ in 0..SETTLE_FRAMES {
        context_menus(&mut harness, Vec::new());
    }
    for layer in [root, layer] {
        assert!(harness.context.layer_transform_to_global(layer).is_none());
    }
}

#[test]
fn 메뉴_상자의_최소_폭은_원본_min_w_8rem처럼_테두리와_안쪽_여백을_넣어_128px다() {
    let mut harness = Harness::new();
    let mut menu = None;
    open_moving(&mut harness, 1.0);
    for step in 1..20 {
        menu = moving_frame(
            &mut harness,
            1.0 + f64::from(step) * FRAME_SECONDS,
            Vec::new(),
        )
        .menu;
    }
    assert_eq!(menu.map(|rect| rect.width()), Some(MIN_WIDTH));
}

#[test]
fn 더하기_메뉴의_단추는_키보드로_열고_닫으며_ctrl을_누른_누름에는_열리지_않는다() {
    const TRIGGER: &str = "dropdown-trigger";
    const AT: Pos2 = Pos2::new(20.0, 20.0);
    let popup = Id::new(TRIGGER).with(DROPDOWN_KEY);
    let mut harness = Harness::new();
    let mut frame = |events: Vec<Event>, is_focused: bool| {
        harness.frame(events, |ui| {
            let response = ui.interact(
                Rect::from_center_size(AT, Vec2::splat(LINE_HEIGHT)),
                Id::new(TRIGGER),
                Sense::click(),
            );
            if is_focused {
                response.request_focus();
            }
            dropdown(&response, RectAlign::BOTTOM_START, |ui, menu| {
                menu.item(ui, Item::new("Item"));
            });
        });
        Popup::is_id_open(&harness.context, popup)
    };
    let press = |pressed, modifiers| Event::PointerButton {
        pos: AT,
        button: PointerButton::Primary,
        pressed,
        modifiers,
    };
    frame(Vec::new(), true);
    assert!(frame(key(Key::Enter), false), "Enter opens it");
    for _ in 0..HOVER_FRAMES {
        assert!(frame(Vec::new(), false));
    }
    frame(key(Key::Escape), false);
    assert!(!frame(Vec::new(), false), "Escape closes it");

    let control = Modifiers::CTRL;
    frame(
        vec![
            Event::PointerMoved(AT),
            Event::ModifiersChanged(control),
            press(true, control),
        ],
        false,
    );
    assert!(!frame(vec![press(false, control)], false));
    frame(vec![Event::ModifiersChanged(Modifiers::NONE)], false);
    assert!(frame(vec![press(true, Modifiers::NONE)], false));
}

const OTHER_WINDOW: &str = "ui-menu-other-window";
const WINDOW_SETTLE_FRAMES: usize = 30;

#[derive(Default)]
struct WindowMenu {
    painted: Option<egui::epaint::RectShape>,
    menu: Option<Rect>,
    focused: Option<Id>,
}

struct Windows {
    harness: Harness,
    shown: Rc<RefCell<HashMap<ViewportId, WindowMenu>>>,
}

impl Windows {
    fn new() -> Self {
        let harness = Harness::new();
        harness.context.set_embed_viewports(false);
        Self {
            harness,
            shown: Rc::default(),
        }
    }

    fn other() -> ViewportId {
        ViewportId::from_hash_of(OTHER_WINDOW)
    }

    fn all() -> [ViewportId; 2] {
        [ViewportId::ROOT, Self::other()]
    }

    fn draw(ui: &mut Ui, shown: &RefCell<HashMap<ViewportId, WindowMenu>>) {
        let response = ui.interact(ui.max_rect(), Id::new(MOVING_TRIGGER), Sense::click());
        let menu = context_menu(&response, |ui, entries| {
            entries.item(ui, Item::new("Item"));
        })
        .map(|shown| shown.response.rect);
        let focused = ui.memory(|memory| memory.focused());
        shown.borrow_mut().insert(
            ui.ctx().viewport_id(),
            WindowMenu {
                painted: None,
                menu,
                focused,
            },
        );
    }

    fn frame(
        &self,
        time: f64,
        sent: Option<(ViewportId, Vec<Event>)>,
    ) -> HashMap<ViewportId, WindowMenu> {
        let input = move |viewport: ViewportId| RawInput {
            viewport_id: viewport,
            viewports: Self::all()
                .map(|id| (id, egui::ViewportInfo::default()))
                .into_iter()
                .collect(),
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::splat(SCREEN))),
            time: Some(time),
            focused: true,
            events: sent
                .iter()
                .filter(|(id, _)| *id == viewport)
                .flat_map(|(_, events)| events.clone())
                .collect(),
            ..Default::default()
        };
        let background = self.harness.tokens.menu_background;
        let keep = move |shown: &RefCell<HashMap<ViewportId, WindowMenu>>,
                         viewport: ViewportId,
                         mut output: egui::FullOutput| {
            output.textures_delta.clear();
            shown.borrow_mut().entry(viewport).or_default().painted =
                painted_menu(&output, background);
        };
        let root_input = input(ViewportId::ROOT);
        let shown = self.shown.clone();
        egui::Context::set_immediate_viewport_renderer(move |context, mut viewport| {
            let id = viewport.ids.this;
            let output = context.run_ui(input(id), |ui| (viewport.viewport_ui_cb)(ui));
            keep(&shown, id, output);
        });
        let output = self.harness.context.run_ui(root_input, |ui| {
            Self::draw(ui, &self.shown);
            ui.ctx().show_viewport_immediate(
                Self::other(),
                egui::ViewportBuilder::default(),
                |ui, _| Self::draw(ui, &self.shown),
            );
        });
        keep(&self.shown, ViewportId::ROOT, output);
        self.shown.take()
    }

    fn open(&self, viewport: ViewportId, time: f64) -> HashMap<ViewportId, WindowMenu> {
        self.frame(
            time - FRAME_SECONDS,
            Some((
                viewport,
                vec![
                    Event::PointerMoved(MOVING_AT),
                    pointer_at(MOVING_AT, PointerButton::Secondary, true),
                    pointer_at(MOVING_AT, PointerButton::Secondary, false),
                ],
            )),
        );
        self.frame(time, None)
    }

    fn settle(&self, time: f64) -> HashMap<ViewportId, WindowMenu> {
        (1..WINDOW_SETTLE_FRAMES).for_each(|step| {
            self.frame(time + step as f64 * FRAME_SECONDS, None);
        });
        self.frame(time + WINDOW_SETTLE_FRAMES as f64 * FRAME_SECONDS, None)
    }
}

#[test]
fn 다른_창이_같은_메뉴를_닫은_채_그려도_연_창의_메뉴는_끝까지_나타나고_다시_그리기를_멈춘다() {
    const OPENED: f64 = 1.0;
    let mut failures = Vec::new();
    for opened in Windows::all() {
        let windows = Windows::new();
        windows.frame(OPENED - MOTION_SECONDS, None);
        windows.open(opened, OPENED);
        let shown = windows.settle(OPENED);
        let context = &windows.harness.context;
        for viewport in Windows::all() {
            let fill = shown[&viewport].painted.as_ref().map(|rect| rect.fill);
            let expected = (viewport == opened).then_some(windows.harness.tokens.menu_background);
            if fill != expected || context.has_requested_repaint_for(&viewport) {
                failures.push(format!(
                    "opened in {opened:?}, {viewport:?}: {fill:?} instead of {expected:?}, repaints: {}",
                    context.has_requested_repaint_for(&viewport)
                ));
            }
        }
        if is_moving(context) {
            failures.push(format!("opened in {opened:?}: the menu still moves"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 두_창이_같은_메뉴를_함께_열어도_각_창의_전환은_자기_모양과_자리를_지킨다() {
    use crate::tooltips::motion::Motion;
    const FIRST_OPENED: f64 = 1.0;
    const SECOND_OPENED: f64 = 1.05;
    const BOTH_MOVING: f64 = 1.1;
    const CLOSED: f64 = 2.0;
    const EDGE_TOLERANCE: f32 = 0.05;
    let assert_painted = |window: &WindowMenu,
                          settled: &egui::epaint::RectShape,
                          motion: Motion,
                          now: f64,
                          origin: Pos2,
                          case: &str| {
        let expected = motion.sample(now, RectAlign::RIGHT);
        let painted = window
            .painted
            .as_ref()
            .unwrap_or_else(|| panic!("{case}: no menu"));
        let wanted = expected.transform(origin) * settled.rect;
        assert!(
            (painted.rect.min - wanted.min).length() <= EDGE_TOLERANCE
                && (painted.rect.max - wanted.max).length() <= EDGE_TOLERANCE,
            "{case}: {:?} instead of {wanted:?}",
            painted.rect
        );
        let wanted = settled.fill.gamma_multiply(expected.opacity);
        assert!(
            painted
                .fill
                .to_array()
                .into_iter()
                .zip(wanted.to_array())
                .all(|(actual, wanted)| actual.abs_diff(wanted) <= COLOR_STEPS),
            "{case}: {:?} instead of {wanted:?}",
            painted.fill
        );
    };
    let [root, other] = Windows::all();
    for (first, second) in [(root, other), (other, root)] {
        let windows = Windows::new();
        windows.frame(FIRST_OPENED - MOTION_SECONDS, None);
        windows.open(first, FIRST_OPENED);
        windows.open(second, SECOND_OPENED);
        let moving = windows.frame(BOTH_MOVING, None);
        let settled = windows.settle(BOTH_MOVING);
        let shape = |viewport| settled[&viewport].painted.as_ref().expect("an open menu");
        let origin = |viewport| settled[&viewport].menu.expect("an open menu").left_top();
        for (viewport, opened) in [(first, FIRST_OPENED), (second, SECOND_OPENED)] {
            assert_painted(
                &moving[&viewport],
                shape(viewport),
                Motion::new(true, opened),
                BOTH_MOVING,
                origin(viewport),
                &format!("{first:?} opened first, {viewport:?} opens"),
            );
        }

        windows.frame(CLOSED, Some((first, key(Key::Escape))));
        for elapsed in MOTION_STEPS {
            let now = CLOSED + elapsed;
            let closing = windows.frame(now, None);
            assert!(closing[&first].menu.is_none());
            assert_painted(
                &closing[&first],
                shape(first),
                Motion::new(false, CLOSED),
                now,
                origin(first),
                &format!("{first:?} closes at {elapsed}"),
            );
            let kept = closing[&second].painted.as_ref().expect("an open menu");
            assert_eq!(
                (kept.rect, kept.fill),
                (shape(second).rect, shape(second).fill),
                "{second:?} stays open at {elapsed}"
            );
        }
        let gone = windows.settle(CLOSED + MOTION_SECONDS);
        assert!(gone[&first].painted.is_none());
        assert!(gone[&second].painted.is_some());
        assert!(!is_moving(&windows.harness.context));
    }
}

#[test]
fn 한_창에서_닫은_메뉴를_다른_창에서_열어도_그_창의_메뉴_내용이_focus를_받는다() {
    const EARLIER_FRAMES: usize = 100;
    const FIRST_OPENED: f64 = 1.0;
    const CLOSED: f64 = 2.0;
    const SECOND_OPENED: f64 = 3.0;
    let [root, other] = Windows::all();
    for (first, second) in [(root, other), (other, root)] {
        let mut windows = Windows::new();
        for _ in 0..EARLIER_FRAMES {
            windows.harness.frame(Vec::new(), |_| ());
        }
        windows.frame(FIRST_OPENED - MOTION_SECONDS, None);
        windows.open(first, FIRST_OPENED);
        assert!(windows.settle(FIRST_OPENED)[&first].focused.is_some());
        windows.frame(CLOSED, Some((first, key(Key::Escape))));
        windows.settle(CLOSED);
        windows.open(second, SECOND_OPENED);
        let shown = windows.settle(SECOND_OPENED);
        assert!(shown[&second].menu.is_some());
        assert!(
            shown[&second].focused.is_some(),
            "the menu opened in {second:?} after {first:?} takes no keyboard focus"
        );
    }
}
