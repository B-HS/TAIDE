use std::borrow::Cow;
use std::ops::Range;
use std::sync::Arc;

use egui::emath::GuiRounding;
use egui::text::CCursor;
use egui::{Color32, FontFamily, FontId, Galley, Painter, Pos2, Rangef, Rect, Vec2, pos2, vec2};
use taide_native_editor::decoration::{DecorationKind, UnderlineKind};
use taide_native_editor::display_map::{
    DisplayMap, JoinedTail, RowSegment, WrapSettings, WrappingIndent,
};
use taide_native_editor::document::DocumentSnapshot;

use crate::editor_paint::{FrameDecoration, color32};
use crate::editor_row_text::{RowColumns, RowInlineStyle, RowText, RowTokens, SPAN_FIELDS};
use crate::editor_surface::{EditorAppearance, EditorTokens};

pub(crate) const CURSOR_STROKE: f32 = 1.0;
const LEADING_SIDES: f32 = 2.0;
const TYPICAL_HALF_WIDTH_CHARACTER: char = 'n';
const TYPICAL_FULL_WIDTH_CHARACTER: char = '\u{FF4D}';
pub(crate) const UNREADABLE_CHARACTER_WIDTH: f32 = 2.0;
pub(crate) const FALLBACK_CHARACTER_WIDTH: f32 = 5.0;
const WRAP_CURSOR_ROOM: f32 = 2.0;
const MAX_STICKY_LINES: f32 = 5.0;
const VIEWPORT_SIDES: f32 = 2.0;
const NEAR_TOP_LINES: f32 = 5.0;
const NEAR_TOP_RATIO: f32 = 0.2;
const REVEAL_LEFT_ROOM: f32 = 30.0;
const REVEAL_RIGHT_ROOM: f32 = 15.0;
pub(crate) const PREVIEW_OPACITY: f32 = 0.7;
pub(crate) const FOLD_PLACEHOLDER: &str = "\u{22EF}";
pub(crate) const FOLD_PLACEHOLDER_MARGIN_EM: f32 = 0.2;

#[derive(Debug, Clone, PartialEq)]
pub struct EditorGeometry {
    pub rect: Rect,
    pub content_rect: Rect,
    pub gutter_rect: Rect,
    pub line_height: f32,
    pub visible_rows: Range<usize>,
    pub scroll: Vec2,
    pub minimap_rect: Option<Rect>,
    /// The sticky scroll lines over the top of the editor (a monaco overlay widget), if shown.
    pub sticky_rect: Option<Rect>,
    pub(crate) rows: Arc<[Row]>,
}

pub(crate) fn caret_rect(rows: &[Row], rect: Rect, line_height: f32, byte: usize) -> Option<Rect> {
    let shown =
        |row: &&Row| row.origin.y + line_height > rect.top() && row.origin.y < rect.bottom();
    let composed = rows
        .iter()
        .rev()
        .filter(shown)
        .find(|row| row.composed_left(byte).is_some());
    let row = composed.or_else(|| {
        rows.iter().filter(shown).find(|row| {
            let bytes = &row.segment.bytes;
            bytes.start <= byte
                && (byte < bytes.end
                    || (byte == bytes.end
                        && (!row.wraps || row.text.injection_anchor(byte - bytes.start))))
        })
    })?;
    Some(Rect::from_x_y_ranges(
        Rangef::point(row.caret_rect(byte).left()),
        Rangef::new(row.origin.y, row.origin.y + line_height),
    ))
}

impl EditorGeometry {
    fn row_band(&self, row: &Row) -> Rangef {
        Rangef::new(row.origin.y, row.origin.y + self.line_height)
    }

    fn shown_rows(&self) -> impl Iterator<Item = &Row> {
        self.rows.iter().filter(|row| {
            let band = self.row_band(row);
            band.max > self.rect.top() && band.min < self.rect.bottom()
        })
    }

    pub fn scroll_anchor(&self) -> Option<(usize, f32)> {
        self.shown_rows()
            .next()
            .map(|row| (row.segment.bytes.start, row.origin.y - self.rect.top()))
    }

