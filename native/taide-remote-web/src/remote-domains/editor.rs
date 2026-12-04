use egui::Context;
use taide_native_ui::intents::editor::Intent;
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
        Intent::NewUntitled { .. } => {}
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
