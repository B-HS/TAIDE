use std::collections::HashMap;
use std::sync::Arc;

use egui::accesskit::Role;
use egui::{Id, Rect, Ui};
use taide_native_editor::documentation::{Alignment, Block, Inline, TableLayout};

use super::{
    CELL_BORDER, COLLAPSED_CELL_MARGIN, FONT_SIZE, InlineText, LINE_HEIGHT, cell_widths,
    inline_contents,
};
use crate::editor_markup::{Colors, Provider, TextWeight};
use crate::editor_surface::EditorAppearance;

const CENTER_FRACTION: f32 = 0.5;
const HORIZONTAL_MARGIN: f32 = (COLLAPSED_CELL_MARGIN.left + COLLAPSED_CELL_MARGIN.right) as f32;

struct Geometry {
    input: Id,
    columns: Vec<f32>,
    rows: Vec<f32>,
    caption_height: f32,
    cell_heights: Vec<Vec<f32>>,
    width: f32,
}

fn paint_edges(ui: &Ui, groups: HashMap<u32, Vec<(f32, f32)>>, vertical: bool, colors: Colors) {
    for (coordinate, mut intervals) in groups {
        intervals.sort_by(|left, right| left.0.total_cmp(&right.0));
        let mut merged = Vec::<(f32, f32)>::new();
        for (start, end) in intervals {
            if start >= end {
                continue;
            }
            if let Some(last) = merged.last_mut()
                && start <= last.1
            {
                last.1 = last.1.max(end);
                continue;
            }
            merged.push((start, end));
        }
        for (start, end) in merged {
            let coordinate = f32::from_bits(coordinate) + CELL_BORDER * CENTER_FRACTION;
            let end = end + CELL_BORDER;
            let points = if vertical {
                [egui::pos2(coordinate, start), egui::pos2(coordinate, end)]
            } else {
                [egui::pos2(start, coordinate), egui::pos2(end, coordinate)]
            };
            ui.painter()
                .line_segment(points, egui::Stroke::new(CELL_BORDER, colors.border));
        }
    }
}

fn grow(tracks: &mut [f32], required: f32) {
    if tracks.is_empty() {
        return;
    }
    let deficit = required - tracks.iter().sum::<f32>();
    if deficit <= 0.0 {
        return;
    }
    let increment = deficit / tracks.len() as f32;
    for track in tracks {
        *track += increment
    }
}

fn offsets(tracks: &[f32]) -> Vec<f32> {
    let mut total = 0.0;
    std::iter::once(0.0)
        .chain(tracks.iter().map(|size| {
            total += size;
            total
        }))
        .collect()
}

fn cell_sizes(
    ui: &Ui,
    values: &[Inline],
    blocks: Option<&[Block]>,
    appearance: &EditorAppearance,
    provider: &(impl Provider + ?Sized),
) -> (f32, f32) {
    if let Some(blocks) = blocks {
        let (min, max) = super::block_widths(ui, blocks, appearance, provider);
        return (
            min.ceil() + HORIZONTAL_MARGIN,
            max.ceil() + HORIZONTAL_MARGIN,
        );
    }
    let (min, max) = cell_widths(ui, values, appearance, provider, false);
    (min.ceil() + CELL_BORDER, max.ceil() + CELL_BORDER)
}

fn inline_image_metrics(
    contents: &[Inline],
    provider: &(impl Provider + ?Sized),
    sizes: &mut Vec<Option<[u32; 2]>>,
) {
    for value in contents {
        if let Inline::Image {
            source, dimensions, ..
        } = value
        {
            sizes.push(
                provider
                    .image_size(source, *dimensions)
                    .map(|size| [size.x.to_bits(), size.y.to_bits()]),
            );
        }
    }
}

fn block_image_metrics(
    contents: &[Block],
    provider: &(impl Provider + ?Sized),
    sizes: &mut Vec<Option<[u32; 2]>>,
) {
    for block in contents {
        match block {
            Block::Inline(values)
            | Block::Paragraph(values)
            | Block::Heading {
                contents: values, ..
            } => inline_image_metrics(values, provider, sizes),
            Block::Quote(values) | Block::Aligned { blocks: values, .. } => {
                block_image_metrics(values, provider, sizes)
            }
            Block::Details { summary, body, .. } => {
                inline_image_metrics(summary, provider, sizes);
                block_image_metrics(body, provider, sizes)
            }
            Block::List { items, .. } => {
                for item in items {
                    block_image_metrics(&item.blocks, provider, sizes)
                }
            }
            Block::Table {
                header,
                rows,
                layout,
                ..
            } => {
                for values in header.iter().chain(rows.iter().flatten()) {
                    inline_image_metrics(values, provider, sizes)
                }
                if let Some(layout) = layout {
                    inline_image_metrics(&layout.caption, provider, sizes);
                    if let Some(blocks) = &layout.caption_blocks {
                        block_image_metrics(blocks, provider, sizes)
                    }
                    for cell in layout.cells.iter().flatten() {
                        if let Some(blocks) = &cell.blocks {
                            block_image_metrics(blocks, provider, sizes)
                        }
                    }
                }
            }
            Block::Code { .. } | Block::Rule => {}
        }
    }
}

