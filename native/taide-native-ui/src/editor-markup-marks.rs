use egui::emath::GuiRounding;
use egui::{Color32, Pos2, Rect, Shape, Stroke, Ui, Vec2, WidgetInfo, WidgetType};
use taide_native_editor::documentation::ListMarkerStyle;

pub(super) const CHECKBOX_SIZE: f32 = 12.0;

const CHECKBOX_DESCENT: f32 = 2.0;
const CHECKED_CORNER_EXPONENT: f32 = 2.45;
const UNCHECKED_CORNER_EXPONENT: f32 = 2.7;
const CHECKBOX_OUTLINE_POINTS: usize = 48;
const CHECKED_FILL: Color32 = Color32::from_rgb(248, 248, 248);
const CHECK_COLOR: Color32 = Color32::from_rgb(136, 136, 136);
const CHECK_WIDTH: f32 = 1.25;
const CHECK_POINTS: [[f32; 2]; 3] = [[2.9, 6.1], [5.2, 8.8], [9.0, 3.2]];
const UNCHECKED_SIZE: f32 = 9.8;
const UNCHECKED_RING_ALPHA: u8 = 64;
const BULLET_OFFSET: f32 = 16.0;
const BULLET_RISE: f32 = 7.0;
const BULLET_SIZE: f32 = 5.0;
const BULLET_STROKE: f32 = 1.0;

fn superellipse(center: Pos2, size: f32, exponent: f32, fill: Color32) -> Shape {
    let radius = size / 2.0;
    let axis = |value: f32| value.signum() * value.abs().powf(2.0 / exponent) * radius;
    let points = (0..CHECKBOX_OUTLINE_POINTS)
        .map(|index| {
            let angle = std::f32::consts::TAU * index as f32 / CHECKBOX_OUTLINE_POINTS as f32;
            center + egui::vec2(axis(angle.cos()), axis(angle.sin()))
        })
        .collect();
    Shape::convex_polygon(points, fill, Stroke::NONE)
}

fn paint_checkbox(ui: &Ui, rect: Rect, is_checked: bool) {
    if !is_checked {
        let ring = Color32::from_black_alpha(UNCHECKED_RING_ALPHA);
        for (size, fill) in [(CHECKBOX_SIZE, ring), (UNCHECKED_SIZE, Color32::WHITE)] {
            ui.painter().add(superellipse(
                rect.center(),
                size,
                UNCHECKED_CORNER_EXPONENT,
                fill,
            ));
        }
        return;
    }
    ui.painter().add(superellipse(
        rect.center(),
        CHECKBOX_SIZE,
        CHECKED_CORNER_EXPONENT,
        CHECKED_FILL,
    ));
    ui.painter().add(Shape::line(
        CHECK_POINTS
            .map(|[x, y]| rect.min + egui::vec2(x, y))
            .to_vec(),
        Stroke::new(CHECK_WIDTH, CHECK_COLOR),
    ));
}

/// A disabled `<input type=checkbox>` as WebKit draws it on macOS: a white 12 by 12 control whatever
/// the theme, with a gray check. It takes its own size in the layout.
pub(super) fn checkbox(ui: &mut Ui, is_checked: bool) {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(CHECKBOX_SIZE), egui::Sense::hover());
    response.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, false, is_checked, ""));
    if ui.is_rect_visible(rect) {
        paint_checkbox(ui, rect, is_checked);
    }
}

/// [`checkbox`] in the text line whose baseline is at `position`, which is its left edge.
pub(super) fn checkbox_on_line(ui: &mut Ui, position: Pos2, is_checked: bool) {
    let rect = Rect::from_min_size(
        position + egui::vec2(0.0, CHECKBOX_DESCENT - CHECKBOX_SIZE),
        Vec2::splat(CHECKBOX_SIZE),
    )
    .round_to_pixels(ui.pixels_per_point());
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("task-prefix")
            .max_rect(rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    checkbox(&mut child, is_checked);
}

/// Whether WebKit draws the list marker as a shape instead of text.
pub(super) fn is_bullet(style: ListMarkerStyle) -> bool {
    matches!(
        style,
        ListMarkerStyle::Disc | ListMarkerStyle::Circle | ListMarkerStyle::Square
    )
}

/// The marker WebKit draws outside a list item whose content starts at `position` on the baseline of
/// its first line. `label` is the marker character it reads out.
pub(super) fn bullet(ui: &Ui, position: Pos2, style: ListMarkerStyle, label: &str, color: Color32) {
    let rect = Rect::from_min_size(
        position - egui::vec2(BULLET_OFFSET, BULLET_RISE),
        Vec2::splat(BULLET_SIZE),
    )
    .round_to_pixels(ui.pixels_per_point());
    let response = ui.interact(rect, ui.unique_id().with("bullet"), egui::Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Label, ui.is_enabled(), label));
    if !ui.is_rect_visible(rect) {
        return;
    }
    let radius = BULLET_SIZE / 2.0;
    match style {
        ListMarkerStyle::Circle => {
            ui.painter().rect_stroke(
                rect,
                radius,
                Stroke::new(BULLET_STROKE, color),
                egui::StrokeKind::Inside,
            );
        }
        ListMarkerStyle::Square => {
            ui.painter()
                .rect_filled(rect, egui::CornerRadius::ZERO, color);
        }
        _ => crate::ui_tokens::paint_disc(ui.painter(), rect.center(), radius, color),
    }
}
