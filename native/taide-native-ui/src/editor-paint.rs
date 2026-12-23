use std::borrow::Cow;
use std::iter::once;
use std::ops::{Range, RangeInclusive};

use egui::emath::GuiRounding;
use egui::epaint::Mesh;
use egui::{
    Align2, Color32, CornerRadius, Painter, Pos2, Rangef, Rect, Shape, Stroke, Vec2, pos2, vec2,
};
use taide_native_editor::decoration::{DecorationKind, DecorationLayer, UnderlineKind};
use taide_native_editor::document::DocumentSnapshot;
use taide_native_editor::view::{Selection, SelectionSet};

use crate::editor_geometry::{CURSOR_STROKE, FOLD_PLACEHOLDER, Row};
use crate::editor_gutter::Gutter;
use crate::editor_surface::EditorAppearance;

const SCROLLBAR_IDLE_OPACITY: f32 = 0.4;
const SCROLLBAR_ENGAGED_OPACITY: f32 = 0.7;
pub(crate) const FOLD_BACKGROUND_OPACITY: f32 = 0.3;
const FOLD_PLACEHOLDER_COLOR: Color32 = Color32::from_gray(128);
const SQUIGGLE_PERIOD: f32 = 6.0;
const SQUIGGLE_HEIGHT: f32 = 3.0;
const SQUIGGLE_TROUGH_OFFSET: f32 = 1.75;
const SQUIGGLE_CREST_OFFSET: f32 = 4.75;
const SQUIGGLE_STROKE: f32 = 1.0;
const SELECTION_RADIUS: u8 = 3;
const SELECTION_FLAT_TOLERANCE: f32 = 0.25;
const MULTIPLE_SELECTION_INSET: f32 = 1.0;
const PIXEL_CENTER: f32 = 0.5;
const SELECTION_ANCHOR_WIDTH: f32 = 2.0;
const EMPTY_DECORATION_WIDTH: f32 = 2.0;
const OUTLINE_WIDTH: f32 = 1.0;
const SELECTION_ANCHOR_COLOR: Color32 = Color32::from_rgb(0, 122, 204);

