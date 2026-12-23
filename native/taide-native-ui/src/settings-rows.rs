use super::*;

const NAME_MIN_WIDTH: f32 = 48.0;
const INPUT_MIN_WIDTH: f32 = 80.0;
const WIDTH_TOLERANCE: f32 = 0.5;

pub(super) fn begin_column(card: &mut Ui, width: f32) -> Ui {
    let origin = card.available_rect_before_wrap().min;
    card.new_child(
        egui::UiBuilder::new()
            .max_rect(Rect::from_min_size(
                origin,
                egui::vec2(width, f32::INFINITY),
            ))
            .layout(egui::Layout::top_down(Align::Min)),
    )
}

pub(super) fn end_column(card: &mut Ui, column: &Ui, width: f32) {
    let used = column.min_rect();
    card.advance_cursor_after_rect(Rect::from_min_size(
        card.available_rect_before_wrap().min,
        egui::vec2(width, used.height()),
    ));
}

pub(super) fn control_width(row: f32, width: f32) -> f32 {
    width.min((row - CONTROL_GAP - NAME_MIN_WIDTH).max(0.0))
}

pub(super) fn text_width(ui: &Ui, text: &str) -> f32 {
    ui.fonts_mut(|fonts| {
        fonts
            .layout_no_wrap(
                text.to_owned(),
                FontId::proportional(TEXT_SIZE),
                Color32::PLACEHOLDER,
            )
            .size()
            .x
    })
}

pub(super) fn has_name_room(ui: &Ui, name: &str, fixed: f32) -> bool {
    fixed + text_width(ui, name).min(NAME_MIN_WIDTH) <= ui.available_width() + WIDTH_TOLERANCE
}

pub(super) fn width_beside<'a>(
    ui: &Ui,
    lines: impl IntoIterator<Item = &'a str>,
    controls: f32,
) -> Option<f32> {
    let room = ui.available_width() - CONTROL_GAP - controls;
    let longest = lines
        .into_iter()
        .flat_map(str::split_whitespace)
        .map(|word| text_width(ui, word))
        .fold(0.0, f32::max);
    (longest <= room + WIDTH_TOLERANCE).then_some(room)
}

pub(super) fn fitted<'a>(ui: &Ui, button: Spec<'a>) -> Spec<'a> {
    let row = ui.max_rect().width();
    if button.natural_width(ui) <= row + WIDTH_TOLERANCE {
        return button;
    }
    let button = match button.column_padding(ui, row) {
        Some(padding) => button.padding(padding),
        None => button,
    };
    button.width(Some(row))
}

pub(super) fn buttons_width(ui: &Ui, buttons: &[Spec<'_>], gap: f32) -> f32 {
    buttons
        .iter()
        .map(|button| button.natural_width(ui))
        .sum::<f32>()
        + gap * buttons.len().saturating_sub(1) as f32
}

pub(super) fn unbroken(ui: &Ui, text: RichText) -> line_text::Label {
    let line = egui::WidgetText::from(text.clone()).into_galley(
        ui,
        Some(egui::TextWrapMode::Extend),
        f32::INFINITY,
        egui::TextStyle::Body,
    );
    if line.size().x <= ui.max_rect().width() + WIDTH_TOLERANCE {
        return line_text::Label::new(line);
    }
    line_text::Label::new(text).wrap()
}

pub(super) fn wrapped<R>(ui: &mut Ui, gap: f32, height: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let line = egui::vec2(ui.available_width(), height);
    let layout = egui::Layout::left_to_right(Align::Center).with_main_wrap(true);
    ui.allocate_ui_with_layout(line, layout, |ui| {
        ui.spacing_mut().item_spacing = egui::Vec2::splat(gap);
        add(ui)
    })
    .inner
}

fn show_all(ui: &mut Ui, buttons: Vec<Spec<'_>>, appearance: &Appearance) -> Vec<egui::Response> {
    buttons
        .into_iter()
        .map(|button| {
            let button = fitted(ui, button);
            ui_button::show(ui, button, &appearance.tokens)
        })
        .collect()
}

fn show_from_right(
    ui: &mut Ui,
    mut buttons: Vec<Spec<'_>>,
    appearance: &Appearance,
) -> Vec<egui::Response> {
    buttons.reverse();
    let mut responses = show_all(ui, buttons, appearance);
    responses.reverse();
    responses
}

pub(super) fn text_and_buttons(
    ui: &mut Ui,
    lines: &[(String, Color32)],
    line_gap: f32,
    (buttons, gap): (Vec<Spec<'_>>, f32),
    appearance: &Appearance,
) -> Vec<egui::Response> {
    let controls = buttons_width(ui, &buttons, gap);
    let Some(room) = width_beside(ui, lines.iter().map(|(line, _)| line.as_str()), controls) else {
        return ui
            .scope(|ui| {
                ui.spacing_mut().item_spacing.y = line_gap;
                for (line, color) in lines {
                    small(ui, line, *color);
                }
                ui.add_space(gap - line_gap);
                wrapped(ui, gap, 0.0, |ui| show_all(ui, buttons, appearance))
            })
            .inner;
    };
    let text_height = lines
        .iter()
        .map(|(line, color)| small_height(ui, line, *color, room))
        .sum::<f32>()
        + line_gap * lines.len().saturating_sub(1) as f32;
    let height = buttons
        .iter()
        .map(|button| button.size.height())
        .fold(text_height, f32::max);
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), height),
        egui::Layout::right_to_left(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = gap;
            let responses = show_from_right(ui, buttons, appearance);
            ui.add_space(CONTROL_GAP - gap);
            ui.with_layout(egui::Layout::top_down(Align::Min), |ui| {
                ui.spacing_mut().item_spacing.y = line_gap;
                ui.add_space((height - text_height) * HALF);
                for (line, color) in lines {
                    small(ui, line, *color);
                }
            });
            responses
        },
    )
    .inner
}

pub(super) fn input_and_buttons(
    ui: &mut Ui,
    (buttons, gap): (Vec<Spec<'_>>, f32),
    appearance: &Appearance,
    input: impl FnOnce(&mut Ui) -> egui::Response,
) -> (egui::Response, Vec<egui::Response>) {
    let room = ui.available_width() - gap - buttons_width(ui, &buttons, gap);
    if room < INPUT_MIN_WIDTH {
        return ui
            .scope(|ui| {
                ui.spacing_mut().item_spacing.y = gap;
                let input = input(ui);
                let buttons = wrapped(ui, gap, 0.0, |ui| show_all(ui, buttons, appearance));
                (input, buttons)
            })
            .inner;
    }
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), PANEL_INPUT_HEIGHT),
        egui::Layout::right_to_left(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = gap;
            let buttons = show_from_right(ui, buttons, appearance);
            (input(ui), buttons)
        },
    )
    .inner
}
