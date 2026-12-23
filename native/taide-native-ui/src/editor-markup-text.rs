use std::ops::Range;

use egui::emath::GuiRounding;
use egui::text::LayoutJob;
use egui::{Color32, Galley, Pos2, Rect, Ui};
use taide_native_editor::documentation::Span;

use super::Colors;
use super::preview::{CJK_BREAK_RANGES, CJK_UNBREAKABLE_START};

const UNDERLINE_GAP: f32 = 1.0;
const TEXT_SIZE_PER_THICKNESS: f32 = 16.0;
const STRIKE_RISE: f32 = 1.0 / 3.0;
const HANGUL_SYLLABLES: std::ops::RangeInclusive<char> = '\u{ac00}'..='\u{d7a3}';
const UNBREAKABLE_END: &str = "([{〔〈《「『【〘〖〝‘“\"'";
const LINE_BREAK: char = '\n';

/// The lines CSS draws along a span of text.
#[derive(Clone, Copy, Default)]
pub(super) struct Decoration {
    underline: Option<Color32>,
    strike: Option<Color32>,
}

impl Decoration {
    pub(super) fn new(span: &Span, colors: Colors) -> Self {
        let color = if span.link.is_some() {
            colors.link
        } else {
            colors.foreground
        };
        Self {
            underline: span.link.is_some().then_some(color),
            strike: span.style.strike.then_some(color),
        }
    }

    pub(super) fn is_drawn(self) -> bool {
        self.underline.is_some() || self.strike.is_some()
    }

    fn lines(self, ascent: f32) -> impl Iterator<Item = (f32, Color32)> {
        [
            self.underline.map(|color| (UNDERLINE_GAP, color)),
            self.strike.map(|color| (-ascent * STRIKE_RISE, color)),
        ]
        .into_iter()
        .flatten()
    }
}

/// Paints the underlines and strikethroughs of the characters in `spans` of `galley`, which was
/// painted at `origin` with its text in the middle of its line boxes. epaint hangs both on the
/// line box, WebKit on the baseline: an underline starts one point below it and a strikethrough a
/// third of the ascent above, a sixteenth of the text size thick. Soft-wrapped rows leave their
/// trailing spaces out.
pub(super) fn paint_decorations(
    ui: &Ui,
    origin: Pos2,
    galley: &Galley,
    size: f32,
    spans: &[(Range<usize>, Decoration)],
) {
    let pixels_per_point = galley.pixels_per_point;
    let pixel = 1.0 / pixels_per_point;
    let thickness = (size / TEXT_SIZE_PER_THICKNESS)
        .round_to_pixels(pixels_per_point)
        .max(pixel);
    let top = origin.y.round_to_pixels(pixels_per_point);
    let last = galley.rows.len().saturating_sub(1);
    let mut character = 0;
    for (index, row) in galley.rows.iter().enumerate() {
        let visible = if index == last {
            row.glyphs.len()
        } else {
            row.glyphs
                .iter()
                .rposition(|glyph| !glyph.chr.is_whitespace())
                .map_or(0, |end| end + 1)
        };
        for (range, decoration) in spans {
            let start = range.start.saturating_sub(character).min(visible);
            let end = range.end.saturating_sub(character).min(visible);
            let Some((first, end)) = row.glyphs[start..end]
                .first()
                .zip(row.glyphs[start..end].last())
            else {
                continue;
            };
            let baseline = top + row.pos.y + first.pos.y;
            for (offset, color) in decoration.lines(first.font_ascent) {
                let y = (baseline + offset).round_to_pixels(pixels_per_point);
                ui.painter().rect_filled(
                    Rect::from_min_max(
                        egui::pos2(origin.x + row.pos.x + first.pos.x, y),
                        egui::pos2(origin.x + row.pos.x + end.max_x(), y + thickness),
                    ),
                    egui::CornerRadius::ZERO,
                    color,
                );
            }
        }
        character += row.glyphs.len() + usize::from(row.ends_with_newline);
    }
}

fn is_cjk(character: char) -> bool {
    CJK_BREAK_RANGES
        .iter()
        .any(|range| range.contains(&character))
}