pub(crate) fn color32([red, green, blue, alpha]: [u8; 4]) -> Color32 {
    Color32::from_rgba_unmultiplied(red, green, blue, alpha)
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct FrameDecoration {
    pub(crate) z_order: u8,
    pub(crate) bytes: Range<usize>,
    pub(crate) lines: RangeInclusive<usize>,
    pub(crate) kind: DecorationKind,
}

pub(crate) fn frame_decorations(
    document: &DocumentSnapshot,
    layers: &[Cow<'_, DecorationLayer>],
    lines: Range<usize>,
) -> Vec<FrameDecoration> {
    if lines.is_empty() {
        return Vec::new();
    }
    let rope = &document.rope;
    let boundary = |byte: usize| rope.char_to_byte(rope.byte_to_char(byte.min(rope.len_bytes())));
    let shown = rope.line_to_byte(lines.start)..rope.line_to_byte(lines.end);
    layers
        .iter()
        .flat_map(|layer| {
            layer
                .intersecting(shown.clone())
                .map(|item| (layer.z_order(), item))
        })
        .map(|(z_order, item)| {
            let bytes = boundary(item.bytes.start)..boundary(item.bytes.end);
            FrameDecoration {
                z_order,
                lines: rope.byte_to_line(bytes.start)..=rope.byte_to_line(bytes.end),
                bytes,
                kind: item.kind,
            }
        })
        .collect()
}

#[derive(Clone, Copy, Default, PartialEq)]
struct RangeOverlay {
    background: Option<[u8; 4]>,
    squiggle: Option<[u8; 4]>,
    outline: Option<[u8; 4]>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Corner {
    Outer,
    Inner,
    Flat,
}

impl Corner {
    fn radius(self) -> u8 {
        match self {
            Self::Outer => SELECTION_RADIUS,
            Self::Inner | Self::Flat => 0,
        }
    }
}

/// The part of one selection on one row, with the corners `selections.js` 98-196 gives it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SelectionBand {
    row: usize,
    extent: Rangef,
    insets: [f32; 2],
    top: [Corner; 2],
    bottom: [Corner; 2],
}

fn selection_extents(
    rows: &[Row],
    bytes: &Range<usize>,
    line_end_width: f32,
) -> Vec<(usize, Rangef)> {
    let first = rows.partition_point(|row| row.segment.bytes.end < bytes.start);
    rows[first..]
        .iter()
        .take_while(|row| row.segment.bytes.start <= bytes.end)
        .filter(|row| {
            let shown = &row.segment.bytes;
            let starts_within = if row.wraps {
                bytes.start < shown.end
            } else {
                bytes.start <= shown.end
            };
            starts_within && (bytes.end > shown.start || !row.segment.is_continuation)
        })
        .map(|row| {
            let shown = &row.segment.bytes;
            let left = row.caret_rect(bytes.start.max(shown.start)).left();
            let right = row.caret_rect(bytes.end.min(shown.end)).left();
            let line_end = if bytes.end > shown.end && !row.wraps {
                line_end_width
            } else {
                0.0
            };
            (row.index, Rangef::new(left, right + line_end))
        })
        .collect()
}

pub(crate) fn selection_bands(
    rows: &[Row],
    selections: &SelectionSet,
    half_width: f32,
) -> Vec<SelectionBand> {
    let Some((first_row, last_row)) = rows.first().zip(rows.last()) else {
        return Vec::new();
    };
    let is_flat =
        |edge: f32, neighbor: f32| (edge - neighbor).abs() < half_width * SELECTION_FLAT_TOLERANCE;
    let inset = if selections.selections.len() > 1 {
        MULTIPLE_SELECTION_INSET
    } else {
        0.0
    };
    let mut bands = Vec::new();
    for selection in &selections.selections {
        let bytes = ordered(selection);
        if bytes.is_empty() {
            continue;
        }
        let extents = selection_extents(rows, &bytes, half_width);
        let continues_above = bytes.start < first_row.segment.bytes.start;
        let continues_below = bytes.end > last_row.segment.bytes.end;
        let last = extents.len().saturating_sub(1);
        for (index, (row, extent)) in extents.iter().enumerate() {
            let (left, right) = (extent.min, extent.max);
            let top = match index.checked_sub(1).map(|above| extents[above].1) {
                Some(above) => [
                    if is_flat(left, above.min) {
                        Corner::Flat
                    } else if left > above.min {
                        Corner::Inner
                    } else {
                        Corner::Outer
                    },
                    if is_flat(right, above.max) {
                        Corner::Flat
                    } else if above.min < right && right < above.max {
                        Corner::Inner
                    } else {
                        Corner::Outer
                    },
                ],
                None if continues_above => [Corner::Flat; 2],
                None => [Corner::Outer; 2],
            };
            let bottom = match extents.get(index + 1).map(|(_, below)| *below) {
                Some(below) => [
                    if is_flat(left, below.min) {
                        Corner::Flat
                    } else if below.min < left && left < below.max {
                        Corner::Inner
                    } else {
                        Corner::Outer
                    },
                    if is_flat(right, below.max) {
                        Corner::Flat
                    } else if right < below.max {
                        Corner::Inner
                    } else {
                        Corner::Outer
                    },
                ],
                None if continues_below => [Corner::Flat; 2],
                None => [Corner::Outer; 2],
            };
            if extent.span() <= 0.0 {
                continue;
            }
            bands.push(SelectionBand {
                row: *row,
                extent: *extent,
                insets: [
                    if index == 0 && !continues_above {
                        inset
                    } else {
                        0.0
                    },
                    if index > 0 && index == last && !continues_below {
                        inset
                    } else {
                        0.0
                    },
                ],
                top,
                bottom,
            });
        }
    }
    bands.sort_by_key(|band| band.row);
    bands
}

fn ordered(selection: &Selection) -> Range<usize> {
    selection.anchor.min(selection.head)..selection.anchor.max(selection.head)
}

pub(crate) struct Carets<'a> {
    pub(crate) selections: &'a SelectionSet,
    pub(crate) selection_bands: &'a [SelectionBand],
    pub(crate) head_rows: &'a [usize],
    pub(crate) primary_row: usize,
    pub(crate) primary_line: usize,
    pub(crate) highlighted_lines: &'a [usize],
    pub(crate) focused: bool,
}

pub(crate) struct Layers<'a> {
    pub(crate) painter: &'a Painter,
    pub(crate) text_painter: &'a Painter,
    pub(crate) rect: Rect,
    pub(crate) text_rect: Rect,
    pub(crate) gutter: Gutter,
    pub(crate) appearance: &'a EditorAppearance,
    pub(crate) decorations: &'a [FrameDecoration],
    pub(crate) gutter_backgrounds: &'a [(Range<usize>, Color32)],
    pub(crate) line_end_fills: &'a [(usize, Color32)],
    pub(crate) current_line_right: f32,
    pub(crate) selection: Color32,
    pub(crate) active_line_number: Color32,
}

