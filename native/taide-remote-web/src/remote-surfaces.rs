use egui::{Color32, Context, Id, Rect, Ui};
use serde_json::{Value, json};
use taide_model::agent::DetectedAgent;
use taide_model::error::AppError;
use taide_model::ids::{PaneId, ProjectId, TabId};
use taide_model::layout::Tab;
use taide_model::locale::ResolvedLocale;
use taide_model::system::{SystemUsage, SystemUsageProcess};
use taide_native_ui::command_palette::FileIndex;
use taide_native_ui::commands::{ShellIntent, ShellMutation};
use taide_native_ui::explorer::PaintIcon;
use taide_native_ui::icons::glyphs::{Glyph, Icons as GlyphIcons};
use taide_native_ui::navigation_icons::{Icon, Icons as NavIcons};
use taide_native_ui::presentation;
use taide_native_ui::project_rail::{agent_status_label_key, top_priority_agent};
use taide_native_ui::search_panel;
use taide_native_ui::shell::{ExplorerMount, ShellColors, ShellSurfaces, WelcomeContent};
use taide_native_ui::snapshot::ShellSnapshot;
use taide_native_ui::surfaces::editor::{EditorArea, EditorSurfaces};
use taide_native_ui::surfaces::explorer_search::ExplorerSearchSurfaces;
use taide_native_ui::surfaces::git::GitSurfaces;
use taide_native_ui::surfaces::preview::PreviewSurfaces;
use taide_native_ui::surfaces::terminal_agent::TerminalAgentSurfaces;
use taide_native_ui::symbol_sidebar::View;
use taide_native_ui::system_usage_view::show_prepared_status;

use std::collections::BTreeMap;

use taide_model::error::AppErrorKind;

use crate::channels::{ChannelId, ChannelSubscription};
use crate::explorer_ui::{ExplorerFrame, ExplorerUi, MountKey, Request};
use crate::shell::mutation_call;
use crate::{InvokeError, ResponsePayload};

const SEARCH_CHANNEL_EXHAUSTED: &str = "search channel capacity is exhausted";
const REMOTE_DISCONNECTED_KEY: &str = "error.remote.disconnected";
const REMOTE_DISCONNECTED_FALLBACK: &str = "The remote connection was lost";
const REJECTED_FALLBACK: &str = "remote command rejected";
const GIT_INIT_FAILED_KEY: &str = "git.initFailed";
const DESCRIBED_COMMANDS: &[&str] = &[
    "system_reveal_path",
    "system_open_path",
    "project_open",
    "project_open_in_slot",
    "project_group_create",
    "project_group_rename",
    "project_group_set_color",
    "project_group_set_collapsed",
    "project_group_set_members",
    "project_group_delete",
    "project_group_open",
    "project_set_display",
    "shell_slot_close",
    "layout_open_tab",
    "layout_open_tab_in_split",
    "layout_open_untitled",
    "layout_close_tab",
    "layout_move_tab_to_window",
    "layout_reopen_closed",
    "file_create",
    "file_rename",
    "file_copy",
    "file_delete",
    "git_stage",
    "git_unstage",
    "git_discard",
    "git_commit",
    "git_pull",
    "git_push",
    "git_branch_checkout",
    "git_checkout_remote_branch",
    "git_branch_create",
    "git_stash_push",
    "git_stash_apply",
    "git_stash_drop",
    "git_revert_commit",
    "git_tag_create",
    "git_tag_delete",
    "git_stage_hunk",
    "git_unstage_hunk",
    "git_stage_lines",
    "ide_resolve_diff",
];

/// How the original client surfaces a rejected invoke of one command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rejection {
    /// The caller ignores the failure (a query, `mutate` without `onError`, `.catch(() => undefined)`).
    Ignore,
    /// `toast.error(describeIpcError(error))`.
    Describe,
    /// `toast.error(t(key))`.
    Notice(&'static str),
}

