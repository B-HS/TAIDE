use std::collections::BTreeMap;

use egui::Context;
use serde_json::{Value, json};
use taide_model::error::AppError;
use taide_model::ids::{PaneId, ProjectGroupId, ProjectId, ShellSlotId, TabId};
use taide_model::layout::{OpenTabInSplitRequest, PaneNode, Tab, TabKind};
use taide_model::locale::ResolvedLocale;
use taide_model::project::{ProjectDisplayPatch, ShellSlotEdge};
use taide_model::system::{SystemUsage, SystemUsageProcess};
use taide_native_ui::close_dialog::CloseChoice;
use taide_native_ui::icons::glyphs::{self, Glyph, Icons};
use taide_native_ui::open_path_dialog::OpenPathDialog;
use taide_native_ui::project_display_dialog::ProjectDisplayDialog;
use taide_native_ui::project_group_dialog::{
    GroupEdit, ProjectGroupDeleteDialog, ProjectGroupDialog, Submission, Target,
};
use taide_native_ui::project_rail::RailIcon;
use taide_native_ui::shell::{ShellColors, WelcomeShortcutRow};
use taide_native_ui::snapshot::ShellSnapshot;
use taide_native_ui::system_usage_view::{Appearance, Icon, show_detail};
use taide_native_ui::tab_close_batch::{Batch, Prepared, Task};
use taide_native_ui::tooltips::Provider;
use taide_native_ui::welcome::Shortcuts;

use crate::ResponsePayload;
use crate::remote_surfaces::{RemoteActions, Strings};
use crate::shell::Call;

const USAGE_POLL_SECONDS: f64 = 3.0;

#[derive(Clone, Debug)]
pub enum Command {
    AppInfo,
    Project(ProjectId),
    ActiveProject,
    OpenProject(String),
    CloseProject(ProjectId),
    ReorderProjects(Vec<ProjectId>),
    SetProjectDisplay {
        project: ProjectId,
        patch: ProjectDisplayPatch,
    },
    CreateGroup {
        name: String,
        color: Option<String>,
        members: Vec<ProjectId>,
    },
    RenameGroup {
        group: ProjectGroupId,
        name: String,
    },
    SetGroupColor {
        group: ProjectGroupId,
        color: Option<String>,
    },
    SetGroupMembers {
        group: ProjectGroupId,
        members: Vec<ProjectId>,
    },
    DeleteGroup(ProjectGroupId),
    ReorderGroups(Vec<ProjectGroupId>),
    OpenGroup(ProjectGroupId),
    OpenProjectInSlot {
        project: ProjectId,
        slot: ShellSlotId,
        edge: ShellSlotEdge,
    },
    CloseTab(TabId),
    OpenTabInSplit(OpenTabInSplitRequest),
    SystemUsage,
    SystemUsageBreakdown,
}

impl Command {
    pub fn call(&self) -> (&'static str, Value) {
        match self {
            Self::AppInfo => ("app_get_info", Value::Null),
            Self::Project(project) => ("project_get", json!({"projectId": project})),
            Self::ActiveProject => ("project_get_active", Value::Null),
            Self::OpenProject(path) => ("project_open", json!({"path": path})),
            Self::CloseProject(project) => ("project_close", json!({"projectId": project})),
            Self::ReorderProjects(ids) => ("project_reorder", json!({"ids": ids})),
            Self::SetProjectDisplay { project, patch } => (
                "project_set_display",
                json!({"projectId": project, "patch": patch}),
            ),
            Self::CreateGroup {
                name,
                color,
                members,
            } => (
                "project_group_create",
                json!({"name": name, "color": color, "members": members}),
            ),
            Self::RenameGroup { group, name } => (
                "project_group_rename",
                json!({"groupId": group, "name": name}),
            ),
            Self::SetGroupColor { group, color } => (
                "project_group_set_color",
                json!({"groupId": group, "color": color}),
            ),
            Self::SetGroupMembers { group, members } => (
                "project_group_set_members",
                json!({"groupId": group, "members": members}),
            ),
            Self::DeleteGroup(group) => ("project_group_delete", json!({"groupId": group})),
            Self::ReorderGroups(ids) => ("project_group_reorder", json!({"ids": ids})),
            Self::OpenGroup(group) => ("project_group_open", json!({"groupId": group})),
            Self::OpenProjectInSlot {
                project,
                slot,
                edge,
            } => (
                "project_open_in_slot",
                json!({"request": {
                    "path": null,
                    "projectId": project,
                    "targetSlot": slot,
                    "edge": edge,
                }}),
            ),
            Self::CloseTab(tab) => ("layout_close_tab", json!({"tabId": tab})),
            Self::OpenTabInSplit(request) => {
                ("layout_open_tab_in_split", json!({"request": request}))
            }
            Self::SystemUsage => ("system_usage_get", Value::Null),
            Self::SystemUsageBreakdown => ("system_usage_breakdown", Value::Null),
        }
    }
}