    pub fn caret_rect(&self, byte: usize) -> Option<Rect> {
        caret_rect(&self.rows, self.rect, self.line_height, byte)
    }

    /// The bytes of the visual row [`Self::caret_rect`] finds `byte` on.
    pub(crate) fn row_bytes(&self, byte: usize) -> Option<Range<usize>> {
        let top = self.caret_rect(byte)?.top();
        self.rows
            .iter()
            .find(|row| {
                let bytes = &row.segment.bytes;
                row.origin.y == top && bytes.start <= byte && byte <= bytes.end
            })
            .map(|row| row.segment.bytes.clone())
    }

    pub fn range_rects(&self, bytes: Range<usize>) -> Vec<Rect> {
        self.shown_rows()
            .filter_map(|row| {
                row.extent(&bytes)
                    .map(|extent| Rect::from_x_y_ranges(extent, self.row_band(row)))
            })
            .collect()
    }

    pub fn byte_at(&self, position: Pos2) -> Option<usize> {
        if !self.content_rect.contains(position) {
            return None;
        }
        self.rows
            .iter()
            .find(|row| {
                let band = self.row_band(row);
                band.min <= position.y && position.y < band.max
            })
            .filter(|row| {
                !row.hint_rects(true)
                    .iter()
                    .any(|(_, rect)| rect.contains(position))
            })
            .map(|row| row.byte_at(position))
    }

    pub fn context_menu_byte_at(&self, position: Pos2, document_end: usize) -> Option<usize> {
        if !self.content_rect.contains(position)
            || self
                .sticky_rect
                .is_some_and(|sticky| sticky.contains(position))
        {
            return None;
        }
        if let Some(byte) = self.byte_at(position) {
            return Some(byte);
        }
        self.shown_rows().last().and_then(|row| {
            (row.segment.bytes.end == document_end && position.y >= row.origin.y + self.line_height)
                .then_some(document_end)
        })
    }

    /// The color decorator swatches shown in the content area: the byte where each color
    /// starts, its RGBA and the swatch box.
    pub fn color_swatches(&self) -> Vec<(usize, [u8; 4], Rect)> {
        self.shown_rows()
            .flat_map(Row::swatches)
            .filter(|(_, _, rect)| self.content_rect.intersects(*rect))
            .collect()
    }

    pub fn content_byte_at(&self, position: Pos2) -> Option<usize> {
        if !self.content_rect.contains(position) {
            return None;
        }
        self.shown_rows()
            .find(|row| {
                let band = self.row_band(row);
                band.min <= position.y
                    && position.y < band.max
                    && row.caret_rect(row.segment.bytes.start).left() <= position.x
                    && position.x < row.caret_rect(row.segment.bytes.end).left()
                    && !row
                        .hint_rects(true)
                        .iter()
                        .any(|(_, rect)| rect.contains(position))
            })
            .map(|row| row.byte_at(position))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Row {
    pub(crate) index: usize,
    pub(crate) segment: RowSegment,
    pub(crate) wraps: bool,
    pub(crate) heads_hidden_lines: bool,
    pub(crate) line_number: usize,
    pub(crate) text: RowText,
    pub(crate) origin: Pos2,
    pub(crate) half_leading: f32,
    pub(crate) galley: Arc<Galley>,
    injection_carets: Vec<(usize, f32)>,
    swatches: Vec<(usize, [u8; 4], Rect)>,
}

#[derive(Clone, Copy)]
pub(crate) struct RowLayout<'a> {
    pub(crate) painter: &'a Painter,
    pub(crate) document: &'a DocumentSnapshot,
    pub(crate) display: &'a DisplayMap,
    pub(crate) appearance: &'a EditorAppearance,
    pub(crate) half_leading: f32,
    pub(crate) tab_size: u32,
    pub(crate) tokens: Option<EditorTokens<'a>>,
    pub(crate) preview_styles: &'a [crate::editor_completion::PreviewStyle],
    pub(crate) preview_colors: crate::editor_completion::PreviewColors,
    pub(crate) hint_colors: Option<crate::editor_inlay_hints::Colors>,
    pub(crate) bold_family: Option<&'a FontFamily>,
    pub(crate) decorations: &'a [FrameDecoration],
    pub(crate) brackets: Option<(
        &'a taide_native_editor::bracket_model::BracketModel,
        &'a crate::editor_brackets::EditorBracketColors,
    )>,
    pub(crate) semantic: Option<SemanticRows<'a>>,
}

pub(crate) type SemanticRows<'a> = (
    &'a taide_native_editor::semantic_tokens::Layer,
    &'a [taide_native_editor::line_tokens::TokenStyle;
            taide_native_editor::semantic_tokens::TARGET_COUNT],
);