/// A rejected invoke the user must see.
#[derive(Clone, Debug)]
pub enum Rejected {
    Describe(AppError),
    Notice(&'static str),
}

/// The original client's reaction to a rejected `command`.
pub fn rejection(command: &str) -> Rejection {
    if command == "git_init" {
        return Rejection::Notice(GIT_INIT_FAILED_KEY);
    }
    if DESCRIBED_COMMANDS.contains(&command) {
        return Rejection::Describe;
    }
    Rejection::Ignore
}

impl Rejection {
    pub fn report(self, error: AppError) -> Option<Rejected> {
        match self {
            Self::Ignore => None,
            Self::Describe => Some(Rejected::Describe(error)),
            Self::Notice(key) => Some(Rejected::Notice(key)),
        }
    }
}

/// The error a pending invoke settles with when the connection closes (`remote-ws-client.ts`).
pub fn remote_disconnected() -> AppError {
    AppError::localized(
        AppErrorKind::Internal,
        REMOTE_DISCONNECTED_KEY,
        REMOTE_DISCONNECTED_FALLBACK,
    )
}

/// Reads a server error payload as the `AppError` the gateway serialized.
pub fn rejected_error(value: &Value) -> AppError {
    serde_json::from_value(value.clone())
        .unwrap_or_else(|_| AppError::Internal(REJECTED_FALLBACK.into()))
}

/// The rejection to report for an invoke that could not be sent.
pub fn unsent(command: &str, error: &InvokeError) -> Option<Rejected> {
    rejection(command).report(AppError::Internal(format!("{command}: {error:?}")))
}

/// Sent invokes whose rejection the user must see, keyed by sequence number.
#[derive(Default)]
pub struct RemoteRequests {
    sent: BTreeMap<u32, Rejection>,
}

impl RemoteRequests {
    pub fn sent(&mut self, seq: u32, command: &str) {
        let rejection = rejection(command);
        if rejection != Rejection::Ignore {
            self.sent.insert(seq, rejection);
        }
    }

    /// Settles one response and returns the rejection to report, if any.
    pub fn response(
        &mut self,
        seq: u32,
        result: &Result<ResponsePayload, Value>,
    ) -> Option<Rejected> {
        let rejection = self.sent.remove(&seq)?;
        let Err(value) = result else {
            return None;
        };
        rejection.report(rejected_error(value))
    }

    /// Settles every invoke the closed connection rejected.
    pub fn disconnected(&mut self, rejected: &[u32]) -> Vec<Rejected> {
        let sent = std::mem::take(&mut self.sent);
        rejected
            .iter()
            .filter_map(|seq| sent.get(seq))
            .filter_map(|rejection| rejection.report(remote_disconnected()))
            .collect()
    }
}

pub struct Strings {
    locale: Option<ResolvedLocale>,
}

impl Strings {
    pub fn new(locale: Option<ResolvedLocale>) -> Self {
        Self { locale }
    }

    pub fn locale(&self) -> Option<&ResolvedLocale> {
        self.locale.as_ref()
    }

    pub fn text(&self, key: &str) -> String {
        self.text_with_args(key, &[])
    }

