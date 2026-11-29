use egui::epaint::Shadow;
use egui::{Color32, Frame, InnerResponse, Margin, Stroke, Ui};

use crate::ui_tokens::{BORDER_WIDTH, RADIUS_LG, Tokens};

const SHADOW_SM_OFFSET: [i8; 2] = [0, 1];
const SHADOW_SM_BLUR: u8 = 3;
const SHADOW_SM_ALPHA: u8 = 26;

/// Inner spacing of a card: `py-*` of `Card` and `px-*` of its header and content.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Padding {
    pub vertical: f32,
    pub horizontal: f32,
}

/// The `Card` of `card.tsx`: `bg-card rounded-lg border shadow-sm` around `add_contents`.
pub fn show<R>(
    ui: &mut Ui,
    padding: Padding,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    let tokens = Tokens::resolve(ui.ctx());
    Frame::NONE
        .fill(tokens.card)
        .stroke(Stroke::new(BORDER_WIDTH, tokens.border))
        .corner_radius(RADIUS_LG)
        .inner_margin(Margin::symmetric(
            padding.horizontal as i8,
            padding.vertical as i8,
        ))
        .shadow(Shadow {
            offset: SHADOW_SM_OFFSET,
            blur: SHADOW_SM_BLUR,
            spread: 0,
            color: Color32::from_black_alpha(SHADOW_SM_ALPHA),
        })
        .show(ui, add_contents)
}

#[cfg(test)]
#[path = "ui-card-tests.rs"]
mod tests;
