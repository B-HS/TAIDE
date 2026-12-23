use egui::{Color32, Event, Key, Modifiers, Pos2, RawInput, Sense};

use super::*;

const SCREEN: [f32; 2] = [800.0, 600.0];
const NARROW_SCREEN: [f32; 2] = [400.0, 600.0];
const FRAME_SECONDS: f64 = 1.0 / 60.0;
const SETTLE_FRAMES: usize = 15;
const OPENER_SIDE: f32 = 12.0;
const OUTSIDE: Pos2 = Pos2::new(4.0, 590.0);
const TOLERANCE: f32 = 0.01;
const TITLE: &str = "Synthetic title";
const DESCRIPTION: &str = "Synthetic description";
const CANCEL: &str = "Keep";
const DISCARD: &str = "Drop";
const SAVE: &str = "Save";
const CLOSE: &str = "Synthetic close";
const FIELD: &str = "synthetic-dialog-field";
const OTHER_DIALOG: &str = "synthetic-other-dialog";
const DRAWER_WIDTH: f32 = 384.0;
const DRAWER_CONTROLS: [&str; 2] = ["synthetic-drawer-close", "synthetic-drawer-row"];
const ACTIONS: [(&str, Variant); 2] = [(DISCARD, Variant::Destructive), (SAVE, Variant::Default)];

#[derive(Clone, Copy, PartialEq)]
enum Shown {
    Nothing,
    Alert(Size),
    Retained,
    Dialog,
    Drawer,
}

struct Scene {
    context: egui::Context,
    time: f64,
    screen: [f32; 2],
    focus: Option<Focus>,
    returning: Option<Returning>,
    opener: Id,
    is_opener_clicked: bool,
    is_opener_hovered: bool,
    is_other_shown: bool,
    alert: Option<AlertOutput>,
    dialog: Option<DialogOutput<Id>>,
    other: Option<DialogOutput<()>>,
    drawer: Option<DrawerOutput<()>>,
}

impl Scene {
    fn new(screen: [f32; 2]) -> Self {
        let context = egui::Context::default();
        context.enable_accesskit();
        crate::ui_focus::install(&context);
        Tokens {
            destructive: Color32::from_rgb(200, 20, 20),
            primary: Color32::from_rgb(20, 20, 200),
            modal_background: Color32::from_rgb(30, 30, 40),
            modal_border: Color32::from_rgb(70, 70, 80),
            modal_item_hover: Color32::from_rgb(50, 50, 60),
            muted_foreground: Color32::from_rgb(150, 150, 160),
            ..Tokens::from_visuals(&egui::Visuals::dark())
        }
        .store(&context);
        Self {
            context,
            time: 0.0,
            screen,
            focus: None,
            returning: None,
            opener: Id::new("synthetic-dialog-opener"),
            is_opener_clicked: false,
            is_opener_hovered: false,
            is_other_shown: false,
            alert: None,
            dialog: None,
            other: None,
            drawer: None,
        }
    }

    fn tokens(&self) -> Tokens {
        Tokens::get(&self.context).unwrap()
    }

    fn frame(&mut self, shown: Shown, events: Vec<Event>) -> egui::FullOutput {
        self.time += FRAME_SECONDS;
        let screen = self.screen;
        let opener = self.opener;
        let tokens = self.tokens();
        let focus = &mut self.focus;
        let returning = &mut self.returning;
        let mut alert_output = None;
        let mut dialog_output = None;
        let mut other_output = None;
        let mut drawer_output = None;
        let is_other_shown = self.is_other_shown;
        let mut is_opener_clicked = false;
        let mut is_opener_hovered = false;
        let mut output = self.context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(screen[0], screen[1]),
                )),
                time: Some(self.time),
                focused: true,
                events,
                ..Default::default()
            },
            |ui| {
                let (rect, _) =
                    ui.allocate_exact_size(egui::Vec2::splat(OPENER_SIDE), Sense::hover());
                let opener_response = ui.interact(rect, opener, Sense::click());
                is_opener_clicked = opener_response.clicked();
                is_opener_hovered = opener_response.hovered();
                settle(ui, returning);
                let id = Id::new("synthetic-dialog");
                match shown {
                    Shown::Nothing => (),
                    Shown::Alert(size) => {
                        let alert = Alert {
                            title: TITLE,
                            description: DESCRIPTION,
                            cancel: CANCEL,
                            actions: &ACTIONS,
                            size,
                        };
                        let focus = focus.get_or_insert_with(|| Focus::open(opener));
                        alert_output = Some(super::alert(
                            ui.ctx(),
                            id,
                            focus,
                            &alert,
                            &tokens,
                            true,
                            |_, _| (),
                        ));
                    }
                    Shown::Retained => {
                        let alert = Alert {
                            title: TITLE,
                            description: DESCRIPTION,
                            cancel: CANCEL,
                            actions: &ACTIONS,
                            size: Size::Default,
                        };
                        alert_output = Some(alert_retained(ui.ctx(), id, &alert, &tokens, true));
                    }
                    Shown::Dialog => {
                        let focus = focus.get_or_insert_with(|| Focus::open(opener));
                        let spec = Dialog {
                            title: TITLE,
                            description: Some(DESCRIPTION),
                            close_label: CLOSE,
                            show_close: true,
                            footer_close: false,
                            max_width: DEFAULT_WIDTH,
                        };
                        dialog_output = Some(super::dialog(
                            ui.ctx(),
                            id,
                            focus,
                            super::DialogFrame {
                                dialog: &spec,
                                tokens: &tokens,
                                enabled: true,
                            },
                            |ui, order| {
                                let field = ui.add(
                                    egui::TextEdit::singleline(&mut String::new())
                                        .id(Id::new(FIELD)),
                                );
                                order.push(field.id);
                                field.id
                            },
                            |_, _| (),
                        ));
                    }
                    Shown::Drawer => {
                        drawer_output = Some(super::drawer(
                            ui.ctx(),
                            id,
                            &Drawer {
                                label: TITLE,
                                width: DRAWER_WIDTH,
                            },
                            &tokens,
                            Some(opener),
                            |ui, size, order| {
                                let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                                for (index, name) in DRAWER_CONTROLS.into_iter().enumerate() {
                                    let offset = egui::vec2(OPENER_SIDE * index as f32, 0.0);
                                    let control = ui.interact(
                                        Rect::from_min_size(
                                            rect.min + offset,
                                            egui::Vec2::splat(OPENER_SIDE),
                                        ),
                                        Id::new(name),
                                        Sense::click(),
                                    );
                                    order.push(control.id);
                                }
                            },
                        ));
                    }
                }
                if is_other_shown {
                    let spec = Dialog {
                        title: TITLE,
                        description: None,
                        close_label: CLOSE,
                        show_close: true,
                        footer_close: false,
                        max_width: DEFAULT_WIDTH,
                    };
                    other_output = Some(dialog_retained(
                        ui.ctx(),
                        Id::new(OTHER_DIALOG),
                        &spec,
                        &tokens,
                        true,
                        |_, _| (),
                    ));
                }
            },
        );
        output.textures_delta.clear();
        self.is_opener_clicked = is_opener_clicked;
        self.is_opener_hovered = is_opener_hovered;
        self.alert = alert_output;
        self.dialog = dialog_output;
        self.other = other_output;
        self.drawer = drawer_output;
        output
    }

    fn open(&mut self, shown: Shown) -> egui::FullOutput {
        (0..SETTLE_FRAMES).fold(self.frame(shown, Vec::new()), |_, _| {
            self.frame(shown, Vec::new())
        })
    }

    fn close(&mut self) {
        self.returning = self.focus.take().and_then(Focus::close);
    }

    fn focused(&self) -> Option<Id> {
        self.context.memory(|memory| memory.focused())
    }
}

