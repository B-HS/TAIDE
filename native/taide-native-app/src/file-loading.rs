use eframe::egui::{Color32, Label, Response, RichText, Ui};
use taide_model::locale::ResolvedLocale;
use taide_native_ui::centered_stack;
use taide_native_ui::presentation;
use taide_native_ui::ui_button::{self, Size, Spec, Variant};
use taide_native_ui::ui_tokens::Tokens;

use crate::host::HostCommand;

const MESSAGE_FONT_SIZE: f32 = 14.0;
const MESSAGE_LINE_HEIGHT: f32 = 20.0;
const DETAIL_FONT_SIZE: f32 = 12.0;
const DETAIL_LINE_HEIGHT: f32 = 16.0;
const DETAIL_OPACITY: f32 = 0.7;
const STACK_GAP: f32 = 8.0;

pub(crate) fn show_refused(
    ui: &mut Ui,
    locale: &ResolvedLocale,
    path: &str,
) -> (Response, Option<HostCommand>) {
    let area = ui.available_rect_before_wrap();
    let tokens = Tokens::resolve(ui.ctx());
    let color = tokens.muted_foreground;
    let line = |key: &str, size: f32, line_height: f32, color| {
        let text = RichText::new(presentation::message(locale, key, &[]))
            .size(size)
            .line_height(Some(line_height))
            .color(color);
        centered_stack::galley(ui, text, area.width())
    };
    let message = line(
        "editor.cannotOpen",
        MESSAGE_FONT_SIZE,
        MESSAGE_LINE_HEIGHT,
        color,
    );
    let detail = line(
        "editor.binaryOrTooLarge",
        DETAIL_FONT_SIZE,
        DETAIL_LINE_HEIGHT,
        color.gamma_multiply(DETAIL_OPACITY),
    );
    let [message_row, detail_row, button_row] = centered_stack::rows(
        area,
        [message.size().y, detail.size().y, Size::Xs.height()],
        STACK_GAP,
    );
    centered_stack::place(ui, message_row, |ui| ui.add(Label::new(message)));
    centered_stack::place(ui, detail_row, |ui| ui.add(Label::new(detail)));
    let label = presentation::message(locale, "editor.openExternally", &[]);
    let spec = Spec::new(&label, Variant::Outline, Size::Xs).color(Some(color));
    let button = centered_stack::place(ui, button_row, |ui| ui_button::show(ui, spec, &tokens));
    ui.advance_cursor_after_rect(area);
    let command = button
        .clicked()
        .then(|| HostCommand::Shell(crate::domains::shell::Command::OpenPath(path.into())));
    (button, command)
}