impl RowLayout<'_> {
    fn highlight_tail(
        &self,
        text: &mut RowText,
        segment: &RowSegment,
        tokens: EditorTokens<'_>,
        tail: &JoinedTail,
    ) {
        let line_start = self.document.rope.line_to_byte(tail.line);
        let first = tail.start_byte.max(segment.bytes.start);
        let spans = tokens.lines.spans(tail.line).as_chunks::<SPAN_FIELDS>().0;
        for (index, [start, style]) in spans.iter().enumerate() {
            let end = spans
                .get(index + 1)
                .map_or(segment.bytes.end, |[next, _]| line_start + *next as usize)
                .min(segment.bytes.end);
            let start = (line_start + *start as usize).max(first);
            if start < end {
                let chars = text.display_char(start - segment.bytes.start)
                    ..text.display_char(end - segment.bytes.start);
                text.restyle(chars, tokens.styles.style(*style));
            }
        }
    }

    fn shown_bytes(&self, bytes: &Range<usize>) -> Vec<Range<usize>> {
        let mut shown = Vec::with_capacity(1);
        let mut start = bytes.start;
        let compositions = self.display.compositions();
        let first = compositions.partition_point(|composed| composed.replace.end <= bytes.start);
        for composed in &compositions[first..] {
            if composed.replace.start >= bytes.end {
                break;
            }
            if start < composed.replace.start {
                shown.push(start..composed.replace.start);
            }
            start = composed.replace.end;
        }
        if start < bytes.end || shown.is_empty() {
            shown.push(start..bytes.end.max(start));
        }
        shown
    }

    pub(crate) fn row(&self, index: usize, origin: Pos2) -> Row {
        let segment = self.display.segment(self.document, index);
        let is_composing = !self.display.compositions().is_empty();
        let shown_bytes = self.shown_bytes(&segment.bytes);
        let columns = RowColumns {
            tab_size: self.tab_size,
            start_column: self.display.row_start_column(index),
            indent_columns: segment.indent_columns,
        };
        let mut text = self.display.row_projection(index).map_or_else(
            || {
                let source = Cow::from(self.document.rope.byte_slice(segment.bytes.clone()));
                RowText::expanded(&source, columns, self.appearance.foreground)
            },
            |projection| RowText::projected(projection, columns, self.appearance.foreground),
        );
        let row_tokens = self.tokens.map(|tokens| RowTokens {
            spans: tokens.lines.spans(segment.line),
            styles: tokens.styles,
            row_start_byte: segment
                .bytes
                .start
                .saturating_sub(self.document.rope.line_to_byte(segment.line)),
        });
        if let Some(tokens) = row_tokens {
            text.highlight(tokens);
        }
        if let Some(tokens) = self.tokens {
            for tail in self.display.joined_tails(segment.line) {
                self.highlight_tail(&mut text, &segment, tokens, tail);
            }
        }
        if let Some((layer, styles)) = self.semantic {
            for (token, shown) in shown_bytes.iter().flat_map(|shown| {
                layer
                    .intersecting(shown.clone())
                    .map(move |token| (token, shown))
            }) {
                let start = token.bytes.start.max(shown.start);
                let end = token.bytes.end.min(shown.end);
                let chars = text.display_char(start - segment.bytes.start)
                    ..text.display_char(end - segment.bytes.start);
                text.restyle(chars, styles[token.target.index()]);
            }
        }
        if is_composing {
            text.style_compositions(row_tokens);
        }
        if let Some((model, colors)) = self.brackets {
            for (bracket, shown) in shown_bytes.iter().flat_map(|shown| {
                model
                    .brackets_in(shown.clone())
                    .iter()
                    .filter(|bracket| bracket.colorized)
                    .map(move |bracket| (bracket, shown))
            }) {
                let start = bracket.bytes.start.max(shown.start);
                let end = bracket.bytes.end.min(shown.end);
                let chars = text.display_char(start - segment.bytes.start)
                    ..text.display_char(end - segment.bytes.start);
                text.decorate(
                    chars,
                    RowInlineStyle {
                        foreground: Some(if bracket.invalid {
                            colors.unexpected
                        } else {
                            colors.palette[bracket.level % colors.palette.len()]
                        }),
                        underline: None,
                    },
                );
            }
        }
        for decoration in self.decorations {
            let DecorationKind::Inline(inline) = decoration.kind else {
                continue;
            };
            let style = RowInlineStyle {
                foreground: inline.foreground.map(color32),
                underline: inline
                    .underline
                    .filter(|underline| underline.kind == UnderlineKind::Straight)
                    .map(|underline| color32(underline.color)),
            };
            let start = decoration.bytes.start.max(segment.bytes.start);
            let end = decoration.bytes.end.min(segment.bytes.end);
            if start >= end || style == RowInlineStyle::default() {
                continue;
            }
            let row_char = |byte: usize| text.display_char(byte - segment.bytes.start);
            let chars = row_char(start)..row_char(end);
            text.decorate(chars, style);
        }
        if self.display.row_projection(index).is_some() {
            let tokens = self
                .preview_styles
                .iter()
                .find(|style| style.line == segment.line && !style.short)
                .and_then(|style| style.tokens.as_deref())
                .map(|tokens| RowTokens {
                    spans: tokens.lines.spans(0),
                    styles: &tokens.styles,
                    row_start_byte: 0,
                });
            let is_syntax_highlighted = !self
                .preview_styles
                .iter()
                .any(|style| style.line == segment.line && style.short);
            let foreground = if is_syntax_highlighted {
                self.appearance.foreground.gamma_multiply(PREVIEW_OPACITY)
            } else {
                self.preview_colors.foreground
            };
            text.style_injections(foreground, tokens, is_syntax_highlighted);
            {
                text.injection_background = self.preview_colors.background;
                text.injection_border = self.preview_colors.border;
                text.injection_foreground = self.preview_colors.foreground;
                for (index, byte) in text.model_bytes.iter().enumerate() {
                    text.injection_dotted[index] = text.injected[index]
                        && self.preview_styles.iter().any(|style| {
                            style.line == segment.line
                                && (style.short
                                    || style
                                        .short_anchors
                                        .contains(&(*byte as usize + segment.bytes.start)))
                        });
                }
            }
        }
        if !self.display.inlay_hints().is_empty() {
            let fallback = crate::editor_inlay_hints::Style {
                foreground: self.appearance.muted,
                background: Color32::TRANSPARENT,
            };
            let colors = self
                .hint_colors
                .unwrap_or(crate::editor_inlay_hints::Colors {
                    default: fallback,
                    type_hint: fallback,
                    parameter: fallback,
                });
            let character = crate::editor_inlay_hints::PADDING_CHARACTER;
            let spacing = (self.appearance.font.size / crate::editor_inlay_hints::PADDING_DIVISOR)
                .floor()
                - advance_width(self.painter, &self.appearance.font, character);
            text.style_hints(self.display.inlay_hints(), &colors, spacing);
        }
        if !self.display.color_swatches().is_empty() {
            let size = self.appearance.font.size;
            text.style_swatches(
                size * crate::editor_color_decorators::ADVANCE_EM
                    - advance_width(
                        self.painter,
                        &self.appearance.font,
                        crate::editor_color_decorators::CHARACTER,
                    ),
            );
        }
        let job = text.styled_layout_job(&self.appearance.font, self.bold_family);
        let mut injection_carets = Vec::new();
        for (index, (byte, injected)) in text.model_bytes.iter().zip(&text.injected).enumerate() {
            if !injected
                || (is_composing && text.composed_chars(*byte as usize).is_some())
                || injection_carets
                    .last()
                    .is_some_and(|(source, _)| *source == *byte as usize)
            {
                continue;
            }
            let hint_end = text
                .hints
                .iter()
                .zip(&text.model_bytes)
                .enumerate()
                .filter(|(_, (hint, source))| hint.is_some() && *source == byte)
                .map(|(index, _)| index + 1)
                .max();
            let index = hint_end.unwrap_or_else(|| text.display_char(*byte as usize).min(index));
            let boundary = job
                .text
                .char_indices()
                .nth(index)
                .map_or(job.text.len(), |(byte, _)| byte);
            let mut prefix = job.clone();
            prefix.text.truncate(boundary);
            prefix
                .sections
                .retain(|section| section.byte_range.start < egui::text::ByteIndex(boundary));
            for section in &mut prefix.sections {
                section.byte_range.end =
                    section.byte_range.end.min(egui::text::ByteIndex(boundary));
            }
            let galley = self.painter.layout_job(prefix);
            injection_carets.push((
                *byte as usize,
                galley.pos_from_cursor(CCursor::new(index)).left(),
            ));
        }
        let galley = self.painter.layout_job(job);
        let compositions = self.display.compositions();
        let first =
            compositions.partition_point(|composed| composed.replace.start < segment.bytes.start);
        for composed in &compositions[first..] {
            if composed.replace.start > segment.bytes.end {
                break;
            }
            let byte = composed.replace.start - segment.bytes.start;
            if let Some(chars) = text.composed_chars(byte) {
                injection_carets.push((byte, text.leading_edge(&galley, chars.end)));
            }
        }
        injection_carets.sort_by_key(|(byte, _)| *byte);
        let swatches = text
            .swatch_chars()
            .map(|(char_index, color)| {
                (
                    segment.bytes.start + text.model_bytes[char_index] as usize,
                    color,
                    crate::editor_color_decorators::swatch_box(
                        text.leading_edge(&galley, char_index),
                        galley.rect.center().y,
                        self.appearance.font.size,
                    ),
                )
            })
            .collect();
        Row {
            index,
            wraps: index + 1 < self.display.rows_of_line(segment.line).end,
            heads_hidden_lines: self
                .display
                .hidden_lines_at(
                    self.display
                        .joined_tails(segment.line)
                        .last()
                        .map_or(segment.line, |tail| tail.line)
                        + 1,
                )
                .is_some(),
            line_number: segment.line + 1 - self.display.joined_lines_before(segment.line),
            segment,
            text,
            origin,
            half_leading: self.half_leading,
            galley,
            injection_carets,
            swatches,
        }
    }
}

