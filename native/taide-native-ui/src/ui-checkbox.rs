use egui::{Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui, WidgetInfo, WidgetType};

use crate::ui_tokens::{BORDER_WIDTH, RADIUS_XS, Tokens, enabled_color};

pub const SIZE: f32 = 14.0;
pub const ICON_SIZE: f32 = 12.0;

const LUCIDE_VIEWBOX: f32 = 24.0;
const LUCIDE_STROKE: f32 = 2.0;
const LUCIDE_CHECK: [[f32; 2]; 3] = [[4.0, 12.0], [9.0, 17.0], [20.0, 6.0]];

/// Paints the Radix checkbox of `checkbox.tsx` in `rect`: an `input` bordered box, or a
/// `primary` box with the lucide `check` in `primary-foreground`, `opacity-50` when disabled and
/// the focus-visible ring.
pub fn paint(ui: &Ui, rect: Rect, checked: bool, enabled: bool, is_focus_visible: bool) {
    let tokens = Tokens::resolve(ui.ctx());
    let painter = ui.painter();
    if checked {
        painter.rect_filled(rect, RADIUS_XS, enabled_color(tokens.primary, enabled));
        let icon = Rect::from_center_size(rect.center(), egui::Vec2::splat(ICON_SIZE));
        let scale = ICON_SIZE / LUCIDE_VIEWBOX;
        let points = LUCIDE_CHECK
            .map(|[x, y]| icon.min + egui::vec2(x * scale, y * scale))
            .to_vec();
        painter.add(Shape::line(
            points,
            Stroke::new(
                LUCIDE_STROKE * scale,
                enabled_color(tokens.primary_foreground, enabled),
            ),
        ));
    } else {
        painter.rect_stroke(
            rect,
            RADIUS_XS,
            Stroke::new(BORDER_WIDTH, enabled_color(tokens.input, enabled)),
            StrokeKind::Inside,
        );
    }
    if is_focus_visible {
        crate::ui_focus::paint_ring(ui, rect, RADIUS_XS, tokens.ring, tokens.focus_halo());
    }
}

/// Exposes `response` as a checkbox named `label` with its checked state.
pub fn describe(response: &Response, checked: bool, label: &str) {
    response.widget_info(|| {
        WidgetInfo::selected(WidgetType::Checkbox, response.enabled(), checked, label)
    });
}

/// Lays out a 14px checkbox; the caller toggles its state when the response is clicked.
pub fn show(ui: &mut Ui, checked: bool, enabled: bool, label: &str) -> Response {
    let response = ui
        .add_enabled_ui(enabled, |ui| {
            ui.allocate_exact_size(egui::Vec2::splat(SIZE), Sense::click())
                .1
        })
        .inner;
    paint(
        ui,
        response.rect,
        checked,
        enabled,
        crate::ui_focus::is_visible(ui, &response),
    );
    describe(&response, checked, label);
    response
}

#[cfg(test)]
#[path = "ui-checkbox-tests.rs"]
mod tests;