fn key(key: Key, modifiers: Modifiers) -> Vec<Event> {
    [true, false]
        .map(|pressed| Event::Key {
            key,
            physical_key: Some(key),
            pressed,
            repeat: false,
            modifiers,
        })
        .to_vec()
}

fn click(at: Pos2) -> Vec<Event> {
    let mut events = vec![Event::PointerMoved(at)];
    events.extend([true, false].map(|pressed| Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }));
    events
}

fn flatten(shape: &egui::Shape, shapes: &mut Vec<egui::Shape>) {
    match shape {
        egui::Shape::Vec(nested) => nested.iter().for_each(|shape| flatten(shape, shapes)),
        shape => shapes.push(shape.clone()),
    }
}

fn rects(output: &egui::FullOutput) -> Vec<egui::epaint::RectShape> {
    let mut shapes = Vec::new();
    output
        .shapes
        .iter()
        .for_each(|clipped| flatten(&clipped.shape, &mut shapes));
    shapes
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Rect(rect) => Some(rect),
            _ => None,
        })
        .collect()
}

fn modal_frame(output: &egui::FullOutput, tokens: &Tokens) -> egui::epaint::RectShape {
    rects(output)
        .into_iter()
        .find(|rect| rect.fill == tokens.modal_background)
        .expect("modal frame")
}

fn fill_of(output: &egui::FullOutput, rect: Rect) -> Option<Color32> {
    rects(output)
        .into_iter()
        .find(|shape| shape.rect == rect && shape.fill != Color32::TRANSPARENT)
        .map(|shape| shape.fill)
}

fn node(output: &egui::FullOutput, label: &str) -> egui::accesskit::Node {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .unwrap()
        .nodes
        .iter()
        .find(|(_, node)| node.label() == Some(label))
        .map(|(_, node)| node.clone())
        .unwrap_or_else(|| panic!("{label} node"))
}

#[test]
fn 알림_대화상자는_바깥_클릭을_무시하고_cancel에_첫_focus를_주며_tab은_안에서_돈다() {
    let mut scene = Scene::new(SCREEN);
    scene.frame(Shown::Alert(Size::Default), Vec::new());
    scene.frame(Shown::Alert(Size::Default), Vec::new());
    let cancel = scene.alert.as_ref().unwrap().cancel.id;
    assert_eq!(scene.focused(), Some(cancel));

    scene.frame(Shown::Alert(Size::Default), click(OUTSIDE));
    assert_eq!(scene.alert.as_ref().unwrap().choice, None);
    scene.frame(Shown::Alert(Size::Default), key(Key::Tab, Modifiers::NONE));
    scene.frame(Shown::Alert(Size::Default), Vec::new());
    assert_eq!(
        scene.focused(),
        Some(cancel),
        "Tab after a click outside re-enters the trapped dialog"
    );

    let actions = scene
        .alert
        .as_ref()
        .unwrap()
        .actions
        .iter()
        .map(|action| action.id)
        .collect::<Vec<_>>();
    for expected in [actions[0], actions[1], cancel] {
        scene.frame(Shown::Alert(Size::Default), key(Key::Tab, Modifiers::NONE));
        scene.frame(Shown::Alert(Size::Default), Vec::new());
        assert_eq!(scene.focused(), Some(expected));
    }
    scene.frame(Shown::Alert(Size::Default), key(Key::Tab, Modifiers::SHIFT));
    scene.frame(Shown::Alert(Size::Default), Vec::new());
    assert_eq!(scene.focused(), Some(actions[1]));

    scene.frame(
        Shown::Alert(Size::Default),
        key(Key::Escape, Modifiers::NONE),
    );
    assert_eq!(
        scene.alert.as_ref().unwrap().choice,
        Some(AlertChoice::Escape)
    );
}