impl Row {
    /// The color decorator swatches of the row: source byte of the color, RGBA and screen box.
    pub(crate) fn swatches(&self) -> impl Iterator<Item = (usize, [u8; 4], Rect)> + '_ {
        let origin = self.text_origin().to_vec2();
        self.swatches
            .iter()
            .map(move |(byte, color, rect)| (*byte, *color, rect.translate(origin)))
    }

    pub(crate) fn hint_rects(&self, include_padding: bool) -> Vec<(usize, Rect)> {
        let mut result = Vec::new();
        let mut first = self.text.indent_chars;
        while first + 1 < self.text.model_bytes.len() {
            let Some(index) = self.text.hints[first] else {
                first += 1;
                continue;
            };
            if !include_padding && self.text.hint_padding[first] {
                first += 1;
                continue;
            }
            let mut end = first + 1;
            while end + 1 < self.text.model_bytes.len()
                && self.text.hints[end] == Some(index)
                && (include_padding || !self.text.hint_padding[end])
            {
                end += 1;
            }
            let origin = self.text_origin();
            let left = origin.x + self.text.leading_edge(&self.galley, first);
            let right = origin.x + self.text.leading_edge(&self.galley, end);
            result.push((
                index,
                Rect::from_min_max(
                    pos2(left, origin.y + self.galley.rect.top()),
                    pos2(right, origin.y + self.galley.rect.bottom()),
                ),
            ));
            first = end;
        }
        result
    }

    pub(crate) fn text_origin(&self) -> Pos2 {
        pos2(self.origin.x, self.origin.y + self.half_leading)
    }

    pub(crate) fn caret(&self, byte: usize) -> Rect {
        let local = byte.saturating_sub(self.segment.bytes.start);
        let rect = self
            .galley
            .pos_from_cursor(CCursor::new(self.text.display_char(local)));
        self.injection_carets
            .binary_search_by_key(&local, |(source, _)| *source)
            .map_or(rect, |index| {
                let (_, x) = self.injection_carets[index];
                rect.translate(vec2(x - rect.left(), 0.0))
            })
    }

    /// The left edge of the text composed at `byte`, in the row where that text starts or goes on.
    pub(crate) fn composed_left(&self, byte: usize) -> Option<f32> {
        let chars = self
            .text
            .composed_chars(byte.checked_sub(self.segment.bytes.start)?)?;
        Some(
            self.text_origin().x
                + self
                    .galley
                    .pos_from_cursor(CCursor::new(chars.start))
                    .left(),
        )
    }

    pub(crate) fn caret_rect(&self, byte: usize) -> Rect {
        self.caret(byte).translate(self.text_origin().to_vec2())
    }

    pub(crate) fn byte_at(&self, position: Pos2) -> usize {
        let cursor = self.galley.cursor_from_pos(vec2(
            position.x - self.origin.x,
            self.galley.rect.center().y,
        ));
        (self.segment.bytes.start + self.text.model_byte(cursor.index.0))
            .min(self.segment.bytes.end)
    }

    pub(crate) fn fold_placeholder_left(&self, appearance: &EditorAppearance) -> f32 {
        self.caret_rect(self.segment.bytes.end).left()
            + FOLD_PLACEHOLDER_MARGIN_EM * appearance.font.size
    }

    pub(crate) fn extent(&self, bytes: &Range<usize>) -> Option<Rangef> {
        let start = bytes.start.max(self.segment.bytes.start);
        let end = bytes.end.min(self.segment.bytes.end);
        if start >= end {
            return None;
        }
        let extent = Rangef::new(self.caret_rect(start).left(), self.caret_rect(end).left());
        (extent.span() > 0.0).then_some(extent)
    }
}

