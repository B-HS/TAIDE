use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::ops::Range;
use std::sync::{Arc, OnceLock};

use eframe::egui::{
    self, Color32, ColorImage, FontData, FontDefinitions, FontId, FullOutput, Mesh, Pos2, Rect,
    Shape, TextureHandle, TextureOptions, Vec2,
    emath::GuiRounding,
    epaint::{
        ClippedShape, TextShape,
        text::{ByteRangeExt, Glyph, PlacedRow},
    },
    pos2, vec2,
};

const FONT: &str = "taide-emoji";
const UNITS_PER_EM: u16 = 1200;
const ASCENT: i16 = 1140;
const DESCENT: i16 = -276;
const EMOJI_ADVANCE: u16 = 1600;
const FLAG_LETTER_ADVANCE: u16 = EMOJI_ADVANCE / 2;
const ADVANCES: [u16; 4] = [0, EMOJI_ADVANCE, FLAG_LETTER_ADVANCE, 0];
const EMOJI_GLYPH: u32 = 1;
const FLAG_LETTER_GLYPH: u32 = 2;
const SKIN_TONE_GLYPH: u32 = 3;
const TRUE_TYPE: u32 = 0x0001_0000;
const HEAD_MAGIC: u32 = 0x5f0f_3cf5;
const MAXP_VERSION: u32 = 0x0000_5000;
const LEFT_TO_RIGHT: u16 = 2;
const WINDOWS_PLATFORM: u16 = 3;
const FULL_UNICODE: u16 = 10;
const SEGMENTED_COVERAGE: u16 = 12;
const CMAP_HEADER_BYTES: u32 = 12;
const COVERAGE_HEADER_BYTES: u32 = 16;
const COVERAGE_GROUP_BYTES: u32 = 12;
const TABLE_RECORD_BYTES: usize = 16;
const TABLE_ALIGNMENT: usize = 4;
const FLAG_LETTERS: Range<char> = '\u{1f1e6}'..'\u{1f200}';
const SKIN_TONES: Range<char> = '\u{1f3fb}'..'\u{1f400}';
const EMOJI_STYLE: char = '\u{fe0f}';
const TEXT_STYLE: char = '\u{fe0e}';
const KEYCAP: char = '\u{20e3}';
const JOINER: char = '\u{200d}';
const GLYPH_VERTICES: usize = 4;
const RETAINED_SPRITES: usize = 512;
const RETAINED_PASSES: u64 = 16;
const HALF: f32 = 0.5;
const TEXTURE: &str = "native-emoji";
const FULL_UV: Rect = Rect {
    min: pos2(0.0, 0.0),
    max: pos2(1.0, 1.0),
};

