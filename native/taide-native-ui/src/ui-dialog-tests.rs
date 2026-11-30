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
const ACTIONS: [(&str, Variant); 2] = [(DISCARD, Variant::Destructive), (SAVE, Variant::Default)];

#[derive(Clone, Copy, PartialEq)]
enum Shown {
    Nothing,
    Alert(Size),
    Retained,
    Dialog,
}

struct Scene {
    context: egui::Context,
    time: f64,
    screen: [f32; 2],
    focus: Option<Focus>,
    returning: Option<Returning>,
    opener: Id,
    alert: Option<AlertOutput>,
    dialog: Option<DialogOutput<Id>>,
}

impl Scene {
    fn new(screen: [f32; 2]) -> Self {
        let context = egui::Context::default();
        context.enable_accesskit();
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
            alert: None,
            dialog: None,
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
                ui.interact(rect, opener, Sense::click());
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
                            &spec,
                            &tokens,
                            true,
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
                }
            },
        );
        output.textures_delta.clear();
        self.alert = alert_output;
        self.dialog = dialog_output;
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
    let mut shapes = Vec::new();
    output
        .shapes
        .iter()
        .for_each(|clipped| flatten(&clipped.shape, &mut shapes));
    let strokes = shapes
        .iter()
        .filter_map(|shape| match shape {
            egui::Shape::LineSegment { points, stroke } if corner.contains(points[0]) => {
                Some(stroke.color)
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        strokes,
        vec![scene.tokens().foreground.gamma_multiply(CLOSE_OPACITY); 2],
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
fn 닫힌_알림은_마지막_모습을_200ms_동안_흐리며_축소해_그리고_입력과_focus를_막지_않는다() {
    let mut scene = Scene::new(SCREEN);
    scene.frame(Shown::Nothing, Vec::new());
    scene
        .context
        .memory_mut(|memory| memory.request_focus(scene.opener));
    scene.frame(Shown::Nothing, Vec::new());
    scene.open(Shown::Alert(Size::Default));
    let tokens = scene.tokens();
    scene.focus = None;
    scene.frame(Shown::Nothing, Vec::new());
    let closed = scene.time;
    let output = scene.frame(Shown::Nothing, Vec::new());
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
        None
    );
    assert_eq!(scene.focused(), Some(scene.opener));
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
    assert_eq!(
        scene
            .context
            .layer_transform_to_global(modal::layer_id(Id::new("synthetic-dialog"))),
        None
    );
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
