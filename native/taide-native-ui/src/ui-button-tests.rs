use egui::{Event, Key, Modifiers, Pos2, RawInput, Rect};

use super::*;
use crate::lucide_icons::Lucide;
use crate::ui_tokens::{DISABLED_OPACITY, FOCUS_RING_WIDTH};

const SCREEN: [f32; 2] = [400.0, 200.0];
const FRAME_SECONDS: f64 = 1.0 / 60.0;
const LABEL: &str = "Go";
const NAME: &str = "Go to page";
const FIXED_ID: &str = "ui-button-tests-fixed";
const ICON_SIZE_3_5: f32 = 14.0;
const TOLERANCE: f32 = 0.01;
const VARIANTS: [Variant; 4] = [
    Variant::Default,
    Variant::Destructive,
    Variant::Outline,
    Variant::Ghost,
];
const SIZES: [(Size, f32, Option<f32>); 5] = [
    (Size::Default, 36.0, Some(14.0)),
    (Size::Xs, 24.0, Some(12.0)),
    (Size::Sm, 32.0, Some(14.0)),
    (Size::IconXs, 24.0, None),
    (Size::Plain, 22.0, Some(12.0)),
];

struct Scene {
    context: egui::Context,
    time: f64,
    tokens: Tokens,
    variant: Variant,
    size: Size,
    enabled: bool,
    color: Option<Color32>,
    fixed: Option<Id>,
    icon: Option<(Lucide, f32)>,
    rect: Rect,
    id: Id,
    clicked: bool,
}

impl Scene {
    fn fixed(variant: Variant, size: Size, enabled: bool) -> Self {
        Self {
            fixed: Some(Id::new(FIXED_ID)),
            ..Self::new(variant, size, enabled)
        }
    }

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
            fixed: None,
            icon: None,
            rect: Rect::NOTHING,
            id: Id::NULL,
            clicked: false,
        }
    }

    fn frame(&mut self, events: Vec<Event>) -> egui::FullOutput {
        self.time += FRAME_SECONDS;
        let (variant, size, enabled, tokens, color, fixed, icon) = (
            self.variant,
            self.size,
            self.enabled,
            self.tokens,
            self.color,
            self.fixed,
            self.icon,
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
                let image = icon.and_then(|(icon, side)| {
                    crate::lucide_icons::image(ui.ctx(), icon, side, Color32::WHITE)
                        .map(|image| (image, side))
                });
                let spec = match image {
                    Some((image, side)) => spec.icon(Some(image), Some(side)),
                    None => spec,
                }
                .enabled(enabled)
                .color(color);
                let response = match fixed {
                    Some(id) => show_with_id(ui, id, NAME, spec, &tokens),
                    None => show(ui, spec, &tokens),
                };
                shown = Some((response.rect, response.id, response.clicked()));
            },
        );
        output.textures_delta.clear();
        (self.rect, self.id, self.clicked) = shown.unwrap();
        output
    }
}

fn icon(output: &egui::FullOutput) -> Option<(Rect, Color32)> {
    shapes(output).into_iter().find_map(|shape| match shape {
        egui::Shape::Rect(shape)
            if shape
                .brush
                .as_ref()
                .is_some_and(|brush| brush.fill_texture_id != egui::TextureId::default()) =>
        {
            Some((shape.rect, shape.fill))
        }
        _ => None,
    })
}

fn accessible_label(output: &egui::FullOutput, id: Id) -> Option<String> {
    output
        .platform_output
        .accesskit_update
        .as_ref()?
        .nodes
        .iter()
        .find(|(node, _)| *node == id.accesskit_id())
        .and_then(|(_, node)| node.label().map(str::to_owned))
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
fn 네_variant와_모든_size는_원본_높이_글자크기_채움_테두리_반경으로_그린다() {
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
            let expected = if size == Size::Plain {
                RADIUS_SM
            } else {
                RADIUS_MD
            };
            assert_eq!(radius, Some(egui::CornerRadius::same(expected as u8)));
        }
    }
}

