use egui::{Color32, FontId, Response, Ui, vec2};
use taide_model::{error::AppResult, locale::ResolvedLocale, theme::ResolvedTheme};

use crate::line_text;
use crate::lucide_icons::{self, Lucide};
use crate::presentation::{color, message};

#[derive(Debug, Default, PartialEq, Eq)]
pub struct ChordStatus {
    pub shortcut: Option<String>,
    pub no_match: bool,
}

const TEXT_SIZE: f32 = 11.0;
const ICON_SIZE: f32 = 12.0;
const ICON_GAP: f32 = 4.0;

pub struct Appearance {
    warning: Color32,
    error: Color32,
}

impl Appearance {
    pub fn new(theme: &ResolvedTheme) -> AppResult<Self> {
        Ok(Self {
            warning: color(theme, "statusIndicator.warning")?,
            error: color(theme, "statusIndicator.error")?,
        })
    }
}

fn label(locale: &ResolvedLocale, status: &ChordStatus) -> Option<String> {
    if status.no_match {
        return Some(message(locale, "keymap.chordNoMatch", &[]));
    }
    status
        .shortcut
        .as_ref()
        .map(|shortcut| message(locale, "keymap.chordPending", &[("shortcut", shortcut)]))
}

pub fn show(
    ui: &mut Ui,
    locale: &ResolvedLocale,
    appearance: &Appearance,
    status: &ChordStatus,
) -> Option<Response> {
    let text = label(locale, status)?;
    let color = if status.no_match {
        appearance.error
    } else {
        appearance.warning
    };
    Some(
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = ICON_GAP;
            let (rect, _) =
                ui.allocate_exact_size(vec2(ICON_SIZE, ICON_SIZE), egui::Sense::hover());
            lucide_icons::paint(ui.painter(), rect, Lucide::Keyboard, color);
            ui.add(
                line_text::Label::new(
                    egui::RichText::new(text)
                        .font(FontId::proportional(TEXT_SIZE))
                        .color(color),
                )
                .extend()
                .selectable(false),
            );
        })
        .response,
    )
}

#[cfg(test)]
#[path = "status-chord-tests.rs"]
mod tests;
