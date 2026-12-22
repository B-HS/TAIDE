use egui::{Color32, Context, Id, Rect, Response, Stroke, StrokeKind, Ui};

use crate::ui_tokens::{BORDER_WIDTH, FOCUS_RING_WIDTH};

const OBSERVER_NAME: &str = "ui-focus-visible";

#[derive(Clone)]
struct Modality {
    frame: Option<u64>,
    keyboard: bool,
    initial_pointer: bool,
    focused: Option<Id>,
    visible: bool,
}

impl Default for Modality {
    fn default() -> Self {
        Self {
            frame: None,
            keyboard: true,
            initial_pointer: true,
            focused: None,
            visible: false,
        }
    }
}

fn modality_id(context: &Context) -> Id {
    Id::new(("ui-focus-visible", context.viewport_id()))
}

/// Reads this frame's input modality once per viewport; screens call it before their widgets so a
/// focus change later in the frame keeps the modality the frame started with.
pub fn update(context: &Context) {
    let id = modality_id(context);
    let frame = context.cumulative_frame_nr();
    let updated = context.data(|data| data.get_temp::<Modality>(id).and_then(|state| state.frame));
    if updated == Some(frame) {
        return;
    }
    let events = context.input(|input| input.raw.events.clone());
    let focused = context.memory(|memory| memory.focused());
    context.data_mut(|data| {
        let state = data.get_temp_mut_or_default::<Modality>(id);
        state.frame = Some(frame);
        for event in events {
            match event {
                egui::Event::Key {
                    pressed: true,
                    modifiers,
                    ..
                } if !modifiers.alt
                    && !modifiers.ctrl
                    && !modifiers.mac_cmd
                    && !modifiers.command =>
                {
                    state.keyboard = true;
                    state.visible = true;
                }
                egui::Event::PointerButton { pressed: true, .. }
                | egui::Event::Touch {
                    phase: egui::TouchPhase::Start,
                    ..
                } => {
                    state.keyboard = false;
                    state.initial_pointer = false;
                }
                egui::Event::PointerMoved(_) if state.initial_pointer => {
                    state.keyboard = false;
                    state.initial_pointer = false;
                }
                egui::Event::WindowFocused(false) => state.initial_pointer = true,
                egui::Event::AccessKitActionRequest(request)
                    if request.action == egui::accesskit::Action::Focus =>
                {
                    state.keyboard = true;
                    state.visible = true;
                }
                _ => {}
            }
        }
        if state.focused != focused {
            state.focused = focused;
            state.visible = state.keyboard;
        }
    });
}

struct Observer;

impl egui::plugin::Plugin for Observer {
    fn debug_name(&self) -> &'static str {
        OBSERVER_NAME
    }

    fn on_begin_pass(&mut self, ui: &mut Ui) {
        update(ui.ctx());
    }
}

/// Follows the input modality of every window from its first frame, so a dialog that takes focus
/// when it opens knows whether a pointer press or a key opened it. A host calls it once at
/// startup.
pub fn install(context: &Context) {
    context.add_plugin(Observer);
}

/// CSS `:focus-visible` for an egui widget: focused and reached by keyboard (or an assistive
/// focus request) rather than by a pointer press.
pub fn is_visible(ui: &Ui, response: &Response) -> bool {
    let context = ui.ctx();
    update(context);
    let id = modality_id(context);
    response.enabled()
        && response.has_focus()
        && context.data_mut(|data| {
            let state = data.get_temp_mut_or_default::<Modality>(id);
            if state.focused != Some(response.id) {
                state.focused = Some(response.id);
                state.visible = state.keyboard;
            }
            state.visible
        })
}

/// The browser's default `:focus-visible` outline of a `button` or `tabIndex` element that sets no
/// focus style of its own (list rows, icon buttons), in `color` (`app.focusBorder`) along the
/// inside of `rect` so a scrolled list does not clip it. Paints nothing for a pointer focus.
pub fn paint_outline(ui: &Ui, response: &Response, rect: Rect, radius: f32, color: Color32) {
    if !is_visible(ui, response) {
        return;
    }
    ui.painter().rect_stroke(
        rect,
        radius,
        Stroke::new(BORDER_WIDTH, color),
        StrokeKind::Inside,
    );
}

/// Paints `focus-visible:border-ring focus-visible:ring-[3px]`: the 1px ring border inside
/// `rect` and the translucent 3px halo outside it.
pub fn paint_ring(ui: &Ui, rect: Rect, radius: f32, border: Color32, halo: Color32) {
    ui.painter().rect_stroke(
        rect,
        radius,
        Stroke::new(BORDER_WIDTH, border),
        StrokeKind::Inside,
    );
    ui.painter().rect_stroke(
        rect,
        radius,
        Stroke::new(FOCUS_RING_WIDTH, halo),
        StrokeKind::Outside,
    );
}

#[cfg(test)]
#[path = "ui-focus-tests.rs"]
mod tests;