pub fn send(actions: &mut dyn RemoteActions, command: Command) -> bool {
    let (name, args) = command.call();
    match actions.invoke(name, args) {
        Ok(_) => true,
        Err(error) => {
            actions.notify_error(AppError::Internal(format!("{name}: {error:?}")));
            false
        }
    }
}

/// The status bar's system usage reads (`systemUsageQueryOptions`,
/// `systemUsageBreakdownQueryOptions`): the latest accepted summary and breakdown, kept when a
/// read fails (`retry: 0`, no toast).
#[derive(Default)]
pub struct SystemUsageQueries {
    pending: BTreeMap<u32, bool>,
    usage: Option<SystemUsage>,
    processes: Vec<SystemUsageProcess>,
}

impl SystemUsageQueries {
    pub fn call(breakdown: bool) -> Call {
        let command = if breakdown {
            Command::SystemUsageBreakdown
        } else {
            Command::SystemUsage
        };
        let (command, args) = command.call();
        Call { command, args }
    }

    pub fn sent(&mut self, seq: u32, breakdown: bool) {
        self.pending.insert(seq, breakdown);
    }

    /// Settles one response and returns whether it answered a system usage read.
    pub fn response(&mut self, seq: u32, result: &Result<ResponsePayload, Value>) -> bool {
        let Some(is_breakdown) = self.pending.remove(&seq) else {
            return false;
        };
        let Ok(ResponsePayload::Json(value)) = result else {
            return true;
        };
        if is_breakdown {
            if let Ok(processes) = serde_json::from_value(value.clone()) {
                self.processes = processes;
            }
        } else if let Ok(usage) = serde_json::from_value(value.clone()) {
            self.usage = Some(usage);
        }
        true
    }

    /// Forgets reads the closed connection rejected; their responses never arrive.
    pub fn disconnected(&mut self) {
        self.pending.clear();
    }

    pub fn usage(&self) -> Option<&SystemUsage> {
        self.usage.as_ref()
    }

    pub fn processes(&self) -> &[SystemUsageProcess] {
        &self.processes
    }
}

#[derive(Default)]
pub struct State {
    pub project_group: ProjectGroupDialog,
    pub project_group_delete: ProjectGroupDeleteDialog,
    pub project_display: ProjectDisplayDialog,
    pub open_path: OpenPathDialog,
    close_batch: Option<Batch>,
    welcome_shortcuts: Vec<WelcomeShortcutRow>,
    shortcuts: Shortcuts,
    icons: Option<Icons>,
    usage_appearance: Option<Appearance>,
    usage_icon: Option<Icon>,
    usage_texture: Option<egui::TextureId>,
    usage_tooltips: Provider,
    detail_open: bool,
    last_usage_poll: Option<f64>,
    usage_visible: bool,
}

impl State {
    pub fn open_file_dialog(&mut self) {}

    pub fn open_project_by_path(&mut self) {
        self.open_path.open();
    }

    pub fn open_welcome(
        &mut self,
        actions: &mut dyn RemoteActions,
        project: &ProjectId,
        pane: &PaneId,
    ) {
        let args = json!({
            "projectId": project,
            "kind": TabKind::Welcome,
            "title": "Welcome",
            "target": pane,
            "preview": false,
        });
        if let Err(error) = actions.invoke("layout_open_tab", args) {
            actions.notify_error(AppError::Internal(format!("layout_open_tab: {error:?}")));
        }
    }

    pub fn set_theme(&mut self, theme: Option<&taide_model::theme::ResolvedTheme>) {
        let Some(theme) = theme else {
            return;
        };
        if self.usage_appearance.is_none() {
            self.usage_appearance = Appearance::new(theme).ok();
        }
        if self.usage_icon.is_none() {
            self.usage_icon = Icon::new().ok();
        }
    }