/// How far below the top of its line box a row's galley starts, so that the baseline lands on the
/// pixel CSS rounds the middle of the line box to.
pub(crate) fn half_leading(painter: &Painter, appearance: &EditorAppearance) -> f32 {
    let galley = painter.layout_no_wrap(
        TYPICAL_HALF_WIDTH_CHARACTER.into(),
        appearance.font.clone(),
        Color32::PLACEHOLDER,
    );
    let Some(glyph) = galley.rows.first().and_then(|row| row.row.glyphs.first()) else {
        return 0.0;
    };
    let baseline = (appearance.line_height - glyph.font_height) / LEADING_SIDES + glyph.font_ascent;
    baseline.round_to_pixels(painter.pixels_per_point()) - glyph.pos.y
}

/// Monaco's `typicalHalfwidthCharacterWidth`.
pub(crate) fn half_width(painter: &Painter, appearance: &EditorAppearance) -> f32 {
    advance_width(painter, &appearance.font, TYPICAL_HALF_WIDTH_CHARACTER)
}

pub(crate) fn full_width(painter: &Painter, appearance: &EditorAppearance) -> f32 {
    advance_width(painter, &appearance.font, TYPICAL_FULL_WIDTH_CHARACTER)
        .max(FALLBACK_CHARACTER_WIDTH)
}

