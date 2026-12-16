use egui;
use taide_model::layout::Tab;
use taide_model::locale::ResolvedLocale;

use crate::ui_dialog::{self, AlertChoice, Variant};
use crate::ui_tokens::Tokens;

const DISCARD_ACTION: usize = 0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloseChoice {
    Save,
    Discard,
    Cancel,
}

pub fn show(
    context: &egui::Context,
    locale: &ResolvedLocale,
    tab: &Tab,
    busy: bool,
) -> Option<CloseChoice> {
    show_titles(context, locale, std::slice::from_ref(&tab.title), busy)
}

pub fn show_titles(
    context: &egui::Context,
    locale: &ResolvedLocale,
    titles: &[String],
    busy: bool,
) -> Option<CloseChoice> {
    let message =
        |key, arguments: &[(&str, &str)]| crate::presentation::message(locale, key, arguments);
    let description = if titles.len() == 1 {
        message("tab.confirmCloseDirtyDescription", &[("title", &titles[0])])
    } else {
        message(
            "tab.confirmCloseDirtyDescriptionMany",
            &[
                ("count", &titles.len().to_string()),
                ("titles", &titles.join(", ")),
            ],
        )
    };
    let title = message("tab.confirmCloseDirtyTitle", &[]);
    let cancel = message("common.cancel", &[]);
    let discard = message("tab.confirmCloseDirtyDiscard", &[]);
    let save = message("tab.confirmCloseDirtySave", &[]);
    let actions = [
        (discard.as_str(), Variant::Destructive),
        (save.as_str(), Variant::Default),
    ];
    let shown = ui_dialog::alert_retained(
        context,
        egui::Id::new("native-close-dirty-tab"),
        &ui_dialog::Alert {
            title: &title,
            description: &description,
            cancel: &cancel,
            actions: &actions,
            size: ui_dialog::Size::Default,
        },
        &Tokens::resolve(context),
        !busy,
    );
    match shown.choice? {
        AlertChoice::Cancel | AlertChoice::Escape => Some(CloseChoice::Cancel),
        AlertChoice::Action(DISCARD_ACTION) => Some(CloseChoice::Discard),
        AlertChoice::Action(_) => Some(CloseChoice::Save),
    }
}

#[cfg(test)]
#[path = "close-dialog-tests.rs"]
mod tests;
