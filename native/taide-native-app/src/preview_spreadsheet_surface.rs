use std::sync::Arc;

use eframe::egui::emath::GuiRounding;
use eframe::egui::{self, Color32, FontId, Id, Rect, Stroke, Ui, pos2, vec2};
use taide_model::ids::TabId;
use taide_model::locale::ResolvedLocale;
use taide_native_ui::line_text;
use taide_native_ui::lucide_icons::Lucide;
use taide_native_ui::ui_tokens::Tokens;

use crate::presentation::message;
use crate::preview_spreadsheet::{Cell, Workbook};
use crate::preview_spreadsheet_cache::Cache;

const TEXT_SIZE: f32 = 12.0;
const LINE_HEIGHT: f32 = 16.0;
const PADDING_X: f32 = 8.0;
const PADDING_Y: f32 = 4.0;
const HEADER_PADDING_X: i8 = 8;
const HEADER_PADDING_Y: i8 = 4;
const HEADER_BORDER: i8 = 1;
const NOTICE_PADDING_X: i8 = 12;
const GAP: f32 = 4.0;
const BORDER: f32 = 1.0;
const TABLE_MARGIN: egui::Margin = egui::Margin {
    right: BORDER as i8,
    bottom: BORDER as i8,
    ..egui::Margin::ZERO
};
const CORNER: f32 = 4.0;

pub struct Appearance {
    pub status: crate::preview_status::Appearance,
    pub header: Color32,
    pub selected_background: Color32,
    pub selected_foreground: Color32,
    pub inactive_foreground: Color32,
    pub hover: Color32,
    pub cell_border: Color32,
    pub warning: Color32,
}

pub fn sheet_id(viewport: egui::ViewportId, tab: &TabId, index: usize) -> Id {
    Id::new(("native-spreadsheet-sheet", viewport, tab, index))
}

fn nowrap(text: &str) -> String {
    let mut output = String::with_capacity(text.len());
    let mut pending_space = false;
    for character in text.chars() {
        if matches!(character, ' ' | '\t' | '\r' | '\n' | '\u{c}') {
            pending_space = !output.is_empty();
            continue;
        }
        if pending_space {
            output.push(' ');
            pending_space = false;
        }
        output.push(character);
    }
    output
}

fn line(ui: &Ui, text: &str, color: Color32) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple(
        nowrap(text),
        FontId::proportional(TEXT_SIZE),
        color,
        f32::INFINITY,
    );
    for section in &mut job.sections {
        section.format.line_height = Some(LINE_HEIGHT);
    }
    ui.painter().layout_job(job)
}

fn empty(ui: &mut Ui, locale: &ResolvedLocale, appearance: &Appearance, key: &str) {
    crate::preview_status::show_empty(ui, locale, &appearance.status, Lucide::TableProperties, key);
}

fn widths(
    ui: &Ui,
    cache: &mut Cache,
    workbook: &Arc<Workbook>,
    tab: &TabId,
    selected: usize,
) -> Arc<Vec<f32>> {
    if let Some(widths) = cache.column_widths(tab, selected) {
        return widths;
    }
    let sheet = &workbook.sheets[selected];
    let mut widths = vec![PADDING_X * 2.0 + BORDER; sheet.rows.first().map_or(0, Vec::len)];
    for row in &sheet.rows {
        for (index, cell) in row.iter().enumerate() {
            if matches!(cell, Cell::Null) {
                continue;
            }
            let text = line(ui, &cell.display(), Color32::WHITE);
            widths[index] = widths[index].max(text.size().x.ceil() + PADDING_X * 2.0 + BORDER);
        }
    }
    let widths = Arc::new(widths);
    cache.set_column_widths(tab, selected, widths.clone());
    widths
}

fn column_lines(widths: &[f32], available: f32, pixels_per_point: f32) -> Vec<f32> {
    let natural = widths.iter().sum::<f32>();
    let scale = if natural > 0.0 {
        ((available - BORDER) / natural).max(1.0)
    } else {
        1.0
    };
    let mut edge = 0.0;
    std::iter::once(edge)
        .chain(widths.iter().map(|width| {
            edge += width * scale;
            edge.round_to_pixels(pixels_per_point)
        }))
        .collect()
}

