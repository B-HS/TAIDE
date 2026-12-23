use egui::emath::GuiRounding;
use egui::text::{LayoutJob, TextFormat};
use egui::{
    self, Align, Color32, CornerRadius, FontFamily, FontId, Layout, Pos2, Rect, Stroke, Ui,
};
use taide_model::{
    error::{AppError, AppResult},
    locale::ResolvedLocale,
    theme::ResolvedTheme,
};

use crate::{
    font_families, line_text,
    presentation::{color, message, parse_color},
    theme_editor_tokens::TERMINAL,
    ui_tokens::{RADIUS_SM, paint_disc},
};

const FONT: f32 = 12.0;
const LINE_HEIGHT: f32 = 16.0;
const BORDER: f32 = 1.0;
const SIDES: f32 = 2.0;
const RADIUS: u8 = 6;
const INNER_RADIUS: u8 = 5;
const TAB_RADIUS: u8 = 4;
const TAB_STRIP_PADDING: i8 = 4;
const TAB_SPACING: f32 = 1.0;
const TAB_X: f32 = 8.0;
const TAB_Y: f32 = 4.0;
const TAB_INDICATOR: f32 = 2.0;
const TAB_CORNER_STEPS: usize = 6;
const DIRTY_SIZE: f32 = 6.0;
const TAB_GAP: f32 = 6.0;
const EDITOR_PADDING: i8 = 12;
const TERMINAL_Y: i8 = 8;
const TERMINAL_GAP: f32 = 8.0;
const LINE_GAP: f32 = 2.0;
const INDENT: f32 = 16.0;
const CURSOR_SIZE: egui::Vec2 = egui::vec2(6.0, 14.0);
const ANSI_COUNT: usize = 16;
const ANSI_COLUMNS: usize = 8;
const ANSI_GAP: f32 = 4.0;
const ANSI_SIZE: f32 = 12.0;

struct Tab {
    label: String,
    fill: Color32,
    foreground: Color32,
    indicator: Option<Color32>,
    dirty: Option<Color32>,
}

fn format(family: FontFamily, color: Color32) -> TextFormat {
    TextFormat {
        font_id: FontId::new(FONT, family),
        line_height: Some(LINE_HEIGHT),
        color,
        ..Default::default()
    }
}

fn top_corners(radius: u8) -> CornerRadius {
    CornerRadius {
        nw: radius,
        ne: radius,
        ..CornerRadius::ZERO
    }
}

fn below_indicator(tab: Rect) -> Vec<Pos2> {
    let reach = egui::vec2(f32::from(TAB_RADIUS), f32::from(TAB_RADIUS) - TAB_INDICATOR);
    let base = tab.top() + f32::from(TAB_RADIUS);
    let corner = |step: usize| {
        let angle = step as f32 / TAB_CORNER_STEPS as f32 * std::f32::consts::FRAC_PI_2;
        egui::vec2(reach.x * (1.0 - angle.cos()), reach.y * angle.sin())
    };
    let left = (0..=TAB_CORNER_STEPS)
        .map(corner)
        .map(|offset| egui::pos2(tab.left() + offset.x, base - offset.y));
    let right = (0..=TAB_CORNER_STEPS)
        .rev()
        .map(corner)
        .map(|offset| egui::pos2(tab.right() - offset.x, base - offset.y));
    left.chain(right)
        .chain([tab.right_bottom(), tab.left_bottom()])
        .collect()
}