#[test]
fn plain_size는_원본_생_button처럼_px_2이고_padding으로_px_1_5를_줄_수_있다() {
    for (padding, inset) in [(None, 8.0), (Some(6.0), 6.0)] {
        let context = egui::Context::default();
        let tokens = Tokens::from_visuals(&egui::Visuals::dark());
        let mut rects = Vec::new();
        let mut output = context.run_ui(RawInput::default(), |ui| {
            let spec = || {
                let spec = Spec::new(LABEL, Variant::Ghost, Size::Plain);
                match padding {
                    Some(padding) => spec.padding(padding),
                    None => spec,
                }
            };
            rects = vec![
                show(ui, spec(), &tokens).rect,
                show_with_id(ui, Id::new(FIXED_ID), NAME, spec(), &tokens).rect,
            ];
        });
        output.textures_delta.clear();
        let text = shapes(&output)
            .into_iter()
            .find_map(|shape| match shape {
                egui::Shape::Text(text) if text.galley.text() == LABEL => Some(text.galley.size()),
                _ => None,
            })
            .unwrap();
        for rect in rects {
            assert!(
                (rect.width() - text.x - inset * SIDES).abs() < TOLERANCE,
                "{padding:?} {rect:?} {text:?}"
            );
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

#[test]
fn 고정_id_버튼은_show와_같은_높이_채움_테두리_글자로_그리고_그_id로_응답한다() {
    for variant in VARIANTS {
        for (size, height, text) in SIZES {
            let mut shown = Scene::new(variant, size, true);
            let expected = shown.frame(Vec::new());
            let mut fixed = Scene::fixed(variant, size, true);
            let output = fixed.frame(Vec::new());
            assert_eq!(fixed.id, Id::new(FIXED_ID));
            assert!(
                (fixed.rect.height() - height).abs() < TOLERANCE,
                "{variant:?} {size:?}"
            );
            assert!(
                (fixed.rect.width() - shown.rect.width()).abs() < TOLERANCE,
                "{variant:?} {size:?} {:?} {:?}",
                fixed.rect,
                shown.rect
            );
            assert_eq!(font_size(&output), text, "{variant:?} {size:?}");
            assert_eq!(text_color(&output), text_color(&expected));
            assert_eq!(
                fill(&output, fixed.rect),
                fill(&expected, shown.rect),
                "{variant:?} {size:?}"
            );
            assert_eq!(
                strokes(&output, fixed.rect),
                strokes(&expected, shown.rect),
                "{variant:?} {size:?}"
            );
        }
    }
}

#[test]
fn 고정_id_버튼은_hover_비활성_클릭과_키보드_포커스_링을_show와_같이_처리한다() {
    let mut ghost = Scene::fixed(Variant::Ghost, Size::IconXs, true);
    ghost.frame(Vec::new());
    let center = ghost.rect.center();
    ghost.frame(pointer(center, None));
    let hovered = ghost.frame(pointer(center, None));
    assert_eq!(fill(&hovered, ghost.rect), Some(ghost.tokens.accent));
    ghost.frame(pointer(center, Some(true)));
    ghost.frame(pointer(center, Some(false)));
    assert!(ghost.clicked);

    let mut disabled = Scene::fixed(Variant::Default, Size::Sm, false);
    let output = disabled.frame(Vec::new());
    assert_eq!(
        fill(&output, disabled.rect),
        Some(disabled.tokens.primary.gamma_multiply(DISABLED_OPACITY))
    );
    let center = disabled.rect.center();
    disabled.frame(pointer(center, Some(true)));
    disabled.frame(pointer(center, Some(false)));
    assert!(!disabled.clicked);

    let mut keyboard = Scene::fixed(Variant::Outline, Size::Sm, true);
    keyboard.frame(Vec::new());
    keyboard.frame(key(Key::Tab));
    let output = keyboard.frame(Vec::new());
    let strokes = strokes(&output, keyboard.rect);
    assert!(strokes.contains(&egui::Stroke::new(BORDER_WIDTH, keyboard.tokens.ring)));
    assert!(strokes.contains(&egui::Stroke::new(
        FOCUS_RING_WIDTH,
        keyboard.tokens.focus_halo()
    )));
}

#[test]
fn 고정_id_icon_xs는_size_3_5_아이콘을_가운데에_부모_색으로_그리고_이름을_접근성_label로_쓴다() {
    let inherited = Color32::from_rgb(200, 210, 220);
    let mut scene = Scene::fixed(Variant::Ghost, Size::IconXs, true);
    scene.icon = Some((Lucide::ChevronLeft, ICON_SIZE_3_5));
    scene.color = Some(inherited);
    scene.context.enable_accesskit();
    scene.frame(Vec::new());
    let output = scene.frame(Vec::new());
    let (rect, tint) = icon(&output).unwrap();
    assert_eq!(rect.size(), Vec2::splat(ICON_SIZE_3_5));
    assert!((rect.center() - scene.rect.center()).length() < TOLERANCE);
    assert_eq!(tint, inherited);
    assert_eq!(accessible_label(&output, scene.id).as_deref(), Some(NAME));
}

#[test]
fn paint_frame은_트리거_rect에_outline_채움_테두리와_hover_accent와_키보드_링을_그리고_글자색을_돌려준다()
 {
    let context = egui::Context::default();
    let tokens = Scene::new(Variant::Outline, Size::Sm, true).tokens;
    let inherited = Color32::from_rgb(1, 2, 3);
    let mut time = 0.0;
    let mut frame = |events: Vec<Event>| {
        time += FRAME_SECONDS;
        let mut shown = None;
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(SCREEN[0], SCREEN[1]),
                )),
                time: Some(time),
                focused: true,
                events,
                ..Default::default()
            },
            |ui| {
                let (rect, _) = ui.allocate_exact_size(
                    egui::vec2(SCREEN[0], Size::Sm.height()),
                    egui::Sense::hover(),
                );
                let response = ui.interact(rect, Id::new(FIXED_ID), egui::Sense::click());
                let color = paint_frame(ui, &response, Variant::Outline, Some(inherited), &tokens);
                shown = Some((rect, color));
            },
        );
        output.textures_delta.clear();
        let (rect, color) = shown.unwrap();
        (output, rect, color)
    };
    let (output, rect, color) = frame(Vec::new());
    assert_eq!(color, inherited);
    assert_eq!(fill(&output, rect), Some(tokens.background));
    assert_eq!(
        strokes(&output, rect),
        vec![egui::Stroke::new(BORDER_WIDTH, tokens.border)]
    );
    frame(pointer(rect.center(), None));
    let (output, _, color) = frame(pointer(rect.center(), None));
    assert_eq!(color, tokens.accent_foreground);
    assert_eq!(fill(&output, rect), Some(tokens.accent));
    frame(key(Key::Tab));
    let (output, ..) = frame(Vec::new());
    assert!(
        strokes(&output, rect).contains(&egui::Stroke::new(FOCUS_RING_WIDTH, tokens.focus_halo()))
    );
}

