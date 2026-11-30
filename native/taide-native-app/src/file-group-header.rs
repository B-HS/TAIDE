use eframe::egui::{self, Color32, FontId, Rect, Ui, Vec2, pos2};
use taide_model::error::AppResult;

use crate::explorer::PaintIcon;
use crate::problems_icons::Glyph;

const TEXT_SIZE: f32 = 12.0;
const GAP: f32 = 4.0;
const CHEVRON_SIZE: f32 = 12.0;
const FILE_ICON_SIZE: f32 = 14.0;

/// The body of `file-group-header.tsx` (36 lines): chevron, file type icon, file name, its path,
/// and the result count pushed to the right with `ml-auto`.
pub(crate) struct Header<'a> {
    pub(crate) name: &'a str,
    pub(crate) path: &'a str,
    pub(crate) count: usize,
    pub(crate) is_expanded: bool,
    pub(crate) file_icon: Glyph,
    pub(crate) file_color: Color32,
}

pub(crate) struct Colors {
    pub(crate) foreground: Color32,
    pub(crate) muted: Color32,
}

/// Paints `header` inside `content`, the body box left after the row padding and the optional
/// checkbox: `gap-1` between the items, a 12px chevron turned 90 degrees when expanded, a 14px file
/// icon, the `font-medium` name and the muted path truncated on one line, and the muted count at
/// the right edge.
pub(crate) fn paint(
    ui: &Ui,
    content: Rect,
    header: &Header<'_>,
    colors: &Colors,
    icons: &mut impl PaintIcon<Glyph>,
) -> AppResult<()> {
    let middle = content.center().y;
    let chevron = Rect::from_center_size(
        pos2(content.left() + CHEVRON_SIZE / 2.0, middle),
        Vec2::splat(CHEVRON_SIZE),
    );
    icons.paint(
        ui,
        chevron,
        Glyph::ChevronRight,
        colors.foreground,
        if header.is_expanded {
            std::f32::consts::FRAC_PI_2
        } else {
            0.0
        },
    )?;
    let file_icon = Rect::from_center_size(
        pos2(chevron.right() + GAP + FILE_ICON_SIZE / 2.0, middle),
        Vec2::splat(FILE_ICON_SIZE),
    );
    icons.paint(ui, file_icon, header.file_icon, header.file_color, 0.0)?;
    let font = FontId::proportional(TEXT_SIZE);
    let count = header.count.to_string();
    let count_width = ui
        .painter()
        .layout_no_wrap(count.clone(), font.clone(), colors.muted)
        .size()
        .x;
    ui.painter().text(
        pos2(content.right(), middle),
        egui::Align2::RIGHT_CENTER,
        &count,
        font.clone(),
        colors.muted,
    );
    let mut text = Rect::from_min_max(
        pos2(file_icon.right() + GAP, content.top()),
        pos2(
            (content.right() - count_width - GAP).max(file_icon.right()),
            content.bottom(),
        ),
    );
    let name_width = paint_line(
        ui,
        text,
        header.name,
        FontId::new(TEXT_SIZE, crate::ui_fonts::medium(ui)),
        colors.foreground,
    );
    text.min.x = (text.min.x + name_width + GAP).min(text.max.x);
    paint_line(ui, text, header.path, font, colors.muted);
    Ok(())
}

fn paint_line(ui: &Ui, rect: Rect, text: &str, font: FontId, color: Color32) -> f32 {
    let text = text.split_ascii_whitespace().collect::<Vec<_>>().join(" ");
    let mut job = egui::text::LayoutJob::simple(text, font, color, rect.width().max(0.0));
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let galley = ui.painter().layout_job(job);
    let width = galley.size().x;
    let position = rect.left_center() - egui::vec2(0.0, galley.size().y / 2.0);
    ui.painter()
        .with_clip_rect(rect.intersect(ui.clip_rect()))
        .galley(position, galley, color);
    width
}

/// The `role=button aria-expanded` node of the header body.
pub(crate) fn describe(ui: &Ui, response: &egui::Response, label: &str, is_expanded: bool) {
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), label)
    });
    ui.ctx()
        .accesskit_node_builder(response.id, |node| node.set_expanded(is_expanded));
}

#[cfg(test)]
#[path = "file-group-header-tests.rs"]
mod tests;
