use egui::{Color32, Context, Event, Modifiers, PointerButton, RawInput, Rect, pos2, vec2};
use taide_model::locale::ResolvedLocale;
use taide_native_ui::conflict_banner::{
    self, BannerAction, BannerAppearance, BannerOutput, BannerVariant,
};
use taide_native_ui::ui_button::Size;
use taide_native_ui::ui_tokens::Tokens;

const WIDTH: f32 = 800.0;
const HEIGHT: f32 = 200.0;
const FONT_SIZE: f32 = 12.0;
const TOLERANCE: f32 = 0.01;

fn frame(context: &Context, variant: BannerVariant, events: Vec<Event>) -> BannerOutput {
    render(context, variant, events).0
}

fn render(
    context: &Context,
    variant: BannerVariant,
    events: Vec<Event>,
) -> (BannerOutput, egui::FullOutput) {
    let locale = ResolvedLocale {
        id: "en".into(),
        name: "English".into(),
        messages: [
            ("editor.changedOnDisk", "Changed on disk"),
            ("editor.mirrorRestored", "Draft restored"),
            (
                "editor.mirrorRestoredConflict",
                "Restored draft conflicts with disk",
            ),
            ("editor.keepMine", "Keep mine"),
            ("editor.viewDiskContent", "View disk content"),
            ("common.close", "Close"),
        ]
        .into_iter()
        .map(|(key, value)| (key.into(), value.into()))
        .collect(),
        warnings: Vec::new(),
    };
    let appearance = BannerAppearance {
        error: Color32::RED,
        warning: Color32::YELLOW,
    };
    let mut result = None;
    let mut output = context.run_ui(
        RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(WIDTH, HEIGHT))),
            events,
            ..Default::default()
        },
        |ui| result = Some(conflict_banner::show(ui, &locale, &appearance, variant)),
    );
    assert!(!output.shapes.is_empty());
    output.textures_delta.clear();
    (result.unwrap(), output)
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

#[test]
fn 선택지는_원본_xs_버튼이고_디스크_보기는_outline_나머지는_ghost이며_글자는_배너_색을_물려받는다()
{
    for variant in [BannerVariant::MirrorRestored, BannerVariant::ChangedOnDisk] {
        let context = Context::default();
        let (output, full) = render(&context, variant, Vec::new());
        let tokens = Tokens::resolve(&context);
        let shapes = shapes(&full);
        let banner = if variant == BannerVariant::MirrorRestored {
            Color32::YELLOW
        } else {
            Color32::RED
        };
        for (action, rect) in &output.actions {
            assert!(
                (rect.height() - Size::Xs.height()).abs() < TOLERANCE,
                "{action:?} {rect:?}"
            );
            let fill = shapes.iter().find_map(|shape| match shape {
                egui::Shape::Rect(shape)
                    if shape.rect == *rect && shape.fill != Color32::TRANSPARENT =>
                {
                    Some(shape.fill)
                }
                _ => None,
            });
            let border = shapes.iter().any(|shape| {
                matches!(shape, egui::Shape::Rect(shape)
                    if shape.rect == *rect && shape.stroke.color == tokens.border)
            });
            match action {
                BannerAction::ViewDisk => {
                    assert_eq!(fill, Some(tokens.background));
                    assert!(border, "{action:?}");
                }
                BannerAction::KeepMine | BannerAction::Dismiss => {
                    assert_eq!(fill, None, "{action:?}");
                    assert!(!border, "{action:?}");
                }
            }
        }
        let labels = if variant == BannerVariant::MirrorRestored {
            vec!["Close"]
        } else {
            vec!["Keep mine", "View disk content"]
        };
        for label in labels {
            let text = shapes
                .iter()
                .find_map(|shape| match shape {
                    egui::Shape::Text(text) if text.galley.text() == label => {
                        Some(text.galley.job.sections[0].format.clone())
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("{label}"));
            assert_eq!(text.color, banner, "{label}");
            assert_eq!(text.font_id.size, FONT_SIZE, "{label}");
        }
    }
}

#[test]
fn 원본_세_배너는_정확한_선택지만_제공하고_실제_클릭을_반환한다() {
    for variant in [
        BannerVariant::MirrorRestored,
        BannerVariant::ChangedOnDisk,
        BannerVariant::MirrorRestoredConflict,
    ] {
        let context = Context::default();
        let output = frame(&context, variant, Vec::new());
        let expected = if variant == BannerVariant::MirrorRestored {
            vec![BannerAction::Dismiss]
        } else {
            vec![BannerAction::KeepMine, BannerAction::ViewDisk]
        };
        assert_eq!(
            output
                .actions
                .iter()
                .map(|(action, _)| *action)
                .collect::<Vec<_>>(),
            expected
        );
        assert!(output.action.is_none());
        for (action, rect) in output.actions {
            assert!(output.rect.contains_rect(rect));
            let position = rect.center();
            frame(
                &context,
                variant,
                vec![
                    Event::PointerMoved(position),
                    Event::PointerButton {
                        pos: position,
                        button: PointerButton::Primary,
                        pressed: true,
                        modifiers: Modifiers::default(),
                    },
                ],
            );
            let clicked = frame(
                &context,
                variant,
                vec![Event::PointerButton {
                    pos: position,
                    button: PointerButton::Primary,
                    pressed: false,
                    modifiers: Modifiers::default(),
                }],
            );
            assert_eq!(clicked.action, Some(action));
        }
    }
}