    pub fn prepare_usage(
        &mut self,
        actions: &mut dyn RemoteActions,
        context: &Context,
        now: f64,
        visible: bool,
    ) {
        self.usage_visible = visible;
        if !visible {
            self.detail_open = false;
            return;
        }
        if self
            .last_usage_poll
            .is_none_or(|last| now - last >= USAGE_POLL_SECONDS)
        {
            self.last_usage_poll = Some(now);
            actions.request_system_usage(self.detail_open);
        }
        if let (Some(icon), Some(_)) = (self.usage_icon.as_mut(), actions.system_usage()) {
            self.usage_texture = icon.prepare(context).ok();
        }
    }

    pub fn open_usage_detail(&mut self, actions: &mut dyn RemoteActions) {
        if !self.usage_visible {
            return;
        }
        self.detail_open = true;
        actions.request_system_usage(true);
    }

    pub fn usage_visible(&self) -> bool {
        self.usage_visible
    }

    pub fn show_usage_detail(
        &mut self,
        actions: &dyn RemoteActions,
        strings: &Strings,
        context: &Context,
    ) {
        if !self.detail_open || !self.usage_visible {
            return;
        }
        let (Some(locale), Some(appearance)) = (strings.locale(), self.usage_appearance.as_ref())
        else {
            return;
        };
        if show_detail(
            context,
            locale,
            appearance,
            actions.system_usage_processes(),
        ) {
            self.detail_open = false;
        }
    }

    pub fn usage_appearance(&self) -> Option<&Appearance> {
        self.usage_appearance.as_ref()
    }

    pub fn usage_texture(&self) -> Option<egui::TextureId> {
        self.usage_texture
    }

    pub fn usage_tooltips(&self) -> &Provider {
        &self.usage_tooltips
    }

    pub fn prepare_shortcuts(&mut self, locale: Option<&ResolvedLocale>, is_mac: bool) {
        self.welcome_shortcuts = match locale {
            Some(locale) => self
                .shortcuts
                .rows(None, locale, is_mac)
                .map(|rows| rows.as_ref().clone())
                .unwrap_or_default(),
            None => Vec::new(),
        };
    }

    pub fn welcome_shortcuts(&self) -> &[WelcomeShortcutRow] {
        &self.welcome_shortcuts
    }

    pub fn request_close_tab(&mut self, snapshot: &ShellSnapshot, tab: &TabId) {
        let Some(tab) = snapshot
            .layouts
            .values()
            .find_map(|layout| find_tab(&layout.root, tab))
            .cloned()
        else {
            return;
        };
        self.close_batch = Batch::new(vec![tab]);
    }

    pub fn request_close_tabs(&mut self, snapshot: &ShellSnapshot, tabs: &[TabId]) {
        let tabs = tabs
            .iter()
            .filter_map(|id| {
                snapshot
                    .layouts
                    .values()
                    .find_map(|layout| find_tab(&layout.root, id))
                    .cloned()
            })
            .collect();
        self.close_batch = Batch::new(tabs);
    }

    pub fn copy_text(&mut self, actions: &mut dyn RemoteActions, strings: &Strings, text: &str) {
        if actions.copy_text(text).is_err() {
            actions.toast_error(strings.text("common.copyFailed"));
        }
    }

    pub fn app_info(&mut self, actions: &mut dyn RemoteActions) {
        send(actions, Command::AppInfo);
    }

    pub fn project(&mut self, actions: &mut dyn RemoteActions, project: ProjectId) {
        send(actions, Command::Project(project));
    }

    pub fn active_project(&mut self, actions: &mut dyn RemoteActions) {
        send(actions, Command::ActiveProject);
    }

    pub fn open_project(&mut self, actions: &mut dyn RemoteActions, path: String) {
        send(actions, Command::OpenProject(path));
    }

    pub fn close_project(&mut self, actions: &mut dyn RemoteActions, project: ProjectId) {
        send(actions, Command::CloseProject(project));
    }

    pub fn reorder_projects(&mut self, actions: &mut dyn RemoteActions, ids: Vec<ProjectId>) {
        send(actions, Command::ReorderProjects(ids));
    }

    pub fn set_project_display(
        &mut self,
        actions: &mut dyn RemoteActions,
        project: ProjectId,
        patch: ProjectDisplayPatch,
    ) {
        send(actions, Command::SetProjectDisplay { project, patch });
    }

    pub fn create_group(
        &mut self,
        actions: &mut dyn RemoteActions,
        name: String,
        color: Option<String>,
        members: Vec<ProjectId>,
    ) {
        send(
            actions,
            Command::CreateGroup {
                name,
                color,
                members,
            },
        );
    }