    pub fn text_with_args(&self, key: &str, arguments: &[(&str, &str)]) -> String {
        match &self.locale {
            Some(locale) => presentation::message(locale, key, arguments),
            None => key.into(),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ClipboardCapability {
    pub can_copy: bool,
    pub can_paste: bool,
}

pub trait RemoteActions {
    fn invoke(&mut self, command: &str, args: Value) -> Result<u32, InvokeError>;
    fn notify_error(&mut self, error: AppError);
    fn toast_info(&mut self, message: String);
    fn toast_error(&mut self, _message: String) {}
    fn report_rejection(&mut self, rejected: Rejected) {
        match rejected {
            Rejected::Describe(error) => self.notify_error(error),
            Rejected::Notice(key) => self.toast_error(key.into()),
        }
    }
    fn copy_text(&mut self, _text: &str) -> Result<(), ()> {
        Ok(())
    }
    fn clipboard_capability(&self) -> ClipboardCapability {
        ClipboardCapability::default()
    }
    fn open_external_url(&mut self, _url: &str) -> Result<(), ()> {
        Ok(())
    }
    fn open_keybindings(&mut self, context: &Context) -> bool;
    fn show_tab(&mut self, ui: &mut Ui, project: &ProjectId, pane: &PaneId, tab: &Tab) -> bool;

    fn keymap_overrides(&self) -> Option<String> {
        None
    }

    fn show_system_usage(&self) -> bool {
        true
    }

    fn request_system_usage(&mut self, _breakdown: bool) {}

    /// Called every palette frame with the project whose files the palette lists, if any.
    fn observe_project_files(&mut self, _project: Option<&ProjectId>) {}

    fn project_file_index(&self, _project: Option<&ProjectId>) -> FileIndex<'_> {
        FileIndex::default()
    }

    fn system_usage(&self) -> Option<&SystemUsage> {
        None
    }

    fn system_usage_processes(&self) -> &[SystemUsageProcess] {
        &[]
    }
    fn preview_can_reopen_with(&self, _path: &str) -> bool {
        false
    }
    fn preview_reopen_with(&mut self, _path: &str, _preview: bool) {}
    fn project_agents(&self, _: &ProjectId) -> Vec<DetectedAgent> {
        Vec::new()
    }

    fn explorer_ui(&mut self) -> Option<&mut ExplorerUi> {
        None
    }
    fn open_channel(&mut self) -> Option<ChannelSubscription> {
        None
    }
    fn close_channel(&mut self, _id: ChannelId) {}
    fn explorer_appearance(&mut self) -> Option<taide_native_ui::explorer::Appearance> {
        None
    }
    fn symbol_appearance(&mut self) -> Option<taide_native_ui::symbol_outline::Appearance> {
        None
    }
    fn open_explorer_file(
        &mut self,
        _project: ProjectId,
        _path: String,
        _title: String,
        _preview: bool,
    ) {
    }
    fn git_stage_selection(
        &self,
        _pane: &PaneId,
        _tab: &TabId,
    ) -> Option<(ProjectId, String, u32, u32)> {
        None
    }
    fn project_tasks(&self, _: &ProjectId) -> Vec<taide_model::task::Task> {
        Vec::new()
    }
}

#[derive(Default)]
pub struct RemoteState {
    pub shell: crate::remote_shell::State,
    pub commands: crate::remote_commands::State,
    pub editor: crate::remote_editor::State,
    pub explorer_search: crate::remote_explorer_search::State,
    pub git: crate::remote_git::State,
    pub terminal_agent: crate::remote_terminal_agent::State,
    pub settings: crate::remote_settings::State,
    pub preview: crate::remote_preview::State,
}

pub struct RemoteSurfaces<'a> {
    actions: &'a mut dyn RemoteActions,
    snapshot: &'a ShellSnapshot,
    strings: Strings,
    pub state: &'a mut RemoteState,
}

impl<'a> RemoteSurfaces<'a> {
    pub fn new(
        actions: &'a mut dyn RemoteActions,
        snapshot: &'a ShellSnapshot,
        locale: Option<ResolvedLocale>,
        state: &'a mut RemoteState,
    ) -> Self {
        Self {
            actions,
            snapshot,
            strings: Strings::new(locale),
            state,
        }
    }

    pub fn show_dialogs(&mut self, context: &Context, colors: &ShellColors) {
        self.state.shell.show_dialogs(
            &mut *self.actions,
            &self.strings,
            self.snapshot,
            context,
            colors,
        );
    }

    pub fn prepare(
        &mut self,
        context: &Context,
        theme: Option<&taide_model::theme::ResolvedTheme>,
    ) {
        self.state.shell.set_theme(theme);
        self.state
            .commands
            .prepare_palette(theme, self.strings.locale(), context.os().is_mac());
        self.state
            .shell
            .prepare_shortcuts(self.strings.locale(), context.os().is_mac());
    }

