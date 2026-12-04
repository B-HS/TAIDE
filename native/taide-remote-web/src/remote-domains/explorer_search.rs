use egui::Context;
use serde_json::json;
use taide_native_ui::intents::explorer_search::Intent;
use taide_native_ui::shell::ExplorerMount;
use taide_native_ui::snapshot::ShellSnapshot;
use taide_native_ui::symbol_sidebar::View;

use crate::explorer_ui::{self, MountKey};
use crate::remote_surfaces::{RemoteActions, Strings};

#[derive(Default)]
pub struct State {}

pub fn apply_intent(
    _state: &mut State,
    actions: &mut dyn RemoteActions,
    _strings: &Strings,
    _snapshot: &ShellSnapshot,
    _context: &Context,
    intent: Intent,
) {
    match intent {
        Intent::RevealInExplorer {
            project,
            slot,
            path,
            rename: _,
        } => {
            let key = MountKey::new(&project, ExplorerMount::Slot(&slot));
            explorer_ui::reveal(actions, key, path);
        }
        Intent::RevealInAuxiliaryExplorer {
            project,
            slot,
            path,
            rename: _,
        } => {
            let key = MountKey::new(&project, ExplorerMount::Auxiliary(slot));
            explorer_ui::reveal(actions, key, path);
        }
        Intent::ToggleAuxiliaryExplorer { .. } | Intent::SetAuxiliaryExplorerOpen { .. } => {}
        Intent::ShowExplorer { project, slot } => {
            let mount = ExplorerMount::Slot(&slot);
            explorer_ui::set_view(actions, &project, mount, View::Files);
            let key = MountKey::new(&project, mount);
            explorer_ui::ensure_rows(actions, key);
        }
        Intent::ShowAuxiliaryExplorer { project, slot } => {
            let mount = ExplorerMount::Auxiliary(slot);
            explorer_ui::set_view(actions, &project, mount, View::Files);
            let key = MountKey::new(&project, mount);
            explorer_ui::ensure_rows(actions, key);
        }
        Intent::ReopenProject { project, root } => {
            if actions
                .invoke("project_close", json!({"projectId": project}))
                .is_ok()
            {
                let _ = actions.invoke("project_open", json!({"path": root}));
            }
        }
        Intent::OpenSearch {
            project,
            slot,
            replace: _,
        } => {
            explorer_ui::set_view(actions, &project, ExplorerMount::Slot(&slot), View::Search);
        }
        Intent::OpenAuxiliarySearch {
            project,
            slot,
            replace: _,
        } => {
            explorer_ui::set_view(
                actions,
                &project,
                ExplorerMount::Auxiliary(slot),
                View::Search,
            );
        }
    }
}