#[test]
fn 알림_버튼은_cancel_outline_뒤에_action을_오른쪽_정렬하고_destructive는_오류색이다() {
    let mut scene = Scene::new(SCREEN);
    let output = scene.open(Shown::Alert(Size::Default));
    let tokens = scene.tokens();
    let shown = scene.alert.as_ref().unwrap();
    let [discard, save] = [&shown.actions[0], &shown.actions[1]];
    assert!(shown.cancel.rect.right() < discard.rect.left());
    assert!(discard.rect.right() < save.rect.left());
    assert!((shown.cancel.rect.height() - BUTTON_HEIGHT).abs() < TOLERANCE);
    assert_eq!(fill_of(&output, discard.rect), Some(tokens.destructive));
    assert_eq!(fill_of(&output, save.rect), Some(tokens.primary));
    assert_eq!(fill_of(&output, shown.cancel.rect), Some(tokens.background));
    let frame_fill = modal_frame(&output, &tokens);
    assert!((frame_fill.rect.width() - DEFAULT_WIDTH).abs() < TOLERANCE);
    assert_eq!(frame_fill.stroke.color, tokens.modal_border);

    let shown_index = |output: &egui::FullOutput, text: &str| {
        output.shapes.iter().position(|shape| {
            matches!(&shape.shape, egui::Shape::Text(galley) if galley.galley.text() == text)
        })
    };
    assert!(shown_index(&output, TITLE).is_some());
    assert!(shown_index(&output, DESCRIPTION).is_some());

    scene.frame(Shown::Alert(Size::Default), click(save.rect.center()));
    assert_eq!(
        scene.alert.as_ref().unwrap().choice,
        Some(AlertChoice::Action(1))
    );
}

#[test]
fn 알림_대화상자_drawer의_버튼은_원본_items_center_justify_center처럼_내용이_상자_가운데이고_나란한_버튼은_가운데와_높이가_같다()
 {
    let mut failures = Vec::new();
    let mut measured = 0;
    for (screen, shown) in [
        (SCREEN, Shown::Alert(Size::Default)),
        (SCREEN, Shown::Alert(Size::Small)),
        (NARROW_SCREEN, Shown::Alert(Size::Default)),
        (SCREEN, Shown::Dialog),
        (SCREEN, Shown::Drawer),
    ] {
        let mut scene = Scene::new(screen);
        let output = scene.open(shown);
        let area = Rect::from_min_size(Pos2::ZERO, egui::vec2(screen[0], screen[1]));
        let buttons = crate::button_audit::buttons(&output, area);
        measured += buttons
            .iter()
            .filter(|button| button.block().is_some())
            .count();
        failures.extend(
            crate::button_audit::findings(&buttons, |_| true)
                .into_iter()
                .map(|finding| format!("{screen:?}: {finding}")),
        );
    }
    assert!(
        measured > ACTIONS.len() && failures.is_empty(),
        "{measured} measured: {failures:#?}"
    );
}

#[test]
fn 작은_알림은_320px이고_두_버튼을_같은_폭의_두_열로_둔다() {
    let mut scene = Scene::new(SCREEN);
    let output = scene.open(Shown::Alert(Size::Small));
    let frame = modal_frame(&output, &scene.tokens()).rect;
    assert!((frame.width() - SMALL_WIDTH).abs() < TOLERANCE, "{frame:?}");
    let shown = scene.alert.as_ref().unwrap();
    let (cancel, discard) = (&shown.cancel, &shown.actions[0]);
    assert!((cancel.rect.top() - discard.rect.top()).abs() < TOLERANCE);
    assert!((cancel.rect.width() - discard.rect.width()).abs() < TOLERANCE);
    assert!(
        (discard.rect.left() - cancel.rect.right() - FOOTER_GAP).abs() < TOLERANCE,
        "gap-2 between the two columns"
    );
    assert!(shown.actions[1].rect.top() > cancel.rect.bottom());

    let mut narrow = Scene::new(NARROW_SCREEN);
    narrow.frame(Shown::Alert(Size::Default), Vec::new());
    assert!(
        (content_width(&narrow.context, Size::Default)
            - (NARROW_SCREEN[0]
                - VIEWPORT_MARGIN
                - f32::from(PADDING) * SIDES
                - BORDER_WIDTH * SIDES))
            .abs()
            < TOLERANCE
    );
}

#[test]
fn sm_보다_좁은_창의_알림은_제목을_가운데_두고_버튼을_전체폭으로_마지막부터_쌓는다() {
    let mut scene = Scene::new(NARROW_SCREEN);
    let output = scene.open(Shown::Alert(Size::Default));
    let frame = modal_frame(&output, &scene.tokens()).rect;
    let inner = frame.width() - f32::from(PADDING) * SIDES - BORDER_WIDTH * SIDES;
    let shown = scene.alert.as_ref().unwrap();
    let [discard, save] = [shown.actions[0].rect, shown.actions[1].rect];
    let cancel = shown.cancel.rect;
    for button in [cancel, discard, save] {
        assert!((button.width() - inner).abs() < TOLERANCE, "{button:?}");
    }
    assert!(
        save.bottom() < discard.top() && discard.bottom() < cancel.top(),
        "flex-col-reverse: {save:?} {discard:?} {cancel:?}"
    );
    assert!((discard.top() - save.bottom() - FOOTER_GAP).abs() < TOLERANCE);
    let title = output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if text.galley.text() == TITLE => {
                Some(text.galley.rect.translate(text.pos.to_vec2()))
            }
            _ => None,
        })
        .expect("title");
    assert!(
        (title.center().x - frame.center().x).abs() < 1.0,
        "text-center below sm: {title:?} {frame:?}"
    );
    assert_eq!(
        scene.focused(),
        Some(scene.alert.as_ref().unwrap().cancel.id),
        "Cancel stays first in the Tab order"
    );
}

