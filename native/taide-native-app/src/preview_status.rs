use eframe::egui::{self, Color32, FontId, Id, Ui, vec2};
use taide_model::ids::TabId;
use taide_model::locale::ResolvedLocale;
use taide_native_ui::lucide_icons::{self, Lucide};
use taide_native_ui::ui_button::{self, Size, Spec, Variant};
use taide_native_ui::ui_tokens::Tokens;

use crate::presentation::message;
use crate::preview::Failure;

pub const EXTERNAL_ACTION_KEY: &str = "preview.openExternally";
const TEXT_SIZE: f32 = 12.0;
const STATUS_TEXT_SIZE: f32 = 14.0;
const STATUS_ICON_SIZE: f32 = 20.0;
const STATUS_GAP: f32 = 12.0;
const UNSUPPORTED_ICON_SIZE: f32 = 40.0;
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
    let text_height = ui
        .painter()
        .layout_no_wrap(
            label.clone(),
            FontId::proportional(STATUS_TEXT_SIZE),
            appearance.foreground,
        )
        .size()
        .y;
    let subtitle_height = if is_read {
        SUBTITLE_GAP
            + ui.painter()
                .layout_no_wrap(
                    file_name.into(),
                    FontId::proportional(TEXT_SIZE),
                    appearance.foreground,
                )
                .size()
                .y
    } else {
        0.0
    };
    let action_height = if is_failed {
        STATUS_GAP + Size::Sm.height()
    } else {
        0.0
    };
    let height = icon_size + STATUS_GAP + text_height + subtitle_height + action_height;
    let color = if is_read {
        appearance.muted
    } else {
        appearance.foreground
    };
    ui.add_space(((ui.available_height() - height) / 2.0).max(0.0));
    ui.vertical_centered(|ui| {
        ui.spacing_mut().item_spacing.y = STATUS_GAP;
        if is_failed {
            let (_, rect) = ui.allocate_space(vec2(icon_size, icon_size));
            let icon = if is_read {
                Lucide::FileQuestion
            } else {
                Lucide::FileWarning
            };
            lucide_icons::paint(ui.painter(), rect, icon, color);
        } else {
            ui.add(egui::Spinner::new().size(STATUS_ICON_SIZE));
        }
        ui.vertical_centered(|ui| {
            ui.spacing_mut().item_spacing.y = SUBTITLE_GAP;
            ui.label(
                egui::RichText::new(label)
                    .size(STATUS_TEXT_SIZE)
                    .color(if is_read {
                        appearance.muted
                    } else {
                        appearance.foreground
                    }),
            );
            if is_read {
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(file_name)
                            .size(TEXT_SIZE)
                            .color(appearance.foreground.gamma_multiply(SUBTITLE_ALPHA)),
                    )
                    .truncate(),
                );
            }
        });
        is_failed && open_external(ui, tab, is_read, locale, color)
    })
    .inner
}

pub fn show_empty(ui: &mut Ui, locale: &ResolvedLocale, appearance: &Appearance, key: &str) {
    let label = message(locale, key, &[]);
    let text_height = ui
        .painter()
        .layout_no_wrap(
            label.clone(),
            FontId::proportional(STATUS_TEXT_SIZE),
            appearance.foreground,
        )
        .size()
        .y;
    let height = STATUS_ICON_SIZE + STATUS_GAP + text_height;
    ui.add_space(((ui.available_height() - height) / 2.0).max(0.0));
    ui.vertical_centered(|ui| {
        ui.spacing_mut().item_spacing.y = STATUS_GAP;
        let (_, rect) = ui.allocate_space(vec2(STATUS_ICON_SIZE, STATUS_ICON_SIZE));
        lucide_icons::paint(
            ui.painter(),
            rect,
            Lucide::FileWarning,
            appearance.foreground,
        );
        ui.label(
            egui::RichText::new(label)
                .size(STATUS_TEXT_SIZE)
                .color(appearance.foreground),
        );
    });
}
