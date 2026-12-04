use egui::{Color32, Context, Rect, Ui};
use serde_json::{Value, json};
use taide_model::agent::DetectedAgent;
use taide_model::error::AppError;
use taide_model::ids::{PaneId, ProjectId};
use taide_model::layout::Tab;
use taide_model::locale::ResolvedLocale;
use taide_native_ui::commands::{ShellIntent, ShellMutation};
use taide_native_ui::presentation;
use taide_native_ui::project_rail::{agent_status_label_key, top_priority_agent};
use taide_native_ui::shell::{ExplorerMount, ShellSurfaces};
use taide_native_ui::snapshot::ShellSnapshot;
use taide_native_ui::surfaces::editor::{EditorArea, EditorSurfaces};
use taide_native_ui::surfaces::explorer_search::ExplorerSearchSurfaces;
use taide_native_ui::surfaces::git::GitSurfaces;
use taide_native_ui::surfaces::preview::PreviewSurfaces;
use taide_native_ui::surfaces::terminal_agent::TerminalAgentSurfaces;

use crate::InvokeError;
use crate::shell::mutation_call;

pub struct Strings {
    locale: Option<ResolvedLocale>,
}

impl Strings {
    pub fn new(locale: Option<ResolvedLocale>) -> Self {
        Self { locale }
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

pub trait RemoteActions {
    fn invoke(&mut self, command: &str, args: Value) -> Result<u32, InvokeError>;
    fn notify_error(&mut self, error: AppError);
    fn toast_info(&mut self, message: String);
    fn open_keybindings(&mut self, context: &Context) -> bool;
    fn show_tab(&mut self, ui: &mut Ui, project: &ProjectId, pane: &PaneId, tab: &Tab) -> bool;
    fn project_agents(&self, _: &ProjectId) -> Vec<DetectedAgent> {
        Vec::new()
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
    pub state: RemoteState,
}

impl<'a> RemoteSurfaces<'a> {
    pub fn new(
        actions: &'a mut dyn RemoteActions,
        snapshot: &'a ShellSnapshot,
        locale: Option<ResolvedLocale>,
    ) -> Self {
        Self {
            actions,
            snapshot,
            strings: Strings::new(locale),
            state: RemoteState::default(),
        }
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
                    self.send("project_open", json!({"path": root}));
                }
            }
            ShellIntent::OpenFile { project, pane } => {
                self.state.shell.open_file_dialog();
                let _ = (project, pane);
            }
            ShellIntent::OpenWelcome { project, pane } => {
                self.state.shell.open_welcome(&project, &pane);
            }
            ShellIntent::CopyText(text) => self.state.shell.copy_text(&text),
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
                self.send("project_close", json!({"projectId": project}));
            }
            ShellIntent::OpenProjectInSlot {
                project,
                slot,
                edge,
            } => {
                self.send(
                    "project_open_in_slot",
                    json!({"request": {
                        "path": null,
                        "projectId": project,
                        "targetSlot": slot,
                        "edge": edge,
                    }}),
                );
            }
            ShellIntent::SetProjectGroupMembers { group, members } => {
                self.send(
                    "project_group_set_members",
                    json!({"groupId": group, "members": members}),
                );
            }
            ShellIntent::ReorderProjects(projects) => {
                self.send("project_reorder", json!({"ids": projects}));
            }
            ShellIntent::ReorderProjectGroups(groups) => {
                self.send("project_group_reorder", json!({"ids": groups}));
            }
            ShellIntent::NewProjectGroup(project) => {
                self.state.shell.new_project_group(&project);
            }
            ShellIntent::OpenProjectGroup(group) => {
                self.send("project_group_open", json!({"groupId": group}));
            }
            ShellIntent::EditProjectGroup(group) => {
                self.state.shell.edit_project_group(&group);
            }
            ShellIntent::DeleteProjectGroup(group) => {
                self.state.shell.delete_project_group(&group);
            }
            ShellIntent::EditProjectDisplay(project) => {
                self.state.shell.edit_project_display(&project);
            }
            ShellIntent::SetProjectDisplay { project, patch } => {
                self.send(
                    "project_set_display",
                    json!({"projectId": project, "patch": patch}),
                );
            }
            ShellIntent::ShowOpenProjectNotice => {
                self.actions
                    .toast_info(self.strings.text("app.openProjectFirst"));
            }
            ShellIntent::RequestCloseTab(tab) => self.state.shell.request_close_tab(&tab),
            ShellIntent::RequestCloseTabs(tabs) => self.state.shell.request_close_tabs(&tabs),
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

    type StatusOutput = ();

    fn can_manage_agent_hooks(&self) -> bool {
        true
    }

    fn status_bar(&self, ui: &mut Ui, project: Option<&ProjectId>, _: &mut Self::StatusOutput) {
        let Some(project) = project else {
            return;
        };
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

    fn apply_status_bar(&mut self, _: Self::StatusOutput) {}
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

impl ExplorerSearchSurfaces for RemoteSurfaces<'_> {
    type Explorer = ();

    fn begin_explorer(&mut self, _: &ProjectId, _: ExplorerMount<'_>) {}

    fn explorer(
        &self,
        _: &mut Ui,
        _: &ProjectId,
        _: ExplorerMount<'_>,
        _: &mut Self::Explorer,
        _: &mut Vec<ShellIntent>,
    ) {
    }

    fn finish_explorer(
        &mut self,
        _: &Context,
        _: &ProjectId,
        _: ExplorerMount<'_>,
        _: Self::Explorer,
    ) {
    }

    fn discard_explorer(&mut self, _: &ProjectId, _: ExplorerMount<'_>, _: Self::Explorer) {}
}

impl GitSurfaces for RemoteSurfaces<'_> {
    fn branch(&self, _: &ProjectId) -> Option<&str> {
        None
    }
}

impl TerminalAgentSurfaces for RemoteSurfaces<'_> {
    fn project_agents(&self, project: &ProjectId) -> Vec<DetectedAgent> {
        self.actions.project_agents(project)
    }
}

impl PreviewSurfaces for RemoteSurfaces<'_> {}
