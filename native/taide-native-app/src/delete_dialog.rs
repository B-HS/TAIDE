use eframe::egui::{self, Response};
use taide_model::locale::ResolvedLocale;
use taide_native_ui::ui_dialog::{self, AlertChoice, Variant};
use taide_native_ui::ui_tokens::Tokens;

use crate::explorer_delete::Request;

const DELETE_ACTION: usize = 0;

pub struct Confirmation {
    pub request: Request,
}

pub struct Output {
    pub choice: Option<bool>,
    pub cancel: Response,
    pub confirm: Response,
}

impl Confirmation {
    pub fn new(request: Request) -> Self {
        Self { request }
    }

    pub fn show(&mut self, context: &egui::Context, locale: &ResolvedLocale) -> Output {
        let message =
            |key, arguments: &[(&str, &str)]| crate::presentation::message(locale, key, arguments);
        let name = [("name", self.request.name.as_str())];
        let title = message("explorer.deleteConfirmTitle", &name);
        let description = message("explorer.deleteConfirmDescription", &name);
        let cancel = message("common.cancel", &[]);
        let delete = message("explorer.delete", &[]);
        let actions = [(delete.as_str(), Variant::Destructive)];
        let shown = ui_dialog::alert_retained(
            context,
            egui::Id::new("native-explorer-delete-confirmation"),
            &ui_dialog::Alert {
                title: &title,
                description: &description,
                cancel: &cancel,
                actions: &actions,
                size: ui_dialog::Size::Default,
            },
            &Tokens::resolve(context),
            true,
        );
        let mut drawn = shown.actions;
        Output {
            choice: shown
                .choice
                .map(|choice| choice == AlertChoice::Action(DELETE_ACTION)),
            cancel: shown.cancel,
            confirm: drawn.swap_remove(DELETE_ACTION),
        }
    }
}