    pub fn rename_group(
        &mut self,
        actions: &mut dyn RemoteActions,
        group: ProjectGroupId,
        name: String,
    ) {
        send(actions, Command::RenameGroup { group, name });
    }

    pub fn set_group_color(
        &mut self,
        actions: &mut dyn RemoteActions,
        group: ProjectGroupId,
        color: Option<String>,
    ) {
        send(actions, Command::SetGroupColor { group, color });
    }

    pub fn set_group_members(
        &mut self,
        actions: &mut dyn RemoteActions,
        group: ProjectGroupId,
        members: Vec<ProjectId>,
    ) {
        send(actions, Command::SetGroupMembers { group, members });
    }

    pub fn delete_group(&mut self, actions: &mut dyn RemoteActions, group: ProjectGroupId) {
        send(actions, Command::DeleteGroup(group));
    }

    pub fn reorder_groups(&mut self, actions: &mut dyn RemoteActions, ids: Vec<ProjectGroupId>) {
        send(actions, Command::ReorderGroups(ids));
    }

    pub fn open_group(&mut self, actions: &mut dyn RemoteActions, group: ProjectGroupId) {
        send(actions, Command::OpenGroup(group));
    }

    pub fn open_project_in_slot(
        &mut self,
        actions: &mut dyn RemoteActions,
        project: ProjectId,
        slot: ShellSlotId,
        edge: ShellSlotEdge,
    ) {
        send(
            actions,
            Command::OpenProjectInSlot {
                project,
                slot,
                edge,
            },
        );
    }

    pub fn close_tab(&mut self, actions: &mut dyn RemoteActions, tab: TabId) {
        send(actions, Command::CloseTab(tab));
    }

    pub fn open_tab_in_split(
        &mut self,
        actions: &mut dyn RemoteActions,
        request: OpenTabInSplitRequest,
    ) {
        send(actions, Command::OpenTabInSplit(request));
    }

    pub fn system_usage(&mut self, actions: &mut dyn RemoteActions) {
        send(actions, Command::SystemUsage);
    }

    pub fn system_usage_breakdown(&mut self, actions: &mut dyn RemoteActions) {
        send(actions, Command::SystemUsageBreakdown);
    }

    pub fn new_project_group(&mut self, snapshot: &ShellSnapshot, project: &ProjectId) {
        if snapshot.project(project).is_some() {
            self.project_group.create(project.clone());
        }
    }

    pub fn edit_project_group(&mut self, snapshot: &ShellSnapshot, group: &ProjectGroupId) {
        if let Some(group) = snapshot.groups.iter().find(|item| &item.id == group) {
            self.project_group.edit(group);
        }
    }

    pub fn delete_project_group(&mut self, snapshot: &ShellSnapshot, group: &ProjectGroupId) {
        if let Some(group) = snapshot.groups.iter().find(|item| &item.id == group) {
            self.project_group_delete.open(group);
        }
    }

    pub fn edit_project_display(&mut self, snapshot: &ShellSnapshot, project: &ProjectId) {
        if let Some(project) = snapshot.project(project) {
            self.project_display.open(project);
        }
    }

    pub fn submit_group(
        &mut self,
        actions: &mut dyn RemoteActions,
        snapshot: &ShellSnapshot,
        submission: Submission,
    ) {
        let color = submission.color.map(str::to_owned);
        match submission.target {
            Target::Create(project) => {
                let is_success = send(
                    actions,
                    Command::CreateGroup {
                        name: submission.name,
                        color,
                        members: vec![project],
                    },
                );
                self.project_group.finish(is_success);
            }
            Target::Edit(group) => {
                let Some(stored) = snapshot.groups.iter().find(|item| item.id == group) else {
                    self.project_group.finish(true);
                    return;
                };
                let edit = GroupEdit::new(stored, &submission.name, submission.color);
                if edit.is_empty() {
                    self.project_group.finish(true);
                    return;
                }
                let is_renamed = edit.name.is_none_or(|name| {
                    send(
                        actions,
                        Command::RenameGroup {
                            group: group.clone(),
                            name,
                        },
                    )
                });
                let is_success = is_renamed
                    && edit
                        .color
                        .is_none_or(|color| send(actions, Command::SetGroupColor { group, color }));
                self.project_group.finish(is_success);
            }
        }
    }

    pub fn submit_delete_group(&mut self, actions: &mut dyn RemoteActions, group: ProjectGroupId) {
        send(actions, Command::DeleteGroup(group));
    }

