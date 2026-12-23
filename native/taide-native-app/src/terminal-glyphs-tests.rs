use std::collections::BTreeMap;

use serde::Deserialize;

use super::*;

const FONT_SIZE: f32 = 13.0;
const FIXTURE: &str = include_str!("../tests/fixtures/terminal-glyphs.json");
const FULL: u8 = u8::MAX;
const SAMPLING_STEP: u8 = 32;
const SMALLEST_WIDTH: u32 = 5;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Reference {
    blocks: BTreeMap<char, Vec<[u8; 4]>>,
    patterns: BTreeMap<char, Vec<Vec<u8>>>,
    boxes: Vec<ReferenceCell>,
    powerline: BTreeMap<char, ReferenceVector>,
}

#[derive(Deserialize)]
struct ReferenceCell {
    width: u32,
    height: u32,
    ratio: f32,
    glyphs: BTreeMap<char, Vec<(u16, String)>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReferenceVector {
    path: String,
    is_stroke: bool,
    left: f32,
    right: f32,
}

fn reference() -> Reference {
    serde_json::from_str(FIXTURE).unwrap()
}

fn metrics(width: u32, height: u32, ratio: f32) -> Metrics {
    Metrics::new(
        Vec2::new(width as f32, height as f32) / ratio,
        ratio,
        FONT_SIZE,
    )
}

fn alpha(mask: &Mask, x: u32, y: u32) -> u8 {
    mask.alpha[((y + mask.margin) * mask.width + x + mask.margin) as usize]
}

fn original_box(cell: &ReferenceCell, metrics: Metrics, paths: &[(u16, String)]) -> Mask {
    let size = metrics.size();
    let placed = |value: f32, length: f32| {
        if value == 0.0 {
            return 0.0;
        }
        metrics.snap(value * length).clamp(0.0, length)
    };
    let mut merged = vec![0; (metrics.width * metrics.height) as usize];
    for (weight, path) in paths {
        let mut builder = PathBuilder::new();
        for instruction in path.split(' ') {
            let points = instruction[1..]
                .split(',')
                .map(|value| value.parse::<f32>().unwrap())
                .collect::<Vec<_>>();
            let points = points
                .as_chunks::<2>()
                .0
                .iter()
                .map(|[x, y]| (placed(*x, size.x), placed(*y, size.y)))
                .collect::<Vec<_>>();
            match &instruction[..1] {
                "M" => builder.move_to(points[0].0, points[0].1),
                "L" => builder.line_to(points[0].0, points[0].1),
                _ => builder.cubic_to(
                    points[0].0,
                    points[0].1,
                    points[1].0,
                    points[1].1,
                    points[2].0,
                    points[2].1,
                ),
            }
        }
        let stroke = Metrics::stroke(cell.ratio * f32::from(*weight));
        let path = builder.finish().unwrap().stroke(&stroke, 1.0);
        let mask = Mask::filled(metrics, 0, path).unwrap();
        for (all, alpha) in merged.iter_mut().zip(mask.alpha) {
            *all = alpha.max(*all);
        }
    }
    Mask {
        width: metrics.width,
        height: metrics.height,
        margin: 0,
        alpha: merged,
    }
}

#[test]
fn 상자_글자_128개는_원본_도형과_선_이음새와_점선_끝의_반_픽셀을_빼고_같다() {
    let mut failures = Vec::new();
    for cell in &reference().boxes {
        let metrics = metrics(cell.width, cell.height, cell.ratio);
        let center = metrics.center();
        let joint = metrics.line * HEAVY_LINES * HALF + 1.0;
        for (glyph, paths) in &cell.glyphs {
            let drawn = mask(metrics, *glyph).unwrap();
            let original = original_box(cell, metrics, paths);
            let is_dashed = DASHED.iter().any(|dashes| dashes.glyph == *glyph);
            for y in 0..cell.height {
                for x in 0..cell.width {
                    let (drawn, original) = (alpha(&drawn, x, y), alpha(&original, x, y));
                    let is_joint = (x as f32 + HALF - center.x).abs() <= joint
                        && (y as f32 + HALF - center.y).abs() <= joint;
                    let is_partial = original != 0 && original != FULL;
                    let is_sampling =
                        is_partial && (is_dashed || drawn.abs_diff(original) <= SAMPLING_STEP);
                    if drawn != original && !is_joint && !is_sampling {
                        failures.push((cell.width, *glyph, x, y, drawn, original));
                    }
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} {:?}",
        failures.len(),
        &failures[..failures.len().min(20)]
    );
}

#[test]
fn 직선과_블록은_모든_칸_크기에서_물리_픽셀을_반만_채우지_않고_칸_끝까지_닿는다() {
    let mut failures = Vec::new();
    for ratio in [1, 2] {
        for width in SMALLEST_WIDTH * ratio..=40 {
            for height in [width * 2, width * 2 + 1] {
                let metrics = metrics(width, height, ratio as f32);
                let center = metrics.center();
                for glyph in ARMS
                    .iter()
                    .map(|(glyph, _)| *glyph)
                    .chain(DOUBLES.iter().map(|(glyph, _)| *glyph))
                    .chain(DASHED.iter().map(|dashes| dashes.glyph))
                    .chain(BLOCKS.iter().map(|(glyph, _)| *glyph))
                {
                    let mask = mask(metrics, glyph).unwrap();
                    if mask.alpha.iter().any(|alpha| !matches!(*alpha, 0 | FULL)) {
                        failures.push((ratio, width, height, glyph, "partial"));
                    }
                    if mask.alpha.iter().all(|alpha| *alpha == 0) {
                        failures.push((ratio, width, height, glyph, "empty"));
                    }
                }
                for (glyph, weights) in ARMS {
                    let mask = mask(metrics, glyph).unwrap();
                    let (x, y) = (center.x as u32, center.y as u32);
                    let ends = [(x, 0), (width - 1, y), (x, height - 1), (0, y)];
                    for ((x, y), shift) in ends.into_iter().zip([12, 8, 4, 0]) {
                        if (alpha(&mask, x, y) == FULL) != ((weights >> shift) & 0xf >= LIGHT) {
                            failures.push((ratio, width, height, glyph, "edge"));
                        }
                    }
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} {:?}",
        failures.len(),
        &failures[..failures.len().min(20)]
    );
}

#[test]
fn 블록과_음영과_powerline_정의는_원본과_같다() {
    let reference = reference();
    assert_eq!(reference.blocks.len(), BLOCKS.len());
    for (glyph, boxes) in &reference.blocks {
        assert_eq!(find(&BLOCKS, *glyph).unwrap(), boxes, "{glyph}");
    }
    assert_eq!(reference.patterns.len(), SHADES.len());
    for (glyph, pattern) in &reference.patterns {
        assert_eq!(find(&SHADES, *glyph).unwrap(), pattern, "{glyph}");
    }
    assert_eq!(reference.powerline.len(), VECTORS.len());
    for vector in &VECTORS {
        let original = &reference.powerline[&vector.glyph];
        assert_eq!(vector.path, original.path, "{}", vector.glyph);
        assert_eq!(vector.is_stroke, original.is_stroke, "{}", vector.glyph);
        assert_eq!(
            vector.padding,
            [original.left, original.right],
            "{}",
            vector.glyph
        );
    }
}

#[test]
fn 블록은_8등분을_물리_픽셀로_반올림하고_마주보는_반쪽끼리_빈틈과_겹침이_없다() {
    let metrics = metrics(15, 31, 2.0);
    let covered = |glyph: char| {
        mask(metrics, glyph)
            .unwrap()
            .alpha
            .iter()
            .map(|alpha| *alpha == FULL)
            .collect::<Vec<_>>()
    };
    for (first, second) in [('▀', '▄'), ('▌', '▐'), ('▚', '▞'), ('▘', '▟')] {
        assert!(
            covered(first)
                .iter()
                .zip(covered(second))
                .all(|(first, second)| *first != second),
            "{first}{second}"
        );
    }
    let columns = |glyph: char| covered(glyph)[..15].iter().filter(|is| **is).count();
    assert_eq!(
        ['▏', '▎', '▍', '▌', '▋', '▊', '▉', '█'].map(columns),
        [2, 4, 6, 8, 9, 11, 13, 15]
    );
}

#[test]
fn powerline_채움_도형은_이웃_칸과_닿는_변을_끝까지_채우고_칸_밖을_칠하지_않는다() {
    for (width, height, ratio) in [(8, 16, 1.0), (15, 31, 2.0)] {
        let metrics = metrics(width, height, ratio);
        let right = mask(metrics, '\u{e0b0}').unwrap();
        let left = mask(metrics, '\u{e0b2}').unwrap();
        assert_eq!((right.width, right.height), (width, height));
        let middle = height / 2;
        assert_eq!(alpha(&right, 0, middle), FULL);
        assert_eq!(alpha(&left, width - 1, middle), FULL);
        assert_eq!(alpha(&right, width - 1, 0), 0);
        assert_eq!(alpha(&left, 0, height - 1), 0);
        for y in 1..height - 1 {
            assert!(alpha(&right, 0, y) > FULL / 2, "{width} {y}");
        }
    }
}

#[test]
fn 대각선은_칸_모서리에서_가늘어지지_않게_이웃_칸으로_선_굵기만큼_넘친다() {
    let metrics = metrics(15, 31, 2.0);
    let mask = mask(metrics, '╲').unwrap();
    assert_eq!(mask.margin, 2);
    assert_eq!((mask.width, mask.height), (19, 35));
    assert!(
        mask.alpha[..(mask.width * mask.margin) as usize]
            .iter()
            .any(|alpha| *alpha > 0)
    );
}

#[test]
fn 크기가_다른_칸은_시트를_따로_두고_오래된_시트의_texture를_버린다() {
    let context = egui::Context::default();
    let allocated = || context.tex_manager().read().num_allocated();
    let fonts = allocated();
    for step in 0..=RETAINED_SHEETS {
        let cell = Vec2::new(8.0 + step as f32, 16.0);
        let mut glyphs = Glyphs::new(&context, cell, 1.0, FONT_SIZE);
        assert!(glyphs.push('─', Pos2::ZERO, Color32::WHITE));
        assert!(!glyphs.push('a', Pos2::ZERO, Color32::WHITE));
        assert!(!glyphs.push('\u{e0c0}', Pos2::ZERO, Color32::WHITE));
    }
    assert_eq!(allocated() - fonts, RETAINED_SHEETS);
}
