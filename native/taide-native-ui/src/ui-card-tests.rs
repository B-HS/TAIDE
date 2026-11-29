use egui::{Pos2, RawInput, Rect};

use super::*;

const SCREEN: [f32; 2] = [600.0, 400.0];
const CONTENT: [f32; 2] = [120.0, 40.0];
const TOLERANCE: f32 = 0.01;

#[test]
fn 카드는_card_채움_border_테두리_lg_반경과_주어진_여백으로_내용을_감싼다() {
    let context = egui::Context::default();
    let tokens = Tokens {
        card: Color32::from_rgb(30, 31, 32),
        border: Color32::from_rgb(60, 61, 62),
        ..Tokens::from_visuals(&egui::Visuals::dark())
    };
    tokens.store(&context);
    for padding in [
        Padding {
            vertical: 20.0,
            horizontal: 20.0,
        },
        Padding {
            vertical: 16.0,
            horizontal: 16.0,
        },
    ] {
        let mut shown = None;
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(SCREEN[0], SCREEN[1]),
                )),
                ..Default::default()
            },
            |ui| {
                let card = show(ui, padding, |ui| {
                    ui.allocate_exact_size(egui::vec2(CONTENT[0], CONTENT[1]), egui::Sense::hover())
                        .0
                });
                shown = Some((card.response.rect, card.inner));
            },
        );
        output.textures_delta.clear();
        let (card, content) = shown.unwrap();
        assert!(
            (content.left() - card.left() - padding.horizontal - BORDER_WIDTH).abs() < TOLERANCE
        );
        assert!((content.top() - card.top() - padding.vertical - BORDER_WIDTH).abs() < TOLERANCE);
        assert!(
            (card.right() - content.right() - padding.horizontal - BORDER_WIDTH).abs() < TOLERANCE
        );
        assert!(
            (card.bottom() - content.bottom() - padding.vertical - BORDER_WIDTH).abs() < TOLERANCE
        );
        let frame = output
            .shapes
            .iter()
            .flat_map(|shape| match &shape.shape {
                egui::Shape::Vec(shapes) => shapes.clone(),
                shape => vec![shape.clone()],
            })
            .find_map(|shape| match shape {
                egui::Shape::Rect(rect) if rect.fill == tokens.card => Some(rect),
                _ => None,
            })
            .expect("card frame");
        assert_eq!(frame.stroke.color, tokens.border);
        assert!((frame.stroke.width - BORDER_WIDTH).abs() < TOLERANCE);
        assert_eq!(
            frame.corner_radius,
            egui::CornerRadius::same(RADIUS_LG as u8)
        );
    }
}
