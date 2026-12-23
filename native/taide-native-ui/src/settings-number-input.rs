use super::*;
use egui::emath::GuiRounding;
use web_time::Duration;

const WIDTH: f32 = 80.0;
const SPIN_BUTTON_WIDTH: i8 = 12;
const SPIN_BUTTON_ALPHA: u8 = 128;
const SPIN_BUTTON_STROKE: f32 = 1.25;
const CHEVRON_HALF_WIDTH: f32 = 3.0;
const CHEVRON_TIP_Y: f32 = 5.0;
const CHEVRON_BASE_Y: f32 = 2.0;
const REPEAT_DELAY_SECONDS: f64 = 0.5;
const REPEAT_INTERVAL_SECONDS: f64 = 0.05;

pub(super) fn numeric(
    ui: &mut Ui,
    field: Numeric,
    draft: &mut NumericDraft,
    settings: &Settings,
    locale: &ResolvedLocale,
    appearance: &Appearance,
    output: &mut Output,
) {
    let stored = field.value(settings);
    draft.sync(stored);
    ui.push_id(field.label(), |ui| {
        let width = ui.available_width();
        let input_width = rows::control_width(width, WIDTH);
        input_row(ui, width, |ui| {
            let name = code_view::left_label(
                ui,
                (width - input_width - CONTROL_GAP).max(0.0),
                field.label(),
                locale,
                appearance,
            );
            let id = ui.make_persistent_id((field.label(), stored));
            step_with_arrows(ui, id, field, draft);
            let response = panel_input(
                ui,
                input_width,
                PanelInput {
                    align: Align::Max,
                    trailing: SPIN_BUTTON_WIDTH,
                    ..PanelInput::new(id, &mut draft.text)
                },
                appearance,
            );
            spin_button(ui, &response, field, draft);
            #[cfg(any(test, feature = "inspection"))]
            output.traces.push(Trace::capture(field.label(), &response));
            if name.clicked() {
                response.request_focus();
            }
            if response.lost_focus() {
                match draft.commit(field, stored) {
                    Ok(Some(change)) => output.changes.push(change),
                    Ok(None) => (),
                    Err(error) => output.error = Some(error),
                }
            }
        });
    });
}

fn step_with_arrows(ui: &Ui, id: Id, field: Numeric, draft: &mut NumericDraft) {
    if !ui.is_enabled() || !ui.memory(|memory| memory.has_focus(id)) {
        return;
    }
    for (key, step) in [
        (egui::Key::ArrowUp, Step::Up),
        (egui::Key::ArrowDown, Step::Down),
    ] {
        let presses = ui.input_mut(|input| input.count_and_consume_key(egui::Modifiers::NONE, key));
        for _ in 0..presses {
            draft.step(field, step);
        }
        if presses > 0 {
            place_caret_at_end(ui, id, &draft.text);
        }
    }
}

fn spin_button(ui: &Ui, response: &egui::Response, field: Numeric, draft: &mut NumericDraft) {
    let right = response.rect.right() - f32::from(input::INSET.right);
    let button = Rect::from_min_max(
        egui::pos2(
            right - f32::from(SPIN_BUTTON_WIDTH),
            response.rect.top() + f32::from(input::INSET.top),
        ),
        egui::pos2(
            right,
            response.rect.bottom() - f32::from(input::INSET.bottom),
        ),
    );
    paint_chevrons(ui, button);
    if response
        .hover_pos()
        .is_some_and(|position| button.contains(position))
    {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Default);
    }
    let (now, is_pressed, pointer) = ui.input(|input| {
        (
            input.time,
            input.pointer.primary_pressed(),
            input.pointer.interact_pos(),
        )
    });
    let is_held = response.is_pointer_button_down_on() || is_pressed && response.clicked();
    let Some(pointer) = pointer.filter(|position| is_held && button.contains(*position)) else {
        draft.repeat_at = None;
        return;
    };
    let next = if is_pressed {
        Some(now + REPEAT_DELAY_SECONDS)
    } else if draft.repeat_at.is_some_and(|at| at <= now) {
        Some(now + REPEAT_INTERVAL_SECONDS)
    } else {
        None
    };
    if let Some(next) = next {
        draft.step(
            field,
            if pointer.y < button.center().y {
                Step::Up
            } else {
                Step::Down
            },
        );
        draft.repeat_at = Some(next);
    }
    if let Some(at) = draft.repeat_at {
        place_caret_at_end(ui, response.id, &draft.text);
        ui.ctx()
            .request_repaint_after(Duration::from_secs_f64((at - now).max(0.0)));
    }
}

fn paint_chevrons(ui: &Ui, button: Rect) {
    let center = button.round_to_pixels(ui.pixels_per_point()).center();
    let stroke = Stroke::new(
        SPIN_BUTTON_STROKE,
        Color32::from_black_alpha(SPIN_BUTTON_ALPHA),
    );
    for direction in [-1.0, 1.0] {
        ui.painter().line(
            [
                egui::vec2(-CHEVRON_HALF_WIDTH, CHEVRON_BASE_Y * direction),
                egui::vec2(0.0, CHEVRON_TIP_Y * direction),
                egui::vec2(CHEVRON_HALF_WIDTH, CHEVRON_BASE_Y * direction),
            ]
            .map(|offset| center + offset)
            .to_vec(),
            stroke,
        );
    }
}

fn place_caret_at_end(ui: &Ui, id: Id, text: &str) {
    let mut state = egui::TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
    let end = egui::text::CCursor::new(text.chars().count());
    state
        .cursor
        .set_char_range(Some(egui::text::CCursorRange::one(end)));
    state.store(ui.ctx(), id);
}