pub(super) fn align_offset(align: egui::Align, room: f32) -> f32 {
    match align {
        egui::Align::Min => 0.0,
        egui::Align::Center => room * CENTER_FRACTION,
        egui::Align::Max => room,
    }
}

struct Cell<'a> {
    id: Id,
    rect: Rect,
    values: &'a [Inline],
    blocks: Option<&'a [Block]>,
    alignment: Alignment,
    margin: egui::Margin,
    measured: bool,
}

fn contents(
    ui: &mut Ui,
    Cell {
        id,
        rect,
        values,
        blocks,
        alignment,
        margin,
        measured,
    }: Cell<'_>,
    appearance: &EditorAppearance,
    colors: Colors,
    provider: &mut (impl Provider + ?Sized),
) -> f32 {
    let (_, preferred) = cell_sizes(ui, values, blocks, appearance, provider);
    let available = (rect.width() - f32::from(margin.left) - f32::from(margin.right)).max(0.0);
    let width = if blocks.is_some() {
        available
    } else {
        (preferred - HORIZONTAL_MARGIN).min(available).max(0.0)
    };
    let align = super::text_align(alignment, ui.layout().horizontal_align());
    let offset = align_offset(align, available - width);
    let mut builder = egui::UiBuilder::new().id(id).max_rect(Rect::from_min_size(
        rect.min + egui::vec2(offset, 0.0),
        egui::vec2(
            width + f32::from(margin.left) + f32::from(margin.right),
            f32::INFINITY,
        ),
    ));
    if blocks.is_some() {
        builder = builder.layout(egui::Layout::top_down(align));
    }
    if measured {
        builder = builder.invisible()
    }
    let mut child = ui.new_child(builder);
    if !measured {
        child.set_clip_rect(rect.intersect(ui.clip_rect()))
    }
    let output = egui::Frame::new()
        .inner_margin(margin)
        .show(&mut child, |ui| {
            ui.set_width(width);
            if let Some(blocks) = blocks {
                super::blocks(ui, blocks, appearance, colors, provider);
                return;
            }
            inline_contents(
                ui,
                values,
                appearance,
                colors,
                provider,
                InlineText {
                    size: FONT_SIZE,
                    line_height: LINE_HEIGHT,
                    weight: TextWeight::Normal,
                },
            );
        });
    output.response.rect.height()
}

pub(super) fn intrinsic_widths(
    ui: &Ui,
    rows: &[Vec<Vec<Inline>>],
    layout: &TableLayout,
    appearance: &EditorAppearance,
    provider: &(impl Provider + ?Sized),
) -> Option<(Vec<f32>, Vec<f32>)> {
    if layout.cells.len() != rows.len() || layout.row_count != rows.len() {
        return None;
    }
    let mut minimum = vec![0.0f32; layout.column_count];
    let mut preferred = minimum.clone();
    for (row, cells) in rows.iter().zip(&layout.cells) {
        if row.len() != cells.len() {
            return None;
        }
        for (values, cell) in row.iter().zip(cells) {
            if cell.column_span == 0
                || cell.row_span == 0
                || cell
                    .column
                    .checked_add(cell.column_span)
                    .is_none_or(|end| end > layout.column_count)
            {
                return None;
            }
            let sizes = cell_sizes(ui, values, cell.blocks.as_deref(), appearance, provider);
            if cell.column_span == 1 {
                minimum[cell.column] = minimum[cell.column].max(sizes.0);
                preferred[cell.column] = preferred[cell.column].max(sizes.1);
            }
        }
    }
    for (row_index, (row, cells)) in rows.iter().zip(&layout.cells).enumerate() {
        for (values, cell) in row.iter().zip(cells) {
            if row_index
                .checked_add(cell.row_span)
                .is_none_or(|end| end > layout.row_count)
            {
                return None;
            }
            if cell.column_span > 1 {
                let sizes = cell_sizes(ui, values, cell.blocks.as_deref(), appearance, provider);
                grow(
                    &mut minimum[cell.column..cell.column + cell.column_span],
                    sizes.0,
                );
                grow(
                    &mut preferred[cell.column..cell.column + cell.column_span],
                    sizes.1,
                );
            }
        }
    }
    let caption = cell_sizes(
        ui,
        &layout.caption,
        layout.caption_blocks.as_deref(),
        appearance,
        provider,
    );
    let margin = HORIZONTAL_MARGIN + CELL_BORDER;
    grow(&mut minimum, (caption.0 - margin).max(0.0));
    grow(&mut preferred, (caption.1 - margin).max(0.0));
    Some((minimum, preferred))
}

