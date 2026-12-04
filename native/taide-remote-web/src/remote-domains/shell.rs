use egui::Context;
use taide_model::ids::{PaneId, ProjectGroupId, ProjectId, TabId};
use taide_native_ui::snapshot::ShellSnapshot;

use crate::remote_surfaces::{RemoteActions, Strings};

#[derive(Default)]
pub struct State {}

impl State {
    pub fn open_file_dialog(&mut self) {}

    pub fn open_project_by_path(&mut self) {}

    pub fn open_welcome(&mut self, _project: &ProjectId, _pane: &PaneId) {}

    pub fn copy_text(&mut self, actions: &mut dyn RemoteActions, strings: &Strings, text: &str) {
        if actions.copy_text(text).is_err() {
            actions.toast_error(strings.text("common.copyFailed"));
        }
    }

    pub fn new_project_group(&mut self, _project: &ProjectId) {}

    pub fn edit_project_group(&mut self, _group: &ProjectGroupId) {}

    pub fn delete_project_group(&mut self, _group: &ProjectGroupId) {}

    pub fn edit_project_display(&mut self, _project: &ProjectId) {}

    pub fn request_close_tab(&mut self, _tab: &TabId) {}

    pub fn request_close_tabs(&mut self, _tabs: &[TabId]) {}
}

pub fn apply_intent(
    _state: &mut State,
    _actions: &mut dyn RemoteActions,
    _strings: &Strings,
    _snapshot: &ShellSnapshot,
    _context: &Context,
    intent: taide_native_ui::intents::shell::Intent,
) {
    match intent {}
}