    pub fn submit_project_display(
        &mut self,
        actions: &mut dyn RemoteActions,
        project: ProjectId,
        patch: ProjectDisplayPatch,
    ) {
        let is_success = send(actions, Command::SetProjectDisplay { project, patch });
        self.project_display.finish(is_success);
    }

    pub fn show_dialogs(
        &mut self,
        actions: &mut dyn RemoteActions,
        strings: &Strings,
        snapshot: &ShellSnapshot,
        context: &Context,
        colors: &ShellColors,
    ) {
        self.close_missing_dialogs(snapshot);
        if let Some(locale) = strings.locale()
            && let Some(path) = self.open_path.show(context, locale)
        {
            self.open_project(actions, path);
        }
        let saved = {
            let icons = &mut self.icons;
            self.project_display.show(
                context,
                colors,
                &|key| strings.text(key),
                &mut |ui, rect, icon, color| {
                    if icons.is_none() {
                        *icons = Icons::new().ok();
                    }
                    let Some(icons) = icons.as_mut() else {
                        return;
                    };
                    let glyph = match icon {
                        RailIcon::Project(name) => glyphs::project(name),
                        RailIcon::RootMissing => Glyph::TriangleAlert,
                    };
                    let _ = icons.paint(ui, rect, glyph, color, 0.0);
                },
            )
        };
        if let Some((project, patch)) = saved {
            self.submit_project_display(actions, project, patch);
        }
        let submission = self
            .project_group
            .show(context, colors, &|key| strings.text(key));
        if let Some(submission) = submission {
            self.submit_group(actions, snapshot, submission);
        }
        let deleted = self.project_group_delete.show(context, &|key, arguments| {
            strings.text_with_args(key, arguments)
        });
        if let Some(group) = deleted {
            self.submit_delete_group(actions, group);
        }
        self.show_close_batch(actions, strings, context);
        self.show_usage_detail(actions, strings, context);
    }

    fn show_close_batch(
        &mut self,
        actions: &mut dyn RemoteActions,
        strings: &Strings,
        context: &Context,
    ) {
        let mut closed = Vec::new();
        let mut is_done = false;
        if let Some(batch) = self.close_batch.as_mut() {
            if !batch.titles().is_empty() {
                let Some(locale) = strings.locale() else {
                    return;
                };
                let Some(choice) = taide_native_ui::close_dialog::show_titles(
                    context,
                    locale,
                    batch.titles(),
                    false,
                ) else {
                    return;
                };
                if matches!(choice, CloseChoice::Cancel) {
                    self.close_batch = None;
                    return;
                }
                if matches!(choice, CloseChoice::Save) {
                    actions.notify_error(AppError::localized(
                        taide_model::error::AppErrorKind::Internal,
                        "common.operationFailed",
                        "Save before close is not available in the remote client",
                    ));
                    self.close_batch = None;
                    return;
                }
                batch.choose(choice);
            }
            loop {
                match batch.next_task() {
                    Some(Task::Prepare(tab, choice)) => batch.prepared(Prepared {
                        tab,
                        discard: matches!(choice, CloseChoice::Discard),
                        approved: None,
                    }),
                    Some(Task::Close(prepared)) => closed.push(prepared.tab.id),
                    Some(Task::Confirm(_)) => break,
                    None => {
                        is_done = true;
                        break;
                    }
                }
            }
        }
        for tab in closed {
            self.close_tab(actions, tab);
        }
        if is_done {
            self.close_batch = None;
        }
    }

    fn close_missing_dialogs(&mut self, snapshot: &ShellSnapshot) {
        if let Some(Target::Edit(group)) = self.project_group.target()
            && !snapshot.groups.iter().any(|item| &item.id == group)
        {
            self.project_group.close();
        }
        if let Some(group) = self.project_group_delete.group()
            && !snapshot.groups.iter().any(|item| &item.id == group)
        {
            self.project_group_delete.close();
        }
        if let Some(project) = self.project_display.project()
            && snapshot.project(project).is_none()
        {
            self.project_display.close();
        }
    }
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

fn find_tab<'a>(node: &'a PaneNode, id: &TabId) -> Option<&'a Tab> {
    match node {
        PaneNode::Leaf { tabs, .. } => tabs.iter().find(|tab| &tab.id == id),
        PaneNode::Split { children, .. } => children.iter().find_map(|child| find_tab(child, id)),
    }
}

#[cfg(test)]
mod shell_tests {
    use std::collections::HashMap;