impl Layers<'_> {
    pub(crate) fn background(&self) {
        self.painter
            .rect_filled(self.rect, 0.0, self.appearance.background);
    }

    pub(crate) fn row(&self, row: &Row, carets: &Carets<'_>) {
        self.row_background(row, carets);
        self.row_content(row, carets);
    }

    pub(crate) fn row_background(&self, row: &Row, carets: &Carets<'_>) {
        if carets
            .highlighted_lines
            .binary_search(&row.segment.line)
            .is_ok()
        {
            self.current_line(row);
        }
        let first = carets
            .selection_bands
            .partition_point(|band| band.row < row.index);
        for band in carets.selection_bands[first..]
            .iter()
            .take_while(|band| band.row == row.index)
        {
            self.selection(row, band);
        }
        if row.heads_hidden_lines {
            self.folded_background(row);
        }
        self.line_backgrounds(row);
        self.range_overlays(row);
        self.gutter_backgrounds(row);
        self.line_end_fills(row);
    }

    pub(crate) fn row_content(&self, row: &Row, carets: &Carets<'_>) {
        for (selection, head_row) in carets.selections.selections.iter().zip(carets.head_rows) {
            if carets.focused && selection.anchor == selection.head && *head_row == row.index {
                self.caret(row, selection.head);
            }
        }
        self.text(row);
        if row.segment.ends_folded {
            self.fold_placeholder(row);
        }
        self.gutter.paint_row(
            self.painter,
            self.rect.left(),
            row,
            self.appearance,
            self.decorations,
            if row.segment.line == carets.primary_line {
                self.active_line_number
            } else {
                self.appearance.muted
            },
        );
    }

    fn row_band(&self, row: &Row) -> Rangef {
        Rangef::new(row.origin.y, row.origin.y + self.appearance.line_height)
    }

    fn current_line(&self, row: &Row) {
        self.painter.rect_filled(
            Rect::from_x_y_ranges(
                Rangef::new(self.text_rect.left(), self.current_line_right),
                self.row_band(row),
            ),
            0.0,
            self.appearance.current_line,
        );
    }

    fn selection(&self, row: &Row, band: &SelectionBand) {
        let [top_inset, bottom_inset] = band.insets;
        let vertical = self.row_band(row);
        let rect = Rect::from_x_y_ranges(
            band.extent,
            Rangef::new(vertical.min + top_inset, vertical.max - bottom_inset),
        );
        let [top_left, top_right] = band.top;
        let [bottom_left, bottom_right] = band.bottom;
        self.text_painter.rect_filled(
            rect,
            CornerRadius {
                nw: top_left.radius(),
                ne: top_right.radius(),
                sw: bottom_left.radius(),
                se: bottom_right.radius(),
            },
            self.selection,
        );
        let snapped = rect.round_to_pixels(self.text_painter.pixels_per_point());
        for (corner, position, inward) in [
            (top_left, snapped.left_top(), vec2(-1.0, 1.0)),
            (top_right, snapped.right_top(), vec2(1.0, 1.0)),
            (bottom_left, snapped.left_bottom(), vec2(-1.0, -1.0)),
            (bottom_right, snapped.right_bottom(), vec2(1.0, -1.0)),
        ] {
            if corner == Corner::Inner {
                fillet(self.text_painter, position, inward, self.selection);
            }
        }
    }

    fn folded_background(&self, row: &Row) {
        self.text_painter.rect_filled(
            Rect::from_x_y_ranges(self.text_rect.x_range(), self.row_band(row)),
            0.0,
            self.appearance
                .selection
                .gamma_multiply(FOLD_BACKGROUND_OPACITY),
        );
    }

    fn fold_placeholder(&self, row: &Row) {
        self.text_painter.text(
            pos2(
                row.fold_placeholder_left(self.appearance),
                row.text_origin().y,
            ),
            Align2::LEFT_TOP,
            FOLD_PLACEHOLDER,
            self.appearance.font.clone(),
            FOLD_PLACEHOLDER_COLOR,
        );
    }

    fn line_backgrounds(&self, row: &Row) {
        for decoration in self.decorations {
            let DecorationKind::LineBackground(color) = decoration.kind else {
                continue;
            };
            if decoration.lines.contains(&row.segment.line) {
                self.text_painter.rect_filled(
                    Rect::from_x_y_ranges(self.text_rect.x_range(), self.row_band(row)),
                    0.0,
                    color32(color),
                );
            }
        }
    }

    fn gutter_backgrounds(&self, row: &Row) {
        for (lines, color) in self.gutter_backgrounds {
            if lines.contains(&row.segment.line) {
                self.painter.rect_filled(
                    Rect::from_x_y_ranges(
                        Rangef::new(self.rect.left(), self.text_rect.left()),
                        self.row_band(row),
                    ),
                    0.0,
                    *color,
                );
            }
        }
    }

    fn line_end_fills(&self, row: &Row) {
        if row.wraps {
            return;
        }
        for (byte, color) in self.line_end_fills {
            if row.segment.bytes.contains(byte) || *byte == row.segment.bytes.end {
                self.text_painter.rect_filled(
                    Rect::from_x_y_ranges(
                        Rangef::new(row.caret_rect(*byte).left(), self.text_rect.right()),
                        self.row_band(row),
                    ),
                    0.0,
                    *color,
                );
            }
        }
    }

    fn range_overlays(&self, row: &Row) {
        let mut groups: Vec<(u8, RangeOverlay, Vec<Rangef>)> = Vec::new();
        for decoration in self.decorations {
            let DecorationKind::Inline(style) = decoration.kind else {
                continue;
            };
            let overlay = RangeOverlay {
                background: style.background,
                squiggle: style
                    .underline
                    .filter(|underline| underline.kind == UnderlineKind::Squiggly)
                    .map(|underline| underline.color),
                outline: style.outline,
            };
            if overlay == RangeOverlay::default() {
                continue;
            }
            let empty_width = if overlay.background.is_some() || overlay.squiggle.is_some() {
                EMPTY_DECORATION_WIDTH
            } else {
                0.0
            };
            let extent = row.extent(&decoration.bytes);
            let extent = extent.or_else(|| {
                (decoration.bytes.is_empty()
                    && (row.segment.bytes.contains(&decoration.bytes.start)
                        || decoration.bytes.start == row.segment.bytes.end && !row.wraps))
                    .then(|| {
                        let x = row.caret_rect(decoration.bytes.start).left();
                        Rangef::new(x, x + empty_width)
                    })
            });
            let Some(extent) = extent else {
                continue;
            };
            let group = groups.iter_mut().find(|(z_order, grouped, _)| {
                *z_order == decoration.z_order && *grouped == overlay
            });
            match group {
                Some((_, _, extents)) => extents.push(extent),
                None => groups.push((decoration.z_order, overlay, vec![extent])),
            }
        }
        for (_, overlay, mut extents) in groups {
            extents.sort_by(|left, right| left.min.total_cmp(&right.min));
            let mut merged: Option<Rangef> = None;
            for extent in extents {
                match &mut merged {
                    Some(current) if extent.min <= current.max => {
                        current.max = current.max.max(extent.max);
                    }
                    _ => {
                        if let Some(finished) = merged.replace(extent) {
                            self.range_overlay(row, overlay, finished);
                        }
                    }
                }
            }
            if let Some(finished) = merged {
                self.range_overlay(row, overlay, finished);
            }
        }
    }

    fn range_overlay(&self, row: &Row, overlay: RangeOverlay, extent: Rangef) {
        let band = self.row_band(row);
        if let Some(color) = overlay.background {
            self.text_painter
                .rect_filled(Rect::from_x_y_ranges(extent, band), 0.0, color32(color));
        }
        if let Some(color) = overlay.squiggle {
            squiggle(self.text_painter, extent, band.max, color32(color));
        }
        if let Some(color) = overlay.outline {
            let inner = Rect::from_x_y_ranges(extent, band);
            let outer = inner.expand(OUTLINE_WIDTH);
            for line in [
                Rect::from_min_max(outer.min, pos2(inner.left(), outer.bottom())),
                Rect::from_min_max(pos2(inner.right(), outer.top()), outer.max),
                Rect::from_min_max(pos2(inner.left(), outer.top()), inner.right_top()),
                Rect::from_min_max(inner.left_bottom(), pos2(inner.right(), outer.bottom())),
            ] {
                if line.is_positive() {
                    self.text_painter.rect_filled(line, 0.0, color32(color));
                }
            }
        }
    }

    fn caret(&self, row: &Row, head: usize) {
        let cursor = row.caret_rect(head.min(row.segment.bytes.end));
        self.text_painter.line_segment(
            [
                pos2(cursor.left(), row.origin.y),
                pos2(cursor.left(), row.origin.y + self.appearance.line_height),
            ],
            Stroke::new(CURSOR_STROKE, self.appearance.cursor),
        );
    }

    fn text(&self, row: &Row) {
        self.text_painter.galley(
            row.text_origin(),
            row.galley.clone(),
            self.appearance.foreground,
        );
        row.text
            .paint_injections(self.text_painter, row.text_origin(), &row.galley);
        for (_, color, rect) in row.swatches() {
            crate::editor_color_decorators::paint_swatch(
                self.text_painter,
                rect,
                color,
                self.appearance.font.size,
            );
        }
    }

    pub(crate) fn selection_anchor(&self, row: &Row, byte: usize) {
        let caret = row.caret_rect(byte);
        self.text_painter.rect_filled(
            Rect::from_min_size(
                caret.min,
                vec2(SELECTION_ANCHOR_WIDTH, self.appearance.line_height),
            ),
            0.0,
            SELECTION_ANCHOR_COLOR,
        );
    }

    pub(crate) fn scrollbar_fill(&self, engaged: bool, opacity: f32) -> Color32 {
        let strength = if engaged {
            SCROLLBAR_ENGAGED_OPACITY
        } else {
            SCROLLBAR_IDLE_OPACITY
        };
        self.appearance.muted.gamma_multiply(strength * opacity)
    }
}

