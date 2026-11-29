use egui::{Key, Modifiers, Painter, Rect, Stroke, StrokeKind};

use crate::ui_tokens::{BORDER_WIDTH, RADIUS_SM, Tokens};

/// A key of a cmdk list, after the keymap translated modifiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Navigation {
    Next,
    Previous,
    First,
    Last,
    Activate,
    Dismiss,
}

/// The cmdk list keys: arrows (with Cmd jumping to an end), the `⌃N`/`⌃J` and `⌃P`/`⌃K` vim
/// bindings, Home/End, Enter and Escape.
pub fn navigation(key: Key, modifiers: Modifiers) -> Option<Navigation> {
    let is_vim_binding = modifiers.ctrl && !modifiers.shift;
    let forward = if modifiers.mac_cmd {
        Navigation::Last
    } else {
        Navigation::Next
    };
    let backward = if modifiers.mac_cmd {
        Navigation::First
    } else {
        Navigation::Previous
    };
    match key {
        Key::ArrowDown => Some(forward),
        Key::N | Key::J if is_vim_binding => Some(forward),
        Key::ArrowUp => Some(backward),
        Key::P | Key::K if is_vim_binding => Some(backward),
        Key::Home => Some(Navigation::First),
        Key::End => Some(Navigation::Last),
        Key::Enter => Some(Navigation::Activate),
        Key::Escape => Some(Navigation::Dismiss),
        _ => None,
    }
}

/// Removes the pressed list keys that `accepts` takes from this frame's input, in order, so the
/// search field drawn after this call never sees them.
pub fn take(context: &egui::Context, accepts: impl Fn(Navigation) -> bool) -> Vec<Navigation> {
    let mut steps = Vec::new();
    context.input_mut(|input| {
        input.events.retain(|event| {
            let egui::Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } = event
            else {
                return true;
            };
            match navigation(*key, *modifiers).filter(|step| accepts(*step)) {
                Some(step) => {
                    steps.push(step);
                    false
                }
                None => true,
            }
        })
    });
    steps
}

/// The row a move selects among `len` enabled rows. cmdk does not `loop` (no consumer sets it), so
/// moving past either end selects nothing new.
pub fn target(current: Option<usize>, len: usize, navigation: Navigation) -> Option<usize> {
    let last = len.checked_sub(1)?;
    match navigation {
        Navigation::Next => {
            Some(current.map_or(0, |index| index + 1)).filter(|index| *index <= last)
        }
        Navigation::Previous => current.and_then(|index| index.checked_sub(1)),
        Navigation::First => Some(0),
        Navigation::Last => Some(last),
        Navigation::Activate | Navigation::Dismiss => None,
    }
}

/// The `data-[selected=true]` cue of `CommandItem`: `bg-list-active-background` plus the 1px inset
/// `ring-app-accent`, on the `rounded-sm` row. `opacity` fades both, as for a disabled row.
pub fn paint_selected(painter: &Painter, rect: Rect, opacity: f32, tokens: &Tokens) {
    painter.rect(
        rect,
        RADIUS_SM,
        tokens.list_active_background.gamma_multiply(opacity),
        Stroke::new(BORDER_WIDTH, tokens.accent_ring.gamma_multiply(opacity)),
        StrokeKind::Inside,
    );
}

#[cfg(test)]
#[path = "ui-command-list-tests.rs"]
mod tests;
