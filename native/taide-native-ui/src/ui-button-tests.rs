use egui::{Event, Key, Modifiers, Pos2, RawInput, Rect};

use super::*;
use crate::ui_tokens::{DISABLED_OPACITY, FOCUS_RING_WIDTH};

const SCREEN: [f32; 2] = [400.0, 200.0];
const FRAME_SECONDS: f64 = 1.0 / 60.0;
const LABEL: &str = "Go";
const TOLERANCE: f32 = 0.01;
const VARIANTS: [Variant; 4] = [
    Variant::Default,
    Variant::Destructive,
    Variant::Outline,
    Variant::Ghost,
];
const SIZES: [(Size, f32, Option<f32>); 4] = [
    (Size::Default, 36.0, Some(14.0)),
    (Size::Xs, 24.0, Some(12.0)),
    (Size::Sm, 32.0, Some(14.0)),
    (Size::IconXs, 24.0, None),
];

struct Scene {
    context: egui::Context,
    time: f64,
    tokens: Tokens,
    variant: Variant,
    size: Size,
    enabled: bool,
    color: Option<Color32>,
    rect: Rect,
    clicked: bool,
}

impl Scene {
    fn new(variant: Variant, size: Size, enabled: bool) -> Self {
        Self {
            context: egui::Context::default(),
            time: 0.0,
            tokens: Tokens {
                primary: Color32::from_rgb(10, 20, 200),
                primary_foreground: Color32::from_rgb(240, 240, 240),
                destructive: Color32::from_rgb(200, 20, 20),
                background: Color32::from_rgb(30, 30, 30),
                foreground: Color32::from_rgb(220, 220, 220),
                accent: Color32::from_rgb(60, 70, 80),
                accent_foreground: Color32::from_rgb(250, 250, 200),
                border: Color32::from_rgb(90, 90, 90),
                ring: Color32::from_rgb(20, 200, 30),
                ..Tokens::from_visuals(&egui::Visuals::dark())
            },
            variant,
            size,
            enabled,
            color: None,
            rect: Rect::NOTHING,
            clicked: false,
        }
    }

    fn frame(&mut self, events: Vec<Event>) -> egui::FullOutput {
        self.time += FRAME_SECONDS;
        let (variant, size, enabled, tokens, color) = (
            self.variant,
            self.size,
            self.enabled,
            self.tokens,
            self.color,
        );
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
                let spec = match size {
                    Size::IconXs => Spec {
                        label: None,
                        ..Spec::new(LABEL, variant, size)
                    },
                    _ => Spec::new(LABEL, variant, size),
                };
                let response = show(ui, spec.enabled(enabled).color(color), &tokens);
                shown = Some((response.rect, response.clicked()));
            },
        );
        output.textures_delta.clear();
        (self.rect, self.clicked) = shown.unwrap();
        output
    }
}

fn shapes(output: &egui::FullOutput) -> Vec<egui::Shape> {
    output
        .shapes
        .iter()
        .flat_map(|clipped| match &clipped.shape {
            egui::Shape::Vec(shapes) => shapes.clone(),
            shape => vec![shape.clone()],
        })
        .collect()
}

fn fill(output: &egui::FullOutput, rect: Rect) -> Option<Color32> {
    shapes(output).into_iter().find_map(|shape| match shape {
        egui::Shape::Rect(shape) if shape.rect == rect && shape.fill != Color32::TRANSPARENT => {
            Some(shape.fill)
        }
        _ => None,
    })
}

fn strokes(output: &egui::FullOutput, rect: Rect) -> Vec<egui::Stroke> {
    shapes(output)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Rect(shape)
                if shape.rect == rect && shape.stroke.color != Color32::TRANSPARENT =>
            {
                Some(shape.stroke)
            }
            _ => None,
        })
        .collect()
}

fn font_size(output: &egui::FullOutput) -> Option<f32> {
    shapes(output).into_iter().find_map(|shape| match shape {
        egui::Shape::Text(text) if text.galley.text() == LABEL => text
            .galley
            .job
            .sections
            .first()
            .map(|section| section.format.font_id.size),
        _ => None,
    })
}

fn text_color(output: &egui::FullOutput) -> Option<Color32> {
    shapes(output).into_iter().find_map(|shape| match shape {
        egui::Shape::Text(text) if text.galley.text() == LABEL => text
            .galley
            .job
            .sections
            .first()
            .map(|section| section.format.color),
        _ => None,
    })
}

fn pointer(at: Pos2, pressed: Option<bool>) -> Vec<Event> {
    let mut events = vec![Event::PointerMoved(at)];
    events.extend(pressed.map(|pressed| Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }));
    events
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