    use egui::{Context, Ui};
    use serde_json::{Value, json};
    use taide_model::error::AppError;
    use taide_model::ids::{PaneId, ProjectGroupId, ShellSlotId, TabId};
    use taide_model::layout::{
        DropEdge, LAYOUT_SCHEMA_VERSION, OpenTabInSplitRequest, PaneNode, ProjectLayout, Tab,
        TabKind,
    };
    use taide_model::project::{
        ProjectDisplay, ProjectDisplayPatch, ProjectGroup, ProjectRef, SessionShellState,
        ShellSlotEdge, ShellSlotTree, WindowChrome,
    };
    use taide_native_ui::project_group_dialog::{Submission, Target};
    use taide_native_ui::snapshot::ShellSnapshot;

    use super::*;

    const PROJECT: &str = "prj-shell";
    const GROUP: &str = "grp-shell";
    const PANE: &str = "pane-shell";
    const SLOT: &str = "slot-shell";
    const TAB: &str = "tab-shell";

    #[derive(Default)]
    struct Recorder {
        calls: Vec<(String, Value)>,
        errors: usize,
        is_closed: bool,
    }

    impl RemoteActions for Recorder {
        fn invoke(&mut self, command: &str, args: Value) -> Result<u32, crate::InvokeError> {
            if self.is_closed {
                return Err(crate::InvokeError::Closed);
            }
            self.calls.push((command.into(), args));
            Ok(self.calls.len().try_into().unwrap())
        }

        fn notify_error(&mut self, _: AppError) {
            self.errors += 1;
        }

        fn toast_info(&mut self, _: String) {}

        fn open_keybindings(&mut self, _: &Context) -> bool {
            false
        }

        fn show_tab(&mut self, _: &mut Ui, _: &ProjectId, _: &PaneId, _: &Tab) -> bool {
            false
        }
    }

    fn project() -> ProjectId {
        ProjectId(PROJECT.into())
    }

    fn group() -> ProjectGroupId {
        ProjectGroupId(GROUP.into())
    }

    fn snapshot() -> ShellSnapshot {
        let project = project();
        let pane = PaneId(PANE.into());
        let slot = ShellSlotId(SLOT.into());
        ShellSnapshot {
            projects: vec![ProjectRef {
                id: project.clone(),
                root: "/synthetic".into(),
                name: "Synthetic".into(),
                display: ProjectDisplay::default(),
                root_missing: false,
            }],
            groups: vec![ProjectGroup {
                id: group(),
                name: "Old".into(),
                color: Some("lane1".into()),
                members: vec![project.clone()],
                collapsed: false,
            }],
            shell: SessionShellState {
                tree: Some(ShellSlotTree::Leaf {
                    slot_id: slot.clone(),
                    project_id: project.clone(),
                }),
                focused: Some(slot),
                window_chrome: WindowChrome::default(),
            },
            layouts: HashMap::from([(
                project,
                ProjectLayout {
                    version: LAYOUT_SCHEMA_VERSION,
                    root: PaneNode::Leaf {
                        id: pane.clone(),
                        tabs: Vec::new(),
                        active: None,
                    },
                    focused_pane: pane,
                    revision: 1,
                    closed_tabs: Vec::new(),
                    auxiliary_windows: Vec::new(),
                    shell_view: Default::default(),
                },
            )]),
            hide_status_in_zen: false,
            resizer_thickness: 4.0,
            welcome_on_empty_editor: false,
        }
    }