fn is_breaking_space(character: char) -> bool {
    character.is_whitespace() && !matches!(character, '\u{a0}' | '\u{202f}')
}

fn can_break(previous: char, next: char) -> bool {
    if is_breaking_space(next) {
        return false;
    }
    if is_breaking_space(previous) {
        return true;
    }
    if previous == '-' {
        return next.is_alphabetic();
    }
    (is_cjk(previous) || is_cjk(next))
        && !CJK_UNBREAKABLE_START.contains(next)
        && !UNBREAKABLE_END.contains(previous)
}

fn line_starts(ui: &Ui, job: &LayoutJob) -> Vec<usize> {
    let max_width = job.effective_wrap_width();
    let mut unwrapped = job.clone();
    unwrapped.wrap.max_width = f32::INFINITY;
    unwrapped.halign = egui::Align::Min;
    let galley = ui.fonts_mut(|fonts| fonts.layout_job(unwrapped));
    let mut starts = Vec::new();
    let mut character = 0;
    for row in &galley.rows {
        let glyphs = &row.glyphs;
        let mut start = 0;
        let mut left = 0.0;
        let mut candidate = None;
        let mut index = 0;
        while let Some(glyph) = glyphs.get(index) {
            if index > start && can_break(glyphs[index - 1].chr, glyph.chr) {
                candidate = Some(index);
            }
            if is_breaking_space(glyph.chr) || glyph.max_x() - left <= max_width {
                index += 1;
                continue;
            }
            if let Some(next) = candidate.take() {
                starts.push(character + next);
                start = next;
                left = glyphs[next].pos.x;
                index = next;
                continue;
            }
            if left < glyphs[start].pos.x {
                left = glyphs[start].pos.x;
                index = start;
                continue;
            }
            start = index.max(start + 1);
            left = glyphs.get(start).map_or(left, |glyph| glyph.pos.x);
            index = start;
        }
        character += glyphs.len() + usize::from(row.ends_with_newline);
    }
    starts
}

/// Text to lay out and where its characters went.
pub(super) struct Flow {
    pub(super) job: LayoutJob,
    inserted: Vec<usize>,
}

impl Flow {
    /// WebKit wraps Korean between any two syllables, epaint only at spaces: `job` with a line
    /// break at every place WebKit would wrap it. A space a line ends with turns into the break.
    pub(super) fn new(ui: &Ui, job: LayoutJob) -> Self {
        let has_hangul = job
            .text
            .chars()
            .any(|character| HANGUL_SYLLABLES.contains(&character));
        if !has_hangul || !job.wrap.max_width.is_finite() {
            return Self {
                job,
                inserted: Vec::new(),
            };
        }
        let starts = line_starts(ui, &job);
        let mut starts = starts.into_iter().peekable();
        let mut text = String::with_capacity(job.text.len());
        let mut inserted = Vec::new();
        let mut inserted_bytes = Vec::new();
        for (index, (byte, character)) in job.text.char_indices().enumerate() {
            if starts.next_if_eq(&index).is_some() {
                if text.ends_with(' ') {
                    text.pop();
                } else {
                    inserted.push(index);
                    inserted_bytes.push(byte);
                }
                text.push(LINE_BREAK);
            }
            text.push(character);
        }
        let moved = |byte: egui::text::ByteIndex| {
            byte + inserted_bytes
                .iter()
                .take_while(|inserted| **inserted <= byte.0)
                .count()
        };
        let mut job = job;
        for section in &mut job.sections {
            section.byte_range = moved(section.byte_range.start)..moved(section.byte_range.end);
        }
        job.text = text;
        Self { job, inserted }
    }

    /// Where the characters of `range` in the text before the line breaks are in [`Self::job`].
    pub(super) fn range(&self, range: Range<usize>) -> Range<usize> {
        let moved = |character: usize| {
            character
                + self
                    .inserted
                    .iter()
                    .take_while(|inserted| **inserted <= character)
                    .count()
        };
        moved(range.start)..moved(range.end)
    }
}