#[test]
fn 닫힌_알림은_연_컨트롤로_focus를_돌려준다() {
    let mut scene = Scene::new(SCREEN);
    scene.frame(Shown::Nothing, Vec::new());
    scene
        .context
        .memory_mut(|memory| memory.request_focus(scene.opener));
    scene.frame(Shown::Nothing, Vec::new());
    scene.frame(Shown::Alert(Size::Default), Vec::new());
    scene.frame(Shown::Alert(Size::Default), Vec::new());
    assert_ne!(scene.focused(), Some(scene.opener));
    scene.close();
    scene.frame(Shown::Nothing, Vec::new());
    scene.frame(Shown::Nothing, Vec::new());
    assert_ne!(
        scene.focused(),
        Some(scene.opener),
        "focus returns on unmount, after the exit animation"
    );
    scene.open(Shown::Nothing);
    assert_eq!(scene.focused(), Some(scene.opener));
}

#[test]
fn 상태_없는_알림은_그리지_않은_프레임_뒤에_다시_열리면_cancel에_focus를_준다() {
    let mut scene = Scene::new(SCREEN);
    scene.frame(Shown::Retained, Vec::new());
    scene.frame(Shown::Retained, Vec::new());
    let cancel = scene.alert.as_ref().unwrap().cancel.id;
    assert_eq!(scene.focused(), Some(cancel));
    scene.frame(Shown::Retained, key(Key::Tab, Modifiers::NONE));
    scene.frame(Shown::Retained, Vec::new());
    assert_ne!(scene.focused(), Some(cancel));
    scene.frame(Shown::Retained, Vec::new());
    assert_ne!(scene.focused(), Some(cancel), "an open alert keeps focus");
    scene.frame(Shown::Nothing, Vec::new());
    scene.frame(Shown::Retained, Vec::new());
    scene.frame(Shown::Retained, Vec::new());
    assert_eq!(scene.focused(), Some(cancel));
    scene.frame(Shown::Retained, click(OUTSIDE));
    assert_eq!(scene.alert.as_ref().unwrap().choice, None);
    scene.frame(Shown::Retained, key(Key::Escape, Modifiers::NONE));
    assert_eq!(
        scene.alert.as_ref().unwrap().choice,
        Some(AlertChoice::Escape)
    );
}

#[test]
fn 대화상자는_바깥_클릭과_x로_닫히고_ime_조합중_escape는_무시한다() {
    let mut scene = Scene::new(SCREEN);
    let output = scene.open(Shown::Dialog);
    let shown = scene.dialog.as_ref().unwrap();
    assert_eq!(
        scene.focused(),
        Some(shown.inner),
        "first tabbable takes focus"
    );
    let corner = shown.corner.as_ref().unwrap().rect;
    assert!((corner.width() - CLOSE_SIZE).abs() < TOLERANCE);
    let frame = modal_frame(&output, &scene.tokens()).rect;
    assert!(
        (frame.width() - DEFAULT_WIDTH).abs() < TOLERANCE,
        "the corner X does not widen the frame: {frame:?}"
    );
    assert!((frame.right() - BORDER_WIDTH - CLOSE_INSET - corner.right()).abs() < TOLERANCE);
    assert!((corner.top() - frame.top() - BORDER_WIDTH - CLOSE_INSET).abs() < TOLERANCE);
    let close = node(&output, CLOSE);
    assert_eq!(close.role(), egui::accesskit::Role::Button);
    assert_eq!(
        fill_of(&output, corner),
        None,
        "DialogClose has no data-state, so no fill"
    );
    let icon = output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Mesh(mesh) if corner.expand(1.0).contains_rect(mesh.calc_bounds()) => {
                Some(mesh.vertices[0].color)
            }
            _ => None,
        });
    assert_eq!(
        icon,
        Some(scene.tokens().foreground.gamma_multiply(CLOSE_OPACITY)),
        "the lucide X in the current text color at opacity-70"
    );
    assert!(shown.footer.is_none());
    let corner_id = shown.corner.as_ref().unwrap().id;
    scene.frame(Shown::Dialog, key(Key::Tab, Modifiers::NONE));
    let focused = scene.frame(Shown::Dialog, Vec::new());
    assert_eq!(scene.focused(), Some(corner_id));
    let tokens = scene.tokens();
    let rings = rects(&focused)
        .into_iter()
        .filter(|rect| rect.stroke_kind == egui::StrokeKind::Outside)
        .map(|rect| (rect.rect, rect.stroke))
        .collect::<Vec<_>>();
    let ring_width = 2.0;
    assert!(
        rings.contains(&(
            corner,
            Stroke::new(ring_width, tokens.background.gamma_multiply(CLOSE_OPACITY))
        )),
        "ring-offset-2 in the background color: {rings:?}"
    );
    assert!(
        rings.contains(&(
            corner.expand(ring_width),
            Stroke::new(ring_width, tokens.ring.gamma_multiply(CLOSE_OPACITY))
        )),
        "focus:ring-2 in the ring color, faded with the button: {rings:?}"
    );

    scene.frame(
        Shown::Dialog,
        vec![
            Event::Ime(egui::ImeEvent::Preedit {
                text: "가".into(),
                active_range_chars: None,
            }),
            key(Key::Escape, Modifiers::NONE)[0].clone(),
        ],
    );
    assert!(!scene.dialog.as_ref().unwrap().close);
    scene.frame(
        Shown::Dialog,
        vec![Event::Ime(egui::ImeEvent::Commit("가".into()))],
    );
    scene.frame(Shown::Dialog, Vec::new());
    scene.frame(Shown::Dialog, key(Key::Escape, Modifiers::NONE));
    assert!(scene.dialog.as_ref().unwrap().close);

    let mut outside = Scene::new(SCREEN);
    outside.frame(Shown::Dialog, Vec::new());
    outside.frame(Shown::Dialog, Vec::new());
    outside.frame(Shown::Dialog, click(OUTSIDE));
    assert!(outside.dialog.as_ref().unwrap().close);

    let mut corner_close = Scene::new(SCREEN);
    corner_close.open(Shown::Dialog);
    let corner = corner_close
        .dialog
        .as_ref()
        .unwrap()
        .corner
        .as_ref()
        .unwrap()
        .rect;
    corner_close.frame(Shown::Dialog, click(corner.center()));
    assert!(corner_close.dialog.as_ref().unwrap().close);
}