fn parent_layouts() -> [(&'static str, egui::Layout); 3] {
    [
        ("top_down(Min)", egui::Layout::top_down(egui::Align::Min)),
        (
            "left_to_right(Min) wrapped",
            egui::Layout::left_to_right(egui::Align::Min).with_main_wrap(true),
        ),
        (
            "top_down(Min) cross_justify",
            egui::Layout::top_down(egui::Align::Min).with_cross_justify(true),
        ),
    ]
}
const PIXELS_PER_POINT: [f32; 2] = [1.0, 2.0];

#[test]
fn show와_고정_id_버튼은_부모_layout과_배율과_무관하게_원본_items_center_justify_center처럼_아이콘과_글자를_상자_가운데에_둔다()
 {
    let mut failures = Vec::new();
    for (layout_name, layout) in parent_layouts() {
        for scale in PIXELS_PER_POINT {
            for variant in VARIANTS {
                for (size, ..) in SIZES {
                    for fixed in [false, true] {
                        let context = egui::Context::default();
                        context.enable_accesskit();
                        context.set_pixels_per_point(scale);
                        let tokens = Scene::new(variant, size, true).tokens;
                        let mut output = None;
                        for _ in 0..2 {
                            if let Some(previous) = output.as_mut() {
                                let previous: &mut egui::FullOutput = previous;
                                previous.textures_delta.clear();
                            }
                            output = Some(context.run_ui(
                                RawInput {
                                    screen_rect: Some(Rect::from_min_size(
                                        Pos2::ZERO,
                                        egui::vec2(SCREEN[0], SCREEN[1]),
                                    )),
                                    ..Default::default()
                                },
                                |ui| {
                                    ui.with_layout(layout, |ui| {
                                        let image = crate::lucide_icons::image(
                                            ui.ctx(),
                                            Lucide::ChevronLeft,
                                            size.icon(),
                                            Color32::WHITE,
                                        );
                                        let label = match size {
                                            Size::IconXs => None,
                                            _ => Some(LABEL),
                                        };
                                        let spec = Spec {
                                            label,
                                            ..Spec::new(LABEL, variant, size)
                                        }
                                        .icon(image, None);
                                        if fixed {
                                            show_with_id(
                                                ui,
                                                Id::new(FIXED_ID),
                                                NAME,
                                                spec,
                                                &tokens,
                                            );
                                        } else {
                                            show(ui, spec, &tokens);
                                        }
                                    });
                                },
                            ));
                        }
                        let mut output = output.unwrap();
                        output.textures_delta.clear();
                        let screen =
                            Rect::from_min_size(Pos2::ZERO, egui::vec2(SCREEN[0], SCREEN[1]));
                        let buttons = crate::button_audit::buttons(&output, screen);
                        let case =
                            format!("{layout_name} ppp {scale} {variant:?} {size:?} fixed {fixed}");
                        if buttons.len() != 1
                            || buttons[0].of_kind(crate::button_audit::Kind::Icon).count() != 1
                        {
                            failures.push(format!("{case}: {buttons:?}"));
                            continue;
                        }
                        failures.extend(
                            crate::button_audit::findings(&buttons, |_| true)
                                .into_iter()
                                .map(|finding| format!("{case}: {finding}")),
                        );
                    }
                }
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 아이콘과_글자_버튼은_show와_고정_id_모두_has_svg_padding과_gap에_아이콘_크기를_그대로_둔다() {
    for mut labeled in [
        Scene::new(Variant::Outline, Size::Sm, true),
        Scene::fixed(Variant::Outline, Size::Sm, true),
    ] {
        labeled.icon = Some((Lucide::ChevronLeft, ICON));
        let output = labeled.frame(Vec::new());
        let (icon_rect, _) = icon(&output).unwrap();
        assert_eq!(icon_rect.size(), Vec2::splat(ICON));
        let padding = PADDING_SM[1] + BORDER_WIDTH;
        assert!(
            (icon_rect.left() - labeled.rect.left() - padding).abs() < TOLERANCE,
            "{icon_rect:?} {:?}",
            labeled.rect
        );
        let text = shapes(&output)
            .into_iter()
            .find_map(|shape| match shape {
                egui::Shape::Text(text) if text.galley.text() == LABEL => {
                    Some(text.galley.rect.translate(text.pos.to_vec2()))
                }
                _ => None,
            })
            .unwrap();
        assert!((text.left() - icon_rect.right() - GAP_SM).abs() < TOLERANCE);
        assert!((labeled.rect.right() - text.right() - padding).abs() < TOLERANCE);
    }
}

#[test]
fn 비활성_버튼은_원본_opacity_50처럼_버튼_한_장을_뒤_배경과_반씩_섞은_색으로_글자와_테두리를_그린다()
 {
    for fixed in [false, true] {
        for variant in VARIANTS {
            let mut scene = if fixed {
                Scene::fixed(variant, Size::Sm, false)
            } else {
                Scene::new(variant, Size::Sm, false)
            };
            let backdrop = scene.tokens.background;
            let output = scene.frame(Vec::new());
            let half = |color: Color32| {
                let [r, g, b, _] = color.to_array();
                let [br, bg, bb, _] = backdrop.to_array();
                [(r, br), (g, bg), (b, bb)]
                    .map(|(top, under)| (f32::from(top) + f32::from(under)) / 2.0)
            };
            let is_half = |painted: Color32, original: Color32| {
                let shown = backdrop.blend(painted).to_array();
                half(original)
                    .into_iter()
                    .zip(shown)
                    .all(|(wanted, shown)| (wanted - f32::from(shown)).abs() <= 1.5)
            };
            let text = match variant {
                Variant::Default => scene.tokens.primary_foreground,
                Variant::Destructive => Color32::WHITE,
                Variant::Outline | Variant::Ghost => scene.tokens.foreground,
            };
            let painted = text_color(&output).unwrap();
            assert!(is_half(painted, text), "{variant:?} {fixed} {painted:?}");
            if variant != Variant::Ghost {
                assert!(painted.is_opaque(), "{variant:?} {fixed} {painted:?}");
            }
            if variant == Variant::Outline {
                let border = strokes(&output, scene.rect)[0].color;
                assert!(is_half(border, scene.tokens.border), "{border:?}");
            }
        }
    }
}

#[test]
fn 버튼_글은_show와_고정_id_모두_원본_줄_상자의_세로_가운데에_그린다() {
    for scale in PIXELS_PER_POINT {
        for (size, _, text) in SIZES {
            if text.is_none() {
                continue;
            }
            for mut scene in [
                Scene::new(Variant::Outline, size, true),
                Scene::fixed(Variant::Outline, size, true),
            ] {
                scene.context.set_pixels_per_point(scale);
                scene.frame(Vec::new());
                let output = scene.frame(Vec::new());
                let painted = crate::line_text::tests::painted(&output, LABEL);
                assert!(
                    (painted.center().y - scene.rect.center().y).abs()
                        <= crate::line_text::tests::HALF_PIXEL / scale,
                    "{size:?} at {scale}: {painted:?} in {:?}",
                    scene.rect
                );
                let findings = crate::button_audit::line_box_findings(&output, scene.rect);
                assert!(findings.is_empty(), "{findings:#?}");
            }
        }
    }
}

#[test]
fn 모달이_덮은_화면에서_활성_버튼은_그대로이고_스스로_비활성인_버튼과_위젯은_50퍼센트로_흐린_채다()
{
    const CHECKED: &str = "Synthetic checkbox";
    let paint = |is_covered: bool, enabled: bool, fixed: bool, variant: Variant| {
        let context = egui::Context::default();
        let tokens = Tokens::from_visuals(&egui::Visuals::dark());
        let mut responses = Vec::new();
        let mut draw = |time: f64| {
            let mut output = context.run_ui(
                egui::RawInput {
                    time: Some(time),
                    ..Default::default()
                },
                |ui| {
                    if is_covered {
                        crate::modal::cover(ui);
                    }
                    let spec = Spec::new(LABEL, variant, Size::Sm).enabled(enabled);
                    responses.push(if fixed {
                        show_with_id(ui, Id::new("covered"), LABEL, spec, &tokens)
                    } else {
                        show(ui, spec, &tokens)
                    });
                    ui.scope(|ui| {
                        ui.visuals_mut().override_text_color = Some(Color32::WHITE);
                        crate::ui_tokens::add_disabled(ui, egui::Label::new(CHECKED));
                    });
                },
            );
            output.textures_delta.clear();
            output
        };
        draw(0.0);
        let output = draw(1.0);
        let checkbox = output
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) if text.galley.text() == CHECKED => {
                    Some(text.fallback_color)
                }
                _ => None,
            })
            .unwrap();
        (
            text_color(&output).unwrap(),
            checkbox,
            responses.last().unwrap().enabled(),
        )
    };
    for variant in VARIANTS {
        for fixed in [false, true] {
            for enabled in [true, false] {
                let (open_text, open_widget, is_open_enabled) =
                    paint(false, enabled, fixed, variant);
                let (covered_text, covered_widget, is_covered_enabled) =
                    paint(true, enabled, fixed, variant);
                let case = format!("{variant:?} fixed {fixed} enabled {enabled}");
                assert_eq!(open_text, covered_text, "{case}");
                assert_eq!(open_widget, covered_widget, "{case}");
                assert_eq!(is_open_enabled, enabled, "{case}");
                assert!(!is_covered_enabled, "{case}: a covered button takes input");
            }
        }
    }
}
