use egui::accesskit::{Role, Toggled};
use egui::{Id, Rect, Response, Ui};

use crate::ui_tokens::{BORDER_WIDTH, TRANSITION_SECONDS, Tokens, enabled_color};

pub const WIDTH: f32 = 32.0;
pub const HEIGHT: f32 = 18.4;
pub const THUMB: f32 = 16.0;

const HALF: f32 = 0.5;

/// Paints the Radix switch of `switch.tsx` in `rect`: the `primary`/`input` track, the
/// `background` thumb sliding over `TRANSITION_SECONDS`, `opacity-50` when disabled and the
/// focus-visible ring.
pub fn paint(ui: &Ui, rect: Rect, id: Id, checked: bool, enabled: bool, is_focus_visible: bool) {
    let tokens = Tokens::resolve(ui.ctx());
    let progress =
        ui.ctx()
            .animate_bool_with_time(id.with("ui-switch-thumb"), checked, TRANSITION_SECONDS);
    let radius = rect.height() * HALF;
    let track = if checked {
        tokens.primary
    } else {
        tokens.input
    };
    ui.painter()
        .rect_filled(rect, radius, enabled_color(track, enabled));
    let travel = rect.width() - THUMB - BORDER_WIDTH * 2.0;
    let center = egui::pos2(
        rect.left() + BORDER_WIDTH + THUMB * HALF + travel * progress,
        rect.center().y,
    );
    ui.painter().circle_filled(
        center,
        THUMB * HALF,
        enabled_color(tokens.background, enabled),
    );
    if is_focus_visible {
        crate::ui_focus::paint_ring(ui, rect, radius, tokens.ring, tokens.focus_halo());
    }
}

/// Exposes `response` as the Radix `role="switch"` with `aria-checked`.
pub fn describe(ui: &Ui, response: &Response, checked: bool, label: &str) {
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_role(Role::Switch);
        node.set_label(label);
        node.set_toggled(if checked {
            Toggled::True
        } else {
            Toggled::False
        });
    });
}

#[cfg(test)]
#[path = "ui-switch-tests.rs"]
mod tests;
