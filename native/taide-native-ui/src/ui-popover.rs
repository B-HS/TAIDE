use std::ops::Range;

use egui::layers::ShapeIdx;
use egui::{Context, Frame, Key, LayerId, Modifiers, Pos2, Stroke};

use crate::css_motion::is_reduced_motion;
use crate::modal::Composition;
use crate::tooltips::motion;
use crate::ui_tokens::{BORDER_WIDTH, RADIUS_MD, Tokens, css_shadow};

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
        .shadow(css_shadow(SHADOW_OFFSET, SHADOW_BLUR, tokens.shadow))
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

/// When a transition of `PopoverContent` that begins in this pass started: now, or a whole transition
/// ago under reduced motion, so it is already over.
pub(crate) fn transition_start(context: &Context) -> f64 {
    let now = context.input(|input| input.time);
    if is_reduced_motion(context) {
        now - motion::DURATION
    } else {
        now
    }
}

/// Draws the popover `layer` at `sample` of its transition: faded and zoomed around `origin`, the
/// corner at its trigger.
pub(crate) fn transition(context: &Context, layer: LayerId, sample: &motion::Sample, origin: Pos2) {
    context.set_transform_layer(layer, sample.transform(origin));
    let shapes = context.graphics_mut(|layers| layers.entry(layer).next_idx().0);
    fade(context, layer, 0..shapes, sample);
    if sample.active {
        context.request_repaint();
    }
}

/// Applies the `fade-in-0`/`fade-out-0` of `PopoverContent` at `sample` to its `shapes` in `layer`.
pub(crate) fn fade(
    context: &Context,
    layer: LayerId,
    shapes: Range<usize>,
    sample: &motion::Sample,
) {
    if sample.opacity >= 1.0 {
        return;
    }
    context.graphics_mut(|layers| {
        let list = layers.entry(layer);
        for index in shapes {
            list.mutate_shape(ShapeIdx(index), |clipped| {
                crate::css_motion::fade(&mut clipped.shape, sample.opacity);
            });
        }
    });
}

#[cfg(test)]
#[path = "ui-popover-tests.rs"]
mod tests;
