use eframe::egui;
use taide_model::locale::ResolvedLocale;
use taide_native_ui::ui_button::{Size, Spec, Variant};
use taide_native_ui::ui_dialog::{self, Focus};
use taide_native_ui::ui_tokens::Tokens;

const DIALOG_ID: &str = "native-open-project-by-path";
const INPUT_ID: &str = "native-open-project-by-path-input";

/// `open-project-by-path-dialog.tsx`: the typed path is trimmed and handed to the project open
/// command as is; the input is cleared on every open.
#[derive(Default)]
pub(crate) struct OpenPathDialog {
    is_open: bool,
    path: String,
    is_pending: bool,
    focus: bool,
    dialog: Option<Focus>,
}

impl OpenPathDialog {
    pub(crate) fn open(&mut self) {
        self.is_open = true;
        self.path.clear();
        self.is_pending = false;
        self.focus = true;
        self.dialog = None;
    }

    pub(crate) fn is_open(&self) -> bool {
        self.is_open
    }

    /// Drops the dialog like the original window reload; a submitted open still settles.
    pub(crate) fn close(&mut self) {
        self.is_open = false;
    }

    /// Settles a submitted open: success closes the dialog, failure keeps the typed path.
    pub(crate) fn finish(&mut self, is_success: bool) {
        self.is_pending = false;
        if is_success {
            self.is_open = false;
        }
    }

    /// Returns the trimmed path to open when the user confirms.
    pub(crate) fn show(
        &mut self,
        context: &egui::Context,
        locale: &ResolvedLocale,
    ) -> Option<String> {
        if !self.is_open {
            self.dialog = None;
            return None;
        }
        let text = |key| crate::presentation::message(locale, key, &[]);
        let (title, close, cancel, confirm, placeholder) = (
            text("sidebar.openByPathTitle"),
            text("common.close"),
            text("common.cancel"),
            text("app.openProject"),
            text("sidebar.openByPathPlaceholder"),
        );
        let tokens = Tokens::resolve(context);
        let can_confirm = !self.path.trim().is_empty() && !self.is_pending;
        let path = &mut self.path;
        let refocus = &mut self.focus;
        let mut confirmed = false;
        let mut cancelled = false;
        let shown = ui_dialog::dialog(
            context,
            egui::Id::new(DIALOG_ID),
            self.dialog.get_or_insert_with(|| Focus::capture(context)),
            ui_dialog::DialogFrame {
                dialog: &ui_dialog::Dialog {
                    title: &title,
                    description: None,
                    close_label: &close,
                    show_close: true,
                    footer_close: false,
                    max_width: ui_dialog::DEFAULT_WIDTH,
                },
                tokens: &tokens,
                enabled: true,
            },
            |ui, order| {
                let input = ui.add(
                    egui::TextEdit::singleline(path)
                        .id(egui::Id::new(INPUT_ID))
                        .hint_text(placeholder.as_str())
                        .desired_width(f32::INFINITY),
                );
                order.push(input.id);
                if std::mem::take(refocus) {
                    input.request_focus();
                }
                if input.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                    confirmed = true;
                    *refocus = true;
                }
                let buttons = ui_dialog::footer(
                    ui,
                    vec![
                        Spec::new(&cancel, Variant::Outline, Size::Default),
                        Spec::new(&confirm, Variant::Default, Size::Default).enabled(can_confirm),
                    ],
                    &tokens,
                );
                order.extend(
                    buttons
                        .iter()
                        .filter(|button| button.enabled())
                        .map(|button| button.id),
                );
                cancelled = buttons[0].clicked();
                confirmed |= buttons[1].clicked();
            },
            |_, _| (),
        );
        if cancelled || shown.close {
            self.is_open = false;
            self.dialog = None;
            return None;
        }
        let trimmed = self.path.trim().to_owned();
        if confirmed && !trimmed.is_empty() && !self.is_pending {
            self.is_pending = true;
            return Some(trimmed);
        }
        None
    }
}

#[cfg(test)]
#[path = "open-path-dialog-tests.rs"]
mod tests;