const EMOJI: [(char, char); 93] = [
    ('\u{231a}', '\u{231b}'),
    ('\u{23e9}', '\u{23ec}'),
    ('\u{23f0}', '\u{23f0}'),
    ('\u{23f3}', '\u{23f3}'),
    ('\u{25fd}', '\u{25fe}'),
    ('\u{2614}', '\u{2615}'),
    ('\u{2648}', '\u{2653}'),
    ('\u{267f}', '\u{267f}'),
    ('\u{2693}', '\u{2693}'),
    ('\u{26a1}', '\u{26a1}'),
    ('\u{26aa}', '\u{26ab}'),
    ('\u{26bd}', '\u{26be}'),
    ('\u{26c4}', '\u{26c5}'),
    ('\u{26ce}', '\u{26ce}'),
    ('\u{26d4}', '\u{26d4}'),
    ('\u{26ea}', '\u{26ea}'),
    ('\u{26f2}', '\u{26f3}'),
    ('\u{26f5}', '\u{26f5}'),
    ('\u{26fa}', '\u{26fa}'),
    ('\u{26fd}', '\u{26fd}'),
    ('\u{2705}', '\u{2705}'),
    ('\u{270a}', '\u{270b}'),
    ('\u{2728}', '\u{2728}'),
    ('\u{274c}', '\u{274c}'),
    ('\u{274e}', '\u{274e}'),
    ('\u{2753}', '\u{2755}'),
    ('\u{2757}', '\u{2757}'),
    ('\u{2795}', '\u{2797}'),
    ('\u{27b0}', '\u{27b0}'),
    ('\u{27bf}', '\u{27bf}'),
    ('\u{2b1b}', '\u{2b1c}'),
    ('\u{2b50}', '\u{2b50}'),
    ('\u{2b55}', '\u{2b55}'),
    ('\u{1f004}', '\u{1f004}'),
    ('\u{1f0cf}', '\u{1f0cf}'),
    ('\u{1f18e}', '\u{1f18e}'),
    ('\u{1f191}', '\u{1f19a}'),
    ('\u{1f1e6}', '\u{1f1ff}'),
    ('\u{1f201}', '\u{1f201}'),
    ('\u{1f21a}', '\u{1f21a}'),
    ('\u{1f22f}', '\u{1f22f}'),
    ('\u{1f232}', '\u{1f236}'),
    ('\u{1f238}', '\u{1f23a}'),
    ('\u{1f250}', '\u{1f251}'),
    ('\u{1f300}', '\u{1f321}'),
    ('\u{1f324}', '\u{1f393}'),
    ('\u{1f396}', '\u{1f397}'),
    ('\u{1f399}', '\u{1f39b}'),
    ('\u{1f39e}', '\u{1f3f0}'),
    ('\u{1f3f3}', '\u{1f3f5}'),
    ('\u{1f3f7}', '\u{1f4fd}'),
    ('\u{1f4ff}', '\u{1f53d}'),
    ('\u{1f549}', '\u{1f54e}'),
    ('\u{1f550}', '\u{1f567}'),
    ('\u{1f56f}', '\u{1f570}'),
    ('\u{1f573}', '\u{1f57a}'),
    ('\u{1f587}', '\u{1f587}'),
    ('\u{1f58a}', '\u{1f58d}'),
    ('\u{1f590}', '\u{1f590}'),
    ('\u{1f595}', '\u{1f596}'),
    ('\u{1f5a4}', '\u{1f5a5}'),
    ('\u{1f5a8}', '\u{1f5a8}'),
    ('\u{1f5b1}', '\u{1f5b2}'),
    ('\u{1f5bc}', '\u{1f5bc}'),
    ('\u{1f5c2}', '\u{1f5c4}'),
    ('\u{1f5d1}', '\u{1f5d3}'),
    ('\u{1f5dc}', '\u{1f5de}'),
    ('\u{1f5e1}', '\u{1f5e1}'),
    ('\u{1f5e3}', '\u{1f5e3}'),
    ('\u{1f5e8}', '\u{1f5e8}'),
    ('\u{1f5ef}', '\u{1f5ef}'),
    ('\u{1f5f3}', '\u{1f5f3}'),
    ('\u{1f5fa}', '\u{1f64f}'),
    ('\u{1f680}', '\u{1f6c5}'),
    ('\u{1f6cb}', '\u{1f6d2}'),
    ('\u{1f6d5}', '\u{1f6d8}'),
    ('\u{1f6dc}', '\u{1f6e5}'),
    ('\u{1f6e9}', '\u{1f6e9}'),
    ('\u{1f6eb}', '\u{1f6ec}'),
    ('\u{1f6f0}', '\u{1f6f0}'),
    ('\u{1f6f3}', '\u{1f6fc}'),
    ('\u{1f7e0}', '\u{1f7eb}'),
    ('\u{1f7f0}', '\u{1f7f0}'),
    ('\u{1f90c}', '\u{1f93a}'),
    ('\u{1f93c}', '\u{1f945}'),
    ('\u{1f947}', '\u{1f9ff}'),
    ('\u{1fa70}', '\u{1fa7c}'),
    ('\u{1fa80}', '\u{1fa8a}'),
    ('\u{1fa8e}', '\u{1fac6}'),
    ('\u{1fac8}', '\u{1fac8}'),
    ('\u{1facd}', '\u{1fadc}'),
    ('\u{1fadf}', '\u{1faea}'),
    ('\u{1faef}', '\u{1faf8}'),
];