fn show_tab(ui: &mut Ui, tab: Tab) {
    let text = format(FontFamily::Proportional, tab.foreground);
    let job = LayoutJob::single_section(tab.label.clone(), text);
    let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
    let lead = tab.dirty.map_or(0.0, |_| DIRTY_SIZE + TAB_GAP);
    let border = tab.indicator.map_or(0.0, |_| TAB_INDICATOR);
    let size = egui::vec2(
        TAB_X * SIDES + lead + galley.size().x,
        TAB_Y * SIDES + LINE_HEIGHT + border,
    );
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, &tab.label));
    let rect = rect.round_to_pixels(ui.pixels_per_point());
    let painter = ui.painter();
    let corners = top_corners(TAB_RADIUS);
    match tab.indicator {
        Some(indicator) => {
            painter.rect_filled(rect, corners, indicator);
            painter.add(egui::Shape::convex_polygon(
                below_indicator(rect),
                tab.fill,
                Stroke::NONE,
            ));
        }
        None => {
            painter.rect_filled(rect, corners, tab.fill);
        }
    }
    let line = rect.min + egui::vec2(TAB_X, TAB_Y + border);
    if let Some(dirty) = tab.dirty {
        let center = line + egui::vec2(DIRTY_SIZE, LINE_HEIGHT) / SIDES;
        paint_disc(painter, center, DIRTY_SIZE / SIDES, dirty);
    }
    line_text::paint(
        painter,
        line + egui::vec2(lead, 0.0),
        galley,
        tab.foreground,
    );
}

