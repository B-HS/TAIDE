use std::sync::Arc;

use egui::emath::GuiRounding;
use egui::text::{LayoutJob, TextFormat};
use egui::{self, Color32, FontId, Galley, Id, Rect, Response, RichText, Ui, vec2};
use resvg::{tiny_skia, usvg};
use taide_model::{
    error::{AppError, AppResult},
    locale::ResolvedLocale,
    system::{SystemUsage, SystemUsageProcess, SystemUsageProcessKind},
    theme::ResolvedTheme,
};

use crate::line_text;
use crate::presentation::{color, message};
use crate::tooltips;
use crate::ui_dialog;
use crate::ui_scroll;
use crate::ui_tokens::{RADIUS_SM, Tokens};

pub const BYTES_PER_MEBIBYTE: f64 = 1024.0 * 1024.0;
pub const ICON_SIZE: f32 = 12.0;
const ICON_VIEWBOX: f32 = 24.0;
const MAX_RASTER_SIDE: f32 = 1024.0;
const STATUS_FONT: f32 = 11.0;
const STATUS_LINE_HEIGHT: f32 = 16.5;
const BUTTON_PADDING: f32 = 4.0;
const ICON_GAP: f32 = 4.0;
pub const MAX_WIDTH: f32 = 672.0;
pub const HEIGHT_RATIO: f32 = 0.7;
pub const BORDER: f32 = 1.0;
const SECTION_GAP: f32 = 16.0;
const GROUP_GAP: f32 = 12.0;
const GROUP_HEADER_GAP: f32 = 4.0;
const COLUMN_FONT: f32 = 10.0;
const PROCESS_FONT: f32 = 12.0;
const CPU_WIDTH: f32 = 64.0;
const MEMORY_WIDTH: f32 = 80.0;
const ROW_PADDING_X: f32 = 12.0;
const ROW_PADDING_Y: f32 = 4.0;
const LINE_HEIGHT: f32 = 16.0;
const COLUMN_LINE_HEIGHT: f32 = 15.0;
const TRACKING_WIDE: f32 = 0.25;
const HEADING_PADDING_X: i8 = 4;
const SCROLL_PADDING: f32 = 8.0;
pub const GROUPS: [(SystemUsageProcessKind, &str); 5] = [
    (SystemUsageProcessKind::App, "window.systemUsageKindApp"),
    (
        SystemUsageProcessKind::Terminal,
        "window.systemUsageKindTerminal",
    ),
    (SystemUsageProcessKind::Lsp, "window.systemUsageKindLsp"),
    (SystemUsageProcessKind::Agent, "window.systemUsageKindAgent"),
    (SystemUsageProcessKind::Other, "window.systemUsageKindOther"),
];

pub struct Appearance {
    pub foreground: Color32,
    pub muted: Color32,
    pub hover: Color32,
    pub focus: Color32,
    pub tooltip: tooltips::Appearance,
}

impl Appearance {
    pub fn new(theme: &ResolvedTheme) -> AppResult<Self> {
        Ok(Self {
            foreground: color(theme, "app.foreground")?,
            muted: color(theme, "appSidebar.iconDefault")?,
            hover: color(theme, "explorer.itemHover")?,
            focus: color(theme, "app.focusBorder")?,
            tooltip: tooltips::Appearance::new(theme)?,
        })
    }
}

pub struct Icon {
    tree: usvg::Tree,
    pub texture: Option<(f32, egui::TextureHandle)>,
}

impl Icon {
    pub fn new() -> AppResult<Self> {
        let options = usvg::Options {
            image_href_resolver: usvg::ImageHrefResolver {
                resolve_string: Box::new(|_, _| None),
                resolve_data: Box::new(|_, _, _| None),
            },
            ..Default::default()
        };
        Ok(Self {
            tree: usvg::Tree::from_data(
                include_bytes!("../../taide-native-app/resources/status/activity.svg"),
                &options,
            )
            .map_err(|error| AppError::Internal(format!("native system usage icon: {error}")))?,
            texture: None,
        })
    }

    pub fn prepare(&mut self, context: &egui::Context) -> AppResult<egui::TextureId> {
        let scale = context.pixels_per_point();
        if let Some((previous, texture)) = &self.texture
            && *previous == scale
        {
            return Ok(texture.id());
        }
        let pixels = (ICON_SIZE * scale).ceil();
        if !pixels.is_finite() || !(1.0..=MAX_RASTER_SIDE).contains(&pixels) {
            return Err(AppError::Internal(
                "native system usage icon scale is out of range".into(),
            ));
        }
        let side = pixels as u32;
        let mut pixmap = tiny_skia::Pixmap::new(side, side).ok_or_else(|| {
            AppError::Internal("native system usage icon allocation failed".into())
        })?;
        resvg::render(
            &self.tree,
            tiny_skia::Transform::from_scale(
                ICON_SIZE * scale / ICON_VIEWBOX,
                ICON_SIZE * scale / ICON_VIEWBOX,
            ),
            &mut pixmap.as_mut(),
        );
        let texture = context.load_texture(
            "native-system-usage-icon",
            egui::ColorImage::from_rgba_unmultiplied(
                [side as usize, side as usize],
                &pixmap.take_demultiplied(),
            ),
            egui::TextureOptions::LINEAR,
        );
        let id = texture.id();
        self.texture = Some((scale, texture));
        Ok(id)
    }
}