#[test]
fn 네_variant와_네_size는_원본_높이_글자크기_채움_테두리_반경으로_그린다() {
    for variant in VARIANTS {
        for (size, height, text) in SIZES {
            let mut scene = Scene::new(variant, size, true);
            let output = scene.frame(Vec::new());
            assert!(
                (scene.rect.height() - height).abs() < TOLERANCE,
                "{variant:?} {size:?} {:?}",
                scene.rect
            );
            if size == Size::IconXs {
                assert!((scene.rect.width() - height).abs() < TOLERANCE);
            }
            assert_eq!(font_size(&output), text, "{variant:?} {size:?}");
            let expected = match variant {
                Variant::Default => Some(scene.tokens.primary),
                Variant::Destructive => Some(scene.tokens.destructive),
                Variant::Outline => Some(scene.tokens.background),
                Variant::Ghost => None,
            };
            assert_eq!(fill(&output, scene.rect), expected, "{variant:?} {size:?}");
            let borders = strokes(&output, scene.rect);
            match variant {
                Variant::Outline => assert_eq!(
                    borders,
                    vec![egui::Stroke::new(BORDER_WIDTH, scene.tokens.border)]
                ),
                _ => assert!(borders.is_empty(), "{variant:?} {borders:?}"),
            }
            let radius = shapes(&output).into_iter().find_map(|shape| match shape {
                egui::Shape::Rect(shape) if shape.rect == scene.rect => Some(shape.corner_radius),
                _ => None,
            });
            assert_eq!(radius, Some(egui::CornerRadius::same(RADIUS_MD as u8)));
        }
    }
}

#[test]
fn hover는_primary_destructive를_90퍼센트로_outline_ghost를_accent로_바꾼다() {
    for variant in VARIANTS {
        let mut scene = Scene::new(variant, Size::Default, true);
        scene.frame(Vec::new());
        let center = scene.rect.center();
        scene.frame(pointer(center, None));
        let output = scene.frame(pointer(center, None));
        let expected = match variant {
            Variant::Default => scene.tokens.primary.gamma_multiply(HOVER_OPACITY),
            Variant::Destructive => scene.tokens.destructive.gamma_multiply(HOVER_OPACITY),
            Variant::Outline | Variant::Ghost => scene.tokens.accent,
        };
        assert_eq!(fill(&output, scene.rect), Some(expected), "{variant:?}");
    }
}

#[test]
fn outline_ghost_글자는_부모_색을_물려받고_hover에_accent_foreground가_되며_default는_무시한다() {
    let inherited = Color32::from_rgb(230, 60, 60);
    for variant in VARIANTS {
        let mut scene = Scene::new(variant, Size::Xs, true);
        scene.color = Some(inherited);
        let output = scene.frame(Vec::new());
        let expected = match variant {
            Variant::Default => scene.tokens.primary_foreground,
            Variant::Destructive => Color32::WHITE,
            Variant::Outline | Variant::Ghost => inherited,
        };
        assert_eq!(text_color(&output), Some(expected), "{variant:?}");
        let center = scene.rect.center();
        scene.frame(pointer(center, None));
        let hovered = scene.frame(pointer(center, None));
        if matches!(variant, Variant::Outline | Variant::Ghost) {
            assert_eq!(
                text_color(&hovered),
                Some(scene.tokens.accent_foreground),
                "{variant:?}"
            );
        }
    }
}

#[test]
fn 비활성은_50퍼센트로_흐리고_클릭을_무시한다() {
    let mut scene = Scene::new(Variant::Default, Size::Sm, false);
    let output = scene.frame(Vec::new());
    assert_eq!(
        fill(&output, scene.rect),
        Some(scene.tokens.primary.gamma_multiply(DISABLED_OPACITY))
    );
    let center = scene.rect.center();
    scene.frame(pointer(center, Some(true)));
    scene.frame(pointer(center, Some(false)));
    assert!(!scene.clicked);

    let mut enabled = Scene::new(Variant::Default, Size::Sm, true);
    enabled.frame(Vec::new());
    let center = enabled.rect.center();
    enabled.frame(pointer(center, Some(true)));
    enabled.frame(pointer(center, Some(false)));
    assert!(enabled.clicked);
}

#[test]
fn 포커스_링은_키보드_포커스에만_3px로_그리고_destructive는_20퍼센트_색이다() {
    let ring = |output: &egui::FullOutput, rect: Rect| {
        strokes(output, rect)
            .into_iter()
            .find(|stroke| (stroke.width - FOCUS_RING_WIDTH).abs() < TOLERANCE)
    };
    for variant in [Variant::Outline, Variant::Destructive] {
        let mut keyboard = Scene::new(variant, Size::Default, true);
        keyboard.frame(Vec::new());
        keyboard.frame(key(Key::Tab));
        let output = keyboard.frame(Vec::new());
        let expected = if variant == Variant::Destructive {
            keyboard
                .tokens
                .destructive
                .gamma_multiply(DESTRUCTIVE_RING_OPACITY)
        } else {
            keyboard.tokens.focus_halo()
        };
        assert_eq!(
            ring(&output, keyboard.rect).map(|stroke| stroke.color),
            Some(expected),
            "{variant:?}"
        );
        if variant == Variant::Outline {
            assert!(
                strokes(&output, keyboard.rect)
                    .contains(&egui::Stroke::new(BORDER_WIDTH, keyboard.tokens.ring))
            );
        }

        let mut pointer_focus = Scene::new(variant, Size::Default, true);
        pointer_focus.frame(Vec::new());
        let center = pointer_focus.rect.center();
        pointer_focus.frame(pointer(center, Some(true)));
        pointer_focus.frame(pointer(center, Some(false)));
        let output = pointer_focus.frame(Vec::new());
        assert!(ring(&output, pointer_focus.rect).is_none(), "{variant:?}");
    }
}