    #[test]
    fn shell_명령_19개는_원본_명령_이름과_인자를_보존한다() {
        let project = project();
        let group = group();
        let slot = ShellSlotId(SLOT.into());
        let tab = TabId(TAB.into());
        let pane = PaneId(PANE.into());
        let patch = ProjectDisplayPatch {
            icon: None,
            label: Some("Label".into()),
            color: None,
        };
        let request = OpenTabInSplitRequest {
            project_id: project.clone(),
            target_pane: pane.clone(),
            edge: DropEdge::Right,
            kind: TabKind::Settings,
            title: "Settings".into(),
            preview: false,
        };
        let cases = vec![
            (Command::AppInfo, "app_get_info", json!(null)),
            (
                Command::Project(project.clone()),
                "project_get",
                json!({"projectId": PROJECT}),
            ),
            (Command::ActiveProject, "project_get_active", json!(null)),
            (
                Command::OpenProject("/synthetic".into()),
                "project_open",
                json!({"path": "/synthetic"}),
            ),
            (
                Command::CloseProject(project.clone()),
                "project_close",
                json!({"projectId": PROJECT}),
            ),
            (
                Command::ReorderProjects(vec![project.clone()]),
                "project_reorder",
                json!({"ids": [PROJECT]}),
            ),
            (
                Command::SetProjectDisplay {
                    project: project.clone(),
                    patch: patch.clone(),
                },
                "project_set_display",
                json!({"projectId": PROJECT, "patch": patch}),
            ),
            (
                Command::CreateGroup {
                    name: "New".into(),
                    color: Some("lane2".into()),
                    members: vec![project.clone()],
                },
                "project_group_create",
                json!({"name": "New", "color": "lane2", "members": [PROJECT]}),
            ),
            (
                Command::RenameGroup {
                    group: group.clone(),
                    name: "New".into(),
                },
                "project_group_rename",
                json!({"groupId": GROUP, "name": "New"}),
            ),
            (
                Command::SetGroupColor {
                    group: group.clone(),
                    color: Some("lane2".into()),
                },
                "project_group_set_color",
                json!({"groupId": GROUP, "color": "lane2"}),
            ),
            (
                Command::SetGroupMembers {
                    group: group.clone(),
                    members: vec![project.clone()],
                },
                "project_group_set_members",
                json!({"groupId": GROUP, "members": [PROJECT]}),
            ),
            (
                Command::DeleteGroup(group.clone()),
                "project_group_delete",
                json!({"groupId": GROUP}),
            ),
            (
                Command::ReorderGroups(vec![group.clone()]),
                "project_group_reorder",
                json!({"ids": [GROUP]}),
            ),
            (
                Command::OpenGroup(group.clone()),
                "project_group_open",
                json!({"groupId": GROUP}),
            ),
            (
                Command::OpenProjectInSlot {
                    project: project.clone(),
                    slot: slot.clone(),
                    edge: ShellSlotEdge::Right,
                },
                "project_open_in_slot",
                json!({"request": {
                    "path": null,
                    "projectId": PROJECT,
                    "targetSlot": SLOT,
                    "edge": "right",
                }}),
            ),
            (
                Command::CloseTab(tab.clone()),
                "layout_close_tab",
                json!({"tabId": TAB}),
            ),
            (
                Command::OpenTabInSplit(request.clone()),
                "layout_open_tab_in_split",
                json!({"request": request}),
            ),
            (Command::SystemUsage, "system_usage_get", json!(null)),
            (
                Command::SystemUsageBreakdown,
                "system_usage_breakdown",
                json!(null),
            ),
        ];
        assert_eq!(cases.len(), 19);
        for (command, name, args) in cases {
            let (actual, actual_args) = command.call();
            assert_eq!(actual, name);
            assert_eq!(actual_args, args);
        }
    }

    #[test]
    fn shell_state_메서드는_19개_명령을_보낸다() {
        let mut recorder = Recorder::default();
        let mut state = State::default();
        let project = project();
        let group = group();
        let slot = ShellSlotId(SLOT.into());
        let tab = TabId(TAB.into());
        let pane = PaneId(PANE.into());
        let patch = ProjectDisplayPatch::default();
        state.app_info(&mut recorder);
        state.project(&mut recorder, project.clone());
        state.active_project(&mut recorder);
        state.open_project(&mut recorder, "/synthetic".into());
        state.close_project(&mut recorder, project.clone());
        state.reorder_projects(&mut recorder, vec![project.clone()]);
        state.set_project_display(&mut recorder, project.clone(), patch);
        state.create_group(&mut recorder, "New".into(), None, vec![project.clone()]);
        state.rename_group(&mut recorder, group.clone(), "New".into());
        state.set_group_color(&mut recorder, group.clone(), None);
        state.set_group_members(&mut recorder, group.clone(), vec![project.clone()]);
        state.delete_group(&mut recorder, group.clone());
        state.reorder_groups(&mut recorder, vec![group.clone()]);
        state.open_group(&mut recorder, group);
        state.open_project_in_slot(&mut recorder, project, slot, ShellSlotEdge::Replace);
        state.close_tab(&mut recorder, tab);
        state.open_tab_in_split(
            &mut recorder,
            OpenTabInSplitRequest {
                project_id: ProjectId(PROJECT.into()),
                target_pane: pane,
                edge: DropEdge::Center,
                kind: TabKind::Welcome,
                title: "Welcome".into(),
                preview: false,
            },
        );
        state.system_usage(&mut recorder);
        state.system_usage_breakdown(&mut recorder);
        assert_eq!(
            recorder
                .calls
                .iter()
                .map(|(name, _)| name.as_str())
                .collect::<Vec<_>>(),
            vec![
                "app_get_info",
                "project_get",
                "project_get_active",
                "project_open",
                "project_close",
                "project_reorder",
                "project_set_display",
                "project_group_create",
                "project_group_rename",
                "project_group_set_color",
                "project_group_set_members",
                "project_group_delete",
                "project_group_reorder",
                "project_group_open",
                "project_open_in_slot",
                "layout_close_tab",
                "layout_open_tab_in_split",
                "system_usage_get",
                "system_usage_breakdown",
            ]
        );
    }

