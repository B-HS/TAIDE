use super::*;
use eframe::egui::{FontFamily, ImageData, TextureId, epaint::textures::TexturesDelta};

const FONT_SIZE: f32 = 13.0;
const RETINA: f32 = 2.0;
const SCREEN: Vec2 = vec2(800.0, 60.0);
const ORIGIN: Pos2 = pos2(10.0, 10.0);
const TOLERANCE: f32 = 1.0;
const REPAINTS: usize = 3;
const COLORED_CHANNEL_GAP: u8 = 60;
const REPORTED: &str = "🤖🙂🙃🤔🤷🥳🧪🧹🧠🦀🧵🪝🟢🟡🔴🟠🟣🟥🟩🥇🧑🤝🛡🧰🪄🫡🏗";

fn context(pixels_per_point: f32) -> egui::Context {
    let context = egui::Context::default();
    context.set_pixels_per_point(pixels_per_point);
    let mut fonts = FontDefinitions::default();
    install(&mut fonts);
    fonts.families.insert(
        crate::terminal_fonts::family(),
        fonts.families[&FontFamily::Monospace].clone(),
    );
    context.set_fonts(fonts);
    context.add_plugin(Sprites::default());
    context
}

struct Drawn {
    text: TextShape,
    pictures: Vec<Rect>,
    colored_images: usize,
    freed_images: usize,
}

fn colored_images(textures: &TexturesDelta) -> usize {
    textures
        .set
        .iter()
        .filter(|(id, _)| **id != TextureId::default())
        .flat_map(|(_, deltas)| deltas)
        .filter(|delta| {
            let ImageData::Color(image) = &delta.image;
            image.pixels.iter().any(|pixel| {
                let [red, green, blue, _] = pixel.to_array();
                red.max(green).max(blue) - red.min(green).min(blue) > COLORED_CHANNEL_GAP
            })
        })
        .count()
}

fn drawn(context: &egui::Context, text: &str, family: FontFamily) -> Drawn {
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
            ..Default::default()
        },
        |ui| {
            let painter = ui.painter();
            let galley = painter.layout_no_wrap(
                text.into(),
                FontId::new(FONT_SIZE, family.clone()),
                Color32::WHITE,
            );
            painter.galley(ORIGIN, galley, Color32::WHITE);
        },
    );
    let mut texts = Vec::new();
    let mut pictures = Vec::new();
    for clipped in &output.shapes {
        match &clipped.shape {
            Shape::Text(text) => texts.push(text.clone()),
            Shape::Vec(shapes) => pictures.extend(shapes.iter().map(Shape::visual_bounding_rect)),
            _ => {}
        }
    }
    let colored_images = colored_images(&output.textures_delta);
    let freed_images = output.textures_delta.free.len();
    output.textures_delta.clear();
    let [text] = texts.try_into().unwrap_or_else(|_| panic!("one text"));
    Drawn {
        text,
        pictures,
        colored_images,
        freed_images,
    }
}

impl Drawn {
    fn glyph(&self, index: usize) -> Rect {
        let row = &self.text.galley.rows[0];
        row.row.glyphs[index]
            .logical_rect()
            .translate(self.text.pos.to_vec2() + row.pos.to_vec2())
    }
}

#[test]
fn 이모지_목록은_겹치지_않는_오름차순이고_점검에서_네모로_나온_글자를_모두_담는다() {
    assert!(EMOJI.iter().all(|(first, last)| first <= last));
    assert!(EMOJI.windows(2).all(|pair| pair[0].1 < pair[1].0));
    assert!(REPORTED.chars().all(is_listed));
    for text in ["⚠", "⏺", "▶", "ℹ", "1", "한", "─", "⎿"] {
        assert!(!text.chars().any(is_listed), "{text}");
    }
}

#[test]
fn 점검에서_네모로_나온_이모지는_글자_사이_제자리에_컬러_그림으로_나온다() {
    for scale in [1.0, RETINA] {
        for family in [FontFamily::Proportional, crate::terminal_fonts::family()] {
            for emoji in REPORTED.chars() {
                let drawn = drawn(&context(scale), &format!("a{emoji}b"), family.clone());
                let (cell, next) = (drawn.glyph(1), drawn.glyph(2));
                assert_eq!(drawn.pictures.len(), 1, "{emoji}");
                assert_eq!(drawn.colored_images, 1, "{emoji}");
                assert!(drawn.text.galley.rows[0].glyphs[1].uv_rect.is_nothing());
                let picture = drawn.pictures[0];
                assert!(
                    picture.left() >= cell.left() - TOLERANCE
                        && picture.right() <= next.left() + TOLERANCE,
                    "{emoji} {scale} {picture:?} {cell:?}"
                );
                assert!(
                    picture.width() > FONT_SIZE - TOLERANCE,
                    "{emoji} {picture:?}"
                );
            }
        }
    }
}

