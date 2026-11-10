use egui::{Color32, Pos2, RawInput};

use super::*;

const SCREEN: [f32; 2] = [400.0, 100.0];
const WIDTH: f32 = 200.0;
const HEIGHT: f32 = 4.0;
const TOLERANCE: f32 = 0.01;

fn frame(context: &egui::Context, value: f32) -> egui::FullOutput {
    let mut output = context.run_ui(
        RawInput {
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                egui::vec2(SCREEN[0], SCREEN[1]),
            )),
            ..Default::default()
        },
        |ui| {
            ui.allocate_ui(egui::vec2(WIDTH, HEIGHT), |ui| {
                ui.set_width(WIDTH);
                show(ui, value, HEIGHT);
            });
        },
    );
    output.textures_delta.clear();
    output
}

fn bars(output: &egui::FullOutput) -> Vec<(Rect, Color32)> {
    output
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            egui::Shape::Rect(rect) if (rect.rect.height() - HEIGHT).abs() < TOLERANCE => {
                Some((rect.rect, rect.fill))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn 값의_비율만큼_primary_표시줄을_primary_20퍼센트_트랙위에_그리고_수치를_노출한다() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let primary = Color32::from_rgb(20, 120, 220);
    Tokens {
        primary,
        ..Tokens::from_visuals(&egui::Visuals::dark())
    }
    .store(&context);
    for (value, ratio) in [
        (0.0, 0.0),
        (37.0, 0.37),
        (100.0, 1.0),
        (140.0, 1.0),
        (f32::NAN, 0.0),
    ] {
        let output = frame(&context, value);
        let bars = bars(&output);
        assert_eq!(bars.len(), 2, "{value}");
        let (track, track_fill) = bars[0];
        let (indicator, indicator_fill) = bars[1];
        assert!((track.width() - WIDTH).abs() < TOLERANCE, "{value}");
        assert_eq!(track_fill, primary.gamma_multiply(TRACK_OPACITY));
        assert_eq!(indicator_fill, primary);
        assert_eq!(indicator.min, track.min);
        assert!(
            (indicator.width() - WIDTH * ratio).abs() < TOLERANCE,
            "{value}"
        );
        let node = output
            .platform_output
            .accesskit_update
            .as_ref()
            .unwrap()
            .nodes
            .iter()
            .find(|(_, node)| node.role() == egui::accesskit::Role::ProgressIndicator)
            .map(|(_, node)| node.clone())
            .expect("progress node");
        assert_eq!(
            node.numeric_value(),
            Some(f64::from(ratio * MAX)),
            "{value}"
        );
        assert_eq!(node.min_numeric_value(), Some(0.0));
        assert_eq!(node.max_numeric_value(), Some(f64::from(MAX)));
    }
}

#[test]
fn 창이_바꿔_넣은_토큰으로_그리고_되돌리면_공유_토큰으로_그린다() {
    let context = egui::Context::default();
    let base = Tokens::from_visuals(&egui::Visuals::dark());
    let main = Tokens {
        primary: Color32::from_rgb(20, 120, 220),
        ..base
    };
    let window = Tokens {
        primary: Color32::from_rgb(220, 120, 20),
        ..base
    };
    main.store(&context);
    let restored = window.swap(&context);
    assert_eq!(bars(&frame(&context, MAX))[1].1, window.primary);
    restored.swap(&context);
    assert_eq!(bars(&frame(&context, MAX))[1].1, main.primary);
}