fn fill_count(output: &egui::FullOutput, fill: Color32) -> usize {
    rects(output)
        .iter()
        .filter(|rect| rect.fill == fill)
        .count()
}

#[test]
fn 알림은_열릴_때_흐린_95퍼센트에서_200ms_동안_원래_크기와_불투명으로_커진다() {
    let mut scene = Scene::new(SCREEN);
    scene.frame(Shown::Alert(Size::Default), Vec::new());
    let opened = scene.time;
    let output = scene.frame(Shown::Alert(Size::Default), Vec::new());
    let tokens = scene.tokens();
    let sample = Presence::enter(opened).sample(scene.time);
    assert!(sample.is_active && sample.scale < 1.0 && sample.opacity < 1.0);
    let opening = rects(&output)
        .into_iter()
        .find(|rect| rect.fill == tokens.modal_background.gamma_multiply(sample.opacity))
        .expect("fading frame");
    assert!((opening.rect.width() - DEFAULT_WIDTH * sample.scale).abs() < TOLERANCE);
    assert_eq!(
        fill_count(&output, chrome(&tokens).scrim(sample.scrim_opacity)),
        1
    );

    let settled = scene.open(Shown::Alert(Size::Default));
    assert!((modal_frame(&settled, &tokens).rect.width() - DEFAULT_WIDTH).abs() < TOLERANCE);
    assert_eq!(fill_count(&settled, chrome(&tokens).scrim(1.0)), 1);
}

#[test]
fn 닫힌_알림은_마지막_모습을_200ms_동안_흐리며_축소하고_그동안_아래_입력과_focus와_escape를_막는다()
{
    let mut scene = Scene::new(SCREEN);
    let opener = Pos2::new(OPENER_SIDE / 2.0, OPENER_SIDE / 2.0);
    let layer = modal::layer_id(Id::new("synthetic-dialog"));
    scene.frame(Shown::Nothing, Vec::new());
    scene
        .context
        .memory_mut(|memory| memory.request_focus(scene.opener));
    scene.frame(Shown::Nothing, Vec::new());
    scene.open(Shown::Alert(Size::Default));
    let tokens = scene.tokens();
    let closed = scene.time;
    scene.focus = None;
    scene.frame(Shown::Nothing, Vec::new());
    let output = scene.frame(Shown::Nothing, click(opener));
    assert!(
        !scene.is_opener_clicked,
        "the exiting overlay still covers the control below"
    );
    let mut presence = Presence::enter(0.0);
    presence.target(false, closed);
    let sample = presence.sample(scene.time);
    assert!(sample.is_active && sample.scale < 1.0 && sample.opacity < 1.0);
    let exiting = rects(&output)
        .into_iter()
        .find(|rect| rect.fill == tokens.modal_background.gamma_multiply(sample.opacity))
        .expect("the last frame replays while fading");
    assert!((exiting.rect.width() - DEFAULT_WIDTH * sample.scale).abs() < TOLERANCE);
    assert_eq!(
        fill_count(&output, chrome(&tokens).scrim(sample.scrim_opacity)),
        1,
        "one fading scrim, not the captured one as well"
    );
    assert_eq!(
        scene.context.memory(|memory| memory.top_modal_layer()),
        Some(layer)
    );
    assert_eq!(scene.context.dismissal_layers().last(), Some(&layer.id));
    assert_ne!(scene.focused(), Some(scene.opener));
    assert!(
        output
            .platform_output
            .accesskit_update
            .as_ref()
            .unwrap()
            .nodes
            .iter()
            .all(|(_, node)| node.role() != Role::AlertDialog)
    );

    let gone = scene.open(Shown::Nothing);
    assert!(
        rects(&gone)
            .iter()
            .all(|rect| rect.fill.to_opaque() != tokens.modal_background)
    );
    assert_eq!(scene.context.layer_transform_to_global(layer), None);
    assert_eq!(
        scene.context.memory(|memory| memory.top_modal_layer()),
        None
    );
    assert!(!scene.context.dismissal_layers().contains(&layer.id));
    assert_eq!(scene.focused(), Some(scene.opener));
    scene.frame(Shown::Nothing, click(opener));
    assert!(scene.is_opener_clicked);
}

#[test]
fn 닫히는_알림은_전환_내내_아래_hover를_막고_끝나면_멈춘_포인터_자리의_hover를_되살린다() {
    let mut scene = Scene::new(SCREEN);
    let opener = Pos2::new(OPENER_SIDE / 2.0, OPENER_SIDE / 2.0);
    let layer = modal::layer_id(Id::new("synthetic-dialog"));
    scene.frame(Shown::Nothing, vec![Event::PointerMoved(opener)]);
    scene.frame(Shown::Nothing, Vec::new());
    assert!(scene.is_opener_hovered);
    scene.open(Shown::Alert(Size::Default));
    assert!(
        !scene.is_opener_hovered,
        "the open overlay covers the control"
    );
    scene.focus = None;
    let mut exiting_frames = 0;
    loop {
        scene.frame(Shown::Nothing, vec![Event::PointerMoved(opener)]);
        if !scene.context.dismissal_layers().contains(&layer.id) {
            break;
        }
        assert!(
            !scene.is_opener_hovered,
            "the exiting overlay still covers the control in exit frame {exiting_frames}"
        );
        exiting_frames += 1;
    }
    assert!(exiting_frames > 1);
    scene.frame(Shown::Nothing, Vec::new());
    assert!(
        scene.is_opener_hovered,
        "the resting pointer hovers the control again once the overlay unmounts"
    );
}

