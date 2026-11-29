use egui::{Context, Frame, Key, Modifiers, Shadow, Stroke};

use crate::modal::Composition;
use crate::ui_tokens::{BORDER_WIDTH, RADIUS_MD, Tokens};

pub const SIDE_OFFSET: f32 = 4.0;
pub const PADDING: i8 = 16;
const SHADOW_OFFSET: [i8; 2] = [0, 2];
const SHADOW_BLUR: u8 = 8;

/// The `PopoverContent` chrome: `bg-popover`, a 1px `popover-border`, `rounded-md`,
/// `shadow-overlay` and `p-4`; a consumer that overrides the padding (`p-0`) sets its own margin.
pub fn frame(tokens: &Tokens) -> Frame {
    Frame::NONE
        .fill(tokens.popover)
        .stroke(Stroke::new(BORDER_WIDTH, tokens.popover_border))
        .shadow(Shadow {
            offset: SHADOW_OFFSET,
            blur: SHADOW_BLUR,
            spread: 0,
            color: tokens.shadow,
        })
        .corner_radius(RADIUS_MD)
        .inner_margin(PADDING)
}

/// The `onEscapeKeyDown` IME guard of `PopoverContent`: while an IME composition is in flight the
/// Escape that cancels it is consumed here, so an egui popup drawn after this call stays open.
/// Returns whether a composition is in flight.
pub fn guard_composition_escape(context: &Context, composition: &mut Composition) -> bool {
    let is_composing = context.input(|input| composition.observe(&input.events));
    if is_composing {
        context.input_mut(|input| while input.consume_key(Modifiers::NONE, Key::Escape) {});
    }
    is_composing
}

#[cfg(test)]
#[path = "ui-popover-tests.rs"]
mod tests;