fn is_listed(character: char) -> bool {
    EMOJI
        .binary_search_by(|(first, last)| {
            if *last < character {
                std::cmp::Ordering::Less
            } else if *first > character {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        })
        .is_ok()
}

fn padded(mut table: Vec<u8>) -> Vec<u8> {
    table.resize(table.len().next_multiple_of(TABLE_ALIGNMENT), 0);
    table
}

fn words(values: &[u16]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|value| value.to_be_bytes())
        .collect()
}

fn long_words(values: &[u32]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|value| value.to_be_bytes())
        .collect()
}

fn coverage() -> Vec<u8> {
    let groups: Vec<[u32; 3]> = EMOJI
        .iter()
        .flat_map(|(first, last)| *first..=*last)
        .map(|character| {
            let glyph = if FLAG_LETTERS.contains(&character) {
                FLAG_LETTER_GLYPH
            } else if SKIN_TONES.contains(&character) {
                SKIN_TONE_GLYPH
            } else {
                EMOJI_GLYPH
            };
            [u32::from(character), u32::from(character), glyph]
        })
        .collect();
    let count = groups.len() as u32;
    [
        words(&[0, 1, WINDOWS_PLATFORM, FULL_UNICODE]),
        long_words(&[CMAP_HEADER_BYTES]),
        words(&[SEGMENTED_COVERAGE, 0]),
        long_words(&[
            COVERAGE_HEADER_BYTES + count * COVERAGE_GROUP_BYTES,
            0,
            count,
        ]),
        long_words(groups.as_flattened()),
    ]
    .concat()
}

fn blank_font() -> Vec<u8> {
    let head = [
        long_words(&[TRUE_TYPE, 0, 0, HEAD_MAGIC]),
        words(&[0, UNITS_PER_EM]),
        long_words(&[0; 4]),
        words(&[0, 0, 0, 0, 0, 0, LEFT_TO_RIGHT, 0, 0]),
    ]
    .concat();
    let count = ADVANCES.len() as u16;
    let horizontal = [
        long_words(&[TRUE_TYPE]),
        words(&[ASCENT as u16, DESCENT as u16, 0, EMOJI_ADVANCE]),
        words(&[0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, count]),
    ]
    .concat();
    let metrics = words(&ADVANCES.map(|advance| [advance, 0]).concat());
    let profile = [long_words(&[MAXP_VERSION]), words(&[count])].concat();
    let tables = [
        (b"cmap", coverage()),
        (b"head", head),
        (b"hhea", horizontal),
        (b"hmtx", metrics),
        (b"maxp", profile),
    ];
    let mut font = [
        long_words(&[TRUE_TYPE]),
        words(&[tables.len() as u16, 0, 0, 0]),
    ]
    .concat();
    let mut offset = font.len() + tables.len() * TABLE_RECORD_BYTES;
    let mut body = Vec::new();
    for (tag, table) in tables {
        font.extend(tag);
        font.extend(long_words(&[0, offset as u32, table.len() as u32]));
        let table = padded(table);
        offset += table.len();
        body.extend(table);
    }
    font.extend(body);
    font
}