#[test]
fn 대화상자_위에서_닫히는_알림은_전환_동안_아래_대화상자의_클릭도_막는다() {
    let mut scene = Scene::new(SCREEN);
    scene.is_other_shown = true;
    scene.open(Shown::Nothing);
    let corner = scene
        .other
        .as_ref()
        .unwrap()
        .corner
        .as_ref()
        .unwrap()
        .rect
        .center();
    scene.open(Shown::Alert(Size::Default));
    scene.focus = None;
    scene.frame(Shown::Nothing, Vec::new());
    scene.frame(Shown::Nothing, Vec::new());
    scene.frame(Shown::Nothing, click(corner));
    assert!(
        !scene.other.as_ref().unwrap().close,
        "the exiting alert still covers the dialog it was opened over"
    );
    scene.open(Shown::Nothing);
    scene.frame(Shown::Nothing, click(corner));
    assert!(scene.other.as_ref().unwrap().close);
}

#[test]
fn 닫히는_알림이_연_대화상자는_닫힘_전환_중에도_modal과_escape를_가진다() {
    let mut scene = Scene::new(SCREEN);
    scene.open(Shown::Alert(Size::Default));
    let cancel = scene.alert.as_ref().unwrap().cancel.rect.center();
    scene.is_other_shown = true;
    scene.frame(Shown::Alert(Size::Default), click(cancel));
    assert_eq!(
        scene.alert.as_ref().unwrap().choice,
        Some(AlertChoice::Cancel)
    );
    scene.focus = None;
    scene.frame(Shown::Nothing, Vec::new());
    scene.frame(Shown::Nothing, Vec::new());
    let other = modal::layer_id(Id::new(OTHER_DIALOG));
    assert_eq!(
        scene.context.dismissal_layers().last(),
        Some(&other.id),
        "the exiting alert does not climb over the newer dialog"
    );
    assert_eq!(
        scene.context.memory(|memory| memory.top_modal_layer()),
        Some(other),
        "the dialog mounted after the exiting alert stays on top"
    );
    scene.frame(Shown::Nothing, key(Key::Escape, Modifiers::NONE));
    assert!(scene.other.as_ref().unwrap().close);
}

#[test]
fn 상태_없는_알림은_닫히면_열_때_focus였던_컨트롤로_focus를_돌려준다() {
    let mut scene = Scene::new(SCREEN);
    scene.frame(Shown::Nothing, Vec::new());
    scene
        .context
        .memory_mut(|memory| memory.request_focus(scene.opener));
    scene.frame(Shown::Nothing, Vec::new());
    scene.open(Shown::Retained);
    let cancel = scene.alert.as_ref().unwrap().cancel.id;
    assert_eq!(scene.focused(), Some(cancel));
    scene.frame(Shown::Nothing, Vec::new());
    scene.frame(Shown::Nothing, Vec::new());
    assert_ne!(scene.focused(), Some(scene.opener));
    scene.open(Shown::Nothing);
    assert_eq!(scene.focused(), Some(scene.opener));
}

#[test]
fn 알림은_alertdialog_대화상자는_dialog_역할로_제목을_이름으로_설명을_설명으로_단다() {
    for (shown, role) in [
        (Shown::Alert(Size::Default), Role::AlertDialog),
        (Shown::Retained, Role::AlertDialog),
        (Shown::Dialog, Role::Dialog),
    ] {
        let mut scene = Scene::new(SCREEN);
        let output = scene.open(shown);
        let nodes = &output
            .platform_output
            .accesskit_update
            .as_ref()
            .unwrap()
            .nodes;
        let (_, dialog) = nodes
            .iter()
            .find(|(_, node)| node.role() == role)
            .unwrap_or_else(|| panic!("{role:?} node"));
        let says = |id: &egui::accesskit::NodeId, text: &str| {
            nodes.iter().any(|(node_id, node)| {
                node_id == id && (node.label() == Some(text) || node.value() == Some(text))
            })
        };
        assert!(dialog.labelled_by().iter().any(|id| says(id, TITLE)));
        assert!(dialog.described_by().iter().any(|id| says(id, DESCRIPTION)));
    }
}

#[test]
fn 오른쪽_drawer는_전체_높이에_왼쪽만_둥글고_자기_중심으로_전환하며_이름_있는_dialog로_바깥과_escape에_닫힌다()
 {
    let mut scene = Scene::new(SCREEN);
    let layer = modal::layer_id(Id::new("synthetic-dialog"));
    let center = Pos2::new(SCREEN[0] - DRAWER_WIDTH / 2.0, SCREEN[1] / 2.0);
    scene.frame(Shown::Drawer, Vec::new());
    scene.frame(Shown::Drawer, Vec::new());
    let opening = scene.context.layer_transform_to_global(layer).unwrap();
    assert!(opening.scaling < 1.0);
    assert!((opening * center).distance(center) < TOLERANCE);

    let output = scene.open(Shown::Drawer);
    let tokens = scene.tokens();
    let frame = modal_frame(&output, &tokens);
    assert!(
        (frame.rect.right() - SCREEN[0]).abs() <= BORDER_WIDTH
            && frame.rect.top().abs() <= BORDER_WIDTH
            && (frame.rect.height() - SCREEN[1]).abs() <= BORDER_WIDTH * SIDES
            && (frame.rect.width() - DRAWER_WIDTH).abs() <= BORDER_WIDTH * SIDES,
        "{frame:?}"
    );
    assert_eq!(
        frame.corner_radius,
        egui::CornerRadius {
            nw: modal::CORNER_RADIUS,
            sw: modal::CORNER_RADIUS,
            ne: 0,
            se: 0,
        }
    );
    assert_eq!(node(&output, TITLE).role(), Role::Dialog);

    scene.frame(Shown::Drawer, key(Key::Escape, Modifiers::NONE));
    assert!(scene.drawer.as_ref().unwrap().close);
    let mut outside = Scene::new(SCREEN);
    outside.open(Shown::Drawer);
    outside.frame(Shown::Drawer, click(OUTSIDE));
    assert!(outside.drawer.as_ref().unwrap().close);
}

