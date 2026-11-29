use egui::{Rect, Response, Sense, Ui, WidgetInfo, WidgetType};

use crate::ui_tokens::Tokens;

pub const MAX: f32 = 100.0;

const TRACK_OPACITY: f32 = 0.2;
const HALF: f32 = 0.5;

/// The Radix progress of `progress.tsx` across the available width: a rounded `primary/20`
/// track whose `primary` indicator covers `value` percent, exposed with its numeric range.
pub fn show(ui: &mut Ui, value: f32, height: f32) -> Response {
    let (track, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), height), Sense::hover());
    let value = if value.is_nan() {
        0.0
    } else {
        value.clamp(0.0, MAX)
    };
    let tokens = Tokens::resolve(ui.ctx());
    let radius = height * HALF;
    ui.painter()
        .rect_filled(track, radius, tokens.primary.gamma_multiply(TRACK_OPACITY));
    ui.painter().rect_filled(
        Rect::from_min_size(track.min, egui::vec2(track.width() * value / MAX, height)),
        radius,
        tokens.primary,
    );
    response.widget_info(|| {
        let mut info = WidgetInfo::new(WidgetType::ProgressIndicator);
        info.value = Some(f64::from(value));
        info
    });
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_min_numeric_value(0.0);
        node.set_max_numeric_value(f64::from(MAX));
    });
    response
}

#[cfg(test)]
#[path = "ui-progress-tests.rs"]
mod tests;