pub fn show(
    ui: &mut Ui,
    theme: &ResolvedTheme,
    locale: &ResolvedLocale,
) -> AppResult<Vec<crate::tooltip_trigger::Trigger>> {
    let mut tooltips = Vec::new();
    let border = color(theme, "app.border")?;
    let tab_background = color(theme, "tabBar.background")?;
    let tab_active = color(theme, "tabBar.tabActiveBackground")?;
    let tab_inactive = color(theme, "tabBar.tabInactiveBackground")?;
    let active_text = color(theme, "tabBar.tabActiveForeground")?;
    let inactive_text = color(theme, "tabBar.tabInactiveForeground")?;
    let indicator = color(theme, "tabBar.tabActiveIndicator")?;
    let dirty = color(theme, "tabBar.dirtyDot")?;
    let editor = color(theme, "editor.background")?;
    let foreground = color(theme, "editor.foreground")?;
    let success = color(theme, "statusIndicator.success")?;
    let terminal = |key: &str| -> AppResult<Color32> {
        let value = theme.terminal.get(key).ok_or_else(|| {
            AppError::Internal(format!("native terminal preview token missing: {key}"))
        })?;
        parse_color(value, key)
    };
    let terminal_background = terminal("background")?;
    let terminal_foreground = terminal("foreground")?;
    let cursor = terminal("cursor")?;
    let ansi = TERMINAL[..ANSI_COUNT]
        .iter()
        .map(|key| terminal(key))
        .collect::<AppResult<Vec<_>>>()?;
    let syntax = theme
        .syntax
        .iter()
        .map(|(key, style)| parse_color(&style.fg, key).map(|color| (key.clone(), color)))
        .collect::<AppResult<std::collections::BTreeMap<_, _>>>()?;
    let width = (ui.available_width() - BORDER * SIDES).max(0.0);
    egui::Frame::NONE
        .stroke(Stroke::new(BORDER, border))
        .corner_radius(RADIUS)
        .show(ui, |ui| {
            ui.set_width(width);
            ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
            egui::Frame::NONE
                .fill(tab_background)
                .corner_radius(top_corners(INNER_RADIUS))
                .inner_margin(egui::Margin {
                    bottom: 0,
                    ..egui::Margin::same(TAB_STRIP_PADDING)
                })
                .show(ui, |ui| {
                    let size = egui::vec2(
                        ui.available_width(),
                        TAB_INDICATOR + TAB_Y * SIDES + LINE_HEIGHT,
                    );
                    let layout = Layout::left_to_right(Align::Center);
                    ui.allocate_ui_with_layout(size, layout, |ui| {
                        ui.set_min_size(size);
                        ui.spacing_mut().item_spacing.x = TAB_SPACING;
                        show_tab(
                            ui,
                            Tab {
                                label: message(locale, "themeEditor.previewEditorTab", &[]),
                                fill: tab_active,
                                foreground: active_text,
                                indicator: Some(indicator),
                                dirty: Some(dirty),
                            },
                        );
                        show_tab(
                            ui,
                            Tab {
                                label: message(locale, "themeEditor.previewTerminalTab", &[]),
                                fill: tab_inactive,
                                foreground: inactive_text,
                                indicator: None,
                                dirty: None,
                            },
                        );
                    });
                });
            let code = |ui: &mut Ui, indent: f32, pieces: &[(&str, &str)]| {
                let mut job = LayoutJob::default();
                for (index, (token, text)) in pieces.iter().enumerate() {
                    let style = theme.syntax.get(*token);
                    let family = if style.is_some_and(|style| style.bold) {
                        font_families::code_bold(ui)
                    } else {
                        FontFamily::Monospace
                    };
                    let color = syntax.get(*token).copied().unwrap_or(foreground);
                    job.append(
                        text,
                        if index == 0 { indent } else { 0.0 },
                        TextFormat {
                            italics: style.is_some_and(|style| style.italic),
                            ..format(family, color)
                        },
                    );
                }
                ui.add(line_text::Label::new(job).extend());
            };
            egui::Frame::NONE
                .fill(editor)
                .inner_margin(EDITOR_PADDING)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = LINE_GAP;
                    code(
                        ui,
                        0.0,
                        &[
                            ("keyword", "const"),
                            ("", " "),
                            ("variable", "greeting"),
                            ("", " = "),
                            ("string", "'taide'"),
                        ],
                    );
                    code(
                        ui,
                        0.0,
                        &[
                            ("keyword", "function"),
                            ("", " "),
                            ("function", "render"),
                            ("punctuation", "("),
                            ("parameter", "props"),
                            ("punctuation", ")"),
                            ("", " {"),
                        ],
                    );
                    code(ui, INDENT, &[("decorator", "@decorator")]);
                    let comment = message(locale, "themeEditor.previewCommentText", &[]);
                    code(ui, INDENT, &[("comment", &format!("// {comment}"))]);
                    code(
                        ui,
                        INDENT,
                        &[("keyword", "return"), ("", " "), ("number", "42")],
                    );
                    code(ui, 0.0, &[("", "}")]);
                });
            egui::Frame::NONE
                .fill(terminal_background)
                .corner_radius(CornerRadius {
                    sw: INNER_RADIUS,
                    se: INNER_RADIUS,
                    ..CornerRadius::ZERO
                })
                .inner_margin(egui::Margin::symmetric(EDITOR_PADDING, TERMINAL_Y))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = TERMINAL_GAP;
                    let mut prompt = LayoutJob::default();
                    for (key, color) in [
                        ("themeEditor.previewTerminalPrompt", success),
                        ("themeEditor.previewTerminalCommand", terminal_foreground),
                    ] {
                        let text = message(locale, key, &[]);
                        let separator = if prompt.is_empty() { "" } else { " " };
                        let text = format!("{separator}{text}");
                        prompt.append(&text, 0.0, format(FontFamily::Monospace, color));
                    }
                    ui.add(line_text::Label::new(prompt).extend());
                    let (rect, _) = ui.allocate_exact_size(CURSOR_SIZE, egui::Sense::hover());
                    ui.painter().rect_filled(rect, 0, cursor);
                    let rows = ANSI_COUNT.div_ceil(ANSI_COLUMNS) as f32;
                    let size = egui::vec2(
                        ui.available_width(),
                        rows * (ANSI_SIZE + ANSI_GAP) - ANSI_GAP,
                    );
                    let (grid, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                    let period = (size.x + ANSI_GAP) / ANSI_COLUMNS as f32;
                    for (index, color) in ansi.into_iter().enumerate() {
                        let (row, column) = (index / ANSI_COLUMNS, index % ANSI_COLUMNS);
                        let offset =
                            egui::vec2(column as f32 * period, row as f32 * (ANSI_SIZE + ANSI_GAP));
                        let cell =
                            Rect::from_min_size(grid.min + offset, egui::Vec2::splat(ANSI_SIZE))
                                .round_to_pixels(ui.pixels_per_point());
                        let id = ui.id().with(("ansi", index));
                        let response = ui.interact(cell, id, egui::Sense::hover());
                        ui.painter().rect_filled(cell, RADIUS_SM, color);
                        tooltips.push(crate::tooltip_trigger::Trigger {
                            response,
                            label: TERMINAL[index].into(),
                            align: egui::RectAlign::TOP,
                            focus_target: None,
                        });
                    }
                });
        });
    Ok(tooltips)
}
