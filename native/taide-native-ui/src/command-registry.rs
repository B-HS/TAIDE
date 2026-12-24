use std::collections::HashSet;
use std::sync::OnceLock;

use serde_json::Value;
use taide_model::error::{AppError, AppResult};
use taide_model::ids::{ProjectId, ShellSlotId};
use taide_model::locale::ResolvedLocale;
use taide_native_editor::cursor_commands::CursorCommand;
pub use taide_native_editor::folding::FoldCommand;
use taide_native_editor::line_commands::{LineCommand, TextCase};

const CATALOG: &str = include_str!("keybinding-commands.json");
const EDITOR_ACTION_PREFIX: &str = "monaco.";
const MAC_PLATFORM: &str = "mac";
pub const EDITOR_FIND_AVAILABLE: bool = cfg!(feature = "native-host");
pub const EDITOR_SYNTAX_FOLDING_AVAILABLE: bool = cfg!(feature = "native-host");
pub const EDITOR_LOCATIONS_AVAILABLE: bool = cfg!(feature = "native-host");
pub const EDITOR_CONTEXT_MENU_AVAILABLE: bool = cfg!(feature = "native-host");
pub const EDITOR_DOCUMENTATION_AVAILABLE: bool = cfg!(feature = "native-host");
pub const EDITOR_HIGHLIGHTS_AVAILABLE: bool = cfg!(feature = "native-host");
pub const EDITOR_FORMATTING_AVAILABLE: bool = cfg!(feature = "native-host");
pub const EDITOR_RENAME_AVAILABLE: bool = cfg!(feature = "native-host");
pub const EDITOR_CODE_ACTIONS_AVAILABLE: bool = cfg!(feature = "native-host");
pub const EDITOR_AI_EDIT_AVAILABLE: bool = cfg!(feature = "native-host");
pub const EDITOR_COMMANDS_AVAILABLE: bool = cfg!(feature = "native-host");
const EDITOR_ACTIONS_WITHOUT_SUPPORT_GATE: [&str; 21] = [
    "editor.action.goToImplementation",
    "editor.action.goToLocation",
    "editor.action.goToReferences",
    "editor.action.goToTypeDefinition",
    "editor.action.inlineSuggest.toggleAlwaysShowToolbar",
    "editor.action.peekDeclaration",
    "editor.action.peekDefinition",
    "editor.action.peekImplementation",
    "editor.action.peekTypeDefinition",
    "editor.action.quickFix",
    "editor.action.referenceSearch.trigger",
    "editor.action.revealDeclaration",
    "editor.action.revealDefinition",
    "editor.action.revealDefinitionAside",
    "editor.action.showOrFocusStandaloneColorPicker",
    "editor.action.toggleStickyScroll",
    "editor.action.toggleTabFocusMode",
    "editor.action.unicodeHighlight.disableHighlightingOfAmbiguousCharacters",
    "editor.action.unicodeHighlight.disableHighlightingOfInvisibleCharacters",
    "editor.action.unicodeHighlight.disableHighlightingOfNonBasicAsciiCharacters",
    "editor.action.unicodeHighlight.showExcludeOptions",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Left,
    Right,
    Up,
    Down,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupTarget {
    Direction(Direction),
    Position(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabCycle {
    Next,
    Previous,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HighlightCommand {
    Next,
    Previous,
    Trigger,
}

impl HighlightCommand {
    pub fn from_action(action: &str) -> Option<Self> {
        match action {
            "editor.action.wordHighlight.next" => Some(Self::Next),
            "editor.action.wordHighlight.prev" => Some(Self::Previous),
            "editor.action.wordHighlight.trigger" => Some(Self::Trigger),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocumentEdit {
    DeleteAllLeft,
    OutdentLines,
    Line(LineCommand),
    Cursor(CursorCommand),
    #[cfg(feature = "native-host")]
    Find(crate::editor_find::FindCommand),
    #[cfg(feature = "native-host")]
    Problem(taide_native_editor::problem_navigation::Command),
    #[cfg(feature = "native-host")]
    Location(taide_native_editor::symbol_locations::Command),
    #[cfg(feature = "native-host")]
    Documentation(taide_native_editor::documentation::Command),
    #[cfg(feature = "native-host")]
    Completion(taide_native_editor::completion::Command),
    #[cfg(feature = "native-host")]
    Highlight(HighlightCommand),
    #[cfg(feature = "native-host")]
    CodeLens,
    #[cfg(feature = "native-host")]
    ContextMenu,
    #[cfg(feature = "native-host")]
    RunSelectedText,
    #[cfg(feature = "native-host")]
    Indentation(taide_native_editor::indent::Command),
    #[cfg(feature = "native-host")]
    OpenLink,
    #[cfg(feature = "native-host")]
    InPlaceReplace(taide_native_editor::inplace_replace::Direction),
    #[cfg(feature = "native-host")]
    PasteAsText,
    #[cfg(feature = "native-host")]
    CopyWithSyntaxHighlighting,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IndentationCommand {
    Tabs,
    Spaces,
    Display,
}

impl IndentationCommand {
    pub fn from_action(action: &str) -> Option<Self> {
        match action {
            "editor.action.indentUsingTabs" => Some(Self::Tabs),
            "editor.action.indentUsingSpaces" => Some(Self::Spaces),
            "editor.action.changeTabDisplaySize" => Some(Self::Display),
            _ => None,
        }
    }

    pub fn change(self, size: u32) -> taide_native_editor::indent::IndentationChange {
        use taide_native_editor::indent::IndentationChange;
        match self {
            Self::Tabs => IndentationChange::UseTabs(size),
            Self::Spaces => IndentationChange::UseSpaces(size),
            Self::Display => IndentationChange::DisplaySize(size),
        }
    }
}

/// The Unicode highlight switches the palette can turn off (`unicodeHighlighter.js` 501-563).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnicodeHighlightCommand {
    DisableAmbiguous,
    DisableInvisible,
    DisableNonBasicAscii,
}

impl UnicodeHighlightCommand {
    pub fn from_action(action: &str) -> Option<Self> {
        match action {
            "editor.action.unicodeHighlight.disableHighlightingOfAmbiguousCharacters" => {
                Some(Self::DisableAmbiguous)
            }
            "editor.action.unicodeHighlight.disableHighlightingOfInvisibleCharacters" => {
                Some(Self::DisableInvisible)
            }
            "editor.action.unicodeHighlight.disableHighlightingOfNonBasicAsciiCharacters" => {
                Some(Self::DisableNonBasicAscii)
            }
            _ => None,
        }
    }
}

/// The editor font zoom steps of the window realm (`fontZoom.js` 9-43).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontZoom {
    In,
    Out,
    Reset,
}

impl FontZoom {
    pub fn from_action(action: &str) -> Option<Self> {
        match action {
            "editor.action.fontZoomIn" => Some(Self::In),
            "editor.action.fontZoomOut" => Some(Self::Out),
            "editor.action.fontZoomReset" => Some(Self::Reset),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaletteEntry {
    Files,
    Commands,
    WorkspaceSymbols,
    Line,
    Symbol,
}

/// The Git commands that run on the active project (`git.commands.ts`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GitRun {
    RevertHead,
    CreateTagOnHead,
    OpenFileHistory,
    ToggleBlame,
    StageSelection,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Run {
    OpenPalette(PaletteEntry),
    OpenFolder,
    OpenSettingsTab,
    OpenSettingsFile,
    OpenKeybindingsEditor,
    OpenTerminalTab,
    ReopenClosedTab,
    CloseTab,
    ToggleSidebar,
    ShowExplorer,
    ShowGit,
    Git(GitRun),
    OpenSearch {
        replace: bool,
    },
    #[cfg(feature = "native-host")]
    OpenTaskRunner,
    Split,
    CycleTab(TabCycle),
    SaveActiveTab,
    ToggleTerminal,
    ToggleZenMode,
    FocusGroup(GroupTarget),
    MoveTabToGroup(Direction),
    CloseAllTabs,
    ChangeEditorFontSize {
        increase: bool,
    },
    #[cfg(feature = "native-host")]
    ToggleEditorStickyScroll,
    #[cfg(feature = "native-host")]
    ToggleEditorMinimap,
    #[cfg(feature = "native-host")]
    ToggleEditorWordWrap,
    #[cfg(feature = "native-host")]
    ToggleProblems,
    #[cfg(feature = "native-host")]
    NewUntitled,
    #[cfg(feature = "native-host")]
    SaveActiveTabAs,
    #[cfg(feature = "native-host")]
    SaveAllTabs,
    #[cfg(feature = "native-host")]
    CloseWindow,
    #[cfg(feature = "native-host")]
    ToggleFullScreen,
    #[cfg(feature = "native-host")]
    TogglePinTab,
    #[cfg(feature = "native-host")]
    NavigateHistory {
        forward: bool,
    },
    #[cfg(feature = "native-host")]
    ChooseIndentation(IndentationCommand),
    #[cfg(feature = "native-host")]
    FormatEditor(taide_native_editor::formatting::Command),
    #[cfg(feature = "native-host")]
    RenameEditor,
    #[cfg(feature = "native-host")]
    CodeActions(crate::editor_code_actions::Command),
    EditDocument(DocumentEdit),
    FoldDocument(FoldCommand),
    #[cfg(feature = "native-host")]
    Cli(crate::intents::terminal_agent::CliAction),
    #[cfg(feature = "native-host")]
    OpenWelcomeTab,
    #[cfg(feature = "native-host")]
    MoveFocusedTab(WindowMove),
    #[cfg(feature = "native-host")]
    UnicodeHighlight(UnicodeHighlightCommand),
    #[cfg(feature = "native-host")]
    FontZoom(FontZoom),
    #[cfg(feature = "native-host")]
    ToggleInlineSuggestToolbar,
    #[cfg(feature = "native-host")]
    ToggleTabFocusMode,
    #[cfg(feature = "native-host")]
    ShowOrFocusStandaloneColorPicker,
    #[cfg(feature = "native-host")]
    Sync(SyncRun),
    #[cfg(feature = "native-host")]
    ReloadWindow,
}

#[cfg(feature = "native-host")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowMove {
    NewWindow,
    MainWindow,
}

#[cfg(feature = "native-host")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyncRun {
    Upload,
    Download,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActiveEditor {
    pub is_read_only: bool,
    pub has_folding: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Execution {
    Native(Run),
    Unavailable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enablement {
    Always,
    Never,
    WebviewDiagnostics,
    MainWindow,
    AuxiliaryWindow,
    ActiveProject,
    ActiveEditor,
    SupportedEditorAction,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WindowKind {
    #[default]
    Main,
    Auxiliary,
}

#[derive(Clone, Debug, Default)]
pub struct CommandContext {
    pub active_project: Option<ProjectId>,
    pub focused_shell_slot: Option<ShellSlotId>,
    pub active_editor_actions: Option<HashSet<String>>,
    /// The diff the active tab shows instead of an editor, whose sides run only the find commands.
    #[cfg(feature = "native-host")]
    pub active_diff: Option<ActiveDiff>,
    pub window: WindowKind,
}

#[cfg(feature = "native-host")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActiveDiff {
    /// Neither side takes edits.
    pub is_read_only: bool,
}

#[cfg(feature = "native-host")]
impl ActiveDiff {
    fn runs(self, run: Run) -> bool {
        matches!(
            run,
            Run::EditDocument(DocumentEdit::Find(command))
                if !self.is_read_only || !command.requires_write()
        )
    }
}

#[derive(Clone, Debug)]
pub struct Command {
    pub id: String,
    pub title_key: String,
    pub category_key: Option<String>,
    pub keymap_id: Option<String>,
    pub title_default_value: Option<String>,
    pub default_binding_label: Option<String>,
    pub is_mac_only: bool,
    pub execution: Execution,
    pub enablement: Enablement,
}

impl Command {
    fn parse(value: &Value) -> AppResult<Self> {
        let text = |key: &str| value.get(key).and_then(Value::as_str).map(str::to_owned);
        let required = |key: &str| {
            text(key)
                .ok_or_else(|| AppError::Internal(format!("native command metadata missing {key}")))
        };
        let id = required("id")?;
        let keymap_id = text("keymapId");
        Ok(Self {
            title_key: required("titleKey")?,
            category_key: text("categoryKey"),
            title_default_value: text("titleDefaultValue"),
            default_binding_label: text("defaultBindingLabel"),
            is_mac_only: value.get("platform").and_then(Value::as_str) == Some(MAC_PLATFORM),
            execution: execution(&id, keymap_id.as_deref()),
            enablement: enablement(&id),
            keymap_id,
            id,
        })
    }

    pub fn editor_action_id(&self) -> Option<&str> {
        self.id.strip_prefix(EDITOR_ACTION_PREFIX)
    }

    pub fn runs_via_command(&self) -> bool {
        self.keymap_id.is_none() && self.editor_action_id().is_none()
    }

    pub fn is_registered(&self, is_mac: bool) -> bool {
        is_mac || !self.is_mac_only
    }

    pub fn runnable(&self, context: &CommandContext) -> Option<Run> {
        match self.execution {
            Execution::Native(run) if self.enablement.allows(self, context) => Some(run),
            #[cfg(feature = "native-host")]
            Execution::Native(run) if context.active_diff.is_some_and(|diff| diff.runs(run)) => {
                Some(run)
            }
            _ => None,
        }
    }

    pub fn is_runnable(&self, context: &CommandContext) -> bool {
        self.runnable(context).is_some()
    }

    pub fn label(&self, locale: &ResolvedLocale) -> String {
        format_categorized_label(
            locale,
            self.category_key.as_deref(),
            &self.title_key,
            self.title_default_value.as_deref(),
        )
    }
}

impl Enablement {
    fn allows(self, command: &Command, context: &CommandContext) -> bool {
        match self {
            Self::Always => true,
            Self::Never | Self::WebviewDiagnostics => false,
            Self::MainWindow => context.window != WindowKind::Auxiliary,
            Self::AuxiliaryWindow => context.window == WindowKind::Auxiliary,
            Self::ActiveProject => context.active_project.is_some(),
            Self::ActiveEditor => context.active_editor_actions.is_some(),
            Self::SupportedEditorAction => command
                .editor_action_id()
                .zip(context.active_editor_actions.as_ref())
                .is_some_and(|(action, supported)| supported.contains(action)),
        }
    }
}

fn enablement(id: &str) -> Enablement {
    #[cfg(feature = "native-host")]
    if id
        .strip_prefix(EDITOR_ACTION_PREFIX)
        .and_then(taide_native_editor::symbol_locations::Command::from_action)
        .is_some()
    {
        return Enablement::SupportedEditorAction;
    }
    #[cfg(feature = "native-host")]
    if id == "editor.find" || id == "terminal.runSelectedText" {
        return Enablement::ActiveEditor;
    }
    match id {
        "tab.close" | "editor.find" => Enablement::Never,
        "terminal.copyImeDebug" | "app.showPerfSnapshot" => Enablement::WebviewDiagnostics,
        "tab.moveToMainWindow" => Enablement::AuxiliaryWindow,
        "view.toggleZenMode" | "view.toggleProblems" | "view.togglePanel" => Enablement::MainWindow,
        "ai.inlineEdit" => Enablement::ActiveEditor,
        "git.revertHead" | "git.createTagOnHead" | "task.runTask" => Enablement::ActiveProject,
        _ => match id.strip_prefix(EDITOR_ACTION_PREFIX) {
            Some(action) if !EDITOR_ACTIONS_WITHOUT_SUPPORT_GATE.contains(&action) => {
                Enablement::SupportedEditorAction
            }
            _ => Enablement::Always,
        },
    }
}

fn execution(id: &str, keymap_id: Option<&str>) -> Execution {
    #[cfg(feature = "native-host")]
    if id == "ai.inlineEdit" {
        return Execution::Native(Run::EditDocument(DocumentEdit::Completion(
            taide_native_editor::completion::Command::TriggerEdit,
        )));
    }
    #[cfg(feature = "native-host")]
    if matches!(
        id,
        "terminal.runSelectedText" | "monaco.taide.runSelectedTextInTerminal"
    ) {
        return Execution::Native(Run::EditDocument(DocumentEdit::RunSelectedText));
    }
    #[cfg(feature = "native-host")]
    if id == "monaco.editor.action.showContextMenu" {
        return Execution::Native(Run::EditDocument(DocumentEdit::ContextMenu));
    }
    #[cfg(feature = "native-host")]
    if id == "monaco.codelens.showLensesInCurrentLine" {
        return Execution::Native(Run::EditDocument(DocumentEdit::CodeLens));
    }
    #[cfg(feature = "native-host")]
    if id == "monaco.editor.action.openLink" {
        return Execution::Native(Run::EditDocument(DocumentEdit::OpenLink));
    }
    #[cfg(feature = "native-host")]
    if let Some(command) = id
        .strip_prefix(EDITOR_ACTION_PREFIX)
        .and_then(UnicodeHighlightCommand::from_action)
    {
        return Execution::Native(Run::UnicodeHighlight(command));
    }
    #[cfg(feature = "native-host")]
    if let Some(command) = id
        .strip_prefix(EDITOR_ACTION_PREFIX)
        .and_then(FontZoom::from_action)
    {
        return Execution::Native(Run::FontZoom(command));
    }
    #[cfg(feature = "native-host")]
    if id == "monaco.editor.action.inlineSuggest.toggleAlwaysShowToolbar" {
        return Execution::Native(Run::ToggleInlineSuggestToolbar);
    }
    #[cfg(feature = "native-host")]
    if id == "monaco.editor.action.toggleTabFocusMode" {
        return Execution::Native(Run::ToggleTabFocusMode);
    }
    #[cfg(feature = "native-host")]
    if id == "monaco.editor.action.showOrFocusStandaloneColorPicker" {
        return Execution::Native(Run::ShowOrFocusStandaloneColorPicker);
    }
    #[cfg(feature = "native-host")]
    if let Some(direction) = id
        .strip_prefix(EDITOR_ACTION_PREFIX)
        .and_then(taide_native_editor::inplace_replace::Direction::from_action)
    {
        return Execution::Native(Run::EditDocument(DocumentEdit::InPlaceReplace(direction)));
    }
    #[cfg(feature = "native-host")]
    if matches!(
        id,
        "monaco.editor.action.pasteAs" | "monaco.editor.action.pasteAsText"
    ) {
        return Execution::Native(Run::EditDocument(DocumentEdit::PasteAsText));
    }
    #[cfg(feature = "native-host")]
    if id == "monaco.editor.action.clipboardCopyWithSyntaxHighlightingAction" {
        return Execution::Native(Run::EditDocument(DocumentEdit::CopyWithSyntaxHighlighting));
    }
    #[cfg(feature = "native-host")]
    if id == "monaco.editor.action.gotoLine" {
        return Execution::Native(Run::OpenPalette(PaletteEntry::Line));
    }
    #[cfg(feature = "native-host")]
    if id == "monaco.editor.action.quickOutline" {
        return Execution::Native(Run::OpenPalette(PaletteEntry::Symbol));
    }
    #[cfg(feature = "native-host")]
    if let Some(command) = crate::editor_code_actions::Command::from_action(id) {
        return Execution::Native(Run::CodeActions(command));
    }
    #[cfg(feature = "native-host")]
    if id == "monaco.editor.action.rename" {
        return Execution::Native(Run::RenameEditor);
    }
    #[cfg(feature = "native-host")]
    if let Some(command) = id
        .strip_prefix(EDITOR_ACTION_PREFIX)
        .and_then(taide_native_editor::formatting::Command::from_action)
    {
        return Execution::Native(Run::FormatEditor(command));
    }
    #[cfg(feature = "native-host")]
    if let Some(command) = id
        .strip_prefix(EDITOR_ACTION_PREFIX)
        .and_then(IndentationCommand::from_action)
    {
        return Execution::Native(Run::ChooseIndentation(command));
    }
    #[cfg(feature = "native-host")]
    if let Some(command) = id
        .strip_prefix(EDITOR_ACTION_PREFIX)
        .and_then(taide_native_editor::indent::Command::from_action)
    {
        return Execution::Native(Run::EditDocument(DocumentEdit::Indentation(command)));
    }
    #[cfg(feature = "native-host")]
    if let Some(command) = id
        .strip_prefix(EDITOR_ACTION_PREFIX)
        .and_then(HighlightCommand::from_action)
    {
        return Execution::Native(Run::EditDocument(DocumentEdit::Highlight(command)));
    }
    #[cfg(feature = "native-host")]
    if let Some(command) = id
        .strip_prefix(EDITOR_ACTION_PREFIX)
        .and_then(taide_native_editor::completion::Command::from_action)
    {
        return Execution::Native(Run::EditDocument(DocumentEdit::Completion(command)));
    }
    #[cfg(feature = "native-host")]
    if let Some(command) = id
        .strip_prefix(EDITOR_ACTION_PREFIX)
        .and_then(taide_native_editor::documentation::Command::from_action)
    {
        return Execution::Native(Run::EditDocument(DocumentEdit::Documentation(command)));
    }
    #[cfg(feature = "native-host")]
    if let Some(command) = id
        .strip_prefix(EDITOR_ACTION_PREFIX)
        .and_then(taide_native_editor::symbol_locations::Command::from_action)
    {
        return Execution::Native(Run::EditDocument(DocumentEdit::Location(command)));
    }
    #[cfg(feature = "native-host")]
    if let Some(command) = if id == "editor.find" {
        Some(crate::editor_find::FindCommand::Open)
    } else {
        id.strip_prefix(EDITOR_ACTION_PREFIX)
            .and_then(crate::editor_find::FindCommand::from_action)
    } {
        return Execution::Native(Run::EditDocument(DocumentEdit::Find(command)));
    }
    #[cfg(feature = "native-host")]
    if let Some(command) = id
        .strip_prefix(EDITOR_ACTION_PREFIX)
        .and_then(taide_native_editor::problem_navigation::Command::from_action)
    {
        return Execution::Native(Run::EditDocument(DocumentEdit::Problem(command)));
    }
    let run = match id {
        #[cfg(feature = "native-host")]
        "monaco.editor.action.toggleStickyScroll" => Some(Run::ToggleEditorStickyScroll),
        #[cfg(feature = "native-host")]
        "monaco.taide.toggleMinimap" => Some(Run::ToggleEditorMinimap),
        #[cfg(feature = "native-host")]
        "task.runTask" => Some(Run::OpenTaskRunner),
        "git.revertHead" => Some(Run::Git(GitRun::RevertHead)),
        "git.createTagOnHead" => Some(Run::Git(GitRun::CreateTagOnHead)),
        "git.openFileHistory" | "monaco.taide.openFileHistory" => {
            Some(Run::Git(GitRun::OpenFileHistory))
        }
        "git.toggleBlame" | "monaco.taide.toggleBlame" => Some(Run::Git(GitRun::ToggleBlame)),
        "monaco.taide.gitStageSelection" => Some(Run::Git(GitRun::StageSelection)),
        #[cfg(feature = "native-host")]
        "cli.connectExternalEditor" => Some(Run::Cli(
            crate::intents::terminal_agent::CliAction::ConnectExternalEditor,
        )),
        #[cfg(feature = "native-host")]
        "cli.installShellCommand" => {
            Some(Run::Cli(crate::intents::terminal_agent::CliAction::Install))
        }
        #[cfg(feature = "native-host")]
        "cli.uninstallShellCommand" => Some(Run::Cli(
            crate::intents::terminal_agent::CliAction::Uninstall,
        )),
        "settings.open" => Some(Run::OpenSettingsTab),
        "app.openSettingsFile" => Some(Run::OpenSettingsFile),
        "monaco.deleteAllLeft" => Some(Run::EditDocument(DocumentEdit::DeleteAllLeft)),
        "monaco.editor.action.outdentLines" => Some(Run::EditDocument(DocumentEdit::OutdentLines)),
        "monaco.taide.saveFile" => Some(Run::SaveActiveTab),
        #[cfg(feature = "native-host")]
        "view.welcome" => Some(Run::OpenWelcomeTab),
        #[cfg(feature = "native-host")]
        "tab.moveToNewWindow" => Some(Run::MoveFocusedTab(WindowMove::NewWindow)),
        #[cfg(feature = "native-host")]
        "tab.moveToMainWindow" => Some(Run::MoveFocusedTab(WindowMove::MainWindow)),
        #[cfg(feature = "native-host")]
        "sync.uploadNow" => Some(Run::Sync(SyncRun::Upload)),
        #[cfg(feature = "native-host")]
        "sync.downloadNow" => Some(Run::Sync(SyncRun::Download)),
        #[cfg(feature = "native-host")]
        "window.reload" => Some(Run::ReloadWindow),
        #[cfg(feature = "native-host")]
        "view.toggleWordWrap" => Some(Run::ToggleEditorWordWrap),
        #[cfg(feature = "native-host")]
        "view.toggleProblems" | "view.togglePanel" => Some(Run::ToggleProblems),
        #[cfg(feature = "native-host")]
        "file.newUntitled" => Some(Run::NewUntitled),
        #[cfg(feature = "native-host")]
        "file.saveAs" => Some(Run::SaveActiveTabAs),
        #[cfg(feature = "native-host")]
        "file.saveAll" => Some(Run::SaveAllTabs),
        #[cfg(feature = "native-host")]
        "window.close" => Some(Run::CloseWindow),
        #[cfg(feature = "native-host")]
        "window.toggleFullScreen" => Some(Run::ToggleFullScreen),
        #[cfg(feature = "native-host")]
        "tab.togglePin" => Some(Run::TogglePinTab),
        #[cfg(feature = "native-host")]
        "navigation.back" => Some(Run::NavigateHistory { forward: false }),
        #[cfg(feature = "native-host")]
        "navigation.forward" => Some(Run::NavigateHistory { forward: true }),
        _ => id
            .strip_prefix(EDITOR_ACTION_PREFIX)
            .and_then(fold_command)
            .map(Run::FoldDocument)
            .or_else(|| {
                id.strip_prefix(EDITOR_ACTION_PREFIX)
                    .and_then(line_command)
                    .map(|command| Run::EditDocument(DocumentEdit::Line(command)))
            })
            .or_else(|| {
                id.strip_prefix(EDITOR_ACTION_PREFIX)
                    .and_then(cursor_command)
                    .map(|command| Run::EditDocument(DocumentEdit::Cursor(command)))
            })
            .or_else(|| keymap_id.and_then(keymap_run)),
    };
    run.map_or(Execution::Unavailable, Execution::Native)
}

pub fn line_command(action: &str) -> Option<LineCommand> {
    Some(match action {
        "editor.action.moveLinesUpAction" => LineCommand::MoveLinesUp,
        "editor.action.moveLinesDownAction" => LineCommand::MoveLinesDown,
        "editor.action.copyLinesUpAction" => LineCommand::CopyLinesUp,
        "editor.action.copyLinesDownAction" => LineCommand::CopyLinesDown,
        "editor.action.duplicateSelection" => LineCommand::DuplicateSelection,
        "editor.action.deleteLines" => LineCommand::DeleteLines,
        "editor.action.insertLineBefore" => LineCommand::InsertLineBefore,
        "editor.action.insertLineAfter" => LineCommand::InsertLineAfter,
        "editor.action.joinLines" => LineCommand::JoinLines,
        "deleteAllLeft" => LineCommand::DeleteAllLeft,
        "deleteAllRight" => LineCommand::DeleteAllRight,
        "deleteInsideWord" => LineCommand::DeleteInsideWord,
        "editor.action.indentLines" => LineCommand::IndentLines,
        "editor.action.outdentLines" => LineCommand::OutdentLines,
        "editor.action.trimTrailingWhitespace" => LineCommand::TrimTrailingWhitespace,
        "editor.action.insertFinalNewLine" => LineCommand::InsertFinalNewLine,
        "editor.action.sortLinesAscending" => LineCommand::SortLinesAscending,
        "editor.action.sortLinesDescending" => LineCommand::SortLinesDescending,
        "editor.action.removeDuplicateLines" => LineCommand::RemoveDuplicateLines,
        "editor.action.reverseLines" => LineCommand::ReverseLines,
        "editor.action.transformToUppercase" => LineCommand::Transform(TextCase::Upper),
        "editor.action.transformToLowercase" => LineCommand::Transform(TextCase::Lower),
        "editor.action.transformToTitlecase" => LineCommand::Transform(TextCase::Title),
        "editor.action.transformToSnakecase" => LineCommand::Transform(TextCase::Snake),
        "editor.action.transformToCamelcase" => LineCommand::Transform(TextCase::Camel),
        "editor.action.transformToPascalcase" => LineCommand::Transform(TextCase::Pascal),
        "editor.action.transformToKebabcase" => LineCommand::Transform(TextCase::Kebab),
        "editor.action.commentLine" => LineCommand::ToggleLineComment,
        "editor.action.addCommentLine" => LineCommand::AddLineComment,
        "editor.action.removeCommentLine" => LineCommand::RemoveLineComment,
        "editor.action.blockComment" => LineCommand::ToggleBlockComment,
        "editor.action.removeBrackets" => LineCommand::RemoveBrackets,
        "editor.action.transpose" => LineCommand::Transpose,
        "editor.action.transposeLetters" => LineCommand::TransposeLetters,
        _ => return None,
    })
}

pub fn cursor_command(action: &str) -> Option<CursorCommand> {
    Some(match action {
        "editor.action.insertCursorAbove" => CursorCommand::AddAbove,
        "editor.action.insertCursorBelow" => CursorCommand::AddBelow,
        "editor.action.insertCursorAtEndOfEachLineSelected" => CursorCommand::LineEnds,
        "editor.action.addCursorsToTop" => CursorCommand::ToTop,
        "editor.action.addCursorsToBottom" => CursorCommand::ToBottom,
        "editor.action.focusNextCursor" => CursorCommand::FocusNext,
        "editor.action.focusPreviousCursor" => CursorCommand::FocusPrevious,
        "editor.action.addSelectionToNextFindMatch" => CursorCommand::AddNextMatch,
        "editor.action.addSelectionToPreviousFindMatch" => CursorCommand::AddPreviousMatch,
        "editor.action.moveSelectionToNextFindMatch" => CursorCommand::MoveNextMatch,
        "editor.action.moveSelectionToPreviousFindMatch" => CursorCommand::MovePreviousMatch,
        "editor.action.selectHighlights" => CursorCommand::SelectMatches,
        "editor.action.changeAll" => CursorCommand::ChangeAll,
        "expandLineSelection" => CursorCommand::ExpandLine,
        "editor.action.smartSelect.expand" => CursorCommand::Expand,
        "editor.action.smartSelect.shrink" => CursorCommand::Shrink,
        "editor.action.jumpToBracket" => CursorCommand::JumpToBracket,
        "editor.action.selectToBracket" => CursorCommand::SelectToBracket,
        "cursorUndo" => CursorCommand::Undo,
        "cursorRedo" => CursorCommand::Redo,
        "editor.action.setSelectionAnchor" => CursorCommand::SetAnchor,
        "editor.action.moveCarretLeftAction" => CursorCommand::MoveCaretLeft,
        "editor.action.moveCarretRightAction" => CursorCommand::MoveCaretRight,
        _ => return None,
    })
}

fn fold_command(action: &str) -> Option<FoldCommand> {
    Some(match action {
        "editor.fold" => FoldCommand::Fold,
        "editor.unfold" => FoldCommand::Unfold,
        "editor.toggleFold" => FoldCommand::ToggleFold,
        "editor.foldRecursively" => FoldCommand::FoldRecursively,
        "editor.unfoldRecursively" => FoldCommand::UnfoldRecursively,
        "editor.toggleFoldRecursively" => FoldCommand::ToggleFoldRecursively,
        "editor.foldAll" => FoldCommand::FoldAll,
        "editor.unfoldAll" => FoldCommand::UnfoldAll,
        "editor.foldAllExcept" => FoldCommand::FoldAllExcept,
        "editor.unfoldAllExcept" => FoldCommand::UnfoldAllExcept,
        "editor.gotoParentFold" => FoldCommand::GotoParentFold,
        "editor.gotoPreviousFold" => FoldCommand::GotoPreviousFold,
        "editor.gotoNextFold" => FoldCommand::GotoNextFold,
        "editor.foldAllBlockComments" => FoldCommand::FoldAllBlockComments,
        "editor.foldAllMarkerRegions" => FoldCommand::FoldAllMarkerRegions,
        "editor.unfoldAllMarkerRegions" => FoldCommand::UnfoldAllMarkerRegions,
        #[cfg(feature = "native-host")]
        "editor.createFoldingRangeFromSelection" => FoldCommand::CreateFromSelection,
        #[cfg(feature = "native-host")]
        "editor.removeManualFoldingRanges" => FoldCommand::RemoveManualRanges,
        #[cfg(feature = "native-host")]
        "editor.toggleImportFold" => FoldCommand::ToggleImports,
        _ => return None,
    })
}

pub fn keymap_run(keymap_id: &str) -> Option<Run> {
    #[cfg(feature = "native-host")]
    if keymap_id == "monaco.codelens.showLensesInCurrentLine" {
        return Some(Run::EditDocument(DocumentEdit::CodeLens));
    }
    #[cfg(feature = "native-host")]
    if let Some(command) = crate::editor_code_actions::Command::from_action(keymap_id) {
        return Some(Run::CodeActions(command));
    }
    #[cfg(feature = "native-host")]
    if keymap_id == "monaco.editor.action.rename" {
        return Some(Run::RenameEditor);
    }
    #[cfg(feature = "native-host")]
    if let Some(command) = keymap_id
        .strip_prefix(EDITOR_ACTION_PREFIX)
        .and_then(taide_native_editor::formatting::Command::from_action)
    {
        return Some(Run::FormatEditor(command));
    }
    #[cfg(feature = "native-host")]
    if let Some(command) = keymap_id
        .strip_prefix(EDITOR_ACTION_PREFIX)
        .and_then(IndentationCommand::from_action)
    {
        return Some(Run::ChooseIndentation(command));
    }
    #[cfg(feature = "native-host")]
    if let Some(command) = keymap_id
        .strip_prefix(EDITOR_ACTION_PREFIX)
        .and_then(taide_native_editor::indent::Command::from_action)
    {
        return Some(Run::EditDocument(DocumentEdit::Indentation(command)));
    }
    #[cfg(feature = "native-host")]
    if let Some(command) = keymap_id
        .strip_prefix(EDITOR_ACTION_PREFIX)
        .and_then(taide_native_editor::completion::Command::from_action)
    {
        return Some(Run::EditDocument(DocumentEdit::Completion(command)));
    }
    #[cfg(feature = "native-host")]
    if keymap_id == "find" {
        return Some(Run::EditDocument(DocumentEdit::Find(
            crate::editor_find::FindCommand::Open,
        )));
    }
    let focus_direction = |direction| Run::FocusGroup(GroupTarget::Direction(direction));
    let focus_position = |position| Run::FocusGroup(GroupTarget::Position(position));
    Some(match keymap_id {
        "quick-open" => Run::OpenPalette(PaletteEntry::Files),
        "command-palette" => Run::OpenPalette(PaletteEntry::Commands),
        "workspace-symbol" => Run::OpenPalette(PaletteEntry::WorkspaceSymbols),
        "open-folder" => Run::OpenFolder,
        "open-keybindings-editor" => Run::OpenKeybindingsEditor,
        "close-tab" => Run::CloseTab,
        "toggle-sidebar" => Run::ToggleSidebar,
        "explorer" => Run::ShowExplorer,
        "git" => Run::ShowGit,
        "search" => Run::OpenSearch { replace: false },
        "search-replace" => Run::OpenSearch { replace: true },
        "split" => Run::Split,
        "tab-cycle-next" | "editor-next" => Run::CycleTab(TabCycle::Next),
        "tab-cycle-prev" | "editor-previous" => Run::CycleTab(TabCycle::Previous),
        "save" => Run::SaveActiveTab,
        "close-all-tabs" => Run::CloseAllTabs,
        "toggle-terminal" => Run::ToggleTerminal,
        "new-terminal" => Run::OpenTerminalTab,
        "reopen-closed-tab" => Run::ReopenClosedTab,
        "font-size-up" => Run::ChangeEditorFontSize { increase: true },
        "font-size-down" => Run::ChangeEditorFontSize { increase: false },
        "toggle-zen-mode" => Run::ToggleZenMode,
        "focus-group-left" => focus_direction(Direction::Left),
        "focus-group-right" => focus_direction(Direction::Right),
        "focus-group-up" => focus_direction(Direction::Up),
        "focus-group-down" => focus_direction(Direction::Down),
        "focus-group-1" => focus_position(1),
        "focus-group-2" => focus_position(2),
        "focus-group-3" => focus_position(3),
        "focus-group-4" => focus_position(4),
        "focus-group-5" => focus_position(5),
        "focus-group-6" => focus_position(6),
        "focus-group-7" => focus_position(7),
        "focus-group-8" => focus_position(8),
        "focus-group-9" => focus_position(9),
        "move-tab-to-group-left" => Run::MoveTabToGroup(Direction::Left),
        "move-tab-to-group-right" => Run::MoveTabToGroup(Direction::Right),
        _ => return None,
    })
}

pub fn format_categorized_label(
    locale: &ResolvedLocale,
    category_key: Option<&str>,
    title_key: &str,
    title_default_value: Option<&str>,
) -> String {
    let title = locale
        .messages
        .get(title_key)
        .map(String::as_str)
        .or_else(|| title_default_value.filter(|value| !value.is_empty()))
        .unwrap_or(title_key);
    let Some(category) = category_key.filter(|value| !value.is_empty()) else {
        return title.to_owned();
    };
    let category = locale
        .messages
        .get(category)
        .map(String::as_str)
        .unwrap_or(category);
    format!("{category}: {title}")
}

pub struct Registry {
    commands: Vec<Command>,
}

impl Registry {
    fn load() -> AppResult<Self> {
        let entries: Vec<Value> =
            serde_json::from_str(CATALOG).map_err(|error| AppError::Internal(error.to_string()))?;
        Ok(Self {
            commands: entries
                .iter()
                .map(Command::parse)
                .collect::<AppResult<_>>()?,
        })
    }

    pub fn commands(&self) -> &[Command] {
        &self.commands
    }

    pub fn command(&self, id: &str) -> Option<&Command> {
        self.commands.iter().find(|command| command.id == id)
    }

    pub fn editor_action_ids(&self, editor: ActiveEditor) -> HashSet<String> {
        self.commands
            .iter()
            .filter_map(|command| {
                let action = command.editor_action_id()?;
                match command.execution {
                    #[cfg(feature = "native-host")]
                    Execution::Native(
                        Run::FormatEditor(_) | Run::RenameEditor | Run::CodeActions(_),
                    ) if editor.is_read_only => None,
                    #[cfg(feature = "native-host")]
                    Execution::Native(Run::EditDocument(DocumentEdit::Indentation(command)))
                        if !editor.is_read_only || !command.requires_write() =>
                    {
                        Some(action.to_owned())
                    }
                    #[cfg(feature = "native-host")]
                    Execution::Native(Run::EditDocument(DocumentEdit::Find(command)))
                        if !editor.is_read_only || !command.requires_write() =>
                    {
                        Some(action.to_owned())
                    }
                    Execution::Native(Run::EditDocument(DocumentEdit::Cursor(command)))
                        if !editor.is_read_only
                            || !matches!(
                                command,
                                CursorCommand::ChangeAll
                                    | CursorCommand::MoveCaretLeft
                                    | CursorCommand::MoveCaretRight
                            ) =>
                    {
                        Some(action.to_owned())
                    }
                    #[cfg(feature = "native-host")]
                    Execution::Native(Run::EditDocument(DocumentEdit::Problem(_))) => {
                        Some(action.to_owned())
                    }
                    #[cfg(feature = "native-host")]
                    Execution::Native(Run::EditDocument(DocumentEdit::Location(_))) => {
                        Some(action.to_owned())
                    }
                    #[cfg(feature = "native-host")]
                    Execution::Native(Run::EditDocument(DocumentEdit::Documentation(_))) => {
                        Some(action.to_owned())
                    }
                    #[cfg(feature = "native-host")]
                    Execution::Native(Run::EditDocument(DocumentEdit::Highlight(_))) => {
                        Some(action.to_owned())
                    }
                    #[cfg(feature = "native-host")]
                    Execution::Native(Run::EditDocument(DocumentEdit::CodeLens)) => {
                        Some(action.to_owned())
                    }
                    #[cfg(feature = "native-host")]
                    Execution::Native(Run::EditDocument(DocumentEdit::ContextMenu)) => {
                        Some(action.to_owned())
                    }
                    #[cfg(feature = "native-host")]
                    Execution::Native(Run::EditDocument(DocumentEdit::RunSelectedText)) => {
                        Some(action.to_owned())
                    }
                    #[cfg(feature = "native-host")]
                    Execution::Native(Run::EditDocument(
                        DocumentEdit::OpenLink | DocumentEdit::CopyWithSyntaxHighlighting,
                    )) => Some(action.to_owned()),
                    #[cfg(feature = "native-host")]
                    Execution::Native(
                        Run::UnicodeHighlight(_)
                        | Run::ToggleInlineSuggestToolbar
                        | Run::ToggleTabFocusMode
                        | Run::ShowOrFocusStandaloneColorPicker,
                    ) => None,
                    #[cfg(feature = "native-host")]
                    Execution::Native(Run::EditDocument(DocumentEdit::Completion(
                        taide_native_editor::completion::Command::ResetSize,
                    ))) => Some(action.to_owned()),
                    Execution::Native(Run::EditDocument(_)) if editor.is_read_only => None,
                    Execution::Native(Run::FoldDocument(_)) if !editor.has_folding => None,
                    Execution::Native(_) => Some(action.to_owned()),
                    Execution::Unavailable => None,
                }
            })
            .collect()
    }
}

pub fn registry() -> AppResult<&'static Registry> {
    static REGISTRY: OnceLock<AppResult<Registry>> = OnceLock::new();
    REGISTRY
        .get_or_init(Registry::load)
        .as_ref()
        .map_err(Clone::clone)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const FIXTURE: &str =
        include_str!("../../taide-native-app/tests/fixtures/keybinding-catalog.json");
    const KEYMAP_DEFAULTS: &str = include_str!("keymap-defaults.json");
    const ORIGINAL_COMMAND_COUNT: usize = 212;

    fn appended_commands() -> Vec<&'static crate::keymap::NativeAddition> {
        crate::keymap::NATIVE_ADDITIONS
            .iter()
            .filter(|addition| addition.command == crate::keymap::AddedCommand::Appended)
            .collect()
    }
    #[cfg(feature = "native-host")]
    const UNAVAILABLE_EDITOR_ACTIONS: &[&str] = &[
        "monaco.editor.action.decreaseHoverVerbosityLevel",
        "monaco.editor.action.goToLocation",
        "monaco.editor.action.increaseHoverVerbosityLevel",
        "monaco.editor.action.unicodeHighlight.showExcludeOptions",
    ];

    #[cfg(feature = "native-host")]
    #[test]
    fn 편집기_액션_묶음은_원본_조건대로_실행_경로와_활성을_가진다() {
        use taide_native_editor::inplace_replace::Direction;
        let registry = registry().unwrap();
        let context = |is_read_only| CommandContext {
            active_editor_actions: Some(registry.editor_action_ids(ActiveEditor {
                is_read_only,
                has_folding: true,
            })),
            ..Default::default()
        };
        let (writable, read_only) = (context(false), context(true));
        for (id, run, runs_read_only) in [
            (
                "monaco.editor.action.gotoLine",
                Run::OpenPalette(PaletteEntry::Line),
                true,
            ),
            (
                "monaco.editor.action.quickOutline",
                Run::OpenPalette(PaletteEntry::Symbol),
                true,
            ),
            (
                "monaco.editor.action.inPlaceReplace.up",
                Run::EditDocument(DocumentEdit::InPlaceReplace(Direction::Previous)),
                false,
            ),
            (
                "monaco.editor.action.inPlaceReplace.down",
                Run::EditDocument(DocumentEdit::InPlaceReplace(Direction::Next)),
                false,
            ),
            (
                "monaco.editor.action.pasteAs",
                Run::EditDocument(DocumentEdit::PasteAsText),
                false,
            ),
            (
                "monaco.editor.action.pasteAsText",
                Run::EditDocument(DocumentEdit::PasteAsText),
                false,
            ),
            (
                "monaco.editor.action.clipboardCopyWithSyntaxHighlightingAction",
                Run::EditDocument(DocumentEdit::CopyWithSyntaxHighlighting),
                true,
            ),
        ] {
            let command = registry.command(id).unwrap();
            assert_eq!(command.execution, Execution::Native(run), "{id}");
            assert_eq!(
                command.enablement,
                Enablement::SupportedEditorAction,
                "{id}"
            );
            assert_eq!(command.runnable(&writable), Some(run), "{id}");
            assert_eq!(
                command.runnable(&read_only),
                runs_read_only.then_some(run),
                "{id}"
            );
            assert_eq!(command.runnable(&CommandContext::default()), None, "{id}");
        }
        for (id, run) in [
            (
                "monaco.editor.action.toggleTabFocusMode",
                Run::ToggleTabFocusMode,
            ),
            (
                "monaco.editor.action.showOrFocusStandaloneColorPicker",
                Run::ShowOrFocusStandaloneColorPicker,
            ),
        ] {
            let command = registry.command(id).unwrap();
            assert_eq!(command.enablement, Enablement::Always, "{id}");
            assert_eq!(
                command.runnable(&CommandContext::default()),
                Some(run),
                "{id}"
            );
            assert!(
                !writable
                    .active_editor_actions
                    .as_ref()
                    .unwrap()
                    .contains(command.editor_action_id().unwrap())
            );
        }
    }

    #[cfg(feature = "native-host")]
    #[test]
    fn 실행_경로가_없는_monaco_액션은_남은_목록과_같다() {
        let unavailable = registry()
            .unwrap()
            .commands()
            .iter()
            .filter(|command| {
                command.id.starts_with(EDITOR_ACTION_PREFIX)
                    && command.execution == Execution::Unavailable
            })
            .map(|command| command.id.as_str())
            .collect::<Vec<_>>();
        assert_eq!(unavailable, UNAVAILABLE_EDITOR_ACTIONS);
    }

    #[cfg(feature = "native-host")]
    #[test]
    fn 링크_열기와_unicode_disable은_실행_경로가_있고_읽기전용에서도_활성화한다() {
        let registry = registry().unwrap();
        let open_link = registry.command("monaco.editor.action.openLink").unwrap();
        assert_eq!(
            open_link.execution,
            Execution::Native(Run::EditDocument(DocumentEdit::OpenLink))
        );
        let read_only = CommandContext {
            active_editor_actions: Some(registry.editor_action_ids(ActiveEditor {
                is_read_only: true,
                has_folding: true,
            })),
            ..Default::default()
        };
        assert!(open_link.is_runnable(&read_only));
        assert!(!open_link.is_runnable(&CommandContext::default()));
        for (id, command) in [
            (
                "monaco.editor.action.unicodeHighlight.disableHighlightingOfAmbiguousCharacters",
                UnicodeHighlightCommand::DisableAmbiguous,
            ),
            (
                "monaco.editor.action.unicodeHighlight.disableHighlightingOfInvisibleCharacters",
                UnicodeHighlightCommand::DisableInvisible,
            ),
            (
                "monaco.editor.action.unicodeHighlight.disableHighlightingOfNonBasicAsciiCharacters",
                UnicodeHighlightCommand::DisableNonBasicAscii,
            ),
        ] {
            let entry = registry.command(id).unwrap();
            assert_eq!(entry.enablement, Enablement::Always, "{id}");
            assert_eq!(
                entry.runnable(&CommandContext::default()),
                Some(Run::UnicodeHighlight(command)),
                "{id}"
            );
        }
    }

    #[cfg(feature = "native-host")]
    #[test]
    fn 고정_줄_토글은_기존_원본_명령만_연결하고_읽기전용에서도_활성화한다() {
        let registry = registry().unwrap();
        let command = registry
            .command("monaco.editor.action.toggleStickyScroll")
            .unwrap();
        assert_eq!(
            command.runnable(&CommandContext::default()),
            Some(Run::ToggleEditorStickyScroll)
        );
        let actions = registry.editor_action_ids(ActiveEditor {
            is_read_only: true,
            has_folding: false,
        });
        assert!(actions.contains("editor.action.toggleStickyScroll"));
        assert!(
            registry
                .command("monaco.editor.action.focusStickyScroll")
                .is_none()
        );
    }
    const CURSOR_ACTIONS: [&str; 23] = [
        "editor.action.insertCursorAbove",
        "editor.action.insertCursorBelow",
        "editor.action.insertCursorAtEndOfEachLineSelected",
        "editor.action.addCursorsToTop",
        "editor.action.addCursorsToBottom",
        "editor.action.focusNextCursor",
        "editor.action.focusPreviousCursor",
        "editor.action.addSelectionToNextFindMatch",
        "editor.action.addSelectionToPreviousFindMatch",
        "editor.action.moveSelectionToNextFindMatch",
        "editor.action.moveSelectionToPreviousFindMatch",
        "editor.action.selectHighlights",
        "editor.action.changeAll",
        "expandLineSelection",
        "editor.action.smartSelect.expand",
        "editor.action.smartSelect.shrink",
        "editor.action.jumpToBracket",
        "editor.action.selectToBracket",
        "cursorUndo",
        "cursorRedo",
        "editor.action.setSelectionAnchor",
        "editor.action.moveCarretLeftAction",
        "editor.action.moveCarretRightAction",
    ];
    const ORIGINAL_KEYMAP_COUNT: usize = 41;
    const KEYMAP_COUNT: usize = ORIGINAL_KEYMAP_COUNT + crate::keymap::NATIVE_ADDITIONS.len();
    const ADDED_KEYMAP_RUN_COUNT: usize = 1;
    const NATIVE_KEYMAP_COUNT: usize = 38 + ADDED_KEYMAP_RUN_COUNT + EDITOR_FIND_AVAILABLE as usize;
    const FOLD_COMMAND_COUNT: usize = if cfg!(feature = "native-host") {
        19
    } else {
        16
    };
    const FOLD_COMMANDS: [(&str, FoldCommand); FOLD_COMMAND_COUNT] = [
        #[cfg(feature = "native-host")]
        (
            "monaco.editor.createFoldingRangeFromSelection",
            FoldCommand::CreateFromSelection,
        ),
        ("monaco.editor.fold", FoldCommand::Fold),
        ("monaco.editor.foldAll", FoldCommand::FoldAll),
        (
            "monaco.editor.foldAllBlockComments",
            FoldCommand::FoldAllBlockComments,
        ),
        ("monaco.editor.foldAllExcept", FoldCommand::FoldAllExcept),
        (
            "monaco.editor.foldAllMarkerRegions",
            FoldCommand::FoldAllMarkerRegions,
        ),
        (
            "monaco.editor.foldRecursively",
            FoldCommand::FoldRecursively,
        ),
        ("monaco.editor.gotoNextFold", FoldCommand::GotoNextFold),
        ("monaco.editor.gotoParentFold", FoldCommand::GotoParentFold),
        (
            "monaco.editor.gotoPreviousFold",
            FoldCommand::GotoPreviousFold,
        ),
        #[cfg(feature = "native-host")]
        (
            "monaco.editor.removeManualFoldingRanges",
            FoldCommand::RemoveManualRanges,
        ),
        ("monaco.editor.toggleFold", FoldCommand::ToggleFold),
        (
            "monaco.editor.toggleFoldRecursively",
            FoldCommand::ToggleFoldRecursively,
        ),
        #[cfg(feature = "native-host")]
        ("monaco.editor.toggleImportFold", FoldCommand::ToggleImports),
        ("monaco.editor.unfold", FoldCommand::Unfold),
        ("monaco.editor.unfoldAll", FoldCommand::UnfoldAll),
        (
            "monaco.editor.unfoldAllExcept",
            FoldCommand::UnfoldAllExcept,
        ),
        (
            "monaco.editor.unfoldAllMarkerRegions",
            FoldCommand::UnfoldAllMarkerRegions,
        ),
        (
            "monaco.editor.unfoldRecursively",
            FoldCommand::UnfoldRecursively,
        ),
    ];
    const UNSUPPORTED_FOLD_COMMAND_COUNT: usize = if cfg!(feature = "native-host") { 0 } else { 3 };
    const UNSUPPORTED_FOLD_COMMANDS: [&str; UNSUPPORTED_FOLD_COMMAND_COUNT] = [
        #[cfg(not(feature = "native-host"))]
        "monaco.editor.createFoldingRangeFromSelection",
        #[cfg(not(feature = "native-host"))]
        "monaco.editor.removeManualFoldingRanges",
        #[cfg(not(feature = "native-host"))]
        "monaco.editor.toggleImportFold",
    ];
    const DOCUMENT_ACTIONS: [&str; 34] = [
        "deleteAllLeft",
        "deleteAllRight",
        "deleteInsideWord",
        "editor.action.moveLinesUpAction",
        "editor.action.moveLinesDownAction",
        "editor.action.copyLinesUpAction",
        "editor.action.copyLinesDownAction",
        "editor.action.duplicateSelection",
        "editor.action.deleteLines",
        "editor.action.insertLineBefore",
        "editor.action.insertLineAfter",
        "editor.action.joinLines",
        "editor.action.indentLines",
        "editor.action.outdentLines",
        "editor.action.trimTrailingWhitespace",
        "editor.action.insertFinalNewLine",
        "editor.action.sortLinesAscending",
        "editor.action.sortLinesDescending",
        "editor.action.removeDuplicateLines",
        "editor.action.reverseLines",
        "editor.action.transformToUppercase",
        "editor.action.transformToLowercase",
        "editor.action.transformToTitlecase",
        "editor.action.transformToSnakecase",
        "editor.action.transformToCamelcase",
        "editor.action.transformToPascalcase",
        "editor.action.transformToKebabcase",
        "editor.action.commentLine",
        "editor.action.addCommentLine",
        "editor.action.removeCommentLine",
        "editor.action.blockComment",
        "editor.action.removeBrackets",
        "editor.action.transpose",
        "editor.action.transposeLetters",
    ];
    const SAVE_ACTION: &str = "taide.saveFile";
    const FOLDING_CATEGORY: &str = "keymap.category.editorFolding";
    const NATIVE_COMMANDS: [(&str, Run); 39] = [
        ("settings.open", Run::OpenSettingsTab),
        ("app.openSettingsFile", Run::OpenSettingsFile),
        ("keybindings.open", Run::OpenKeybindingsEditor),
        ("terminal.new", Run::OpenTerminalTab),
        ("tab.reopenClosed", Run::ReopenClosedTab),
        ("file.quickOpen", Run::OpenPalette(PaletteEntry::Files)),
        ("tab.close", Run::CloseTab),
        ("view.toggleSidebar", Run::ToggleSidebar),
        ("search.find", Run::OpenSearch { replace: false }),
        ("search.replace", Run::OpenSearch { replace: true }),
        ("view.explorer", Run::ShowExplorer),
        ("view.git", Run::ShowGit),
        ("editor.split", Run::Split),
        ("tab.cycleNext", Run::CycleTab(TabCycle::Next)),
        ("tab.cyclePrev", Run::CycleTab(TabCycle::Previous)),
        ("editor.save", Run::SaveActiveTab),
        ("view.toggleTerminal", Run::ToggleTerminal),
        ("view.toggleZenMode", Run::ToggleZenMode),
        ("tab.previousEditor", Run::CycleTab(TabCycle::Previous)),
        ("tab.nextEditor", Run::CycleTab(TabCycle::Next)),
        (
            "editor.focusGroupLeft",
            Run::FocusGroup(GroupTarget::Direction(Direction::Left)),
        ),
        (
            "editor.focusGroupRight",
            Run::FocusGroup(GroupTarget::Direction(Direction::Right)),
        ),
        (
            "editor.focusGroupUp",
            Run::FocusGroup(GroupTarget::Direction(Direction::Up)),
        ),
        (
            "editor.focusGroupDown",
            Run::FocusGroup(GroupTarget::Direction(Direction::Down)),
        ),
        ("tab.moveToGroupLeft", Run::MoveTabToGroup(Direction::Left)),
        (
            "tab.moveToGroupRight",
            Run::MoveTabToGroup(Direction::Right),
        ),
        ("tab.closeAllInGroup", Run::CloseAllTabs),
        (
            "editor.focusGroup1",
            Run::FocusGroup(GroupTarget::Position(1)),
        ),
        (
            "editor.focusGroup2",
            Run::FocusGroup(GroupTarget::Position(2)),
        ),
        (
            "editor.focusGroup3",
            Run::FocusGroup(GroupTarget::Position(3)),
        ),
        (
            "editor.focusGroup4",
            Run::FocusGroup(GroupTarget::Position(4)),
        ),
        (
            "editor.focusGroup5",
            Run::FocusGroup(GroupTarget::Position(5)),
        ),
        (
            "editor.focusGroup6",
            Run::FocusGroup(GroupTarget::Position(6)),
        ),
        (
            "editor.focusGroup7",
            Run::FocusGroup(GroupTarget::Position(7)),
        ),
        (
            "editor.focusGroup8",
            Run::FocusGroup(GroupTarget::Position(8)),
        ),
        (
            "editor.focusGroup9",
            Run::FocusGroup(GroupTarget::Position(9)),
        ),
        (
            "monaco.deleteAllLeft",
            Run::EditDocument(DocumentEdit::DeleteAllLeft),
        ),
        (
            "monaco.editor.action.outdentLines",
            Run::EditDocument(DocumentEdit::OutdentLines),
        ),
        ("monaco.taide.saveFile", Run::SaveActiveTab),
    ];

    fn locale(messages: &[(&str, &str)]) -> ResolvedLocale {
        ResolvedLocale {
            id: "en".into(),
            name: "English".into(),
            warnings: Vec::new(),
            messages: messages
                .iter()
                .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
                .collect(),
        }
    }

    #[cfg(feature = "native-host")]
    #[test]
    fn code_lens_명령은_native_편집기의_keymap과_readonly_탐색에_연결된다() {
        let registry = registry().unwrap();
        let id = "monaco.codelens.showLensesInCurrentLine";
        assert_eq!(
            keymap_run(id),
            Some(Run::EditDocument(DocumentEdit::CodeLens))
        );
        let command = registry.command(id).unwrap();
        assert_eq!(
            command.runnable(&editor_context(registry, false)),
            Some(Run::EditDocument(DocumentEdit::CodeLens))
        );
        assert_eq!(
            command.runnable(&editor_context(registry, true)),
            Some(Run::EditDocument(DocumentEdit::CodeLens))
        );
        assert!(command.runnable(&CommandContext::default()).is_none());
    }

    #[cfg(feature = "native-host")]
    #[test]
    fn diff_탭에서는_찾기_명령만_실행되고_바꾸기는_수정_쪽을_고칠_수_있을_때만_실행된다() {
        let registry = registry().unwrap();
        let [read_only, writable] = [true, false].map(|is_read_only| CommandContext {
            active_diff: Some(ActiveDiff { is_read_only }),
            ..Default::default()
        });
        for (id, contexts) in [
            ("editor.find", [true, true]),
            ("monaco.editor.action.nextMatchFindAction", [true, true]),
            ("monaco.editor.action.startFindReplaceAction", [false, true]),
            ("ai.inlineEdit", [false, false]),
            ("terminal.runSelectedText", [false, false]),
            ("monaco.editor.action.commentLine", [false, false]),
        ] {
            let command = registry.command(id).unwrap();
            assert_eq!(
                [&read_only, &writable].map(|context| command.is_runnable(context)),
                contexts,
                "{id}"
            );
        }
    }

    #[cfg(feature = "native-host")]
    #[test]
    fn 들여쓰기_변환과_명시_감지는_기존_명령으로_실행되고_readonly를_구분한다() {
        let registry = registry().unwrap();
        let writable = editor_context(registry, false);
        let readonly = editor_context(registry, true);
        for id in [
            "monaco.editor.action.indentationToSpaces",
            "monaco.editor.action.indentationToTabs",
            "monaco.editor.action.detectIndentation",
        ] {
            let command = registry.command(id).unwrap();
            assert!(command.runnable(&writable).is_some(), "{id}");
            assert_eq!(
                command.runnable(&readonly).is_some(),
                id.ends_with("detectIndentation"),
                "{id}"
            );
        }
    }

    #[cfg(feature = "native-host")]
    #[test]
    fn 재들여쓰기_명령은_연결된_편집기에만_노출되고_readonly에서는_거절된다() {
        let registry = registry().unwrap();
        let writable = editor_context(registry, false);
        let readonly = editor_context(registry, true);
        for id in [
            "monaco.editor.action.reindentlines",
            "monaco.editor.action.reindentselectedlines",
        ] {
            let command = registry.command(id).unwrap();
            assert!(command.runnable(&writable).is_some(), "{id}");
            assert!(command.runnable(&readonly).is_none(), "{id}");
        }
    }

    fn editor_context(registry: &Registry, is_read_only: bool) -> CommandContext {
        CommandContext {
            active_editor_actions: Some(registry.editor_action_ids(ActiveEditor {
                is_read_only,
                has_folding: false,
            })),
            ..Default::default()
        }
    }

    #[test]
    fn command_registry는_원본_전체명령의_등록순서_메타데이터와_플랫폼등록을_보존한다() {
        let fixtures: Vec<Value> = serde_json::from_str(FIXTURE).unwrap();
        let registry = registry().unwrap();
        let appended = appended_commands();
        let command_count = ORIGINAL_COMMAND_COUNT + appended.len();
        assert_eq!(registry.commands().len(), command_count);
        assert_eq!(
            registry
                .commands()
                .iter()
                .map(|command| command.id.as_str())
                .collect::<HashSet<_>>()
                .len(),
            command_count
        );
        let (original, tail) = registry.commands().split_at(ORIGINAL_COMMAND_COUNT);
        assert_eq!(
            json!(
                tail.iter()
                    .map(|command| json!({
                        "id": command.id,
                        "titleKey": command.title_key,
                        "titleDefaultValue": command.title_default_value,
                        "categoryKey": command.category_key,
                        "keymapId": command.keymap_id,
                        "defaultBindingLabel": command.default_binding_label,
                        "runsViaCommand": command.runs_via_command(),
                        "isMacOnly": command.is_mac_only,
                        "isUnavailable": command.execution == Execution::Unavailable,
                    }))
                    .collect::<Vec<_>>()
            ),
            json!(
                appended
                    .iter()
                    .map(|addition| json!({
                        "id": addition.id,
                        "titleKey": addition.title_key,
                        "titleDefaultValue": null,
                        "categoryKey": addition.category_key,
                        "keymapId": null,
                        "defaultBindingLabel": null,
                        "runsViaCommand": true,
                        "isMacOnly": false,
                        "isUnavailable": !cfg!(feature = "native-host"),
                    }))
                    .collect::<Vec<_>>()
            ),
            "native additions after the original registry"
        );
        for name in ["default-mac", "default-non-mac"] {
            let fixture = fixtures
                .iter()
                .find(|fixture| fixture["name"] == name)
                .unwrap();
            let is_mac = fixture["mac"].as_bool().unwrap();
            let expected = fixture["rows"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|row| !row["commandId"].is_null())
                .map(|row| {
                    json!({
                        "id": row["commandId"],
                        "titleKey": row["titleKey"],
                        "titleDefaultValue": row["titleDefaultValue"],
                        "categoryKey": row["categoryKey"],
                        "keymapId": row["keymapId"],
                        "defaultBindingLabel": row["defaultBindingLabel"],
                        "runsViaCommand": row["runsViaCommand"],
                        "source": row["source"],
                    })
                })
                .collect::<Vec<_>>();
            let actual = original
                .iter()
                .filter(|command| command.is_registered(is_mac))
                .map(|command| {
                    json!({
                        "id": command.id,
                        "titleKey": command.title_key,
                        "titleDefaultValue": command.title_default_value,
                        "categoryKey": command.category_key,
                        "keymapId": command.keymap_id,
                        "defaultBindingLabel": command.default_binding_label,
                        "runsViaCommand": command.runs_via_command(),
                        "source": if command.editor_action_id().is_some() { "monaco" } else { "app" },
                    })
                })
                .collect::<Vec<_>>();
            assert_eq!(json!(actual), json!(expected), "{name}");
        }
        assert!(
            registry
                .command("cli.installShellCommand")
                .unwrap()
                .is_mac_only
        );
        assert!(registry.command("unknown.future").is_none());
    }

    #[cfg(feature = "native-host")]
    #[test]
    fn 보기_전환_세_명령은_같은_id의_기본_키로_실행되고_문제_보기와_패널_토글은_한_실행경로를_메인창에서만_쓴다()
     {
        let registry = registry().unwrap();
        let main = CommandContext::default();
        let auxiliary = CommandContext {
            window: WindowKind::Auxiliary,
            ..Default::default()
        };
        let word_wrap = registry.command("view.toggleWordWrap").unwrap();
        assert_eq!(word_wrap.enablement, Enablement::Always);
        for context in [&main, &auxiliary] {
            assert_eq!(word_wrap.runnable(context), Some(Run::ToggleEditorWordWrap));
        }
        for id in ["view.toggleProblems", "view.togglePanel"] {
            let command = registry.command(id).unwrap();
            assert_eq!(command.enablement, Enablement::MainWindow, "{id}");
            assert_eq!(command.runnable(&main), Some(Run::ToggleProblems), "{id}");
            assert_eq!(command.runnable(&auxiliary), None, "{id}");
        }
        for addition in appended_commands() {
            let command = registry.command(addition.id).unwrap();
            assert!(command.runs_via_command(), "{}", addition.id);
            assert_eq!(keymap_run(addition.id), None, "{}", addition.id);
        }
    }

    #[cfg(feature = "native-host")]
    #[test]
    fn 파일_세_명령은_같은_id의_기본_키로_실행되고_프로젝트와_창에_상관없이_실행경로가_있다() {
        let registry = registry().unwrap();
        let contexts = [
            CommandContext::default(),
            CommandContext {
                window: WindowKind::Auxiliary,
                active_project: Some(ProjectId::new()),
                ..Default::default()
            },
            CommandContext {
                active_project: Some(ProjectId::new()),
                ..Default::default()
            },
        ];
        for (id, run) in [
            ("file.newUntitled", Run::NewUntitled),
            ("file.saveAs", Run::SaveActiveTabAs),
            ("file.saveAll", Run::SaveAllTabs),
        ] {
            let command = registry.command(id).unwrap();
            assert_eq!(command.enablement, Enablement::Always, "{id}");
            assert_eq!(
                command.category_key.as_deref(),
                Some("keymap.category.file"),
                "{id}"
            );
            for context in &contexts {
                assert_eq!(command.runnable(context), Some(run), "{id}");
            }
        }
    }

    #[cfg(feature = "native-host")]
    #[test]
    fn 창과_탭_고정_세_명령과_새_창_명령은_같은_id의_기본_키로_실행되고_프로젝트와_창에_상관없이_실행경로가_있다()
     {
        let registry = registry().unwrap();
        let contexts = [
            CommandContext::default(),
            CommandContext {
                window: WindowKind::Auxiliary,
                active_project: Some(ProjectId::new()),
                ..Default::default()
            },
            CommandContext {
                active_project: Some(ProjectId::new()),
                ..Default::default()
            },
        ];
        let keymap_ids = serde_json::from_str::<Vec<Value>>(KEYMAP_DEFAULTS)
            .unwrap()
            .into_iter()
            .filter_map(|entry| entry["id"].as_str().map(str::to_owned))
            .collect::<HashSet<_>>();
        for (id, run, category) in [
            ("window.close", Run::CloseWindow, "keymap.category.window"),
            (
                "window.toggleFullScreen",
                Run::ToggleFullScreen,
                "keymap.category.window",
            ),
            ("tab.togglePin", Run::TogglePinTab, "keymap.category.tab"),
            (
                "tab.moveToNewWindow",
                Run::MoveFocusedTab(WindowMove::NewWindow),
                "keymap.category.tab",
            ),
        ] {
            let command = registry.command(id).unwrap();
            assert_eq!(command.enablement, Enablement::Always, "{id}");
            assert!(command.keymap_id.is_none(), "{id}");
            assert!(
                keymap_ids.contains(id),
                "{id}: no keymap entry of the same id"
            );
            assert_eq!(command.category_key.as_deref(), Some(category), "{id}");
            for context in &contexts {
                assert_eq!(command.runnable(context), Some(run), "{id}");
            }
        }
    }

    #[cfg(feature = "native-host")]
    #[test]
    fn 뒤로와_앞으로_명령은_같은_id의_기본_키로_실행되고_프로젝트와_창에_상관없이_한_이동_실행경로를_방향만_달리_쓴다()
     {
        let registry = registry().unwrap();
        let contexts = [
            CommandContext::default(),
            CommandContext {
                window: WindowKind::Auxiliary,
                active_project: Some(ProjectId::new()),
                ..Default::default()
            },
            CommandContext {
                active_project: Some(ProjectId::new()),
                ..Default::default()
            },
        ];
        let keymap_ids = serde_json::from_str::<Vec<Value>>(KEYMAP_DEFAULTS)
            .unwrap()
            .into_iter()
            .filter_map(|entry| entry["id"].as_str().map(str::to_owned))
            .collect::<HashSet<_>>();
        for (id, forward) in [("navigation.back", false), ("navigation.forward", true)] {
            let command = registry.command(id).unwrap();
            assert_eq!(command.enablement, Enablement::Always, "{id}");
            assert!(command.keymap_id.is_none(), "{id}");
            assert!(!command.is_mac_only, "{id}");
            assert!(
                keymap_ids.contains(id),
                "{id}: no keymap entry of the same id"
            );
            assert_eq!(
                command.category_key.as_deref(),
                Some("keymap.category.editorNavigation"),
                "{id}"
            );
            for context in &contexts {
                assert_eq!(
                    command.runnable(context),
                    Some(Run::NavigateHistory { forward }),
                    "{id}"
                );
            }
        }
    }

    #[test]
    fn cli_세_명령은_mac_전용_셸_명령_범주로_native_host에서만_cli_실행경로를_갖는다() {
        let registry = registry().unwrap();
        let contexts = [
            CommandContext::default(),
            CommandContext {
                window: WindowKind::Auxiliary,
                ..Default::default()
            },
            CommandContext {
                active_project: Some(ProjectId::new()),
                ..Default::default()
            },
        ];
        #[cfg(feature = "native-host")]
        let expected = [
            (
                "cli.connectExternalEditor",
                Some(Run::Cli(
                    crate::intents::terminal_agent::CliAction::ConnectExternalEditor,
                )),
            ),
            (
                "cli.installShellCommand",
                Some(Run::Cli(crate::intents::terminal_agent::CliAction::Install)),
            ),
            (
                "cli.uninstallShellCommand",
                Some(Run::Cli(
                    crate::intents::terminal_agent::CliAction::Uninstall,
                )),
            ),
        ];
        #[cfg(not(feature = "native-host"))]
        let expected = [
            ("cli.connectExternalEditor", None),
            ("cli.installShellCommand", None),
            ("cli.uninstallShellCommand", None),
        ];
        for (id, run) in expected {
            let command = registry.command(id).unwrap();
            assert!(command.is_mac_only, "{id}");
            assert!(command.is_registered(true), "{id}");
            assert!(!command.is_registered(false), "{id}");
            assert!(command.runs_via_command(), "{id}");
            assert_eq!(
                command.category_key.as_deref(),
                Some("keymap.category.shellCommand"),
                "{id}"
            );
            assert_eq!(command.enablement, Enablement::Always, "{id}");
            assert_eq!(
                command.execution,
                run.map_or(Execution::Unavailable, Execution::Native),
                "{id}"
            );
            for context in &contexts {
                assert_eq!(command.runnable(context), run, "{id}");
            }
        }
    }

    #[test]
    fn welcome과_탭_창이동_명령은_native_host에서만_실행되고_메인창_이동은_보조창에서만_활성이다() {
        let registry = registry().unwrap();
        let contexts = [
            CommandContext::default(),
            CommandContext {
                window: WindowKind::Auxiliary,
                active_project: Some(ProjectId::new()),
                ..Default::default()
            },
            CommandContext {
                active_project: Some(ProjectId::new()),
                ..Default::default()
            },
        ];
        #[cfg(feature = "native-host")]
        let runs = [
            Some(Run::OpenWelcomeTab),
            Some(Run::MoveFocusedTab(WindowMove::NewWindow)),
            Some(Run::MoveFocusedTab(WindowMove::MainWindow)),
        ];
        #[cfg(not(feature = "native-host"))]
        let runs = [None; 3];
        for ((id, enablement, allowed), run) in [
            ("view.welcome", Enablement::Always, [true, true, true]),
            (
                "tab.moveToNewWindow",
                Enablement::Always,
                [true, true, true],
            ),
            (
                "tab.moveToMainWindow",
                Enablement::AuxiliaryWindow,
                [false, true, false],
            ),
        ]
        .into_iter()
        .zip(runs)
        {
            let command = registry.command(id).unwrap();
            assert!(command.runs_via_command(), "{id}");
            assert!(command.keymap_id.is_none(), "{id}");
            assert_eq!(command.enablement, enablement, "{id}");
            assert_eq!(
                command.execution,
                run.map_or(Execution::Unavailable, Execution::Native),
                "{id}"
            );
            assert_eq!(
                contexts.each_ref().map(|context| command.runnable(context)),
                allowed.map(|allowed| run.filter(|_| allowed)),
                "{id}"
            );
        }
    }

    #[test]
    fn sync_두_명령은_native_host에서만_실행경로를_갖고_항상_활성이다() {
        let registry = registry().unwrap();
        let contexts = [
            CommandContext::default(),
            CommandContext {
                window: WindowKind::Auxiliary,
                active_project: Some(ProjectId::new()),
                ..Default::default()
            },
            CommandContext {
                active_project: Some(ProjectId::new()),
                ..Default::default()
            },
        ];
        #[cfg(feature = "native-host")]
        let runs = [
            Some(Run::Sync(SyncRun::Upload)),
            Some(Run::Sync(SyncRun::Download)),
        ];
        #[cfg(not(feature = "native-host"))]
        let runs = [None; 2];
        for (id, run) in ["sync.uploadNow", "sync.downloadNow"].into_iter().zip(runs) {
            let command = registry.command(id).unwrap();
            assert!(command.runs_via_command(), "{id}");
            assert!(command.keymap_id.is_none(), "{id}");
            assert!(!command.is_mac_only, "{id}");
            assert_eq!(
                command.category_key.as_deref(),
                Some("keymap.category.sync"),
                "{id}"
            );
            assert_eq!(command.enablement, Enablement::Always, "{id}");
            assert_eq!(
                command.execution,
                run.map_or(Execution::Unavailable, Execution::Native),
                "{id}"
            );
            for context in &contexts {
                assert_eq!(command.runnable(context), run, "{id}");
            }
        }
    }

    #[test]
    fn 실행경로는_native동작이_있는_명령과_keymap액션만_typed요청으로_구분한다() {
        let registry = registry().unwrap();
        let native = registry
            .commands()
            .iter()
            .filter_map(|command| match command.execution {
                #[cfg(feature = "native-host")]
                Execution::Native(Run::ToggleEditorStickyScroll) => None,
                #[cfg(feature = "native-host")]
                Execution::Native(Run::ToggleEditorMinimap) => None,
                #[cfg(feature = "native-host")]
                Execution::Native(Run::ToggleEditorWordWrap | Run::ToggleProblems) => None,
                #[cfg(feature = "native-host")]
                Execution::Native(Run::NewUntitled | Run::SaveActiveTabAs | Run::SaveAllTabs) => {
                    None
                }
                #[cfg(feature = "native-host")]
                Execution::Native(Run::CloseWindow | Run::ToggleFullScreen | Run::TogglePinTab) => {
                    None
                }
                #[cfg(feature = "native-host")]
                Execution::Native(Run::NavigateHistory { .. }) => None,
                #[cfg(feature = "native-host")]
                Execution::Native(Run::OpenTaskRunner) => None,
                #[cfg(feature = "native-host")]
                Execution::Native(Run::Cli(_)) => None,
                #[cfg(feature = "native-host")]
                Execution::Native(Run::OpenWelcomeTab | Run::MoveFocusedTab(_)) => None,
                #[cfg(feature = "native-host")]
                Execution::Native(Run::Sync(_)) => None,
                #[cfg(feature = "native-host")]
                Execution::Native(Run::ReloadWindow) => None,
                #[cfg(feature = "native-host")]
                Execution::Native(Run::ChooseIndentation(_)) => None,
                #[cfg(feature = "native-host")]
                Execution::Native(Run::FormatEditor(_)) => None,
                #[cfg(feature = "native-host")]
                Execution::Native(Run::RenameEditor) => None,
                #[cfg(feature = "native-host")]
                Execution::Native(Run::CodeActions(_)) => None,
                #[cfg(feature = "native-host")]
                Execution::Native(Run::EditDocument(DocumentEdit::Find(_))) => None,
                #[cfg(feature = "native-host")]
                Execution::Native(Run::EditDocument(DocumentEdit::Problem(_))) => None,
                #[cfg(feature = "native-host")]
                Execution::Native(Run::EditDocument(DocumentEdit::Location(_))) => None,
                #[cfg(feature = "native-host")]
                Execution::Native(Run::EditDocument(DocumentEdit::Documentation(_))) => None,
                #[cfg(feature = "native-host")]
                Execution::Native(Run::EditDocument(DocumentEdit::Completion(_))) => None,
                #[cfg(feature = "native-host")]
                Execution::Native(Run::EditDocument(DocumentEdit::Highlight(_))) => None,
                #[cfg(feature = "native-host")]
                Execution::Native(Run::EditDocument(DocumentEdit::CodeLens)) => None,
                #[cfg(feature = "native-host")]
                Execution::Native(Run::EditDocument(DocumentEdit::ContextMenu)) => None,
                #[cfg(feature = "native-host")]
                Execution::Native(Run::EditDocument(DocumentEdit::RunSelectedText)) => None,
                #[cfg(feature = "native-host")]
                Execution::Native(Run::EditDocument(DocumentEdit::Indentation(_))) => None,
                #[cfg(feature = "native-host")]
                Execution::Native(
                    Run::EditDocument(DocumentEdit::OpenLink)
                    | Run::UnicodeHighlight(_)
                    | Run::FontZoom(_)
                    | Run::ToggleInlineSuggestToolbar,
                ) => None,
                #[cfg(feature = "native-host")]
                Execution::Native(
                    Run::EditDocument(
                        DocumentEdit::InPlaceReplace(_)
                        | DocumentEdit::PasteAsText
                        | DocumentEdit::CopyWithSyntaxHighlighting,
                    )
                    | Run::OpenPalette(PaletteEntry::Line | PaletteEntry::Symbol)
                    | Run::ToggleTabFocusMode
                    | Run::ShowOrFocusStandaloneColorPicker,
                ) => None,
                Execution::Native(Run::EditDocument(
                    DocumentEdit::Line(_) | DocumentEdit::Cursor(_),
                )) => None,
                Execution::Native(Run::Git(_)) => None,
                Execution::Native(run) => Some((command.id.as_str(), run)),
                Execution::Unavailable => None,
            })
            .collect::<Vec<_>>();
        let fold_commands = FOLD_COMMANDS.map(|(id, command)| (id, Run::FoldDocument(command)));
        let (before_folds, after_folds) = NATIVE_COMMANDS.split_at(NATIVE_COMMANDS.len() - 1);
        assert_eq!(native, [before_folds, &fold_commands, after_folds].concat());
        #[cfg(feature = "native-host")]
        {
            assert_eq!(
                registry
                    .command("monaco.editor.action.showContextMenu")
                    .unwrap()
                    .execution,
                Execution::Native(Run::EditDocument(DocumentEdit::ContextMenu))
            );
            assert!(
                registry
                    .editor_action_ids(ActiveEditor {
                        is_read_only: true,
                        has_folding: false
                    })
                    .contains("editor.action.showContextMenu")
            );
            assert_eq!(
                registry
                    .command("monaco.editor.action.rename")
                    .unwrap()
                    .execution,
                Execution::Native(Run::RenameEditor)
            );
            assert_eq!(
                keymap_run("monaco.editor.action.rename"),
                Some(Run::RenameEditor)
            );
            let run_task = registry.command("task.runTask").unwrap();
            assert_eq!(run_task.execution, Execution::Native(Run::OpenTaskRunner));
            assert!(run_task.runnable(&CommandContext::default()).is_none());
            assert_eq!(
                run_task.runnable(&CommandContext {
                    active_project: Some(ProjectId::new()),
                    ..Default::default()
                }),
                Some(Run::OpenTaskRunner)
            );
        }
        #[cfg(not(feature = "native-host"))]
        assert_eq!(
            registry.command("task.runTask").unwrap().execution,
            Execution::Unavailable
        );
        assert_eq!(keymap_run("explorer"), Some(Run::ShowExplorer));
        assert_eq!(
            registry
                .command("view.explorer")
                .unwrap()
                .runnable(&CommandContext::default()),
            Some(Run::ShowExplorer)
        );
        assert_eq!(keymap_run("git"), Some(Run::ShowGit));
        assert_eq!(
            registry
                .command("view.git")
                .unwrap()
                .runnable(&CommandContext::default()),
            Some(Run::ShowGit)
        );
        for (keymap_id, command_id, replace) in [
            ("search", "search.find", false),
            ("search-replace", "search.replace", true),
        ] {
            assert_eq!(
                keymap_run(keymap_id),
                Some(Run::OpenSearch { replace }),
                "{keymap_id}"
            );
            assert_eq!(
                registry
                    .command(command_id)
                    .unwrap()
                    .runnable(&CommandContext::default()),
                Some(Run::OpenSearch { replace }),
                "{command_id}"
            );
        }
        let defaults: Vec<Value> = serde_json::from_str(KEYMAP_DEFAULTS).unwrap();
        assert_eq!(defaults.len(), KEYMAP_COUNT);
        let keymap_ids = defaults
            .iter()
            .map(|entry| entry["id"].as_str().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(
            keymap_ids
                .iter()
                .filter(|id| keymap_run(id).is_some())
                .count(),
            NATIVE_KEYMAP_COUNT
        );
        for (id, entry) in [
            ("quick-open", PaletteEntry::Files),
            ("command-palette", PaletteEntry::Commands),
            ("workspace-symbol", PaletteEntry::WorkspaceSymbols),
        ] {
            assert_eq!(keymap_run(id), Some(Run::OpenPalette(entry)), "{id}");
        }
        assert_eq!(keymap_run("open-folder"), Some(Run::OpenFolder));
        for pending in [
            "find",
            "terminal-jump-to-previous-command",
            "terminal-jump-to-next-command",
            "focus-group-10",
            "settings.open",
        ] {
            if pending == "find" && EDITOR_FIND_AVAILABLE {
                continue;
            }
            assert_eq!(keymap_run(pending), None, "{pending}");
        }
        for command in registry.commands() {
            if let Some(keymap_id) = &command.keymap_id {
                assert!(keymap_ids.contains(&keymap_id.as_str()), "{}", command.id);
                assert_eq!(
                    command.execution,
                    keymap_run(keymap_id).map_or(Execution::Unavailable, Execution::Native),
                    "{}",
                    command.id
                );
            }
        }
        let fold_actions =
            FOLD_COMMANDS.map(|(id, _)| id.strip_prefix(EDITOR_ACTION_PREFIX).unwrap());
        for (is_read_only, has_folding) in
            [(false, false), (true, false), (false, true), (true, true)]
        {
            let expected = [SAVE_ACTION]
                .into_iter()
                .chain(DOCUMENT_ACTIONS.into_iter().filter(|_| !is_read_only))
                .chain(CURSOR_ACTIONS.into_iter().filter(|action| {
                    !is_read_only
                        || !matches!(
                            *action,
                            "editor.action.changeAll"
                                | "editor.action.moveCarretLeftAction"
                                | "editor.action.moveCarretRightAction"
                        )
                }))
                .chain(fold_actions.into_iter().filter(|_| has_folding))
                .chain(
                    [
                        "editor.action.toggleStickyScroll",
                        "taide.toggleMinimap",
                        "editor.action.showContextMenu",
                        "taide.runSelectedTextInTerminal",
                    ]
                    .into_iter()
                    .filter(|_| cfg!(feature = "native-host")),
                )
                .chain(
                    [
                        "editor.action.marker.next",
                        "editor.action.marker.prev",
                        "editor.action.marker.nextInFiles",
                        "editor.action.marker.prevInFiles",
                    ]
                    .into_iter()
                    .filter(|_| cfg!(feature = "native-host")),
                )
                .chain(
                    [
                        "actions.find",
                        "actions.findWithSelection",
                        "editor.actions.findWithArgs",
                        "editor.action.nextMatchFindAction",
                        "editor.action.previousMatchFindAction",
                        "editor.action.nextSelectionMatchFindAction",
                        "editor.action.previousSelectionMatchFindAction",
                        "editor.action.startFindReplaceAction",
                    ]
                    .into_iter()
                    .filter(|action| {
                        EDITOR_FIND_AVAILABLE
                            && (!is_read_only || *action != "editor.action.startFindReplaceAction")
                    }),
                )
                .chain(
                    [
                        "editor.action.revealDefinition",
                        "editor.action.revealDeclaration",
                        "editor.action.goToTypeDefinition",
                        "editor.action.goToImplementation",
                        "editor.action.goToReferences",
                        "editor.action.revealDefinitionAside",
                        "editor.action.peekDefinition",
                        "editor.action.peekDeclaration",
                        "editor.action.peekTypeDefinition",
                        "editor.action.peekImplementation",
                        "editor.action.referenceSearch.trigger",
                        "editor.action.showDefinitionPreviewHover",
                    ]
                    .into_iter()
                    .filter(|_| EDITOR_LOCATIONS_AVAILABLE),
                )
                .chain(
                    [
                        "editor.action.showHover",
                        "editor.action.hideHover",
                        "editor.action.triggerParameterHints",
                    ]
                    .into_iter()
                    .filter(|_| EDITOR_DOCUMENTATION_AVAILABLE),
                )
                .chain(
                    [
                        "editor.action.wordHighlight.next",
                        "editor.action.wordHighlight.prev",
                        "editor.action.wordHighlight.trigger",
                    ]
                    .into_iter()
                    .filter(|_| EDITOR_HIGHLIGHTS_AVAILABLE),
                )
                .chain(
                    [
                        "editor.action.triggerSuggest",
                        "editor.action.inlineSuggest.trigger",
                    ]
                    .into_iter()
                    .filter(|_| cfg!(feature = "native-host") && !is_read_only),
                )
                .chain(
                    [
                        "editor.action.formatDocument",
                        "editor.action.formatSelection",
                    ]
                    .into_iter()
                    .filter(|_| EDITOR_FORMATTING_AVAILABLE && !is_read_only),
                )
                .chain(
                    ["editor.action.rename"]
                        .into_iter()
                        .filter(|_| EDITOR_RENAME_AVAILABLE && !is_read_only),
                )
                .chain(
                    [
                        "editor.action.quickFix",
                        "editor.action.refactor",
                        "editor.action.sourceAction",
                        "editor.action.organizeImports",
                        "editor.action.fixAll",
                        "editor.action.autoFix",
                    ]
                    .into_iter()
                    .filter(|_| EDITOR_CODE_ACTIONS_AVAILABLE && !is_read_only),
                )
                .chain(
                    ["editor.action.resetSuggestSize"]
                        .into_iter()
                        .filter(|_| cfg!(feature = "native-host")),
                )
                .chain(
                    [
                        "codelens.showLensesInCurrentLine",
                        "editor.action.openLink",
                        "editor.action.fontZoomIn",
                        "editor.action.fontZoomOut",
                        "editor.action.fontZoomReset",
                    ]
                    .into_iter()
                    .filter(|_| cfg!(feature = "native-host")),
                )
                .chain(
                    [
                        "editor.action.indentUsingTabs",
                        "editor.action.indentUsingSpaces",
                        "editor.action.changeTabDisplaySize",
                    ]
                    .into_iter()
                    .filter(|_| cfg!(feature = "native-host")),
                )
                .chain(
                    [
                        "editor.action.indentationToSpaces",
                        "editor.action.indentationToTabs",
                        "editor.action.detectIndentation",
                        "editor.action.reindentlines",
                        "editor.action.reindentselectedlines",
                    ]
                    .into_iter()
                    .filter(|action| {
                        cfg!(feature = "native-host")
                            && (!is_read_only || *action == "editor.action.detectIndentation")
                    }),
                )
                .chain(
                    ["taide.aiInlineEdit"]
                        .into_iter()
                        .filter(|_| EDITOR_AI_EDIT_AVAILABLE && !is_read_only),
                )
                .chain(
                    [
                        "editor.action.gotoLine",
                        "editor.action.quickOutline",
                        "editor.action.clipboardCopyWithSyntaxHighlightingAction",
                    ]
                    .into_iter()
                    .filter(|_| EDITOR_COMMANDS_AVAILABLE),
                )
                .chain(
                    [
                        "editor.action.inPlaceReplace.up",
                        "editor.action.inPlaceReplace.down",
                        "editor.action.pasteAs",
                        "editor.action.pasteAsText",
                    ]
                    .into_iter()
                    .filter(|_| EDITOR_COMMANDS_AVAILABLE && !is_read_only),
                )
                .chain([
                    "taide.toggleBlame",
                    "taide.gitStageSelection",
                    "taide.openFileHistory",
                ])
                .map(str::to_owned)
                .collect::<HashSet<_>>();
            assert_eq!(
                registry.editor_action_ids(ActiveEditor {
                    is_read_only,
                    has_folding,
                }),
                expected,
                "read only {is_read_only} folding {has_folding}"
            );
        }
    }

    #[test]
    #[cfg(feature = "native-host")]
    fn native_문서와_선택_포맷은_기존_명령과_재지정_키에_연결된다() {
        let registry = registry().unwrap();
        for (action, expected) in [
            (
                "editor.action.formatDocument",
                taide_native_editor::formatting::Command::Document,
            ),
            (
                "editor.action.formatSelection",
                taide_native_editor::formatting::Command::Selection,
            ),
        ] {
            let id = format!("monaco.{action}");
            let command = registry.command(&id).unwrap();
            assert!(
                matches!(command.execution, Execution::Native(Run::FormatEditor(actual)) if actual == expected),
                "{id}"
            );
            assert_eq!(keymap_run(&id), Some(Run::FormatEditor(expected)), "{id}");
        }
    }

    #[test]
    #[cfg(feature = "native-host")]
    fn 하이라이트_명령은_읽기전용_editor에서도_실행되고_본문이_없으면_비활성이다() {
        let registry = registry().unwrap();
        for (action, operation) in [
            ("editor.action.wordHighlight.next", HighlightCommand::Next),
            (
                "editor.action.wordHighlight.prev",
                HighlightCommand::Previous,
            ),
            (
                "editor.action.wordHighlight.trigger",
                HighlightCommand::Trigger,
            ),
        ] {
            let command = registry.command(&format!("monaco.{action}")).unwrap();
            for is_read_only in [false, true] {
                let context = CommandContext {
                    active_editor_actions: Some(registry.editor_action_ids(ActiveEditor {
                        is_read_only,
                        has_folding: false,
                    })),
                    ..Default::default()
                };
                assert_eq!(
                    command.runnable(&context),
                    Some(Run::EditDocument(DocumentEdit::Highlight(operation)))
                );
            }
            assert!(!command.is_runnable(&CommandContext::default()));
        }
    }

    #[test]
    #[cfg(feature = "native-host")]
    fn 미니맵_토글은_기존_명령으로_읽기_전용_editor에서도_실행되고_본문이_없으면_비활성이다() {
        let registry = registry().unwrap();
        let command = registry.command("monaco.taide.toggleMinimap").unwrap();
        for is_read_only in [false, true] {
            let context = CommandContext {
                active_editor_actions: Some(registry.editor_action_ids(ActiveEditor {
                    is_read_only,
                    has_folding: false,
                })),
                ..Default::default()
            };
            assert_eq!(command.runnable(&context), Some(Run::ToggleEditorMinimap));
        }
        assert!(!command.is_runnable(&CommandContext::default()));
    }

    #[test]
    #[cfg(feature = "native-host")]
    fn 문서_도움말은_읽기전용_editor에서도_실행되고_본문이_없으면_비활성이다() {
        use taide_native_editor::documentation::{Command, SignatureCommand};
        let registry = registry().unwrap();
        for (action, operation) in [
            ("editor.action.showHover", Command::ShowHover),
            ("editor.action.hideHover", Command::HideHover),
            (
                "editor.action.triggerParameterHints",
                Command::Signature(SignatureCommand::Trigger),
            ),
        ] {
            let command = registry.command(&format!("monaco.{action}")).unwrap();
            for is_read_only in [false, true] {
                let context = CommandContext {
                    active_editor_actions: Some(registry.editor_action_ids(ActiveEditor {
                        is_read_only,
                        has_folding: false,
                    })),
                    ..Default::default()
                };
                assert_eq!(
                    command.runnable(&context),
                    Some(Run::EditDocument(DocumentEdit::Documentation(operation)))
                );
            }
            assert!(!command.is_runnable(&CommandContext::default()));
        }
    }

    #[test]
    #[cfg(feature = "native-host")]
    fn 문제_이동_네_명령은_읽기전용_본문에서_허용하고_본문이_없으면_비활성이다() {
        use taide_native_editor::problem_navigation::Command;
        let registry = registry().unwrap();
        for (action, operation) in [
            ("editor.action.marker.next", Command::Next),
            ("editor.action.marker.prev", Command::Previous),
            ("editor.action.marker.nextInFiles", Command::NextInFiles),
            ("editor.action.marker.prevInFiles", Command::PreviousInFiles),
        ] {
            let command = registry.command(&format!("monaco.{action}")).unwrap();
            for is_read_only in [false, true] {
                let context = CommandContext {
                    active_editor_actions: Some(registry.editor_action_ids(ActiveEditor {
                        is_read_only,
                        has_folding: false,
                    })),
                    ..Default::default()
                };
                assert_eq!(
                    command.runnable(&context),
                    Some(Run::EditDocument(DocumentEdit::Problem(operation)))
                );
            }
            assert!(!command.is_runnable(&CommandContext::default()));
        }
    }

    #[test]
    fn 접기_명령은_접기가_켜진_활성_editor에서만_실행되고_수동과_import는_native에서만_지원한다() {
        let registry = registry().unwrap();
        let foldable = CommandContext {
            active_editor_actions: Some(registry.editor_action_ids(ActiveEditor {
                is_read_only: true,
                has_folding: true,
            })),
            ..Default::default()
        };
        let unfoldable = editor_context(registry, false);
        for (id, fold) in FOLD_COMMANDS {
            let command = registry.command(id).unwrap();
            assert_eq!(
                command.enablement,
                Enablement::SupportedEditorAction,
                "{id}"
            );
            assert_eq!(
                command.runnable(&foldable),
                Some(Run::FoldDocument(fold)),
                "{id}"
            );
            assert!(!command.is_runnable(&unfoldable), "{id}");
            assert!(!command.is_runnable(&CommandContext::default()), "{id}");
        }
        for id in UNSUPPORTED_FOLD_COMMANDS {
            let command = registry.command(id).unwrap();
            assert_eq!(command.execution, Execution::Unavailable, "{id}");
            assert!(!command.is_runnable(&foldable), "{id}");
        }
        assert_eq!(
            registry
                .commands()
                .iter()
                .filter(|command| command.category_key.as_deref() == Some(FOLDING_CATEGORY))
                .count(),
            FOLD_COMMANDS.len() + UNSUPPORTED_FOLD_COMMANDS.len()
        );
    }

    #[test]
    fn enabled_판정은_원본_조건과_실행경로_유무를_함께_적용한다() {
        let registry = registry().unwrap();
        let command = |id: &str| registry.command(id).unwrap();
        let main = CommandContext::default();
        let auxiliary = CommandContext {
            window: WindowKind::Auxiliary,
            ..Default::default()
        };
        let project = CommandContext {
            active_project: Some(ProjectId::new()),
            ..Default::default()
        };
        let writable = editor_context(registry, false);
        let read_only = editor_context(registry, true);
        let contexts = [&main, &auxiliary, &project, &writable, &read_only];

        for always in ["settings.open", "app.openSettingsFile", "editor.save"] {
            assert_eq!(command(always).enablement, Enablement::Always);
            assert!(
                contexts
                    .iter()
                    .all(|context| command(always).is_runnable(context))
            );
        }
        assert_eq!(
            command("settings.open").runnable(&main),
            Some(Run::OpenSettingsTab)
        );

        for (id, enablement) in [
            ("tab.close", Enablement::Never),
            ("terminal.copyImeDebug", Enablement::WebviewDiagnostics),
            ("app.showPerfSnapshot", Enablement::WebviewDiagnostics),
        ] {
            assert_eq!(command(id).enablement, enablement, "{id}");
            assert!(
                contexts
                    .iter()
                    .all(|context| !command(id).is_runnable(context))
            );
        }
        let find = command("editor.find");
        assert_eq!(
            find.enablement,
            if EDITOR_FIND_AVAILABLE {
                Enablement::ActiveEditor
            } else {
                Enablement::Never
            }
        );
        assert!(!find.is_runnable(&main));
        assert_eq!(find.is_runnable(&writable), EDITOR_FIND_AVAILABLE);
        assert_eq!(find.is_runnable(&read_only), EDITOR_FIND_AVAILABLE);
        assert_eq!(
            command("tab.close").execution,
            Execution::Native(Run::CloseTab)
        );

        assert_eq!(
            command("view.toggleZenMode").enablement,
            Enablement::MainWindow
        );
        assert!(command("view.toggleZenMode").is_runnable(&main));
        assert!(!command("view.toggleZenMode").is_runnable(&auxiliary));

        for (id, enablement, allowed) in [
            (
                "tab.moveToMainWindow",
                Enablement::AuxiliaryWindow,
                [false, true, false, false, false],
            ),
            (
                "git.revertHead",
                Enablement::ActiveProject,
                [false, false, true, false, false],
            ),
            (
                "git.createTagOnHead",
                Enablement::ActiveProject,
                [false, false, true, false, false],
            ),
            (
                "task.runTask",
                Enablement::ActiveProject,
                [false, false, true, false, false],
            ),
            (
                "ai.inlineEdit",
                Enablement::ActiveEditor,
                [false, false, false, true, true],
            ),
            ("window.reload", Enablement::Always, [true; 5]),
            ("sync.uploadNow", Enablement::Always, [true; 5]),
            ("git.toggleBlame", Enablement::Always, [true; 5]),
            ("git.openFileHistory", Enablement::Always, [true; 5]),
            (
                "monaco.taide.toggleBlame",
                Enablement::SupportedEditorAction,
                [false, false, false, true, true],
            ),
            (
                "monaco.taide.gitStageSelection",
                Enablement::SupportedEditorAction,
                [false, false, false, true, true],
            ),
            (
                "monaco.taide.openFileHistory",
                Enablement::SupportedEditorAction,
                [false, false, false, true, true],
            ),
            (
                "monaco.editor.action.quickFix",
                Enablement::Always,
                [true; 5],
            ),
        ] {
            let command = command(id);
            assert_eq!(command.enablement, enablement, "{id}");
            assert_eq!(
                contexts.map(|context| command.enablement.allows(command, context)),
                allowed,
                "{id}"
            );
            #[cfg(feature = "native-host")]
            if id == "ai.inlineEdit" {
                assert_eq!(
                    command.execution,
                    Execution::Native(Run::EditDocument(DocumentEdit::Completion(
                        taide_native_editor::completion::Command::TriggerEdit
                    )))
                );
                assert_eq!(
                    contexts.map(|context| command.is_runnable(context)),
                    allowed
                );
                continue;
            }
            #[cfg(feature = "native-host")]
            if id == "task.runTask" {
                assert_eq!(command.execution, Execution::Native(Run::OpenTaskRunner));
                assert_eq!(
                    contexts.map(|context| command.is_runnable(context)),
                    allowed
                );
                continue;
            }
            #[cfg(feature = "native-host")]
            if id == "window.reload" {
                assert_eq!(command.execution, Execution::Native(Run::ReloadWindow));
                assert!(command.keymap_id.is_none());
                assert_eq!(
                    contexts.map(|context| command.runnable(context)),
                    allowed.map(|allowed| allowed.then_some(Run::ReloadWindow))
                );
                continue;
            }
            #[cfg(feature = "native-host")]
            if id == "sync.uploadNow" {
                assert_eq!(
                    command.execution,
                    Execution::Native(Run::Sync(SyncRun::Upload))
                );
                assert_eq!(
                    contexts.map(|context| command.is_runnable(context)),
                    allowed
                );
                continue;
            }
            if let Some(git) = match id {
                "git.revertHead" => Some(GitRun::RevertHead),
                "git.createTagOnHead" => Some(GitRun::CreateTagOnHead),
                "git.openFileHistory" | "monaco.taide.openFileHistory" => {
                    Some(GitRun::OpenFileHistory)
                }
                "git.toggleBlame" | "monaco.taide.toggleBlame" => Some(GitRun::ToggleBlame),
                "monaco.taide.gitStageSelection" => Some(GitRun::StageSelection),
                _ => None,
            } {
                assert_eq!(command.execution, Execution::Native(Run::Git(git)), "{id}");
                assert_eq!(
                    contexts.map(|context| command.runnable(context)),
                    allowed.map(|allowed| allowed.then_some(Run::Git(git))),
                    "{id}"
                );
                continue;
            }
            #[cfg(feature = "native-host")]
            if id == "tab.moveToMainWindow" {
                assert_eq!(
                    command.execution,
                    Execution::Native(Run::MoveFocusedTab(WindowMove::MainWindow))
                );
                assert_eq!(
                    contexts.map(|context| command.is_runnable(context)),
                    allowed
                );
                continue;
            }
            #[cfg(feature = "native-host")]
            if id == "monaco.editor.action.quickFix" {
                assert_eq!(
                    command.execution,
                    Execution::Native(Run::CodeActions(
                        crate::editor_code_actions::Command::QuickFix
                    ))
                );
                assert!(contexts.iter().all(|context| command.is_runnable(context)));
                continue;
            }
            assert_eq!(command.execution, Execution::Unavailable, "{id}");
            assert!(
                contexts.iter().all(|context| !command.is_runnable(context)),
                "{id}"
            );
        }

        for edit in [
            "monaco.deleteAllLeft",
            "monaco.editor.action.outdentLines",
            "monaco.editor.action.commentLine",
        ] {
            assert_eq!(command(edit).enablement, Enablement::SupportedEditorAction);
            assert!(command(edit).is_runnable(&writable));
            for context in [&main, &auxiliary, &project, &read_only] {
                assert!(!command(edit).is_runnable(context), "{edit}");
            }
        }
        assert!(command("monaco.taide.saveFile").is_runnable(&writable));
        assert!(command("monaco.taide.saveFile").is_runnable(&read_only));
        assert!(!command("monaco.taide.saveFile").is_runnable(&main));
        assert_eq!(
            registry
                .commands()
                .iter()
                .filter(|command| command.editor_action_id().is_some()
                    && command.enablement == Enablement::Always)
                .count(),
            EDITOR_ACTIONS_WITHOUT_SUPPORT_GATE
                .iter()
                .filter(|action| {
                    !EDITOR_LOCATIONS_AVAILABLE
                        || taide_native_editor::symbol_locations::Command::from_action(action)
                            .is_none()
                })
                .count()
        );
    }

    #[test]
    #[cfg(feature = "native-host")]
    fn 수동_들여쓰기_선택_세_명령은_readonly에서도_실행_가능하고_키_재지정을_지원한다() {
        let registry = registry().unwrap();
        let actions = registry.editor_action_ids(ActiveEditor {
            is_read_only: true,
            has_folding: false,
        });
        for action in [
            "editor.action.indentUsingTabs",
            "editor.action.indentUsingSpaces",
            "editor.action.changeTabDisplaySize",
        ] {
            let id = format!("monaco.{action}");
            assert!(keymap_run(&id).is_some(), "{id}");
            assert!(
                matches!(
                    registry.command(&id).unwrap().execution,
                    Execution::Native(_)
                ),
                "{id}"
            );
            assert!(actions.contains(action), "{action}");
            assert!(
                registry.command(&id).unwrap().is_runnable(&CommandContext {
                    active_editor_actions: Some(actions.clone()),
                    ..Default::default()
                }),
                "{id}"
            );
        }
    }

    #[test]
    fn 제목은_카테고리_콜론_제목_형식과_번역_기본값_키_순서를_따른다() {
        let registry = registry().unwrap();
        let locale = locale(&[
            ("keymap.category.app", "App"),
            ("settings.title", "Settings"),
            ("app.welcome", "Welcome"),
        ]);
        assert_eq!(
            registry.command("settings.open").unwrap().label(&locale),
            "App: Settings"
        );
        assert_eq!(
            registry
                .command("app.showPerfSnapshot")
                .unwrap()
                .label(&locale),
            "App: Show Performance Snapshot"
        );
        assert_eq!(
            registry.command("view.welcome").unwrap().label(&locale),
            "keymap.category.view: Welcome"
        );
        assert_eq!(
            format_categorized_label(&locale, None, "app.welcome", None),
            "Welcome"
        );
        assert_eq!(
            format_categorized_label(&locale, Some(""), "missing.title", Some("")),
            "missing.title"
        );
        assert_eq!(
            format_categorized_label(&locale, None, "settings.title", Some("Fallback")),
            "Settings"
        );
    }
}