#[test]
fn 이모지_모양_선택자가_붙은_글자만_컬러로_바꾸고_글꼴이_그린_흑백_글자를_숨긴다() {
    let corners = |drawn: &Drawn, index: usize| {
        let row = &drawn.text.galley.rows[0].row;
        let first = row.glyphs[index].first_vertex as usize;
        row.visuals.mesh.vertices[first..first + GLYPH_VERTICES]
            .iter()
            .map(|vertex| vertex.pos)
            .fold(Rect::NOTHING, |all, corner| {
                all.union(Rect::from_pos(corner))
            })
    };
    let plain = drawn(&context(RETINA), "⚠ x", FontFamily::Proportional);
    assert!(plain.pictures.is_empty());
    assert!(corners(&plain, 0).width() > 0.0);
    let styled = drawn(&context(RETINA), "⚠\u{fe0f} x", FontFamily::Proportional);
    assert_eq!(styled.pictures.len(), 1);
    assert_eq!(corners(&styled, 0).width(), 0.0);
    assert!(styled.pictures[0].right() <= styled.glyph(3).left() + TOLERANCE);
}

#[test]
fn 피부색과_국기와_숫자키는_한_그림이고_묶음_이모지는_나눠_보이며_글자_수는_그대로다() {
    for (text, count) in [
        ("👍🏽", 1),
        ("🇰🇷", 1),
        ("🇰🇷🇯🇵", 2),
        ("1\u{fe0f}\u{20e3}", 1),
        ("👨\u{200d}👩\u{200d}👧", 3),
        ("❤\u{fe0f}\u{200d}🔥", 2),
        ("⚠\u{fe0f}🚀", 2),
        ("한글 ✅완료 🟢", 2),
        ("평문 text", 0),
    ] {
        let drawn = drawn(&context(RETINA), text, FontFamily::Proportional);
        assert_eq!(drawn.pictures.len(), count, "{text}");
        assert_eq!(drawn.colored_images, count, "{text}");
        assert_eq!(
            drawn.text.galley.rows[0].glyphs.len(),
            text.chars().count(),
            "{text}"
        );
        assert!(
            drawn
                .pictures
                .windows(2)
                .all(|pair| pair[1].left() >= pair[0].right() - TOLERANCE),
            "{text}"
        );
    }
}

#[test]
fn 한_화면에_보관_개수보다_많은_이모지가_보여도_다시_그릴_때_새로_만들지_않는다() {
    let context = context(RETINA);
    let shown: String = EMOJI
        .iter()
        .flat_map(|(first, last)| *first..=*last)
        .filter(|emoji| !FLAG_LETTERS.contains(emoji) && !SKIN_TONES.contains(emoji))
        .take(RETAINED_SPRITES * 2)
        .collect();
    let first = drawn(&context, &shown, FontFamily::Proportional);
    assert!(first.colored_images > RETAINED_SPRITES);
    for _ in 0..REPAINTS {
        let again = drawn(&context, &shown, FontFamily::Proportional);
        assert_eq!(again.pictures.len(), first.pictures.len());
        assert_eq!((again.colored_images, again.freed_images), (0, 0));
    }
}

#[test]
fn 같은_이모지는_다음_프레임에_다시_만들지_않고_너무_많이_쌓이면_안_보이는_것을_비운다() {
    let context = context(RETINA);
    assert_eq!(
        drawn(&context, "🤖🤖", FontFamily::Proportional).colored_images,
        1
    );
    assert_eq!(
        drawn(&context, "🤖", FontFamily::Proportional).colored_images,
        0
    );
    let listed: Vec<char> = EMOJI
        .iter()
        .flat_map(|(first, last)| *first..=*last)
        .take(RETAINED_SPRITES * 2)
        .collect();
    let freed: usize = listed
        .into_iter()
        .map(|emoji| drawn(&context, &emoji.to_string(), FontFamily::Proportional).freed_images)
        .sum();
    assert!(freed > RETAINED_SPRITES);
    assert_eq!(
        drawn(&context, "🤖", FontFamily::Proportional).colored_images,
        1
    );
}
