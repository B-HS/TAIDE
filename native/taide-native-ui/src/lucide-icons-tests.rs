use std::collections::HashSet;

use egui::{Color32, Rect};

use super::{Lucide, paint, raster};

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
        .values()
        .flat_map(|deltas| deltas.iter())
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

const RESOURCE_DIRECTORIES: [&str; 8] = [
    "icons",
    "keybindings",
    "problems",
    "project-icons",
    "snippets",
    "status",
    "themes",
    "toasts",
];
const RASTER_SIDE: f32 = 32.0;
const MEASURED_ALPHA: u8 = 16;
const WHITE_CHANNEL: u8 = 250;

#[test]
fn native_resource의_svg는_모두_흰색_raster라_tint한_색이_원본_current_color처럼_그대로_칠해진다() {
    use resvg::{tiny_skia, usvg};
    let root =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../taide-native-app/resources");
    let mut failures = Vec::new();
    let mut measured = 0;
    for directory in RESOURCE_DIRECTORIES {
        let mut paths = std::fs::read_dir(root.join(directory))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|extension| extension == "svg"))
            .collect::<Vec<_>>();
        paths.sort();
        for path in paths {
            let tree =
                usvg::Tree::from_data(&std::fs::read(&path).unwrap(), &usvg::Options::default())
                    .unwrap();
            let mut pixmap =
                tiny_skia::Pixmap::new(RASTER_SIDE as u32, RASTER_SIDE as u32).unwrap();
            resvg::render(
                &tree,
                tiny_skia::Transform::from_scale(
                    RASTER_SIDE / tree.size().width(),
                    RASTER_SIDE / tree.size().height(),
                ),
                &mut pixmap.as_mut(),
            );
            let colored = pixmap
                .take_demultiplied()
                .as_chunks::<4>()
                .0
                .iter()
                .filter(|[red, green, blue, alpha]| {
                    *alpha >= MEASURED_ALPHA
                        && [red, green, blue]
                            .into_iter()
                            .any(|channel| *channel < WHITE_CHANNEL)
                })
                .count();
            if colored > 0 {
                failures.push(format!("{}: {colored} non-white pixels", path.display()));
            }
            measured += 1;
        }
    }
    assert!(measured > Lucide::ALL.len(), "{measured} svg files");
    assert!(failures.is_empty(), "{failures:#?}");
}

fn icon_uploads(output: &egui::FullOutput) -> usize {
    let side = ICON_SIDE as usize;
    output
        .textures_delta
        .set
        .values()
        .flat_map(|deltas| deltas.iter())
        .filter(|delta| matches!(&delta.image, egui::ImageData::Color(image) if image.size == [side, side]))
        .count()
}

#[test]
fn lucide_아이콘은_같은_배율에서_다시_그려도_texture를_새로_만들지_않는다() {
    let context = egui::Context::default();
    let rect = Rect::from_min_size(egui::Pos2::ZERO, egui::Vec2::splat(ICON_SIDE));
    let mut first = context.run_ui(egui::RawInput::default(), |ui| {
        paint(ui.painter(), rect, Lucide::Search, Color32::WHITE);
    });
    assert_eq!(icon_uploads(&first), 1);
    first.textures_delta.clear();
    let mut second = context.run_ui(egui::RawInput::default(), |ui| {
        paint(ui.painter(), rect, Lucide::Search, Color32::WHITE);
    });
    assert_eq!(icon_uploads(&second), 0);
    second.textures_delta.clear();
}

#[test]
fn 화면이_함께_쓰는_아이콘은_원본_lucide_react의_도형을_그대로_담는다() {
    for (icon, shapes) in [
        (Lucide::Check, &[r#"<path d="M20 6 9 17l-5-5"/>"#][..]),
        (Lucide::ChevronDown, &[r#"<path d="m6 9 6 6 6-6"/>"#]),
        (
            Lucide::ChevronsDownUp,
            &[
                r#"<path d="m7 20 5-5 5 5"/>"#,
                r#"<path d="m7 4 5 5 5-5"/>"#,
            ],
        ),
        (
            Lucide::CircleCheck,
            &[
                r#"<circle cx="12" cy="12" r="10"/>"#,
                r#"<path d="m9 12 2 2 4-4"/>"#,
            ],
        ),
        (
            Lucide::Columns2,
            &[
                r#"<rect width="18" height="18" x="3" y="3" rx="2"/>"#,
                r#"<path d="M12 3v18"/>"#,
            ],
        ),
        (Lucide::Minus, &[r#"<path d="M5 12h14"/>"#]),
        (
            Lucide::Plus,
            &[r#"<path d="M5 12h14"/>"#, r#"<path d="M12 5v14"/>"#],
        ),
        (
            Lucide::X,
            &[r#"<path d="M18 6 6 18"/>"#, r#"<path d="m6 6 12 12"/>"#],
        ),
    ] {
        let source = std::str::from_utf8(icon.source()).unwrap();
        assert!(
            source.contains(r#"stroke-width="2" stroke-linecap="round" stroke-linejoin="round""#),
            "{icon:?}"
        );
        let body = source.split_once('>').unwrap().1;
        assert_eq!(
            body.trim(),
            format!("{}</svg>", shapes.concat()),
            "{icon:?}"
        );
    }
}

const ONE_PIXEL_STROKE_SIDE: u32 = 12;
const X_ARM: f32 = 12.0 * std::f32::consts::SQRT_2 / 2.0;
const X_AREA: f32 = 2.0 * X_ARM + std::f32::consts::FRAC_PI_4 * 2.0 - 1.0;
const AREA_TOLERANCE: f32 = 0.06;

#[test]
fn 한_화소_굵기의_선도_원본_화면처럼_덮은_넓이만큼_칠한다() {
    let pixmap = raster(Lucide::X, ONE_PIXEL_STROKE_SIDE).unwrap();
    let covered = pixmap
        .pixels()
        .iter()
        .map(|pixel| f32::from(pixel.alpha()) / f32::from(u8::MAX))
        .sum::<f32>();
    assert!(
        (covered / X_AREA - 1.0).abs() <= AREA_TOLERANCE,
        "size-3 X covers {covered} pixels instead of {X_AREA}"
    );
}