pub fn show(
    ui: &mut Ui,
    cache: &mut Cache,
    tab: &TabId,
    path: &str,
    file_name: &str,
    locale: &ResolvedLocale,
    appearance: &Appearance,
) -> bool {
    cache.ensure(tab, path);
    ui.painter().rect_filled(
        ui.max_rect(),
        egui::CornerRadius::ZERO,
        appearance.status.background,
    );
    ui.scope(|ui| {
        ui.visuals_mut().override_text_color = Some(appearance.status.foreground);
        ui.spacing_mut().item_spacing.y = 0.0;
        if let Some(failure) = cache.error(tab) {
            return crate::preview_status::show(
                ui,
                tab,
                Some(failure),
                file_name,
                locale,
                &appearance.status,
                "preview.spreadsheet.loadFailed",
            );
        }
        let Some(workbook) = cache.workbook(tab).cloned() else {
            return false;
        };
        if workbook.sheets.is_empty() {
            empty(ui, locale, appearance, "preview.spreadsheet.noSheets");
            return false;
        }
        let selected = cache.selected(tab).unwrap_or_default();
        egui::Frame::NONE
            .fill(appearance.header)
            .inner_margin(egui::Margin {
                bottom: HEADER_BORDER,
                ..egui::Margin::ZERO
            })
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.x = GAP;
                taide_native_ui::ui_scroll::show_default(
                    ui,
                    ("native-spreadsheet-sheet-scroll", tab),
                    taide_native_ui::ui_scroll::Orientation::Horizontal,
                    egui::ScrollArea::horizontal().content_margin(egui::Margin::symmetric(
                        HEADER_PADDING_X,
                        HEADER_PADDING_Y,
                    )),
                    |ui| {
                        ui.horizontal(|ui| {
                            for (index, sheet) in workbook.sheets.iter().enumerate() {
                                let is_selected = index == selected;
                                let foreground = if is_selected {
                                    appearance.selected_foreground
                                } else {
                                    appearance.inactive_foreground
                                };
                                let text = line(ui, &sheet.name, foreground);
                                let (_, rect) = ui.allocate_space(vec2(
                                    text.size().x + PADDING_X * 2.0,
                                    LINE_HEIGHT + PADDING_Y * 2.0,
                                ));
                                let response = ui.interact(
                                    rect,
                                    sheet_id(ui.ctx().viewport_id(), tab, index),
                                    egui::Sense::click(),
                                );
                                response.widget_info(|| {
                                    egui::WidgetInfo::selected(
                                        egui::WidgetType::SelectableLabel,
                                        ui.is_enabled(),
                                        is_selected,
                                        &sheet.name,
                                    )
                                });
                                ui.ctx().accesskit_node_builder(response.id, |node| {
                                    node.set_role(egui::accesskit::Role::Tab);
                                    node.set_selected(is_selected);
                                    node.clear_toggled();
                                });
                                if is_selected {
                                    ui.painter().rect_filled(
                                        rect,
                                        CORNER,
                                        appearance.selected_background,
                                    );
                                } else if response.hovered() {
                                    ui.painter().rect_filled(rect, CORNER, appearance.hover);
                                }
                                taide_native_ui::ui_focus::paint_outline(
                                    ui,
                                    &response,
                                    rect,
                                    CORNER,
                                    Tokens::resolve(ui.ctx()).ring,
                                );
                                line_text::paint(
                                    ui.painter(),
                                    rect.min + vec2(PADDING_X, PADDING_Y),
                                    text,
                                    foreground,
                                );
                                if response.clicked() && cache.select(tab, index) {
                                    ui.ctx().request_repaint();
                                }
                            }
                            ui.ctx().accesskit_node_builder(ui.id(), |node| {
                                node.set_role(egui::accesskit::Role::TabList)
                            });
                        });
                    },
                );
            });
        ui.painter().hline(
            ui.min_rect().x_range(),
            ui.min_rect().bottom() - BORDER / 2.0,
            Stroke::new(BORDER, appearance.status.border),
        );
        let sheet = &workbook.sheets[selected];
        if sheet.truncated {
            egui::Frame::NONE
                .fill(appearance.header)
                .inner_margin(egui::Margin {
                    bottom: HEADER_PADDING_Y + HEADER_BORDER,
                    ..egui::Margin::symmetric(NOTICE_PADDING_X, HEADER_PADDING_Y)
                })
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.add(
                        line_text::Label::new(
                            egui::RichText::new(message(
                                locale,
                                "preview.spreadsheet.truncatedNotice",
                                &[
                                    ("shown", &sheet.rows.len().to_string()),
                                    ("total", &sheet.total_row_count.to_string()),
                                ],
                            ))
                            .size(TEXT_SIZE)
                            .line_height(Some(LINE_HEIGHT))
                            .color(appearance.warning),
                        )
                        .wrap(),
                    );
                });
            ui.painter().hline(
                ui.min_rect().x_range(),
                ui.min_rect().bottom() - BORDER / 2.0,
                Stroke::new(BORDER, appearance.status.border),
            );
        }
        if sheet.rows.is_empty() {
            empty(ui, locale, appearance, "preview.spreadsheet.emptySheet");
            return false;
        }
        let widths = widths(ui, cache, &workbook, tab, selected);
        let columns = column_lines(&widths, ui.available_width(), ui.pixels_per_point());
        let width = columns.last().copied().unwrap_or_default();
        let row_height = LINE_HEIGHT + PADDING_Y * 2.0 + BORDER;
        taide_native_ui::ui_scroll::show_rows(
            ui,
            (
                "native-spreadsheet-table-scroll",
                tab,
                cache.scroll_generation(tab),
            ),
            taide_native_ui::ui_scroll::Orientation::Both,
            egui::ScrollArea::both().content_margin(TABLE_MARGIN),
            row_height,
            sheet.rows.len(),
            |ui, range| {
                ui.set_min_width(width);
                ui.spacing_mut().item_spacing.y = 0.0;
                for row_index in range {
                    let (_, rect) = ui.allocate_space(vec2(width, row_height));
                    if row_index % 2 == 1 {
                        ui.painter()
                            .rect_filled(rect, egui::CornerRadius::ZERO, appearance.header);
                    }
                    let is_last = row_index + 1 == sheet.rows.len();
                    let bottom = is_last.then_some(rect.bottom());
                    for top in std::iter::once(rect.top()).chain(bottom) {
                        ui.painter().rect_filled(
                            Rect::from_min_size(
                                pos2(rect.left(), top),
                                vec2(width + BORDER, BORDER),
                            ),
                            egui::CornerRadius::ZERO,
                            appearance.cell_border,
                        );
                    }
                    for column in &columns {
                        let line = Rect::from_min_size(
                            pos2(rect.left() + column, rect.top()),
                            vec2(BORDER, row_height),
                        );
                        if line.intersects(ui.clip_rect()) {
                            ui.painter().rect_filled(
                                line,
                                egui::CornerRadius::ZERO,
                                appearance.cell_border,
                            );
                        }
                    }
                    for (column, cell) in sheet.rows[row_index].iter().enumerate() {
                        let cell_rect = Rect::from_min_max(
                            pos2(rect.left() + columns[column], rect.top()),
                            pos2(rect.left() + columns[column + 1], rect.bottom()),
                        );
                        if !cell_rect.intersects(ui.clip_rect()) {
                            continue;
                        }
                        let text = line(ui, &cell.display(), appearance.status.foreground);
                        let response = ui.interact(
                            cell_rect,
                            Id::new((
                                "native-spreadsheet-cell",
                                ui.ctx().viewport_id(),
                                tab,
                                row_index,
                                column,
                            )),
                            egui::Sense::hover(),
                        );
                        response.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::WidgetType::Label,
                                ui.is_enabled(),
                                text.text(),
                            )
                        });
                        ui.ctx().accesskit_node_builder(response.id, |node| {
                            node.set_role(egui::accesskit::Role::Cell);
                            node.set_row_index(row_index);
                            node.set_column_index(column);
                        });
                        line_text::paint(
                            ui.painter(),
                            cell_rect.min + vec2(BORDER + PADDING_X, BORDER + PADDING_Y),
                            text,
                            appearance.status.foreground,
                        );
                    }
                }
                ui.ctx().accesskit_node_builder(ui.id(), |node| {
                    node.set_role(egui::accesskit::Role::Table);
                    node.set_row_count(sheet.rows.len());
                    node.set_column_count(widths.len());
                });
            },
        );
        false
    })
    .inner
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spreadsheet_빈_화면은_원본_preview_status처럼_아이콘과_글을_영역_가로세로_가운데에_둔다() {
        let context = egui::Context::default();
        let locale = ResolvedLocale {
            id: "en".into(),
            name: "English".into(),
            warnings: Vec::new(),
            messages: Default::default(),
        };
        let gray = Color32::from_rgb(140, 140, 140);
        let appearance = Appearance {
            status: crate::preview_status::Appearance {
                background: Color32::BLACK,
                border: gray,
                foreground: Color32::from_rgb(220, 220, 220),
                muted: gray,
            },
            header: gray,
            selected_background: gray,
            selected_foreground: gray,
            inactive_foreground: gray,
            hover: gray,
            cell_border: gray,
            warning: gray,
        };
        let mut failures = Vec::new();
        for area in [
            egui::Rect::from_min_size(egui::pos2(40.0, 60.0), vec2(900.0, 600.0)),
            egui::Rect::from_min_size(egui::pos2(10.0, 20.0), vec2(320.0, 100.0)),
        ] {
            let mut output = egui::FullOutput::default();
            for _ in 0..2 {
                output = context.run_ui(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            vec2(1000.0, 700.0),
                        )),
                        ..Default::default()
                    },
                    |ui| {
                        ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
                            empty(ui, &locale, &appearance, "preview.spreadsheet.emptySheet")
                        });
                    },
                );
                output.textures_delta.clear();
            }
            failures.extend(
                taide_native_ui::button_audit::empty_state_findings(&output, area)
                    .into_iter()
                    .map(|finding| format!("{area:?}: {finding}")),
            );
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }
}
