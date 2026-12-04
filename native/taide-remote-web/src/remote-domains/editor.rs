use egui::Context;
use serde_json::json;
use taide_model::error::AppError;
use taide_model::ids::{PaneId, ProjectId};
use taide_native_ui::intents::editor::Intent;
use taide_native_ui::snapshot::ShellSnapshot;

use crate::remote_surfaces::{RemoteActions, Strings};
use crate::shell::Call;

#[derive(Default)]
pub struct State {}

pub fn new_untitled_call(project: &ProjectId, pane: &PaneId) -> Call {
    Call {
        command: "layout_open_untitled",
        args: json!({"projectId": project, "target": pane}),
    }
}

pub fn apply_intent(
    _state: &mut State,
    actions: &mut dyn RemoteActions,
    _strings: &Strings,
    _snapshot: &ShellSnapshot,
    _context: &Context,
    intent: Intent,
) {
    match intent {
        Intent::NewUntitled { project, pane } => {
            let call = new_untitled_call(&project, &pane);
            if let Err(error) = actions.invoke(call.command, call.args) {
                actions.notify_error(AppError::Internal(format!(
                    "layout_open_untitled failed: {error:?}"
                )));
            }
        }
        Intent::ChooseIndentation { .. } => {}
        Intent::FormatEditor { .. } => {}
        Intent::RenameEditor { .. } => {}
        Intent::CodeActions { .. } => {}
        Intent::ToggleEditorStickyScroll => {}
        Intent::RequestSaveTab(_) => {}
        Intent::EditDocument { .. } => {}
        Intent::FoldDocument { .. } => {}
        Intent::UnicodeHighlight(_) => {}
        Intent::FontZoom(_) => {}
        Intent::ToggleInlineSuggestToolbar => {}
        Intent::ToggleTabFocusMode => {}
        Intent::ShowOrFocusStandaloneColorPicker { .. } => {}
    }
}