pub(super) fn show(
    ui: &mut Ui,
    rows: &[Vec<Vec<Inline>>],
    layout: &TableLayout,
    appearance: &EditorAppearance,
    colors: Colors,
    provider: &mut (impl Provider + ?Sized),
) {
    let Some((minimum, preferred)) = intrinsic_widths(ui, rows, layout, appearance, provider)
    else {
        return;
    };
    ui.ctx().accesskit_node_builder(ui.unique_id(), |node| {
        node.set_role(Role::Table);
        node.set_row_count(layout.row_count);
        node.set_column_count(layout.column_count);
    });
    let caption = cell_sizes(
        ui,
        &layout.caption,
        layout.caption_blocks.as_deref(),
        appearance,
        provider,
    );
    let mut metrics = Vec::new();
    let mut image_sizes = Vec::new();
    for (row, cells) in rows.iter().zip(&layout.cells) {
        for (values, cell) in row.iter().zip(cells) {
            let sizes = cell_sizes(ui, values, cell.blocks.as_deref(), appearance, provider);
            metrics.push([sizes.0.to_bits(), sizes.1.to_bits()]);
            inline_image_metrics(values, provider, &mut image_sizes);
            if let Some(blocks) = &cell.blocks {
                block_image_metrics(blocks, provider, &mut image_sizes)
            }
        }
    }
    inline_image_metrics(&layout.caption, provider, &mut image_sizes);
    if let Some(blocks) = &layout.caption_blocks {
        block_image_metrics(blocks, provider, &mut image_sizes)
    }
    let min = minimum.iter().sum::<f32>();
    let max = preferred.iter().sum::<f32>();
    let available = ui.available_width() - CELL_BORDER;
    let widths = if max <= available {
        preferred
    } else if min >= available || max <= min {
        minimum
    } else {
        let fraction = (available - min) / (max - min);
        minimum
            .into_iter()
            .zip(preferred)
            .map(|(min, max)| (min + (max - min) * fraction).floor())
            .collect()
    };
    let input = Id::new((
        rows,
        layout,
        ui.available_width().to_bits(),
        ui.ctx().pixels_per_point().to_bits(),
        &appearance.font.family,
        metrics,
        image_sizes,
        [caption.0.to_bits(), caption.1.to_bits()],
    ));
    let owner = ui.make_persistent_id("html-table");
    let cached = ui
        .ctx()
        .data(|data| data.get_temp::<Arc<Geometry>>(owner))
        .filter(|geometry| geometry.input == input);
    let origin = ui.cursor().min;
    let geometry = cached.unwrap_or_else(|| {
        let columns = offsets(&widths);
        let mut heights = vec![0.0f32; layout.row_count];
        let mut measured = Vec::new();
        let mut cell_heights = Vec::new();
        for (row_index, (row, cells)) in rows.iter().zip(&layout.cells).enumerate() {
            let mut row_heights = Vec::new();
            for (index, (values, cell)) in row.iter().zip(cells).enumerate() {
                let width = columns[cell.column + cell.column_span] - columns[cell.column];
                let rect = Rect::from_min_size(origin, egui::vec2(width, f32::INFINITY));
                let height = contents(
                    ui,
                    Cell {
                        id: owner.with(("measure", row_index, index)),
                        rect,
                        values,
                        blocks: cell.blocks.as_deref(),
                        alignment: cell.alignment,
                        margin: COLLAPSED_CELL_MARGIN,
                        measured: true,
                    },
                    appearance,
                    colors,
                    provider,
                );
                if cell.row_span == 1 {
                    heights[row_index] = heights[row_index].max(height)
                }
                measured.push((row_index, cell.row_span, height));
                row_heights.push(height);
            }
            cell_heights.push(row_heights);
        }
        for (row, span, height) in measured {
            if span > 1 {
                grow(&mut heights[row..row + span], height)
            }
        }
        let width = if layout.column_count == 0 {
            (caption.1 - HORIZONTAL_MARGIN)
                .min(ui.available_width())
                .max((caption.0 - HORIZONTAL_MARGIN).max(0.0))
        } else {
            columns.last().copied().unwrap_or_default() + CELL_BORDER
        };
        let caption_height = if layout.caption.is_empty() && layout.caption_blocks.is_none() {
            0.0
        } else {
            contents(
                ui,
                Cell {
                    id: owner.with("caption-measure"),
                    rect: Rect::from_min_size(origin, egui::vec2(width, f32::INFINITY)),
                    values: &layout.caption,
                    blocks: layout.caption_blocks.as_deref(),
                    alignment: Alignment::Center,
                    margin: egui::Margin::ZERO,
                    measured: true,
                },
                appearance,
                colors,
                provider,
            )
        };
        let geometry = Arc::new(Geometry {
            input,
            columns,
            rows: offsets(&heights),
            caption_height,
            cell_heights,
            width,
        });
        ui.ctx()
            .data_mut(|data| data.insert_temp(owner, geometry.clone()));
        geometry
    });
    let width = geometry.width;
    let room = (ui.available_width() - width).max(0.0);
    let origin = origin + egui::vec2(align_offset(ui.layout().horizontal_align(), room), 0.0);
    let bounds_min = origin;
    if !layout.caption.is_empty() || layout.caption_blocks.is_some() {
        contents(
            ui,
            Cell {
                id: owner.with("caption"),
                rect: Rect::from_min_size(origin, egui::vec2(width, geometry.caption_height)),
                values: &layout.caption,
                blocks: layout.caption_blocks.as_deref(),
                alignment: Alignment::Center,
                margin: egui::Margin::ZERO,
                measured: false,
            },
            appearance,
            colors,
            provider,
        );
    }
    let origin = origin + egui::vec2(0.0, geometry.caption_height);
    let mut horizontal_edges = HashMap::<u32, Vec<(f32, f32)>>::new();
    let mut vertical_edges = HashMap::<u32, Vec<(f32, f32)>>::new();
    let grid_width = geometry.columns.last().copied().unwrap_or_default();
    for (row_index, (row, cells)) in rows.iter().zip(&layout.cells).enumerate() {
        let row_rect = Rect::from_min_max(
            origin + egui::vec2(0.0, geometry.rows[row_index]),
            origin + egui::vec2(grid_width, geometry.rows[row_index + 1]),
        );
        let mut row_ui = ui.new_child(
            egui::UiBuilder::new()
                .id(owner.with(("row", row_index)))
                .max_rect(row_rect),
        );
        row_ui.expand_to_include_rect(row_rect);
        row_ui
            .ctx()
            .accesskit_node_builder(row_ui.unique_id(), |node| {
                node.set_role(Role::Row);
                node.set_row_index(row_index);
            });
        for (index, (values, cell)) in row.iter().zip(cells).enumerate() {
            let column_end = cell.column + cell.column_span;
            let row_end = row_index + cell.row_span;
            let rect = Rect::from_min_max(
                origin + egui::vec2(geometry.columns[cell.column], geometry.rows[row_index]),
                origin + egui::vec2(geometry.columns[column_end], geometry.rows[row_end]),
            );
            let offset = (rect.height() - geometry.cell_heights[row_index][index]).max(0.0)
                * CENTER_FRACTION;
            let content_rect = Rect::from_min_max(rect.min + egui::vec2(0.0, offset), rect.max);
            let mut cell_ui = row_ui.new_child(
                egui::UiBuilder::new()
                    .id(owner.with(("cell", row_index, index)))
                    .max_rect(rect),
            );
            cell_ui.expand_to_include_rect(rect);
            cell_ui
                .ctx()
                .accesskit_node_builder(cell_ui.unique_id(), |node| {
                    node.set_role(if cell.header {
                        Role::ColumnHeader
                    } else {
                        Role::Cell
                    });
                    node.set_row_index(row_index);
                    node.set_column_index(cell.column);
                    node.set_row_span(cell.row_span);
                    node.set_column_span(cell.column_span);
                });
            contents(
                &mut cell_ui,
                Cell {
                    id: owner.with(("contents", row_index, index)),
                    rect: content_rect,
                    values,
                    blocks: cell.blocks.as_deref(),
                    alignment: cell.alignment,
                    margin: COLLAPSED_CELL_MARGIN,
                    measured: false,
                },
                appearance,
                colors,
                provider,
            );
            for y in [rect.top(), rect.bottom()] {
                horizontal_edges
                    .entry(y.to_bits())
                    .or_default()
                    .push((rect.left(), rect.right()));
            }
            for x in [rect.left(), rect.right()] {
                vertical_edges
                    .entry(x.to_bits())
                    .or_default()
                    .push((rect.top(), rect.bottom()));
            }
        }
    }
    paint_edges(ui, horizontal_edges, false, colors);
    paint_edges(ui, vertical_edges, true, colors);
    let border = if rows.is_empty() { 0.0 } else { CELL_BORDER };
    let height =
        geometry.caption_height + geometry.rows.last().copied().unwrap_or_default() + border;
    ui.advance_cursor_after_rect(Rect::from_min_size(bounds_min, egui::vec2(width, height)));
}