/// Adds the blank emoji font to every family, after the fonts that a page would name and before the
/// monochrome emoji fonts of egui.
pub(crate) fn install(definitions: &mut FontDefinitions) {
    static BLANKS: OnceLock<Arc<FontData>> = OnceLock::new();
    let blanks = BLANKS.get_or_init(|| Arc::new(FontData::from_owned(blank_font())));
    definitions.font_data.insert(FONT.into(), blanks.clone());
    let builtin = FontDefinitions::builtin_font_names();
    for names in definitions.families.values_mut() {
        if names.is_empty() {
            continue;
        }
        let position = names
            .iter()
            .skip(1)
            .position(|name| builtin.contains(&name.as_str()))
            .map_or(names.len(), |position| position + 1);
        names.insert(position, FONT.into());
    }
}

fn part_length(characters: &[char]) -> usize {
    let mut length = 1;
    if characters.len() > 1
        && FLAG_LETTERS.contains(&characters[0])
        && FLAG_LETTERS.contains(&characters[1])
    {
        length += 1;
    }
    length
        + characters[length..]
            .iter()
            .take_while(|character| {
                matches!(**character, EMOJI_STYLE | TEXT_STYLE | KEYCAP)
                    || SKIN_TONES.contains(*character)
            })
            .count()
}

fn parts(characters: &[char]) -> Vec<Range<usize>> {
    let mut parts = Vec::new();
    let mut start = 0;
    loop {
        let end = start + part_length(&characters[start..]);
        parts.push(start..end);
        if characters.get(end) != Some(&JOINER) || end + 1 == characters.len() {
            return parts;
        }
        start = end + 1;
    }
}

fn is_drawn(glyph: &Glyph) -> bool {
    glyph.advance_width > 0.0 || !glyph.uv_rect.is_nothing()
}

struct Sprite {
    texture: TextureHandle,
    origin: Vec2,
    advance: f32,
}

impl Sprite {
    fn new(context: &egui::Context, text: &str, (size, scale): (f32, f32)) -> Option<Self> {
        let bitmap = crate::emoji_system::draw(text, f64::from(size), f64::from(scale))?;
        let image = ColorImage::from_rgba_unmultiplied(bitmap.raster.size, &bitmap.raster.rgba);
        Some(Self {
            texture: context.load_texture(TEXTURE, image, TextureOptions::LINEAR),
            origin: vec2(bitmap.origin[0] as f32, bitmap.origin[1] as f32),
            advance: bitmap.advance as f32,
        })
    }
}

struct Retained {
    sprite: Option<Sprite>,
    shown: u64,
}

#[derive(PartialEq, Eq, Hash)]
struct SpriteKey {
    text: String,
    size: u32,
    scale: u32,
}

struct Emoji {
    text: String,
    font: FontId,
    baseline: Pos2,
    advance: f32,
    room: f32,
    row: usize,
    replaced: Option<Range<usize>>,
}

fn font_at(text: &TextShape, byte: usize) -> Option<&FontId> {
    text.galley
        .job
        .sections
        .iter()
        .find(|section| section.byte_range.as_usize().contains(&byte))
        .map(|section| &section.format.font_id)
}

