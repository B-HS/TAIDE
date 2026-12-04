use egui::Context;
use taide_native_ui::intents::commands::Intent;
use taide_native_ui::snapshot::ShellSnapshot;

use crate::remote_surfaces::{RemoteActions, Strings};

#[derive(Default)]
pub struct State {}

pub fn apply_intent(
    _state: &mut State,
    actions: &mut dyn RemoteActions,
    _strings: &Strings,
    _snapshot: &ShellSnapshot,
    context: &Context,
    intent: Intent,
) {
    match intent {
        Intent::OpenPalette(_) => {}
        Intent::OpenKeybindings => {
            actions.open_keybindings(context);
        }
    }
}