pub(crate) fn show_failed(ui: &mut Ui, message: String, color: Color32) {
    let area = ui.available_rect_before_wrap();
    let text = RichText::new(message)
        .size(MESSAGE_FONT_SIZE)
        .line_height(Some(MESSAGE_LINE_HEIGHT))
        .color(color);
    let message = centered_stack::galley(ui, text, area.width());
    let [row] = centered_stack::rows(area, [message.size().y], STACK_GAP);
    centered_stack::place(ui, row, |ui| ui.add(Label::new(message)));
    ui.advance_cursor_after_rect(area);
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui;
    use std::collections::BTreeMap;

    const FRAME_SIZE: egui::Vec2 = egui::vec2(1000.0, 700.0);

    fn render(
        context: &egui::Context,
        locale: &ResolvedLocale,
        events: Vec<egui::Event>,
    ) -> (Response, Option<HostCommand>) {
        let mut result = None;
        let mut output = context.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, FRAME_SIZE)),
                events,
                ..Default::default()
            },
            |ui| result = Some(show_refused(ui, locale, "/synthetic/refused.rs")),
        );
        output.textures_delta.clear();
        result.unwrap()
    }

    #[test]
    fn 실제_외부_열기_버튼은_한번의_typed_host_명령만_만든다() {
        let context = egui::Context::default();
        let locale = ResolvedLocale {
            id: "synthetic".into(),
            name: "synthetic".into(),
            messages: BTreeMap::from([
                ("editor.cannotOpen".into(), "Cannot open".into()),
                (
                    "editor.binaryOrTooLarge".into(),
                    "Binary or too large".into(),
                ),
                ("editor.openExternally".into(), "Open externally".into()),
            ]),
            warnings: Vec::new(),
        };
        let (button, command) = render(&context, &locale, Vec::new());
        assert!(command.is_none());
        assert_eq!(button.rect.height(), Size::Xs.height());
        let position = button.rect.center();
        let (_, command) = render(
            &context,
            &locale,
            vec![
                egui::Event::PointerMoved(position),
                egui::Event::PointerButton {
                    pos: position,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        assert!(command.is_none());
        let (_, command) = render(
            &context,
            &locale,
            vec![egui::Event::PointerButton {
                pos: position,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }],
        );
        assert!(
            matches!(command, Some(HostCommand::Shell(crate::domains::shell::Command::OpenPath(path))) if path == "/synthetic/refused.rs")
        );
        assert!(render(&context, &locale, Vec::new()).1.is_none());
    }

    const REFUSED_PATH: &str = "/synthetic/refused.bin";
    const AREAS: [(&str, egui::Rect); 2] = [
        (
            "wide",
            egui::Rect {
                min: egui::pos2(48.0, 72.0),
                max: egui::pos2(948.0, 632.0),
            },
        ),
        (
            "narrow",
            egui::Rect {
                min: egui::pos2(16.0, 40.0),
                max: egui::pos2(276.0, 200.0),
            },
        ),
    ];
    const TITLE_FONT_SIZE: f32 = 14.0;
    const TITLE_LINE_HEIGHT: f32 = 20.0;
    const DETAIL_FONT_SIZE: f32 = 12.0;
    const DETAIL_LINE_HEIGHT: f32 = 16.0;
    const DETAIL_OPACITY: f32 = 0.7;
    const STACK_GAP: f32 = 8.0;
    const TOLERANCE: f32 = 0.5;

    fn english() -> ResolvedLocale {
        ResolvedLocale {
            id: "en".into(),
            name: "English".into(),
            warnings: Vec::new(),
            messages: serde_json::from_str(include_str!(
                "../../../crates/taide-locale/resources/locales/en.json"
            ))
            .unwrap(),
        }
    }

    fn render_in(
        context: &egui::Context,
        locale: &ResolvedLocale,
        area: egui::Rect,
        events: Vec<egui::Event>,
    ) -> (egui::FullOutput, Option<HostCommand>) {
        let mut command = None;
        let mut output = context.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, FRAME_SIZE)),
                events,
                ..Default::default()
            },
            |ui| {
                command = ui
                    .scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
                        show_refused(ui, locale, REFUSED_PATH).1
                    })
                    .inner;
            },
        );
        output.textures_delta.clear();
        (output, command)
    }

    fn text_line(
        output: &egui::FullOutput,
        text: &str,
    ) -> Option<(egui::Rect, egui::epaint::text::TextFormat, usize)> {
        output
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(shape) if shape.galley.text() == text => Some((
                    shape.galley.rect.translate(shape.pos.to_vec2()),
                    shape.galley.job.sections[0].format.clone(),
                    shape.galley.rows.len(),
                )),
                _ => None,
            })
    }

    fn near(actual: f32, expected: f32) -> bool {
        (actual - expected).abs() <= TOLERANCE
    }

    #[test]
    fn 열_수_없는_파일_안내는_원본_editor_pane처럼_영역_가로세로_가운데에_text_sm_text_xs_outline_xs를_8px_간격으로_쌓는다()
     {
        let context = egui::Context::default();
        context.enable_accesskit();
        let locale = english();
        let message = |key: &str| presentation::message(&locale, key, &[]);
        let muted = Tokens::resolve(&context).muted_foreground;
        let mut failures = Vec::new();
        for (case, area) in AREAS {
            render_in(&context, &locale, area, Vec::new());
            let (output, _) = render_in(&context, &locale, area, Vec::new());
            let title = text_line(&output, &message("editor.cannotOpen"));
            let detail = text_line(&output, &message("editor.binaryOrTooLarge"));
            let buttons = taide_native_ui::button_audit::buttons(&output, area);
            let button = buttons
                .iter()
                .find(|button| button.label == message("editor.openExternally"));
            let (
                Some((title, title_format, title_rows)),
                Some((detail, detail_format, detail_rows)),
                Some(button),
            ) = (title, detail, button)
            else {
                failures.push(format!("{case}: missing pieces in {buttons:#?}"));
                continue;
            };
            let block = taide_native_ui::button_audit::content_block(&output, area);
            let expected = title.union(detail).union(button.rect);
            if block != Some(expected) {
                failures.push(format!(
                    "{case}: block {block:?} is not the three pieces {expected:?}"
                ));
            }
            if !near(expected.center().x, area.center().x)
                || !near(expected.center().y, area.center().y)
            {
                failures.push(format!(
                    "{case}: block {expected:?} center {:?} is not the area {area:?} center {:?}",
                    expected.center(),
                    area.center()
                ));
            }
            for (name, rect) in [
                ("title", title),
                ("detail", detail),
                ("button", button.rect),
            ] {
                if !near(rect.center().x, area.center().x) {
                    failures.push(format!(
                        "{case}: {name} {rect:?} is off the horizontal center"
                    ));
                }
            }
            if !near(detail.top() - title.bottom(), STACK_GAP)
                || !near(button.rect.top() - detail.bottom(), STACK_GAP)
            {
                failures.push(format!(
                    "{case}: gap-2 between {title:?}, {detail:?} and {:?}",
                    button.rect
                ));
            }
            if title_format.font_id.size != TITLE_FONT_SIZE
                || !near(title.height(), TITLE_LINE_HEIGHT * title_rows as f32)
                || title_format.color != muted
            {
                failures.push(format!("{case}: text-sm title {title:?} {title_format:?}"));
            }
            if detail_format.font_id.size != DETAIL_FONT_SIZE
                || !near(detail.height(), DETAIL_LINE_HEIGHT * detail_rows as f32)
                || detail_format.color != muted.gamma_multiply(DETAIL_OPACITY)
            {
                failures.push(format!(
                    "{case}: text-xs opacity-70 detail {detail:?} {detail_format:?}"
                ));
            }
            if !near(button.rect.height(), Size::Xs.height()) {
                failures.push(format!("{case}: outline xs button {:?}", button.rect));
            }
            failures.extend(
                taide_native_ui::button_audit::findings(&buttons, |_| true)
                    .into_iter()
                    .map(|finding| format!("{case}: {finding}")),
            );
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }

    #[test]
    fn 파일_열기_실패_글은_원본_editor_pane처럼_영역_가로세로_가운데에_오류색_text_sm으로_그린다() {
        let context = egui::Context::default();
        let message = "synthetic open failure: permission denied";
        let color = egui::Color32::from_rgb(240, 80, 80);
        let mut failures = Vec::new();
        for (case, area) in AREAS {
            let mut output = egui::FullOutput::default();
            for _ in 0..2 {
                output = context.run_ui(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, FRAME_SIZE)),
                        ..Default::default()
                    },
                    |ui| {
                        ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
                            show_failed(ui, message.into(), color)
                        });
                    },
                );
                output.textures_delta.clear();
            }
            failures.extend(
                taide_native_ui::button_audit::empty_state_findings(&output, area)
                    .into_iter()
                    .map(|finding| format!("{case}: {finding}")),
            );
            match text_line(&output, message) {
                Some((rect, format, rows))
                    if format.font_id.size == TITLE_FONT_SIZE
                        && near(rect.height(), TITLE_LINE_HEIGHT * rows as f32)
                        && format.color == color => {}
                line => failures.push(format!("{case}: text-sm text-status-error {line:?}")),
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }
}