fn fillet(painter: &Painter, corner: Pos2, inward: Vec2, color: Color32) {
    let pixels_per_point = painter.pixels_per_point();
    let radius = f32::from(SELECTION_RADIUS) * pixels_per_point;
    let pixels = radius.ceil() as usize;
    let mut mesh = Mesh::default();
    for (column, row) in (0..pixels).flat_map(|column| (0..pixels).map(move |row| (column, row))) {
        let near = vec2(column as f32, row as f32);
        let distance = (Vec2::splat(radius - PIXEL_CENTER) - near).length();
        let coverage = (distance - radius + PIXEL_CENTER).clamp(0.0, 1.0);
        if coverage > 0.0 {
            mesh.add_colored_rect(
                Rect::from_two_pos(
                    corner + near * inward / pixels_per_point,
                    corner + (near + Vec2::splat(1.0)) * inward / pixels_per_point,
                ),
                color.gamma_multiply(coverage),
            );
        }
    }
    painter.add(Shape::mesh(mesh));
}

pub(crate) fn squiggle(painter: &Painter, extent: Rangef, bottom: f32, color: Color32) {
    let top = bottom - SQUIGGLE_HEIGHT;
    let periods = (extent.span() / SQUIGGLE_PERIOD).ceil() as usize + 1;
    let points = once(pos2(
        extent.min + SQUIGGLE_CREST_OFFSET - SQUIGGLE_PERIOD,
        top,
    ))
    .chain((0..periods).flat_map(|period| {
        let start = extent.min + period as f32 * SQUIGGLE_PERIOD;
        [
            pos2(start + SQUIGGLE_TROUGH_OFFSET, bottom),
            pos2(start + SQUIGGLE_CREST_OFFSET, top),
        ]
    }))
    .collect();
    painter
        .with_clip_rect(Rect::from_x_y_ranges(extent, Rangef::new(top, bottom)))
        .add(Shape::line(points, Stroke::new(SQUIGGLE_STROKE, color)));
}
