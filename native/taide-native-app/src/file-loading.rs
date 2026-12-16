use std::fmt::Debug;
use std::hash::Hash;

use eframe::egui::{
    self, Align, Color32, FontId, Label, Layout, Margin, Response, RichText, Sense, Ui, Vec2,
};
use taide_model::locale::ResolvedLocale;
use taide_native_ui::centered_stack;
use taide_native_ui::lucide_icons::{self, Lucide};
use taide_native_ui::presentation;
use taide_native_ui::ui_button::{self, Size, Spec, Variant};
use taide_native_ui::ui_scroll;
use taide_native_ui::ui_tokens::Tokens;

use crate::host::HostCommand;

const MESSAGE_FONT_SIZE: f32 = 14.0;
const MESSAGE_LINE_HEIGHT: f32 = 20.0;
const DETAIL_FONT_SIZE: f32 = 12.0;
const DETAIL_LINE_HEIGHT: f32 = 16.0;
const DETAIL_OPACITY: f32 = 0.7;
const STACK_GAP: f32 = 8.0;
const BAND_PADDING_X: i8 = 12;
const BAND_PADDING_Y: i8 = 6;
const BAND_GAP: f32 = 8.0;
const BAND_ICON_SIZE: f32 = 14.0;
const BAND_BACKGROUND_ALPHA: f32 = 0.15;
const DRAFT_PADDING_X: i8 = 12;
const DRAFT_PADDING_Y: i8 = 8;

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

pub(crate) fn show_missing_draft(
    ui: &mut Ui,
    locale: &ResolvedLocale,
    id_salt: impl Hash + Debug + Copy,
    content: &str,
) -> bool {
    ui.scope(|ui| {
        let tokens = Tokens::resolve(ui.ctx());
        let color = tokens.destructive;
        let width = ui.available_width();
        ui.spacing_mut().item_spacing.y = 0.0;
        let saved = egui::Frame::NONE
            .fill(color.gamma_multiply(BAND_BACKGROUND_ALPHA))
            .inner_margin(Margin::symmetric(BAND_PADDING_X, BAND_PADDING_Y))
            .show(ui, |ui| {
                let inner = (width - f32::from(BAND_PADDING_X) * 2.0).max(0.0);
                ui.set_min_width(inner);
                ui.allocate_ui_with_layout(
                    egui::vec2(inner, Size::Xs.height()),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.spacing_mut().item_spacing.x = BAND_GAP;
                        let (icon, _) =
                            ui.allocate_exact_size(Vec2::splat(BAND_ICON_SIZE), Sense::hover());
                        lucide_icons::paint(ui.painter(), icon, Lucide::TriangleAlert, color);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let label = presentation::message(locale, "editor.saveDraftAs", &[]);
                            let spec =
                                Spec::new(&label, Variant::Outline, Size::Xs).color(Some(color));
                            let saved = ui_button::show(ui, spec, &tokens).clicked();
                            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                ui.add(
                                    Label::new(
                                        RichText::new(presentation::message(
                                            locale,
                                            "editor.sourceDeleted",
                                            &[],
                                        ))
                                        .size(DETAIL_FONT_SIZE)
                                        .line_height(Some(DETAIL_LINE_HEIGHT))
                                        .color(color),
                                    )
                                    .truncate(),
                                );
                            });
                            saved
                        })
                        .inner
                    },
                )
                .inner
            })
            .inner;
        ui_scroll::show_default(
            ui,
            id_salt,
            ui_scroll::Orientation::Vertical,
            egui::ScrollArea::vertical().auto_shrink([false, false]),
            |ui| {
                egui::Frame::NONE
                    .inner_margin(Margin::symmetric(DRAFT_PADDING_X, DRAFT_PADDING_Y))
                    .show(ui, |ui| {
                        ui.add(
                            Label::new(
                                RichText::new(content)
                                    .font(FontId::monospace(DETAIL_FONT_SIZE))
                                    .line_height(Some(DETAIL_LINE_HEIGHT))
                                    .color(tokens.foreground),
                            )
                            .wrap(),
                        );
                    });
            },
        );
        saved
    })
    .inner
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

    const ORIGINAL_BAND_HEIGHT: f32 = 36.0;
    const ORIGINAL_BAND_INSET: f32 = 12.0;
    const ORIGINAL_BAND_GAP: f32 = 8.0;
    const ORIGINAL_BAND_ALPHA: f32 = 0.15;

    #[test]
    fn 누락_초안_띠는_좁은_폭에서도_글이_저장_버튼과_겹치지_않고_띠_높이와_버튼_오른쪽_끝을_지킨다()
    {
        let context = egui::Context::default();
        context.enable_accesskit();
        let locale = english();
        let message = presentation::message(&locale, "editor.sourceDeleted", &[]);
        let save = presentation::message(&locale, "editor.saveDraftAs", &[]);
        let fill = Tokens::resolve(&context)
            .destructive
            .gamma_multiply(ORIGINAL_BAND_ALPHA);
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
                            show_missing_draft(ui, &locale, "missing-draft-test", "draft")
                        });
                    },
                );
                output.textures_delta.clear();
            }
            let band = output
                .shapes
                .iter()
                .find_map(|clipped| match &clipped.shape {
                    egui::Shape::Rect(rect) if rect.fill == fill => Some(rect.rect),
                    _ => None,
                });
            let text = output
                .shapes
                .iter()
                .find_map(|clipped| match &clipped.shape {
                    egui::Shape::Text(shape) if shape.galley.job.text == message => {
                        Some(shape.galley.rect.translate(shape.pos.to_vec2()))
                    }
                    _ => None,
                });
            let button = taide_native_ui::button_audit::buttons(&output, area)
                .into_iter()
                .find(|button| button.label == save);
            match (band, text, button) {
                (Some(band), Some(text), Some(button))
                    if near(band.height(), ORIGINAL_BAND_HEIGHT)
                        && near(band.left(), area.left())
                        && near(band.right(), area.right())
                        && near(button.rect.right(), area.right() - ORIGINAL_BAND_INSET)
                        && text.right() <= button.rect.left() - ORIGINAL_BAND_GAP + TOLERANCE => {}
                pieces => failures.push(format!("{case}: {pieces:?}")),
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }

    #[test]
    fn 누락_초안_보기는_호출한_ui의_항목_간격을_바꾸지_않는다() {
        let context = egui::Context::default();
        let locale = english();
        let mut spacing = None;
        let mut output = context.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, FRAME_SIZE)),
                ..Default::default()
            },
            |ui| {
                let before = ui.spacing().item_spacing;
                show_missing_draft(ui, &locale, "missing-draft-spacing-test", "draft");
                spacing = Some((before, ui.spacing().item_spacing));
            },
        );
        output.textures_delta.clear();
        let (before, after) = spacing.expect("missing draft was drawn");
        assert_eq!(after, before);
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