    #[test]
    fn 그룹과_표시_대화상자는_스냅샷_항목으로만_열린다() {
        let snapshot = snapshot();
        let mut state = State::default();
        state.new_project_group(&snapshot, &ProjectId("missing".into()));
        assert!(!state.project_group.is_open());
        state.new_project_group(&snapshot, &project());
        assert!(state.project_group.is_open());
        assert_eq!(
            state.project_group.target(),
            Some(&Target::Create(project()))
        );
        state.project_group.close();
        state.edit_project_group(&snapshot, &ProjectGroupId("missing".into()));
        assert!(!state.project_group.is_open());
        state.edit_project_group(&snapshot, &group());
        assert_eq!(state.project_group.target(), Some(&Target::Edit(group())));
        state.delete_project_group(&snapshot, &group());
        assert!(state.project_group_delete.is_open());
        assert_eq!(state.project_group_delete.group(), Some(&group()));
        state.edit_project_display(&snapshot, &ProjectId("missing".into()));
        assert!(!state.project_display.is_open());
        state.edit_project_display(&snapshot, &project());
        assert_eq!(state.project_display.project(), Some(&project()));
    }

    #[test]
    fn 그룹과_표시_제출은_바뀐_축만_원본_순서로_보낸다() {
        let snapshot = snapshot();
        let mut state = State::default();
        let mut recorder = Recorder::default();
        state.submit_group(
            &mut recorder,
            &snapshot,
            Submission {
                target: Target::Create(project()),
                name: "New".into(),
                color: Some("lane2"),
            },
        );
        assert_eq!(
            recorder.calls,
            vec![(
                "project_group_create".into(),
                json!({"name": "New", "color": "lane2", "members": [PROJECT]}),
            )]
        );
        recorder.calls.clear();
        state.submit_group(
            &mut recorder,
            &snapshot,
            Submission {
                target: Target::Edit(group()),
                name: "New".into(),
                color: Some("lane1"),
            },
        );
        assert_eq!(
            recorder.calls,
            vec![(
                "project_group_rename".into(),
                json!({"groupId": GROUP, "name": "New"}),
            )]
        );
        recorder.calls.clear();
        state.submit_group(
            &mut recorder,
            &snapshot,
            Submission {
                target: Target::Edit(group()),
                name: "Old".into(),
                color: Some("lane2"),
            },
        );
        assert_eq!(
            recorder.calls,
            vec![(
                "project_group_set_color".into(),
                json!({"groupId": GROUP, "color": "lane2"}),
            )]
        );
        recorder.calls.clear();
        state.submit_group(
            &mut recorder,
            &snapshot,
            Submission {
                target: Target::Edit(group()),
                name: "Old".into(),
                color: Some("lane1"),
            },
        );
        assert!(recorder.calls.is_empty());
        state.submit_delete_group(&mut recorder, group());
        assert_eq!(
            recorder.calls.pop(),
            Some(("project_group_delete".into(), json!({"groupId": GROUP})))
        );
        state.submit_project_display(
            &mut recorder,
            project(),
            ProjectDisplayPatch {
                icon: None,
                label: Some("Label".into()),
                color: None,
            },
        );
        assert_eq!(
            recorder.calls.pop(),
            Some((
                "project_set_display".into(),
                json!({"projectId": PROJECT, "patch": {"icon": null, "label": "Label", "color": null}}),
            ))
        );
    }

    #[test]
    fn shell_명령_전송_실패는_오류로_보고한다() {
        let snapshot = snapshot();
        let mut state = State::default();
        let mut recorder = Recorder {
            is_closed: true,
            ..Default::default()
        };
        state.submit_group(
            &mut recorder,
            &snapshot,
            Submission {
                target: Target::Create(project()),
                name: "New".into(),
                color: None,
            },
        );
        assert!(recorder.calls.is_empty());
        assert_eq!(recorder.errors, 1);
        state.submit_project_display(&mut recorder, project(), ProjectDisplayPatch::default());
        assert_eq!(recorder.errors, 2);
    }
}
