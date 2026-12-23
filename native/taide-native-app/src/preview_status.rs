use std::f32::consts::TAU;

use eframe::egui::{self, Color32, Id, Rect, Ui, Vec2, vec2};
use taide_model::ids::TabId;
use taide_model::locale::ResolvedLocale;
use taide_native_ui::line_text;
use taide_native_ui::lucide_icons::{self, Lucide};
use taide_native_ui::ui_button::{self, Size, Spec, Variant};
use taide_native_ui::ui_tokens::Tokens;

use crate::presentation::message;
use crate::preview::Failure;

pub const EXTERNAL_ACTION_KEY: &str = "preview.openExternally";
const TEXT_SIZE: f32 = 12.0;
const TEXT_LINE_HEIGHT: f32 = 16.0;
const STATUS_TEXT_SIZE: f32 = 14.0;
const STATUS_LINE_HEIGHT: f32 = 20.0;
const SPIN_SECONDS: f64 = 1.0;
const SPIN_ORIGIN: Vec2 = Vec2::splat(0.5);
const STATUS_ICON_SIZE: f32 = 20.0;
const STATUS_GAP: f32 = 12.0;
const UNSUPPORTED_ICON_SIZE: f32 = 40.0;
const UNSUPPORTED_PADDING: f32 = 16.0;
const MAX_NAME_WIDTH: f32 = 448.0;
const SUBTITLE_GAP: f32 = 4.0;
const SUBTITLE_ALPHA: f32 = 0.7;
const EXTERNAL_ICON_SIZE: f32 = 16.0;

pub struct Appearance {
    pub background: Color32,
    pub border: Color32,
    pub foreground: Color32,
    pub muted: Color32,
}

pub fn control_id(viewport: egui::ViewportId, tab: &TabId, key: &str) -> Id {
    Id::new(("native-preview-status-control", viewport, tab, key))
}

fn open_external(
    ui: &mut Ui,
    tab: &TabId,
    with_icon: bool,
    locale: &ResolvedLocale,
    color: Color32,
) -> bool {
    let label = message(locale, EXTERNAL_ACTION_KEY, &[]);
    let icon = with_icon
        .then(|| lucide_icons::image(ui.ctx(), Lucide::ExternalLink, EXTERNAL_ICON_SIZE, color))
        .flatten();
    let spec = Spec::new(&label, Variant::Outline, Size::Sm)
        .icon(icon, Some(EXTERNAL_ICON_SIZE))
        .color(Some(color));
    let id = control_id(ui.ctx().viewport_id(), tab, EXTERNAL_ACTION_KEY);
    let tokens = Tokens::resolve(ui.ctx());
    ui_button::show_with_id(ui, id, &label, spec, &tokens).clicked()
}

fn spinner(ui: &Ui, rect: Rect, color: Color32) {
    ui.ctx().request_repaint();
    let turn = ui.input(|input| input.time).rem_euclid(SPIN_SECONDS) / SPIN_SECONDS;
    if let Some(image) = lucide_icons::image(ui.ctx(), Lucide::LoaderCircle, rect.width(), color) {
        image
            .rotate(turn as f32 * TAU, SPIN_ORIGIN)
            .paint_at(ui, rect);
    }
}

fn line(text: &str, size: f32, line_height: f32, color: Color32) -> line_text::Label {
    line_text::Label::new(
        egui::RichText::new(text)
            .size(size)
            .line_height(Some(line_height))
            .color(color),
    )
}