fn advance_width(painter: &Painter, font: &FontId, character: char) -> f32 {
    painter
        .layout_no_wrap(character.into(), font.clone(), Color32::PLACEHOLDER)
        .rows
        .first()
        .and_then(|row| row.row.glyphs.first())
        .map_or(0.0, |glyph| glyph.advance_width)
}

pub(crate) fn wrap_settings(
    painter: &Painter,
    appearance: &EditorAppearance,
    content_width: f32,
    vertical_scrollbar_width: f32,
    tab_size: u32,
) -> WrapSettings {
    let measured = [TYPICAL_HALF_WIDTH_CHARACTER, TYPICAL_FULL_WIDTH_CHARACTER]
        .map(|character| advance_width(painter, &appearance.font, character));
    let [half_width, full_width] = if measured
        .iter()
        .any(|width| *width <= UNREADABLE_CHARACTER_WIDTH)
    {
        measured.map(|width| width.max(FALLBACK_CHARACTER_WIDTH))
    } else {
        measured
    };
    let viewport_column =
        ((content_width - vertical_scrollbar_width - WRAP_CURSOR_ROOM) / half_width).floor();
    WrapSettings {
        wrap_column: viewport_column.max(1.0) as u32,
        tab_size,
        full_width_columns: f64::from(full_width) / f64::from(half_width),
        wrapping_indent: WrappingIndent::Same,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RevealPlace {
    Nearest,
    Center,
    CenterIfOutside,
    NearTopIfOutside,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct RevealedRows {
    pub rows: Rangef,
    pub place: RevealPlace,
    pub is_minimal: bool,
    pub has_many_cursors: bool,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct RevealViewport {
    pub top: f32,
    pub height: f32,
    pub line_height: f32,
    pub has_sticky_scroll: bool,
}

impl RevealViewport {
    pub(crate) fn scroll_top(&self, revealed: RevealedRows) -> Option<f32> {
        let mut above = 0.0;
        let mut below = 0.0;
        if !revealed.is_minimal {
            let surrounding = if self.has_sticky_scroll {
                MAX_STICKY_LINES
            } else {
                0.0
            };
            let context = (self.height / self.line_height / VIEWPORT_SIDES).min(surrounding);
            above = context * self.line_height;
            below = (context - 1.0).max(0.0) * self.line_height;
            if revealed.place == RevealPlace::Nearest {
                below += self.line_height;
            }
        }
        let target = Rangef::new(revealed.rows.min - above, revealed.rows.max + below);
        let viewport = Rangef::new(self.top, self.top + self.height);
        if target.span() > self.height {
            return (!revealed.has_many_cursors).then_some(target.min);
        }
        let is_inside = viewport.min <= target.min && target.max <= viewport.max;
        Some(match revealed.place {
            RevealPlace::Nearest => minimum_scrolling(viewport, target),
            RevealPlace::CenterIfOutside | RevealPlace::NearTopIfOutside if is_inside => self.top,
            RevealPlace::Center | RevealPlace::CenterIfOutside => {
                target.center() - self.height / VIEWPORT_SIDES
            }
            RevealPlace::NearTopIfOutside => {
                let gap = (NEAR_TOP_LINES * self.line_height).max(self.height * NEAR_TOP_RATIO);
                (target.min - gap).max(target.max - self.height)
            }
        })
    }
}

pub(crate) fn scroll_x_revealing(
    scroll_x: f32,
    target: Rangef,
    text_width: f32,
    is_minimal: bool,
) -> f32 {
    let target = if is_minimal {
        Rangef::new(target.min, target.max + CURSOR_STROKE)
    } else {
        Rangef::new(
            (target.min - REVEAL_LEFT_ROOM).max(0.0),
            target.max + REVEAL_RIGHT_ROOM,
        )
    };
    minimum_scrolling(Rangef::new(scroll_x, scroll_x + text_width), target)
}

fn minimum_scrolling(viewport: Rangef, target: Rangef) -> f32 {
    if target.min < viewport.min || target.span() >= viewport.span() {
        return target.min;
    }
    if target.max > viewport.max {
        return target.max - viewport.span();
    }
    viewport.min
}