pub fn summary_text(locale: &ResolvedLocale, usage: &SystemUsage) -> String {
    let cpu = usage
        .cpu_percent
        .map(|cpu| format!("{:.0}", cpu.round()))
        .unwrap_or_else(|| "--".into());
    let memory = format!("{:.0}", (usage.memory_bytes / BYTES_PER_MEBIBYTE).round());
    message(
        locale,
        "window.systemUsage",
        &[("cpu", &cpu), ("memory", &memory)],
    )
}

pub fn show_status(
    ui: &mut Ui,
    locale: &ResolvedLocale,
    appearance: &Appearance,
    icon: &mut Icon,
    usage: Option<&SystemUsage>,
    tooltips: &tooltips::Provider,
) -> AppResult<Option<Response>> {
    let Some(usage) = usage else {
        return Ok(None);
    };
    let texture = icon.prepare(ui.ctx())?;
    Ok(Some(show_prepared_status(
        ui, locale, appearance, texture, usage, tooltips,
    )))
}

pub fn show_prepared_status(
    ui: &mut Ui,
    locale: &ResolvedLocale,
    appearance: &Appearance,
    texture: egui::TextureId,
    usage: &SystemUsage,
    tooltips: &tooltips::Provider,
) -> Response {
    let text = summary_text(locale, usage);
    let galley = line(
        ui,
        &text,
        TextFormat::simple(FontId::proportional(STATUS_FONT), appearance.muted),
    );
    let (id, rect) = ui.allocate_space(vec2(
        galley.size().x + ICON_SIZE + ICON_GAP + BUTTON_PADDING * 2.0,
        STATUS_LINE_HEIGHT,
    ));
    let response = ui.interact(rect, id.with("native-system-usage"), egui::Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), &text)
    });
    if response.hovered() {
        ui.painter().rect_filled(rect, RADIUS_SM, appearance.hover);
    }
    crate::ui_focus::paint_outline(ui, &response, rect, RADIUS_SM, appearance.focus);
    let icon_rect = Rect::from_min_size(
        egui::pos2(
            rect.left() + BUTTON_PADDING,
            rect.center().y - ICON_SIZE / 2.0,
        ),
        vec2(ICON_SIZE, ICON_SIZE),
    );
    ui.painter().image(
        texture,
        icon_rect.round_to_pixels(ui.pixels_per_point()),
        Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
        appearance.muted,
    );
    line_text::paint(
        ui.painter(),
        egui::pos2(
            icon_rect.right() + ICON_GAP,
            rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        appearance.muted,
    );
    tooltips.show(
        &response,
        &message(locale, "window.systemUsageHint", &[]),
        egui::RectAlign::TOP,
        &appearance.tooltip,
    );
    response
}

fn line(ui: &Ui, text: &str, format: TextFormat) -> Arc<Galley> {
    ui.fonts_mut(|fonts| fonts.layout_job(LayoutJob::single_section(text.to_owned(), format)))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Row {
    Header,
    Process,
}

impl Row {
    fn format(self, color: Color32) -> TextFormat {
        let (size, line_height) = match self {
            Self::Header => (COLUMN_FONT, COLUMN_LINE_HEIGHT),
            Self::Process => (PROCESS_FONT, LINE_HEIGHT),
        };
        TextFormat {
            line_height: Some(line_height),
            extra_letter_spacing: self.tracking(),
            ..TextFormat::simple(FontId::proportional(size), color)
        }
    }

    fn tracking(self) -> f32 {
        match self {
            Self::Header => TRACKING_WIDE,
            Self::Process => 0.0,
        }
    }

    fn height(self) -> f32 {
        match self {
            Self::Header => COLUMN_LINE_HEIGHT,
            Self::Process => LINE_HEIGHT + ROW_PADDING_Y * 2.0,
        }
    }
}

fn columns(ui: &mut Ui, appearance: &Appearance, labels: [&str; 3], row: Row) {
    let (rect, response) = ui.allocate_exact_size(
        vec2(ui.available_width(), row.height()),
        egui::Sense::hover(),
    );
    if row == Row::Process && response.hovered() {
        ui.painter().rect_filled(rect, RADIUS_SM, appearance.hover);
    }
    let content = rect.shrink2(vec2(ROW_PADDING_X, 0.0));
    let memory = Rect::from_min_max(
        egui::pos2(
            (content.right() - MEMORY_WIDTH).max(content.left()),
            content.top(),
        ),
        content.right_bottom(),
    );
    let cpu_right = (memory.left() - GROUP_GAP).max(content.left());
    let cpu = Rect::from_min_max(
        egui::pos2((cpu_right - CPU_WIDTH).max(content.left()), content.top()),
        egui::pos2(cpu_right, content.bottom()),
    );
    let label = Rect::from_min_max(
        content.left_top(),
        egui::pos2(
            (cpu.left() - GROUP_GAP).max(content.left()),
            content.bottom(),
        ),
    );
    let name = match row {
        Row::Header => row.format(appearance.muted),
        Row::Process => row.format(appearance.foreground),
    };
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(label)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
        |ui| {
            ui.set_clip_rect(ui.clip_rect().intersect(label));
            let response = ui.add(
                line_text::Label::new(LayoutJob::single_section(labels[0].to_owned(), name))
                    .truncate()
                    .selectable(false)
                    .show_tooltip_when_elided(false),
            );
            if row == Row::Process {
                response.on_hover_text(labels[0]);
            }
        },
    );
    for (bounds, text) in [(cpu, labels[1]), (memory, labels[2])] {
        let galley = line(ui, text, row.format(appearance.muted));
        line_text::paint(
            &ui.painter()
                .with_clip_rect(ui.clip_rect().intersect(bounds)),
            egui::pos2(
                bounds.right() - row.tracking() - galley.size().x,
                bounds.center().y - galley.size().y / 2.0,
            ),
            galley,
            appearance.muted,
        );
    }
}