    pub fn show_palette(&mut self, context: &Context) {
        self.state
            .commands
            .show(context, self.snapshot, &mut *self.actions, &self.strings);
    }

    pub fn route_keymap(&mut self, context: &Context, input: &egui::RawInput) {
        let overrides = self.actions.keymap_overrides();
        self.state.commands.route_keymap(
            context,
            &input.events,
            self.snapshot,
            &mut *self.actions,
            overrides.as_deref(),
        );
    }

    pub fn dispatch(&mut self, context: &Context, intents: Vec<ShellIntent>) {
        for intent in intents {
            self.apply_intent(context, intent);
        }
    }

    fn apply_intent(&mut self, context: &Context, intent: ShellIntent) {
        match intent {
            ShellIntent::Mutate(mutation) => self.mutate(&mutation),
            ShellIntent::OpenFolder => {}
            ShellIntent::OpenProjectByPath => self.state.shell.open_project_by_path(),
            ShellIntent::SelectRecentProject { project, root } => {
                if self.snapshot.layouts.contains_key(&project) {
                    self.mutate(&ShellMutation::ActivateProject(project));
                } else {
                    self.state.shell.open_project(&mut *self.actions, root);
                }
            }
            ShellIntent::OpenFile { project, pane } => {
                self.state.shell.open_file_dialog();
                let _ = (project, pane);
            }
            ShellIntent::OpenWelcome { project, pane } => {
                self.state
                    .shell
                    .open_welcome(&mut *self.actions, &project, &pane);
            }
            ShellIntent::CopyText(text) => {
                self.state
                    .shell
                    .copy_text(&mut *self.actions, &self.strings, &text);
            }
            ShellIntent::RevealPath(path) => {
                self.send("system_reveal_path", json!({"path": path}));
            }
            ShellIntent::MoveTabToWindow { tab, target } => {
                self.send(
                    "layout_move_tab_to_window",
                    json!({"tabId": tab, "target": target}),
                );
            }
            ShellIntent::OpenPath(path) => {
                self.send("system_open_path", json!({"path": path}));
            }
            ShellIntent::CloseProject(project) => {
                self.state.shell.close_project(&mut *self.actions, project);
            }
            ShellIntent::OpenProjectInSlot {
                project,
                slot,
                edge,
            } => {
                self.state
                    .shell
                    .open_project_in_slot(&mut *self.actions, project, slot, edge);
            }
            ShellIntent::SetProjectGroupMembers { group, members } => {
                self.state
                    .shell
                    .set_group_members(&mut *self.actions, group, members);
            }
            ShellIntent::ReorderProjects(projects) => {
                self.state
                    .shell
                    .reorder_projects(&mut *self.actions, projects);
            }
            ShellIntent::ReorderProjectGroups(groups) => {
                self.state.shell.reorder_groups(&mut *self.actions, groups);
            }
            ShellIntent::NewProjectGroup(project) => {
                self.state.shell.new_project_group(self.snapshot, &project);
            }
            ShellIntent::OpenProjectGroup(group) => {
                self.state.shell.open_group(&mut *self.actions, group);
            }
            ShellIntent::EditProjectGroup(group) => {
                self.state.shell.edit_project_group(self.snapshot, &group);
            }
            ShellIntent::DeleteProjectGroup(group) => {
                self.state.shell.delete_project_group(self.snapshot, &group);
            }
            ShellIntent::EditProjectDisplay(project) => {
                self.state
                    .shell
                    .edit_project_display(self.snapshot, &project);
            }
            ShellIntent::SetProjectDisplay { project, patch } => {
                self.state
                    .shell
                    .set_project_display(&mut *self.actions, project, patch);
            }
            ShellIntent::ShowOpenProjectNotice => {
                self.actions
                    .toast_info(self.strings.text("app.openProjectFirst"));
            }
            ShellIntent::RequestCloseTab(tab) => {
                self.state.shell.request_close_tab(self.snapshot, &tab)
            }
            ShellIntent::RequestCloseTabs(tabs) => {
                self.state.shell.request_close_tabs(self.snapshot, &tabs)
            }
            ShellIntent::Shell(intent) => crate::remote_shell::apply_intent(
                &mut self.state.shell,
                &mut *self.actions,
                &self.strings,
                self.snapshot,
                context,
                intent,
            ),
            ShellIntent::Commands(intent) => crate::remote_commands::apply_intent(
                &mut self.state.commands,
                &mut *self.actions,
                &self.strings,
                self.snapshot,
                context,
                intent,
            ),
            ShellIntent::Editor(intent) => crate::remote_editor::apply_intent(
                &mut self.state.editor,
                &mut *self.actions,
                &self.strings,
                self.snapshot,
                context,
                intent,
            ),
            ShellIntent::ExplorerSearch(intent) => crate::remote_explorer_search::apply_intent(
                &mut self.state.explorer_search,
                &mut *self.actions,
                &self.strings,
                self.snapshot,
                context,
                intent,
            ),
            ShellIntent::Git(intent) => crate::remote_git::apply_intent(
                &mut self.state.git,
                &mut *self.actions,
                &self.strings,
                self.snapshot,
                context,
                intent,
            ),
            ShellIntent::TerminalAgent(intent) => crate::remote_terminal_agent::apply_intent(
                &mut self.state.terminal_agent,
                &mut *self.actions,
                &self.strings,
                self.snapshot,
                context,
                intent,
            ),
            ShellIntent::Settings(intent) => crate::remote_settings::apply_intent(
                &mut self.state.settings,
                &mut *self.actions,
                &self.strings,
                self.snapshot,
                context,
                intent,
            ),
            ShellIntent::Preview(intent) => crate::remote_preview::apply_intent(
                &mut self.state.preview,
                &mut *self.actions,
                &self.strings,
                self.snapshot,
                context,
                intent,
            ),
        }
    }

