use std::collections::HashSet;

use egui::{Color32, Rect};

use super::{Lucide, paint};

const ICON_SIDE: f32 = 16.0;
const SCREEN_SIDE: f32 = 400.0;

fn rasters(scale: f32) -> Vec<Vec<Color32>> {
    let context = egui::Context::default();
    context.set_pixels_per_point(scale);
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::Vec2::splat(SCREEN_SIDE),
            )),
            ..Default::default()
        },
        |ui| {
            for icon in Lucide::ALL {
                paint(
                    ui.painter(),
                    Rect::from_min_size(egui::Pos2::ZERO, egui::Vec2::splat(ICON_SIDE)),
                    icon,
                    Color32::WHITE,
                );
            }
        },
    );
    let side = (ICON_SIDE * scale).ceil() as usize;
    let rasters = output
        .textures_delta
        .set
        .iter()
        .flat_map(|(_, deltas)| deltas.iter())
        .filter_map(|delta| match &delta.image {
            egui::ImageData::Color(image) if image.size == [side, side] => {
                Some(image.pixels.clone())
            }
            _ => None,
        })
        .collect();
    output.textures_delta.clear();
    rasters
}

#[test]
fn lucide_아이콘은_모두_배율별로_비지_않은_서로_다른_raster를_만든다() {
    for scale in [1.0, 2.0] {
        let rasters = rasters(scale);
        assert_eq!(rasters.len(), Lucide::ALL.len());
        for pixels in &rasters {
            assert!(pixels.iter().any(|pixel| pixel.a() > 0));
            assert!(pixels.iter().any(|pixel| pixel.a() == 0));
        }
        assert_eq!(
            rasters.iter().collect::<HashSet<_>>().len(),
            Lucide::ALL.len()
        );
    }
}

fn icon_uploads(output: &egui::FullOutput) -> usize {
    let side = ICON_SIDE as usize;
    output
        .textures_delta
        .set
        .iter()
        .flat_map(|(_, deltas)| deltas.iter())
        .filter(|delta| matches!(&delta.image, egui::ImageData::Color(image) if image.size == [side, side]))
        .count()
}

#[test]
fn lucide_아이콘은_같은_배율에서_다시_그려도_texture를_새로_만들지_않는다() {
    let context = egui::Context::default();
    let rect = Rect::from_min_size(egui::Pos2::ZERO, egui::Vec2::splat(ICON_SIDE));
    let mut first = context.run_ui(egui::RawInput::default(), |ui| {
        paint(ui.painter(), rect, Lucide::Scissors, Color32::WHITE);
    });
    assert_eq!(icon_uploads(&first), 1);
    first.textures_delta.clear();
    let mut second = context.run_ui(egui::RawInput::default(), |ui| {
        paint(ui.painter(), rect, Lucide::Scissors, Color32::WHITE);
    });
    assert_eq!(icon_uploads(&second), 0);
    second.textures_delta.clear();
}