pub fn show(
    ui: &mut Ui,
    tab: &TabId,
    failure: Option<&Failure>,
    file_name: &str,
    locale: &ResolvedLocale,
    appearance: &Appearance,
    decode_error_key: &str,
) -> bool {
    let is_failed = failure.is_some();
    let is_read = matches!(failure, Some(Failure::Read(_)));
    let key = if is_read {
        "preview.notSupported"
    } else if is_failed {
        decode_error_key
    } else {
        "common.loading"
    };
    let label = message(locale, key, &[]);
    let icon_size = if is_read {
        UNSUPPORTED_ICON_SIZE
    } else {
        STATUS_ICON_SIZE
    };
    let subtitle_height = if is_read {
        SUBTITLE_GAP + TEXT_LINE_HEIGHT
    } else {
        0.0
    };
    let action_height = if is_failed {
        STATUS_GAP + Size::Sm.height()
    } else {
        0.0
    };
    let height = icon_size + STATUS_GAP + STATUS_LINE_HEIGHT + subtitle_height + action_height;
    let color = if is_read {
        appearance.muted
    } else {
        appearance.foreground
    };
    let name_width = (ui.available_width() - UNSUPPORTED_PADDING * 2.0).clamp(0.0, MAX_NAME_WIDTH);
    ui.add_space(((ui.available_height() - height) / 2.0).max(0.0));
    ui.vertical_centered(|ui| {
        ui.spacing_mut().item_spacing.y = STATUS_GAP;
        let (_, rect) = ui.allocate_space(Vec2::splat(icon_size));
        if is_failed {
            let icon = if is_read {
                Lucide::FileQuestion
            } else {
                Lucide::FileWarning
            };
            lucide_icons::paint(ui.painter(), rect, icon, color);
        } else {
            spinner(ui, rect, color);
        }
        ui.vertical_centered(|ui| {
            ui.spacing_mut().item_spacing.y = SUBTITLE_GAP;
            ui.add(line(&label, STATUS_TEXT_SIZE, STATUS_LINE_HEIGHT, color));
            if is_read {
                ui.allocate_ui_with_layout(
                    vec2(name_width, TEXT_LINE_HEIGHT),
                    egui::Layout::top_down(egui::Align::Center),
                    |ui| {
                        let color = appearance.foreground.gamma_multiply(SUBTITLE_ALPHA);
                        ui.add(line(file_name, TEXT_SIZE, TEXT_LINE_HEIGHT, color).truncate());
                    },
                );
            }
        });
        is_failed && open_external(ui, tab, is_read, locale, color)
    })
    .inner
}

/// The centered icon and message of a preview with nothing to show.
pub fn show_empty(
    ui: &mut Ui,
    locale: &ResolvedLocale,
    appearance: &Appearance,
    icon: Lucide,
    key: &str,
) {
    let height = STATUS_ICON_SIZE + STATUS_GAP + STATUS_LINE_HEIGHT;
    ui.add_space(((ui.available_height() - height) / 2.0).max(0.0));
    ui.vertical_centered(|ui| {
        ui.spacing_mut().item_spacing.y = STATUS_GAP;
        let (_, rect) = ui.allocate_space(Vec2::splat(STATUS_ICON_SIZE));
        lucide_icons::paint(ui.painter(), rect, icon, appearance.foreground);
        ui.add(line(
            &message(locale, key, &[]),
            STATUS_TEXT_SIZE,
            STATUS_LINE_HEIGHT,
            appearance.foreground,
        ));
    });
}

#[cfg(test)]
#[path = "preview-parity-tests.rs"]
mod parity_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use taide_model::error::AppError;

    const SCREEN: egui::Vec2 = vec2(1000.0, 700.0);
    const AREAS: [egui::Rect; 2] = [
        egui::Rect {
            min: egui::pos2(40.0, 60.0),
            max: egui::pos2(940.0, 660.0),
        },
        egui::Rect {
            min: egui::pos2(10.0, 20.0),
            max: egui::pos2(330.0, 240.0),
        },
    ];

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

    fn appearance() -> Appearance {
        Appearance {
            background: Color32::BLACK,
            border: Color32::DARK_GRAY,
            foreground: Color32::from_rgb(220, 220, 220),
            muted: Color32::from_rgb(140, 140, 140),
        }
    }

    #[test]
    fn preview_상태와_지원_안_함과_빈_화면은_원본_preview_status처럼_아이콘_글_버튼_묶음을_영역_가운데에_둔다()
     {
        let context = egui::Context::default();
        context.enable_accesskit();
        let locale = english();
        let tab = TabId::new();
        let failures_of = [
            (
                "read",
                Some(Failure::Read(AppError::Internal("synthetic".into()))),
            ),
            (
                "decode",
                Some(Failure::Decode(AppError::Internal("synthetic".into()))),
            ),
            ("empty", None),
        ];
        let mut failures = Vec::new();
        for (name, failure) in &failures_of {
            for area in AREAS {
                let mut output = egui::FullOutput::default();
                for _ in 0..2 {
                    output = context.run_ui(
                        egui::RawInput {
                            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
                            ..Default::default()
                        },
                        |ui| {
                            ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
                                match failure {
                                    Some(failure) => {
                                        show(
                                            ui,
                                            &tab,
                                            Some(failure),
                                            "synthetic.xlsx",
                                            &locale,
                                            &appearance(),
                                            "preview.decodeFailed",
                                        );
                                    }
                                    None => show_empty(
                                        ui,
                                        &locale,
                                        &appearance(),
                                        Lucide::FileWarning,
                                        "preview.notSupported",
                                    ),
                                }
                            });
                        },
                    );
                    output.textures_delta.clear();
                }
                failures.extend(
                    taide_native_ui::button_audit::empty_state_findings(&output, area)
                        .into_iter()
                        .map(|finding| format!("{name} {area:?}: {finding}")),
                );
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }
}