    fn mutate(&mut self, mutation: &ShellMutation) {
        let call = mutation_call(mutation);
        self.send(call.command, call.args);
    }

    fn send(&mut self, command: &str, args: Value) {
        if let Err(error) = self.actions.invoke(command, args) {
            self.actions
                .notify_error(AppError::Internal(format!("{command}: {error:?}")));
        }
    }
}

impl ShellSurfaces for RemoteSurfaces<'_> {
    fn text(&self, key: &str) -> String {
        self.strings.text(key)
    }

    fn text_with_args(&self, key: &str, arguments: &[(&str, &str)]) -> String {
        self.strings.text_with_args(key, arguments)
    }

    fn welcome_content(&self, _: Option<&ProjectId>) -> WelcomeContent {
        WelcomeContent {
            recent: None,
            shortcuts: self.state.shell.welcome_shortcuts().to_vec(),
        }
    }

    fn can_manage_agent_hooks(&self) -> bool {
        true
    }

    type StatusOutput = bool;

    fn prepare_status_bar(&mut self, context: &Context) {
        let now = context.input(|input| input.time);
        let visible = self.actions.show_system_usage();
        self.state
            .shell
            .prepare_usage(&mut *self.actions, context, now, visible);
    }

    fn status_bar(
        &self,
        ui: &mut Ui,
        project: Option<&ProjectId>,
        output: &mut Self::StatusOutput,
    ) {
        if let Some(project) = project {
            let tasks = self.actions.project_tasks(project);
            if !tasks.is_empty() {
                let label = format!("{} ({})", self.strings.text("task.runTask"), tasks.len());
                ui.menu_button(label, |ui| {
                    for task in &tasks {
                        ui.label(format!("{} — {}", task.label, task.command));
                    }
                });
            }
            let agents = self.actions.project_agents(project);
            if let Some(agent) = top_priority_agent(&agents) {
                ui.label(
                    self.strings
                        .text(agent_status_label_key(agent.activity, agent.blocked_reason)),
                );
            }
        }
        if !self.state.shell.usage_visible() {
            return;
        }
        let (Some(appearance), Some(texture), Some(locale), Some(usage)) = (
            self.state.shell.usage_appearance(),
            self.state.shell.usage_texture(),
            self.strings.locale(),
            self.actions.system_usage(),
        ) else {
            return;
        };
        let response = show_prepared_status(
            ui,
            locale,
            appearance,
            texture,
            usage,
            self.state.shell.usage_tooltips(),
        );
        *output = response.clicked();
    }