fn run_emoji(
    text: &TextShape,
    row: usize,
    (characters, start): (&[char], usize),
    font: &FontId,
) -> Vec<Emoji> {
    let PlacedRow { pos, row: line, .. } = &text.galley.rows[row];
    let glyphs = &line.glyphs;
    let end = start + characters.len();
    let drawn: Vec<usize> = (start..end)
        .filter(|glyph| is_drawn(&glyphs[*glyph]))
        .collect();
    let mut parts = parts(characters);
    if drawn.len() < parts.len() {
        parts.truncate(1);
        parts[0].end = characters.len();
    }
    let is_joined = parts.len() > 1;
    let mut drawn = drawn.into_iter();
    let mut found = Vec::new();
    for part in &parts {
        let first = drawn.next().unwrap_or(start);
        let part = &characters[part.clone()];
        let is_flag_letter = FLAG_LETTERS.contains(&part[0]);
        let second = (is_flag_letter && part.len() > 1)
            .then(|| drawn.next())
            .flatten();
        let glyph = &glyphs[first];
        let is_blank = glyph.uv_rect.is_nothing();
        let is_emoji = if is_blank || is_joined {
            is_listed(part[0]) || part.contains(&EMOJI_STYLE)
        } else {
            part.contains(&EMOJI_STYLE) || part.contains(&JOINER)
        };
        if !is_emoji {
            continue;
        }
        let advance = glyph.advance_width + second.map_or(0.0, |glyph| glyphs[glyph].advance_width);
        let room = if is_blank && is_flag_letter {
            advance
        } else if is_blank {
            f32::INFINITY
        } else {
            glyphs[second.unwrap_or(first) + 1..]
                .iter()
                .find(|next| is_drawn(next) && !next.chr.is_whitespace())
                .map_or(f32::INFINITY, |next| next.pos.x - glyph.pos.x)
        };
        let replaced = if is_joined {
            first..first + 1
        } else {
            start..end
        };
        found.push(Emoji {
            text: part
                .iter()
                .filter(|character| **character != TEXT_STYLE)
                .collect(),
            font: font.clone(),
            baseline: text.pos + pos.to_vec2() + glyph.pos.to_vec2(),
            advance,
            room,
            row,
            replaced: (!is_blank).then_some(replaced),
        });
    }
    found
}

fn emoji_in(text: &TextShape) -> Vec<Emoji> {
    let (bytes, characters): (Vec<usize>, Vec<char>) = text.galley.job.text.char_indices().unzip();
    let mut found = Vec::new();
    let mut row_start = 0;
    for (row, placed) in text.galley.rows.iter().enumerate() {
        let row_end = (row_start + placed.row.glyphs.len()).min(characters.len());
        let line = characters.get(row_start..row_end).unwrap_or_default();
        let mut start = 0;
        while start < line.len() {
            if !is_listed(line[start]) && line.get(start + 1) != Some(&EMOJI_STYLE) {
                start += 1;
                continue;
            }
            let end = start + parts(&line[start..]).last().map_or(1, |part| part.end);
            if let Some(font) = font_at(text, bytes[row_start + start]) {
                found.extend(run_emoji(text, row, (&line[start..end], start), font));
            }
            start = end;
        }
        row_start = row_end + usize::from(placed.ends_with_newline);
    }
    found
}

/// Puts the color pictures of the system emoji font over the blanks of every text that a frame
/// draws, in the terminal, the editor and the rest of the window.
#[derive(Default)]
pub(crate) struct Sprites {
    sprites: HashMap<SpriteKey, Retained>,
    pass: u64,
    is_changed: bool,
}

