use egui::{Color32, Event, Key, Modifiers, Pos2, RawInput};

use super::*;
use crate::ui_tokens::{DISABLED_OPACITY, FOCUS_RING_WIDTH};

const SCREEN: [f32; 2] = [300.0, 200.0];
const FRAME_SECONDS: f64 = 1.0 / 60.0;
const LABEL: &str = "Synthetic checkbox";
const TOLERANCE: f32 = 0.01;

struct Scene {
    context: egui::Context,
    time: f64,
    checked: bool,
    enabled: bool,
    rect: Rect,
}

impl Scene {
    fn new(checked: bool, enabled: bool) -> Self {
        let context = egui::Context::default();
        context.enable_accesskit();
        Tokens {
            primary: Color32::from_rgb(10, 20, 200),
            primary_foreground: Color32::from_rgb(240, 240, 240),
            input: Color32::from_rgb(90, 90, 90),
            ring: Color32::from_rgb(200, 30, 30),
            ..Tokens::from_visuals(&egui::Visuals::dark())
        }
        .store(&context);
        Self {
            context,
            time: 0.0,
            checked,
            enabled,
            rect: Rect::NOTHING,
        }
    }

    fn frame(&mut self, events: Vec<Event>) -> egui::FullOutput {
        self.time += FRAME_SECONDS;
        let (checked, enabled) = (self.checked, self.enabled);
        let mut shown = None;
        let mut output = self.context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(SCREEN[0], SCREEN[1]),
                )),
                time: Some(self.time),
                focused: true,
                events,
                ..Default::default()
            },
            |ui| {
                let response = show(ui, checked, enabled, LABEL);
                shown = Some((response.rect, response.clicked()));
            },
        );
        output.textures_delta.clear();
        let (rect, clicked) = shown.unwrap();
        self.rect = rect;
        if clicked {
            self.checked = !self.checked;
        }
        output
    }

    fn tokens(&self) -> Tokens {
        Tokens::get(&self.context).unwrap()
    }
}

fn rects(output: &egui::FullOutput) -> Vec<egui::epaint::RectShape> {
    output
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            egui::Shape::Rect(rect) => Some(rect.clone()),
            _ => None,
        })
        .collect()
}

fn check_line(output: &egui::FullOutput) -> Option<egui::epaint::PathShape> {
    output.shapes.iter().find_map(|shape| match &shape.shape {
        egui::Shape::Path(path) => Some(path.clone()),
        _ => None,
    })
}

fn node(output: &egui::FullOutput) -> egui::accesskit::Node {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .unwrap()
        .nodes
        .iter()
        .find(|(_, node)| node.label() == Some(LABEL))
        .map(|(_, node)| node.clone())
        .expect("checkbox node")
}

fn key(key: Key) -> Vec<Event> {
    [true, false]
        .map(|pressed| Event::Key {
            key,
            physical_key: Some(key),
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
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

#[test]
fn 해제는_input_테두리_14px_체크는_primary_상자와_12px_lucide_체크를_그린다() {
    let mut scene = Scene::new(false, true);
    let unchecked = scene.frame(Vec::new());
    let tokens = scene.tokens();
    assert!((scene.rect.width() - SIZE).abs() < TOLERANCE);
    assert!((scene.rect.height() - SIZE).abs() < TOLERANCE);
    let border = rects(&unchecked)
        .into_iter()
        .find(|rect| rect.rect == scene.rect)
        .unwrap();
    assert_eq!(border.stroke.color, tokens.input);
    assert!((border.stroke.width - BORDER_WIDTH).abs() < TOLERANCE);
    assert_eq!(
        border.corner_radius,
        egui::CornerRadius::same(RADIUS_XS as u8)
    );
    assert!(check_line(&unchecked).is_none());
    assert_eq!(
        node(&unchecked).toggled(),
        Some(egui::accesskit::Toggled::False)
    );

    let mut scene = Scene::new(true, true);
    let checked = scene.frame(Vec::new());
    let fill = rects(&checked)
        .into_iter()
        .find(|rect| rect.rect == scene.rect)
        .unwrap();
    assert_eq!(fill.fill, tokens.primary);
    let line = check_line(&checked).unwrap();
    assert!(matches!(
        line.stroke.color,
        egui::epaint::ColorMode::Solid(color) if color == tokens.primary_foreground
    ));
    let icon = Rect::from_points(&line.points);
    assert!(icon.width() <= ICON_SIZE && icon.height() <= ICON_SIZE);
    assert!(scene.rect.contains_rect(icon));
    assert_eq!(
        node(&checked).toggled(),
        Some(egui::accesskit::Toggled::True)
    );
}

#[test]
fn 클릭과_space로_토글되고_비활성은_50퍼센트로_흐리고_무시한다() {
    let mut scene = Scene::new(false, true);
    scene.frame(Vec::new());
    let center = scene.rect.center();
    scene.frame(click(center));
    assert!(scene.checked);
    scene.frame(key(Key::Tab));
    scene.frame(key(Key::Space));
    assert!(!scene.checked);

    let mut disabled = Scene::new(true, false);
    let output = disabled.frame(Vec::new());
    let tokens = disabled.tokens();
    let fill = rects(&output)
        .into_iter()
        .find(|rect| rect.rect == disabled.rect)
        .unwrap();
    assert_eq!(fill.fill, tokens.primary.gamma_multiply(DISABLED_OPACITY));
    assert!(node(&output).is_disabled());
    let center = disabled.rect.center();
    disabled.frame(click(center));
    assert!(disabled.checked);
}

#[test]
fn 포커스_링은_키보드_포커스에만_그린다() {
    let has_halo = |output: &egui::FullOutput, rect: Rect| {
        rects(output).iter().any(|shape| {
            shape.rect == rect && (shape.stroke.width - FOCUS_RING_WIDTH).abs() < TOLERANCE
        })
    };
    let mut pointer = Scene::new(false, true);
    pointer.frame(Vec::new());
    let center = pointer.rect.center();
    pointer.frame(click(center));
    let output = pointer.frame(Vec::new());
    assert!(!has_halo(&output, pointer.rect));
    let mut keyboard = Scene::new(false, true);
    keyboard.frame(Vec::new());
    keyboard.frame(key(Key::Tab));
    let output = keyboard.frame(Vec::new());
    assert!(has_halo(&output, keyboard.rect));
}