    fn apply_status_bar(&mut self, clicked: Self::StatusOutput) {
        if clicked {
            self.state.shell.open_usage_detail(&mut *self.actions);
        }
    }
}

impl EditorSurfaces for RemoteSurfaces<'_> {
    fn problems_open(&self, _: &taide_model::ids::ShellSlotId) -> bool {
        false
    }

    fn problems_panel(&mut self, _: &mut Ui, _: &ProjectId, _: &taide_model::ids::ShellSlotId) {}

    fn begin_editor_region(&mut self, _: &ProjectId, _: &PaneId, _: EditorArea) {}

    fn tab_content(
        &mut self,
        ui: &mut Ui,
        project: &ProjectId,
        pane: &PaneId,
        tab: &Tab,
        _: &mut Vec<ShellIntent>,
    ) {
        self.actions.show_tab(ui, project, pane, tab);
    }

    fn finish_editor_region(&mut self, _: &ProjectId, _: &PaneId) {}

    fn discard_editor_region(&mut self, _: &ProjectId, _: &PaneId) {}

    fn tab_icon(&mut self, _: &Ui, _: Rect, _: &Tab, _: Option<Color32>, _: Color32) {}
}

struct SearchIcons<'a> {
    glyphs: &'a mut GlyphIcons,
    nav: &'a mut NavIcons,
}

impl PaintIcon<Glyph> for SearchIcons<'_> {
    fn paint(
        &mut self,
        ui: &Ui,
        rect: Rect,
        icon: Glyph,
        color: Color32,
        angle: f32,
    ) -> taide_model::error::AppResult<()> {
        self.glyphs.paint(ui, rect, icon, color, angle)
    }
}

impl PaintIcon<Icon> for SearchIcons<'_> {
    fn paint(
        &mut self,
        ui: &Ui,
        rect: Rect,
        icon: Icon,
        color: Color32,
        angle: f32,
    ) -> taide_model::error::AppResult<()> {
        self.nav.paint(ui, rect, icon, color, angle)
    }
}

