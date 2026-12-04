use egui::Context;
use taide_native_ui::intents::explorer_search::Intent;
use taide_native_ui::snapshot::ShellSnapshot;

use crate::remote_surfaces::{RemoteActions, Strings};

#[derive(Default)]
pub struct State {}

pub fn apply_intent(
    _state: &mut State,
    _actions: &mut dyn RemoteActions,
    _strings: &Strings,
    _snapshot: &ShellSnapshot,
    _context: &Context,
    intent: Intent,
) {
    match intent {
        Intent::RevealInExplorer { .. } => {}
        Intent::RevealInAuxiliaryExplorer { .. } => {}
        Intent::ToggleAuxiliaryExplorer { .. } => {}
        Intent::SetAuxiliaryExplorerOpen { .. } => {}
        Intent::ShowExplorer { .. } => {}
        Intent::ShowAuxiliaryExplorer { .. } => {}
        Intent::ReopenProject { .. } => {}
        Intent::OpenSearch { .. } => {}
        Intent::OpenAuxiliarySearch { .. } => {}
    }
}
