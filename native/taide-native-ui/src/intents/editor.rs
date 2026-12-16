use taide_model::ids::{PaneId, ProjectId, ShellSlotId, TabId};

use crate::command_registry::{DocumentEdit, FoldCommand};

#[derive(Debug, Clone)]
pub enum Intent {
    NewUntitled {
        project: ProjectId,
        pane: PaneId,
    },
    ChooseIndentation {
        tab: TabId,
        command: crate::command_registry::IndentationCommand,
    },
    FormatEditor {
        tab: TabId,
        command: taide_native_editor::formatting::Command,
    },
    RenameEditor {
        tab: TabId,
    },
    CodeActions {
        tab: TabId,
        command: crate::editor_code_actions::Command,
    },
    ToggleEditorStickyScroll,
    RequestSaveTab(TabId),
    RequestSaveTabAs(TabId),
    SaveAllTabs,
    EditDocument {
        tab: TabId,
        edit: DocumentEdit,
    },
    FoldDocument {
        tab: TabId,
        command: FoldCommand,
    },
    UnicodeHighlight(crate::command_registry::UnicodeHighlightCommand),
    FontZoom(crate::command_registry::FontZoom),
    ToggleInlineSuggestToolbar,
    ToggleTabFocusMode,
    ToggleProblems {
        slot: ShellSlotId,
    },
    NavigateHistory {
        forward: bool,
    },
    ShowOrFocusStandaloneColorPicker {
        tab: TabId,
    },
}