#[test]
fn 오른쪽_drawer는_열리면_첫_tabbable에_focus를_주고_tab은_drawer_안에서_돌며_닫히면_연_컨트롤로_돌려준다()
 {
    let mut scene = Scene::new(SCREEN);
    let [close, row] = DRAWER_CONTROLS.map(Id::new);
    let tab = |scene: &mut Scene| {
        scene.frame(Shown::Drawer, key(Key::Tab, Modifiers::NONE));
        scene.frame(Shown::Drawer, Vec::new());
        scene.focused()
    };
    scene.frame(Shown::Nothing, Vec::new());
    scene
        .context
        .memory_mut(|memory| memory.request_focus(scene.opener));
    scene.frame(Shown::Nothing, Vec::new());
    scene.open(Shown::Drawer);
    assert_eq!(
        scene.focused(),
        Some(close),
        "Radix FocusScope focuses the first tabbable"
    );
    assert_eq!(tab(&mut scene), Some(row));
    assert_eq!(tab(&mut scene), Some(close), "Tab loops inside the drawer");

    scene.open(Shown::Nothing);
    assert_eq!(scene.focused(), Some(scene.opener));
    scene.open(Shown::Drawer);
    assert_eq!(
        scene.focused(),
        Some(close),
        "reopening focuses the first tabbable again"
    );
}

#[test]
fn 제목과_설명과_단추_글은_원본_줄_상자의_세로_가운데에_그린다() {
    const ORIGINAL_CONTENT_TOP: f32 = 25.0;
    for (shown, title_line, header_gap) in [
        (Shown::Alert(Size::Default), 28.0, 6.0),
        (Shown::Dialog, 18.0, 8.0),
    ] {
        let mut scene = Scene::new(SCREEN);
        let output = scene.open(shown);
        let top = modal_frame(&output, &scene.tokens()).rect.top() + ORIGINAL_CONTENT_TOP;
        for (text, center) in [
            (TITLE, top + title_line / 2.0),
            (
                DESCRIPTION,
                top + title_line + header_gap + DESCRIPTION_LINE_HEIGHT / 2.0,
            ),
        ] {
            let painted = crate::line_text::tests::painted(&output, text).center().y;
            assert!(
                (painted - center).abs() <= crate::line_text::tests::HALF_PIXEL,
                "{text}: {painted} instead of {center}"
            );
        }
    }
}

fn focus_rings(output: &egui::FullOutput) -> Vec<Rect> {
    rects(output)
        .into_iter()
        .filter(|rect| {
            rect.stroke.width == crate::ui_tokens::FOCUS_RING_WIDTH && rect.stroke.color.a() > 0
        })
        .map(|rect| rect.rect)
        .collect()
}

#[test]
fn 마우스로_연_대화상자는_첫_단추에_초점만_주고_테두리를_그리지_않으며_tab부터_그린다() {
    let mut scene = Scene::new(SCREEN);
    scene.frame(Shown::Nothing, Vec::new());
    scene.frame(Shown::Nothing, click(OUTSIDE));
    scene.frame(Shown::Nothing, Vec::new());
    let output = scene.open(Shown::Alert(Size::Default));
    let alert = scene.alert.as_ref().unwrap();
    assert_eq!(scene.focused(), Some(alert.cancel.id));
    assert_eq!(focus_rings(&output), Vec::<Rect>::new());

    scene.frame(Shown::Alert(Size::Default), key(Key::Tab, Modifiers::NONE));
    let output = scene.open(Shown::Alert(Size::Default));
    let alert = scene.alert.as_ref().unwrap();
    assert_eq!(scene.focused(), Some(alert.actions[0].id));
    assert_eq!(focus_rings(&output), vec![alert.actions[0].rect]);
}

#[test]
fn 키보드로_연_대화상자는_첫_단추에_초점_테두리를_그린다() {
    let mut scene = Scene::new(SCREEN);
    scene.frame(Shown::Nothing, click(OUTSIDE));
    scene.frame(Shown::Nothing, key(Key::Enter, Modifiers::NONE));
    let output = scene.open(Shown::Alert(Size::Default));
    let alert = scene.alert.as_ref().unwrap();
    assert_eq!(scene.focused(), Some(alert.cancel.id));
    assert_eq!(focus_rings(&output), vec![alert.cancel.rect]);
}

#[test]
fn 닫기_x는_원본_lucide_x_icon을_16px로_그린다() {
    let mut scene = Scene::new(SCREEN);
    let output = scene.open(Shown::Dialog);
    let corner = scene.dialog.as_ref().unwrap().corner.as_ref().unwrap().rect;
    let texture =
        crate::lucide_icons::texture(&scene.context, crate::lucide_icons::Lucide::X, CLOSE_SIZE);
    let color = scene.tokens().foreground.gamma_multiply(CLOSE_OPACITY);
    assert!(output.shapes.iter().any(|clipped| matches!(
        &clipped.shape,
        egui::Shape::Mesh(mesh) if Some(mesh.texture_id) == texture
            && (mesh.calc_bounds().center() - corner.center()).length() <= 1.0
            && mesh.vertices.iter().all(|vertex| vertex.color == color)
    )));
    assert!(!output.shapes.iter().any(|clipped| matches!(
        &clipped.shape,
        egui::Shape::LineSegment { points, .. } if corner.contains(points[0])
    )));
}