pub fn show_detail(
    context: &egui::Context,
    locale: &ResolvedLocale,
    appearance: &Appearance,
    processes: &[SystemUsageProcess],
) -> bool {
    let title = message(locale, "window.systemUsageDetailTitle", &[]);
    let close = message(locale, "common.close", &[]);
    let margin = (f32::from(ui_dialog::PADDING) + BORDER) * 2.0;
    let height = (context.content_rect().height() * HEIGHT_RATIO - margin).max(0.0);
    ui_dialog::dialog_retained(
        context,
        Id::new("native-system-usage-detail"),
        &ui_dialog::Dialog {
            title: &title,
            description: None,
            close_label: &close,
            show_close: true,
            footer_close: false,
            max_width: MAX_WIDTH,
        },
        &Tokens::resolve(context),
        true,
        |ui, _| {
            let used = ui.cursor().top() - ui.max_rect().top();
            let size = vec2(ui.available_width(), (height - used).max(0.0));
            ui.allocate_ui(size, |ui| {
                ui.set_min_height(size.y);
                process_list(ui, locale, appearance, processes);
            });
        },
    )
    .close
}

fn process_list(
    ui: &mut Ui,
    locale: &ResolvedLocale,
    appearance: &Appearance,
    processes: &[SystemUsageProcess],
) {
    let width = ui.available_width();
    let headers = [
        "window.systemUsageProcessColumn",
        "window.systemUsageCpuColumn",
        "window.systemUsageMemoryColumn",
    ]
    .map(|key| message(locale, key, &[]).to_uppercase());
    columns(
        ui,
        appearance,
        [&headers[0], &headers[1], &headers[2]],
        Row::Header,
    );
    let area = egui::ScrollArea::vertical()
        .max_height(ui.available_height())
        .auto_shrink([false, false]);
    ui_scroll::show(
        ui,
        "native-system-usage-processes",
        ui_scroll::Orientation::Vertical,
        area,
        |ui| {
            ui.spacing_mut().item_spacing.y = GROUP_GAP;
            ui.set_width((width - SCROLL_PADDING).max(0.0));
            if processes.is_empty() {
                ui.add_space(SECTION_GAP);
                ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                    ui.add(line_text::Label::new(
                        RichText::new(message(locale, "window.systemUsageEmpty", &[]))
                            .size(PROCESS_FONT)
                            .line_height(Some(LINE_HEIGHT))
                            .color(appearance.muted),
                    ));
                });
                return;
            }
            for (kind, key) in GROUPS {
                let rows = processes
                    .iter()
                    .filter(|process| process.kind == kind)
                    .collect::<Vec<_>>();
                if rows.is_empty() {
                    continue;
                }
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = GROUP_HEADER_GAP;
                    egui::Frame::NONE
                        .inner_margin(egui::Margin::symmetric(HEADING_PADDING_X, 0))
                        .show(ui, |ui| {
                            ui.add(line_text::Label::new(
                                RichText::new(message(locale, key, &[]).to_uppercase())
                                    .size(COLUMN_FONT)
                                    .family(crate::font_families::semibold(ui))
                                    .line_height(Some(COLUMN_LINE_HEIGHT))
                                    .extra_letter_spacing(TRACKING_WIDE)
                                    .color(appearance.muted),
                            ));
                        });
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        for process in rows {
                            ui.push_id(process.pid, |ui| {
                                let cpu = format!(
                                    "{:.0}%",
                                    process.cpu_percent.unwrap_or_default().round()
                                );
                                let memory = format!(
                                    "{:.0}MB",
                                    (process.memory_bytes / BYTES_PER_MEBIBYTE).round()
                                );
                                columns(
                                    ui,
                                    appearance,
                                    [&process.label, &cpu, &memory],
                                    Row::Process,
                                );
                            });
                        }
                    });
                });
            }
        },
    );
}

#[cfg(test)]
#[path = "system-usage-view-tests.rs"]
mod tests;