impl ExplorerSearchSurfaces for RemoteSurfaces<'_> {
    type Explorer = ExplorerFrame;

    fn begin_explorer(&mut self, project: &ProjectId, mount: ExplorerMount<'_>) -> ExplorerFrame {
        let appearance = self.actions.explorer_appearance();
        let symbol_appearance = self.actions.symbol_appearance();
        match self.actions.explorer_ui() {
            Some(ui) => ui.begin(project, mount, appearance, symbol_appearance),
            None => ExplorerFrame::empty(),
        }
    }

    fn explorer(
        &self,
        ui: &mut Ui,
        project: &ProjectId,
        _: ExplorerMount<'_>,
        frame: &mut ExplorerFrame,
        _: &mut Vec<ShellIntent>,
    ) {
        let Some(slot) = frame.slot.as_mut() else {
            return;
        };
        let Some(locale) = self.strings.locale() else {
            return;
        };
        let Some(symbol_appearance) = slot.symbol_appearance.as_ref() else {
            return;
        };
        let Some(nav_icons) = slot.nav_icons.as_mut() else {
            return;
        };
        let _ = slot.sidebar.switch(
            ui,
            Id::new(("remote-sidebar", project, &slot.mount)),
            locale,
            symbol_appearance,
            nav_icons,
        );
        if slot.sidebar.view == View::Search {
            let Some(appearance) = slot.appearance.as_ref() else {
                return;
            };
            let Some(icons) = slot.icons.as_mut() else {
                return;
            };
            let panel = slot.search.get_or_insert_with(|| {
                search_panel::Panel::new(taide_native_ui::search_stream::Session {
                    owner: "remote".into(),
                    id: format!("search-panel-{}", slot.mount),
                })
            });
            let mut search_icons = SearchIcons {
                glyphs: icons,
                nav: slot.nav_icons.as_mut().expect("navigation icons"),
            };
            let inputs = search_panel::Inputs {
                request: slot.search_request.as_ref(),
                nonce: slot.search_nonce,
                settings: search_panel::Settings {
                    is_live: false,
                    debounce_ms: 0,
                },
                history: &[],
                streams: &frame.streams,
                appearance,
                locale,
            };
            if let Ok(output) = panel.show(
                ui,
                Id::new(("remote-search", project, &slot.mount)),
                inputs,
                &mut search_icons,
            ) {
                if let Some(run) = output.run {
                    frame.push(Request::SearchRun {
                        project: project.clone(),
                        run,
                    });
                }
                if let Some(open) = output.open {
                    let title = open
                        .path
                        .rsplit('/')
                        .next()
                        .unwrap_or(open.path.as_str())
                        .to_owned();
                    frame.push(Request::SearchOpen {
                        project: project.clone(),
                        path: open.path,
                        title,
                    });
                }
                if let Some(replace) = output.replace {
                    frame.push(Request::SearchReplace {
                        project: project.clone(),
                        replace,
                    });
                }
                if let Some(query) = output.open_editor {
                    frame.push(Request::SearchEditor {
                        project: project.clone(),
                        query,
                    });
                }
            }
            return;
        }
        if slot.sidebar.view != View::Files {
            return;
        }
        let Some(page) = slot.page.as_ref() else {
            return;
        };
        let Some(appearance) = slot.appearance.as_ref() else {
            return;
        };
        let Some(icons) = slot.icons.as_mut() else {
            return;
        };
        let output = slot.explorer.show_with_icons(
            ui,
            project,
            &slot.mount,
            page,
            locale,
            taide_native_ui::explorer::RowIcons {
                glyphs: icons,
                appearance,
                decorations: None,
            },
        );
        let mount = slot.mount.clone();
        for action in output.actions {
            match action {
                taide_native_ui::explorer::Action::Toggle(path) => {
                    frame.push(Request::Toggle {
                        key: MountKey::new(project, ExplorerMount::Slot(&mount)),
                        path,
                    });
                }
                taide_native_ui::explorer::Action::Refresh => {
                    if let Some(root) = self
                        .snapshot
                        .projects
                        .iter()
                        .find(|candidate| &candidate.id == project)
                        .map(|candidate| candidate.root.clone())
                    {
                        frame.push(Request::Refresh {
                            key: MountKey::new(project, ExplorerMount::Slot(&mount)),
                            dir: root,
                        });
                    }
                }
                taide_native_ui::explorer::Action::Collapse => {
                    frame.push(Request::Collapse {
                        key: MountKey::new(project, ExplorerMount::Slot(&mount)),
                    });
                }
                taide_native_ui::explorer::Action::Create(request) => {
                    frame.push(Request::Create {
                        key: MountKey::new(project, ExplorerMount::Slot(&mount)),
                        request,
                    });
                }
                taide_native_ui::explorer::Action::Rename(request) => {
                    frame.push(Request::Rename {
                        key: MountKey::new(project, ExplorerMount::Slot(&mount)),
                        request,
                    });
                }
                taide_native_ui::explorer::Action::Paste(request) => {
                    frame.push(Request::Paste {
                        key: MountKey::new(project, ExplorerMount::Slot(&mount)),
                        request,
                    });
                }
                taide_native_ui::explorer::Action::RequestDelete(row) => {
                    frame.push(Request::Delete {
                        key: MountKey::new(project, ExplorerMount::Slot(&mount)),
                        request: taide_native_ui::delete_dialog::Request {
                            project: project.clone(),
                            path: row.path,
                            name: row.name,
                        },
                    });
                }
                taide_native_ui::explorer::Action::Open { path, preview } => {
                    let title = path.rsplit('/').next().unwrap_or(path.as_str()).to_owned();
                    frame.push(Request::Open {
                        project: project.clone(),
                        path,
                        title,
                        preview,
                    });
                }
                _ => {}
            }
        }
    }

    fn finish_explorer(
        &mut self,
        _: &Context,
        _: &ProjectId,
        _: ExplorerMount<'_>,
        frame: ExplorerFrame,
    ) {
        let requests = match self.actions.explorer_ui() {
            Some(ui) => ui.finish(frame),
            None => Vec::new(),
        };
        for request in requests {
            match request {
                Request::Delete { request, .. } => {
                    if let Some(ui) = self.actions.explorer_ui() {
                        ui.request_delete(request);
                    }
                }
                Request::SearchRun { project, run } => self.run_search(project, run),
                Request::Open {
                    project,
                    path,
                    title,
                    preview,
                } => self
                    .actions
                    .open_explorer_file(project, path, title, preview),
                request => {
                    let call = request.call();
                    match self.actions.invoke(call.command, call.args) {
                        Ok(seq) => {
                            if let Some(ui) = self.actions.explorer_ui() {
                                ui.sent(seq, request);
                            }
                        }
                        Err(error) => {
                            if let Some(ui) = self.actions.explorer_ui() {
                                ui.failed(&request);
                            }
                            if let Some(rejected) = unsent(call.command, &error) {
                                self.actions.report_rejection(rejected);
                            }
                        }
                    }
                }
            }
        }
    }

    fn discard_explorer(&mut self, _: &ProjectId, _: ExplorerMount<'_>, frame: ExplorerFrame) {
        let Some(session) = self.actions.explorer_ui().and_then(|ui| ui.discard(frame)) else {
            return;
        };
        let call = Request::SearchCancel { session }.call();
        if let Err(error) = self.actions.invoke(call.command, call.args)
            && let Some(rejected) = unsent(call.command, &error)
        {
            self.actions.report_rejection(rejected);
        }
    }
}

