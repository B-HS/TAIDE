use egui::{Color32, Event, Key, Modifiers, Pos2, RawInput, Sense};

use super::*;
use crate::ui_tokens::{DISABLED_OPACITY, FOCUS_RING_WIDTH};

const SCREEN: [f32; 2] = [400.0, 200.0];
const ORIGIN: Pos2 = egui::pos2(40.0, 40.0);
const FRAME_SECONDS: f64 = 1.0 / 60.0;
const SETTLED_SECONDS: f64 = 1.0;
const LABEL: &str = "Synthetic switch";
const TOLERANCE: f32 = 0.01;

struct Scene {
    context: egui::Context,
    time: f64,
    checked: bool,
    enabled: bool,
    clicks: usize,
}

impl Scene {
    fn new(checked: bool, enabled: bool) -> Self {
        let context = egui::Context::default();
        context.enable_accesskit();
        Tokens {
            primary: Color32::from_rgb(10, 20, 200),
            input: Color32::from_rgb(90, 90, 90),
            background: Color32::from_rgb(250, 250, 250),
            ring: Color32::from_rgb(200, 30, 30),
            ..Tokens::from_visuals(&egui::Visuals::dark())
        }
        .store(&context);
        Self {
            context,
            time: 0.0,
            checked,
            enabled,
            clicks: 0,
        }
    }

    fn rect() -> Rect {
        Rect::from_min_size(ORIGIN, egui::vec2(WIDTH, HEIGHT))
    }

    fn frame(&mut self, seconds: f64, events: Vec<Event>) -> egui::FullOutput {
        self.time += seconds;
        let (checked, enabled) = (self.checked, self.enabled);
        let mut clicked = false;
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
                let id = Id::new("synthetic-switch");
                let response = ui
                    .add_enabled_ui(enabled, |ui| ui.interact(Self::rect(), id, Sense::click()))
                    .inner;
                paint(
                    ui,
                    Self::rect(),
                    id,
                    checked,
                    enabled,
                    crate::ui_focus::is_visible(ui, &response),
                );
                describe(ui, &response, checked, LABEL);
                clicked = response.clicked();
            },
        );
        output.textures_delta.clear();
        if clicked {
            self.checked = !self.checked;
            self.clicks += 1;
        }
        output
    }

    fn settle(&mut self) -> egui::FullOutput {
        self.frame(SETTLED_SECONDS, Vec::new())
    }

    fn tokens(&self) -> Tokens {
        Tokens::get(&self.context).unwrap()
    }
}

fn track(output: &egui::FullOutput) -> egui::epaint::RectShape {
    output
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Rect(rect)
                if rect.rect == Scene::rect() && rect.fill != Color32::TRANSPARENT =>
            {
                Some(rect.clone())
            }
            _ => None,
        })
        .expect("switch track")
}

fn thumb(output: &egui::FullOutput) -> egui::epaint::CircleShape {
    output
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Circle(circle) => Some(*circle),
            _ => None,
        })
        .expect("switch thumb")
}

fn has_halo(output: &egui::FullOutput) -> bool {
    output.shapes.iter().any(|shape| {
        matches!(&shape.shape, egui::Shape::Rect(rect)
            if rect.rect == Scene::rect() && (rect.stroke.width - FOCUS_RING_WIDTH).abs() < TOLERANCE)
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
        .expect("switch node")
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

fn click() -> Vec<Event> {
    let center = Scene::rect().center();
    let mut events = vec![Event::PointerMoved(center)];
    events.extend([true, false].map(|pressed| Event::PointerButton {
        pos: center,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }));
    events
}

#[test]
fn 켜짐과_꺼짐은_원본_크기의_primary_input_트랙과_끝까지_이동한_background_thumb를_그린다() {
    for checked in [false, true] {
        let mut scene = Scene::new(checked, true);
        let output = scene.settle();
        let tokens = scene.tokens();
        let track = track(&output);
        assert!((track.rect.width() - WIDTH).abs() < TOLERANCE);
        assert!((track.rect.height() - HEIGHT).abs() < TOLERANCE);
        assert_eq!(
            track.fill,
            if checked {
                tokens.primary
            } else {
                tokens.input
            }
        );
        let thumb = thumb(&output);
        assert!((thumb.radius - THUMB / 2.0).abs() < TOLERANCE);
        assert_eq!(thumb.fill, tokens.background);
        let expected = if checked {
            Scene::rect().right() - BORDER_WIDTH - THUMB / 2.0
        } else {
            Scene::rect().left() + BORDER_WIDTH + THUMB / 2.0
        };
        assert!((thumb.center.x - expected).abs() < TOLERANCE, "{checked}");
        let node = node(&output);
        assert_eq!(node.role(), Role::Switch);
        assert_eq!(
            node.toggled(),
            Some(if checked {
                Toggled::True
            } else {
                Toggled::False
            })
        );
    }
}

#[test]
fn 비활성은_50퍼센트로_흐리고_클릭을_무시한다() {
    let mut scene = Scene::new(true, false);
    let output = scene.settle();
    let tokens = scene.tokens();
    assert_eq!(
        track(&output).fill,
        tokens.primary.gamma_multiply(DISABLED_OPACITY)
    );
    assert_eq!(
        thumb(&output).fill,
        tokens.background.gamma_multiply(DISABLED_OPACITY)
    );
    assert!(node(&output).is_disabled());
    scene.frame(FRAME_SECONDS, click());
    assert_eq!((scene.checked, scene.clicks), (true, 0));
}

#[test]
fn 클릭과_space로_토글되고_thumb은_150ms_동안_두_끝_사이를_지난다() {
    let mut scene = Scene::new(false, true);
    scene.settle();
    scene.frame(FRAME_SECONDS, click());
    assert!(scene.checked);
    let moving = scene.frame(FRAME_SECONDS, Vec::new());
    let left = Scene::rect().left() + BORDER_WIDTH + THUMB / 2.0;
    let right = Scene::rect().right() - BORDER_WIDTH - THUMB / 2.0;
    let x = thumb(&moving).center.x;
    assert!(left < x && x < right, "{x}");
    let settled = scene.frame(f64::from(TRANSITION_SECONDS), Vec::new());
    assert!((thumb(&settled).center.x - right).abs() < TOLERANCE);
    assert!(!has_halo(&settled));
    scene.frame(FRAME_SECONDS, key(Key::Tab));
    scene.frame(FRAME_SECONDS, key(Key::Space));
    assert_eq!((scene.checked, scene.clicks), (false, 2));
}

#[test]
fn 포커스_링은_키보드_포커스에만_3px로_그린다() {
    let mut pointer = Scene::new(false, true);
    pointer.settle();
    pointer.frame(FRAME_SECONDS, click());
    assert!(!has_halo(&pointer.frame(FRAME_SECONDS, Vec::new())));
    let mut keyboard = Scene::new(false, true);
    keyboard.settle();
    keyboard.frame(FRAME_SECONDS, key(Key::Tab));
    assert!(has_halo(&keyboard.frame(FRAME_SECONDS, Vec::new())));
}