#[test]
fn 닫기_x가_첫_초점이면_원본_focus_ring_2처럼_마우스로_열어도_고리를_그린다() {
    let mut scene = Scene::new(SCREEN);
    scene.frame(Shown::Nothing, click(OUTSIDE));
    scene.is_other_shown = true;
    let output = scene.open(Shown::Nothing);
    let corner = scene.other.as_ref().unwrap().corner.as_ref().unwrap();
    assert_eq!(scene.focused(), Some(corner.id));
    let ring = scene.tokens().ring.gamma_multiply(CLOSE_OPACITY);
    assert!(rects(&output).iter().any(|rect| {
        rect.rect == corner.rect.expand(CLOSE_RING_WIDTH)
            && rect.stroke == Stroke::new(CLOSE_RING_WIDTH, ring)
    }));
}

#[test]
fn 동작_줄이기에서_대화상자는_전환_없이_바로_나타나고_사라진다() {
    let mut scene = Scene::new(SCREEN);
    crate::css_motion::set_reduced_motion(&scene.context, true);
    scene.frame(Shown::Alert(Size::Default), Vec::new());
    let output = scene.frame(Shown::Alert(Size::Default), Vec::new());
    let tokens = scene.tokens();
    let frame = modal_frame(&output, &tokens);
    assert!((frame.rect.width() - DEFAULT_WIDTH).abs() < TOLERANCE);
    let output = scene.frame(Shown::Nothing, Vec::new());
    assert_eq!(fill_count(&output, tokens.modal_background), 0);
    scene.frame(Shown::Nothing, Vec::new());
    assert!(
        scene
            .context
            .memory(|memory| memory.top_modal_layer())
            .is_none()
    );
}

const ROW_SCREEN: [f32; 2] = [1400.0, 900.0];
const CROWDED_SCREEN: [f32; 2] = [800.0, 700.0];
const FIVE_BUTTONS: [(&str, Variant); 4] = [
    ("Compare Changes", Variant::Outline),
    ("Accept Both Changes", Variant::Outline),
    ("Accept Incoming Change", Variant::Outline),
    ("Accept Current Change", Variant::Default),
];

fn five_button_alert(screen: [f32; 2]) -> (Scene, Rect, Vec<Rect>) {
    let mut scene = Scene::new(screen);
    let tokens = scene.tokens();
    let alert = Alert {
        title: TITLE,
        description: DESCRIPTION,
        cancel: CANCEL,
        actions: &FIVE_BUTTONS,
        size: Size::Default,
    };
    let mut shown = None;
    for _ in 0..SETTLE_FRAMES {
        scene.time += FRAME_SECONDS;
        let mut output = scene.context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, screen.into())),
                time: Some(scene.time),
                focused: true,
                ..Default::default()
            },
            |ui| {
                let id = Id::new("synthetic-five-buttons");
                shown = Some(alert_retained(ui.ctx(), id, &alert, &tokens, true));
            },
        );
        output.textures_delta.clear();
    }
    let shown = shown.unwrap();
    let buttons = std::iter::once(&shown.cancel)
        .chain(&shown.actions)
        .map(|button| button.rect)
        .collect();
    (scene, shown.frame, buttons)
}

fn assert_centered(frame: Rect, screen: [f32; 2]) {
    let center = Pos2::new(screen[0], screen[1]) / SIDES;
    assert!(
        (frame.width() - DEFAULT_WIDTH).abs() < TOLERANCE
            && (frame.center() - center).length() <= 1.0,
        "{frame:?} in {screen:?}"
    );
}

#[test]
fn 단추_줄이_상자보다_넓은_알림은_원본_flex_row_nowrap처럼_안쪽_왼쪽부터_놓아_오른쪽으로_넘기고_상자는_창_가운데에_둔다()
 {
    let (_, frame, buttons) = five_button_alert(ROW_SCREEN);
    assert_centered(frame, ROW_SCREEN);
    let inset = f32::from(PADDING) + BORDER_WIDTH;
    assert!(
        (buttons[0].left() - frame.left() - inset).abs() < TOLERANCE,
        "{frame:?} {buttons:?}"
    );
    for pair in buttons.windows(2) {
        assert!((pair[1].left() - pair[0].right() - FOOTER_GAP).abs() < TOLERANCE);
        assert!((pair[1].center().y - pair[0].center().y).abs() < TOLERANCE);
    }
    let last = buttons.last().unwrap();
    assert!(
        last.right() > frame.right() && last.right() < ROW_SCREEN[0],
        "{last:?}"
    );
    assert!((frame.bottom() - last.bottom() - inset).abs() < TOLERANCE);
}

#[test]
fn 단추_줄이_창_밖으로_나가는_알림은_좁은_창의_flex_col_reverse로_쌓아_모든_단추를_창_안에_둔다() {
    let (_, frame, buttons) = five_button_alert(CROWDED_SCREEN);
    assert_centered(frame, CROWDED_SCREEN);
    let inner = frame.shrink(f32::from(PADDING));
    for button in &buttons {
        assert!(inner.contains_rect(*button), "{button:?} in {inner:?}");
    }
    for pair in buttons.windows(2) {
        assert!((pair[0].top() - pair[1].bottom() - FOOTER_GAP).abs() < TOLERANCE);
    }
}