impl RemoteSurfaces<'_> {
    fn run_search(&mut self, project: ProjectId, run: search_panel::Run) {
        let Some(subscription) = self.actions.open_channel() else {
            if let Some(ui) = self.actions.explorer_ui() {
                ui.search_failed(
                    &run.session,
                    run.generation,
                    AppError::Internal(SEARCH_CHANNEL_EXHAUSTED.into()),
                );
            }
            return;
        };
        let call = crate::shell::Call {
            command: "search_run",
            args: json!({
                "projectId": project,
                "owner": run.session.owner,
                "sessionId": run.session.id,
                "query": run.query,
                "onMatch": subscription.argument(),
            }),
        };
        match self.actions.invoke(call.command, call.args) {
            Ok(seq) => {
                if let Some(ui) = self.actions.explorer_ui() {
                    ui.search_sent(seq, subscription.id(), run.session, run.generation);
                }
            }
            Err(error) => {
                self.actions.close_channel(subscription.id());
                if let Some(ui) = self.actions.explorer_ui() {
                    ui.search_failed(
                        &run.session,
                        run.generation,
                        AppError::Internal(format!("{}: {error:?}", call.command)),
                    );
                }
            }
        }
    }
}

impl GitSurfaces for RemoteSurfaces<'_> {
    fn branch(&self, project: &ProjectId) -> Option<String> {
        self.state.git.branch(project).map(str::to_owned)
    }
}

impl TerminalAgentSurfaces for RemoteSurfaces<'_> {
    fn project_agents(&self, project: &ProjectId) -> Vec<DetectedAgent> {
        self.actions.project_agents(project)
    }
}

impl PreviewSurfaces for RemoteSurfaces<'_> {
    fn can_reopen_with(&self, path: &str) -> bool {
        self.actions.preview_can_reopen_with(path)
    }
}