impl Sprites {
    fn sprite(
        &mut self,
        context: &egui::Context,
        text: &str,
        (size, scale): (f32, f32),
    ) -> Option<&Sprite> {
        let key = SpriteKey {
            text: text.into(),
            size: size.to_bits(),
            scale: scale.to_bits(),
        };
        let retained = match self.sprites.entry(key) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => {
                let sprite = crate::emoji_system::is_emoji(text)?
                    .then(|| Sprite::new(context, text, (size, scale)))
                    .flatten();
                self.is_changed |= sprite.is_some();
                entry.insert(Retained {
                    sprite,
                    shown: self.pass,
                })
            }
        };
        retained.shown = self.pass;
        retained.sprite.as_ref()
    }

    fn drop_hidden(&mut self) {
        let count = self.sprites.len();
        if count <= RETAINED_SPRITES {
            return;
        }
        let oldest = self.pass.saturating_sub(RETAINED_PASSES);
        self.sprites.retain(|_, retained| retained.shown >= oldest);
        self.is_changed |= self.sprites.len() < count;
    }

    fn picture(
        &mut self,
        context: &egui::Context,
        emoji: &Emoji,
        (pixels, opacity): (f32, f32),
    ) -> Option<Shape> {
        let is_cell = crate::terminal_fonts::is_terminal(&emoji.font.family);
        let density = if is_cell {
            (emoji.font.size * pixels, 1.0)
        } else {
            (emoji.font.size, pixels)
        };
        let sprite = self.sprite(context, &emoji.text, density)?;
        let natural = sprite.advance / pixels;
        let scale = (emoji.room / natural).min(1.0);
        let indent = if is_cell {
            0.0
        } else {
            (emoji.advance.min(emoji.room) - natural * scale).max(0.0) * HALF
        };
        let start = (emoji.baseline + vec2(indent, 0.0)).round_to_pixels(pixels);
        let mut mesh = Mesh::with_texture(sprite.texture.id());
        mesh.add_rect_with_uv(
            Rect::from_min_size(
                start - sprite.origin * scale / pixels,
                sprite.texture.size_vec2() * scale / pixels,
            ),
            FULL_UV,
            Color32::WHITE.gamma_multiply(opacity),
        );
        Some(Shape::mesh(mesh))
    }

    fn cover(&mut self, context: &egui::Context, shape: &mut Shape, pictures: &mut Vec<Shape>) {
        match shape {
            Shape::Vec(shapes) => {
                for shape in shapes {
                    self.cover(context, shape, pictures);
                }
            }
            Shape::Text(text) if text.angle == 0.0 && may_have_emoji(&text.galley.job.text) => {
                let density = (text.galley.pixels_per_point, text.opacity_factor);
                for emoji in emoji_in(text) {
                    let Some(picture) = self.picture(context, &emoji, density) else {
                        continue;
                    };
                    pictures.push(picture);
                    if let Some(glyphs) = emoji.replaced {
                        hide(text, emoji.row, glyphs);
                    }
                }
            }
            _ => {}
        }
    }
}

fn may_have_emoji(text: &str) -> bool {
    !text.is_ascii()
        && text
            .chars()
            .any(|character| character == EMOJI_STYLE || is_listed(character))
}

fn hide(text: &mut TextShape, row: usize, glyphs: Range<usize>) {
    let row = Arc::make_mut(&mut Arc::make_mut(&mut text.galley).rows[row].row);
    for glyph in &row.glyphs[glyphs] {
        if glyph.uv_rect.is_nothing() {
            continue;
        }
        let first = glyph.first_vertex as usize;
        let vertices = &mut row.visuals.mesh.vertices[first..first + GLYPH_VERTICES];
        let corner = vertices[0].pos;
        for vertex in vertices {
            vertex.pos = corner;
        }
    }
}

impl egui::Plugin for Sprites {
    fn debug_name(&self) -> &'static str {
        TEXTURE
    }

    fn output_hook(&mut self, context: &egui::Context, output: &mut FullOutput) {
        self.pass += 1;
        self.drop_hidden();
        let mut covers = Vec::new();
        for (index, clipped) in output.shapes.iter_mut().enumerate() {
            let mut pictures = Vec::new();
            self.cover(context, &mut clipped.shape, &mut pictures);
            if !pictures.is_empty() {
                let cover = ClippedShape {
                    clip_rect: clipped.clip_rect,
                    shape: Shape::Vec(pictures),
                };
                covers.push((index, cover));
            }
        }
        if !covers.is_empty() {
            let mut covers = covers.into_iter().peekable();
            let mut shapes = Vec::with_capacity(output.shapes.len() + covers.len());
            for (index, shape) in std::mem::take(&mut output.shapes).into_iter().enumerate() {
                shapes.push(shape);
                shapes.extend(
                    covers
                        .next_if(|(at, _)| *at == index)
                        .map(|(_, cover)| cover),
                );
            }
            output.shapes = shapes;
        }
        if std::mem::take(&mut self.is_changed) {
            let textures = context.tex_manager().write().take_delta();
            output.textures_delta.append(textures);
        }
    }
}

#[cfg(test)]
#[path = "emoji-glyphs-tests.rs"]
mod tests;
