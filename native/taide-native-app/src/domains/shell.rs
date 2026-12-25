use std::collections::HashSet;
use std::sync::Arc;
use std::time::Instant;

use eframe::egui;
use taide_model::error::{AppError, AppResult};
use taide_model::ids::{PaneId, ProjectId, TabId};
use taide_model::layout::{TabKind, TabWindowTarget};
use taide_native_editor::document::DocumentId;
use taide_native_ui::commands::{ShellIntent, ShellMutation};
use taide_native_ui::shell::WindowScope;
use taide_runtime::{AppServices, layout_actions, project_actions, system_actions};

use crate::application::{APPLICATION_NAME, NativeApplication, WindowPass, paint_rail_icon};
use crate::host::{
    HostCommand, HostIntegrations, HostReply, HostWorker, flush_layouts, open_file_tab, stopped,
    write_clipboard,
};
use crate::presentation;

/// Original `WELCOME_TAB_TITLE`.
const WELCOME_TAB_TITLE: &str = "Welcome";

pub enum Command {
    OpenWelcome {
        project: ProjectId,
        pane: PaneId,
    },
    CopyText(String),
    RevealPath(String),
    OpenInBrowser(String),
    OpenPath(String),
    OpenProject(String),
    OpenProjectByPath(String),
    OpenDroppedPaths {
        focused: Option<ProjectId>,
        paths: Vec<String>,
    },
    OpenRecentProject(ProjectId),
    ClearRecentProjects,
    CloseProject(ProjectId),
    OpenProjectInSlot {
        project: ProjectId,
        slot: taide_model::ids::ShellSlotId,
        edge: taide_model::project::ShellSlotEdge,
    },
    MoveProjectToSlot {
        project: ProjectId,
        from: taide_model::ids::ShellSlotId,
        slot: taide_model::ids::ShellSlotId,
        edge: taide_model::project::ShellSlotEdge,
    },
    SetProjectGroupMembers {
        group: taide_model::ids::ProjectGroupId,
        members: Vec<ProjectId>,
    },
    ReorderProjects(Vec<ProjectId>),
    ReorderProjectGroups(Vec<taide_model::ids::ProjectGroupId>),
    ReturnAuxiliaryWindowTabs {
        project: ProjectId,
        slot: u32,
    },
    MoveTabToWindow {
        tab: TabId,
        target: TabWindowTarget,
        label: Option<String>,
    },
    CreateProjectGroup {
        name: String,
        color: Option<String>,
        members: Vec<ProjectId>,
    },
    EditProjectGroup {
        group: taide_model::ids::ProjectGroupId,
        name: Option<String>,
        color: Option<Option<String>>,
    },
    DeleteProjectGroup(taide_model::ids::ProjectGroupId),
    OpenProjectGroup(taide_model::ids::ProjectGroupId),
    SetProjectDisplay {
        project: ProjectId,
        patch: taide_model::project::ProjectDisplayPatch,
    },
    Notify(crate::native_notifications::Request),
    ResolveIdeSave {
        request: String,
        saved: bool,
    },
    PublishIdeDiagnostics {
        project: ProjectId,
        items: Vec<taide_model::ide::IdeDiagnostic>,
    },
    ProcessExternalOpens,
}

pub enum Reply {
    TabMovedToWindow {
        label: Option<String>,
        result: AppResult<Option<(ProjectId, u32)>>,
    },
    CopiedText {
        result: AppResult<()>,
    },
    SystemFinished {
        result: AppResult<()>,
    },
    ProjectOpenedByPath(AppResult<()>),
    DroppedPathsOpened(Vec<crate::file_drop::Notice>),
    ProjectDisplaySet(AppResult<()>),
    ProjectClosed(ProjectId),
    ProjectGroupSaved(AppResult<()>),
    ProjectGroupOpened(AppResult<taide_model::project::ProjectGroupOpenResult>),
    NotificationSent(AppResult<taide_model::notification::NotificationDelivery>),
    ExternalOpensProcessed(Vec<crate::external_open::Outcome>),
}

pub(crate) struct State {
    pub(crate) welcome: crate::welcome::State,
    pub(crate) app_menu: crate::app_menu::State,
    pub(crate) open_path_dialog: crate::open_path_dialog::OpenPathDialog,
    pub(crate) project_display_dialog:
        taide_native_ui::project_display_dialog::ProjectDisplayDialog,
    pub(crate) project_group_dialog: taide_native_ui::project_group_dialog::ProjectGroupDialog,
    pub(crate) project_group_delete:
        taide_native_ui::project_group_dialog::ProjectGroupDeleteDialog,
    pub(crate) system_usage: crate::system_usage::Sampler,
    pub(crate) system_usage_appearance: crate::system_usage_view::Appearance,
    pub(crate) system_usage_icon: crate::system_usage_view::Icon,
    pub(crate) zen_hint: crate::zen::Hint,
    pub(crate) zen_hint_colors: crate::zen::HintColors,
    pub(crate) file_drop_colors: crate::file_drop::Colors,
    pub(crate) auxiliary_windows: crate::auxiliary_windows::Windows,
    pub(crate) window_state: crate::window_state::Tracker,
    pub(crate) auxiliary_pass_root: Option<WindowScope>,
    pub(crate) overlay_viewport: egui::ViewportId,
    pub(crate) zen_fullscreen_state: crate::zen::Fullscreen,
    pub(crate) provider_events: Arc<crate::provider_events::Inbox>,
    pub(crate) notifications: crate::native_notifications::Tracker,
    pub(crate) ide_sync: crate::ide_sync::State,
    pub(crate) main_window_zoomed: Option<bool>,
    pub(crate) project_path_picker: crate::file_dialogs::ProjectPathPicker,
}

pub(crate) async fn dispatch(worker: &HostWorker<'_>, command: Command) -> Option<HostReply> {
    let services = worker.services;
    let clipboard = worker.clipboard;
    let integrations = worker.integrations;
    match command {
        Command::OpenWelcome { project, pane } => {
            match layout_actions::layout_open_tab(
                services.events.as_ref(),
                &services.state,
                project,
                TabKind::Welcome,
                WELCOME_TAB_TITLE.into(),
                Some(pane),
                false,
            )
            .await
            {
                Ok(_) => None,
                Err(error) => Some(HostReply::Failed(error)),
            }
        }
        Command::OpenPath(path) => {
            let task_services = services.clone();
            let result = services
                .tasks
                .run_blocking_result("native-preview-open-path", move || {
                    if task_services.state.is_shutting_down() {
                        return Err(stopped());
                    }
                    system_actions::system_open_path(
                        &task_services.state,
                        task_services.platform.0.as_ref(),
                        &path,
                    )
                })
                .await;
            Some(HostReply::Shell(Reply::SystemFinished { result }))
        }
        Command::CopyText(text) => {
            let result =
                write_clipboard(services, clipboard, "native-explorer-copy-path", text).await;
            Some(HostReply::Shell(Reply::CopiedText { result }))
        }
        Command::RevealPath(path) => {
            let task_services = services.clone();
            let result = services
                .tasks
                .run_blocking_result("native-explorer-reveal-path", move || {
                    if task_services.state.is_shutting_down() {
                        return Err(stopped());
                    }
                    system_actions::system_reveal_path(
                        &task_services.state,
                        task_services.platform.0.as_ref(),
                        &path,
                    )
                })
                .await;
            Some(HostReply::Shell(Reply::SystemFinished { result }))
        }
        Command::OpenInBrowser(path) => {
            let task_services = services.clone();
            let result = services
                .tasks
                .run_blocking_result("native-explorer-open-browser", move || {
                    if task_services.state.is_shutting_down() {
                        return Err(stopped());
                    }
                    system_actions::system_open_in_browser(
                        &task_services.state,
                        task_services.platform.0.as_ref(),
                        &path,
                    )
                })
                .await;
            Some(HostReply::Shell(Reply::SystemFinished { result }))
        }
        Command::OpenProject(path) => {
            let result = async {
                taide_runtime::project_actions::validate_open_root(std::path::Path::new(&path))?;
                integrations.flush_view_states(services).await?;
                crate::projects::NativeProjects::new(services.clone())
                    .open(path)
                    .await
            }
            .await;
            match result {
                Ok(_) => None,
                Err(error) => Some(HostReply::Failed(error)),
            }
        }
        Command::OpenProjectByPath(path) => {
            let result = async {
                taide_runtime::project_actions::validate_open_root(std::path::Path::new(&path))?;
                integrations.flush_view_states(services).await?;
                crate::projects::NativeProjects::new(services.clone())
                    .open(path)
                    .await
                    .map(|_| ())
            }
            .await;
            Some(HostReply::Shell(Reply::ProjectOpenedByPath(result)))
        }
        Command::OpenDroppedPaths { focused, paths } => {
            let notices = open_dropped_paths(services, integrations, focused, paths).await;
            (!notices.is_empty()).then_some(HostReply::Shell(Reply::DroppedPathsOpened(notices)))
        }
        Command::OpenRecentProject(project) => {
            let result = async {
                let Some(root) =
                    taide_runtime::project_actions::project_list_recent(&services.state)
                        .await?
                        .into_iter()
                        .find(|candidate| candidate.id == project)
                        .map(|candidate| candidate.root)
                else {
                    log::warn!("native recent menu project record is missing");
                    return Ok(());
                };
                taide_runtime::project_actions::validate_open_root(std::path::Path::new(&root))?;
                integrations.flush_view_states(services).await?;
                crate::projects::NativeProjects::new(services.clone())
                    .open(root)
                    .await
                    .map(|_| ())
            }
            .await;
            if let Err(error) = result {
                log::warn!("native recent menu open failed: {:?}", error.kind());
            }
            None
        }
        Command::ClearRecentProjects => {
            if let Err(error) = taide_runtime::project_actions::project_forget_recent(
                services.events.as_ref(),
                &services.state,
            )
            .await
            {
                log::warn!("native clear recent failed: {:?}", error.kind());
            }
            None
        }
        Command::CloseProject(project) => {
            let closed = project.clone();
            let result = async {
                project_actions::get_project(&services.state.projects.read(), &project)?;
                integrations.flush_view_states(services).await?;
                flush_layouts(services).await?;
                project_actions::project_close(
                    services.events.as_ref(),
                    &services.state,
                    &integrations.projects(services),
                    project,
                )
                .await
            }
            .await;
            Some(match result {
                Ok(()) => HostReply::Shell(Reply::ProjectClosed(closed)),
                Err(error) => HostReply::Failed(error),
            })
        }
        Command::OpenProjectInSlot {
            project,
            slot,
            edge,
        } => {
            let result = async {
                project_actions::get_project(&services.state.projects.read(), &project)?;
                project_actions::ensure_slot_placement_allowed(
                    &services.state.session.read(),
                    Some(&project),
                    &slot,
                    edge,
                )?;
                integrations.flush_view_states(services).await?;
                project_actions::project_open_in_slot(
                    services.events.as_ref(),
                    &services.state,
                    &integrations.projects(services),
                    taide_model::project::OpenProjectInSlotRequest {
                        path: None,
                        project_id: Some(project),
                        target_slot: slot,
                        edge,
                    },
                )
                .await
            }
            .await;
            result.err().map(HostReply::Failed)
        }
        Command::MoveProjectToSlot {
            project,
            from,
            slot,
            edge,
        } => {
            let result = async {
                project_actions::get_project(&services.state.projects.read(), &project)?;
                ensure_slot_move_allowed(&services.state.session.read(), &project, (&from, &slot))?;
                integrations.flush_view_states(services).await?;
                project_actions::shell_slot_close(services.events.as_ref(), &services.state, from)
                    .await?;
                project_actions::project_open_in_slot(
                    services.events.as_ref(),
                    &services.state,
                    &integrations.projects(services),
                    taide_model::project::OpenProjectInSlotRequest {
                        path: None,
                        project_id: Some(project),
                        target_slot: slot,
                        edge,
                    },
                )
                .await
            }
            .await;
            result.err().map(HostReply::Failed)
        }
        Command::SetProjectGroupMembers { group, members } => {
            project_actions::project_group_set_members(
                services.events.as_ref(),
                &services.state,
                group,
                members,
            )
            .await
            .err()
            .map(HostReply::Failed)
        }
        Command::ReorderProjects(ids) => {
            project_actions::project_reorder(services.events.as_ref(), &services.state, ids)
                .await
                .err()
                .map(HostReply::Failed)
        }
        Command::ReorderProjectGroups(ids) => {
            project_actions::project_group_reorder(services.events.as_ref(), &services.state, ids)
                .await
                .err()
                .map(HostReply::Failed)
        }
        Command::ReturnAuxiliaryWindowTabs { project, slot } => {
            layout_actions::return_auxiliary_window_tabs(
                services.events.as_ref(),
                &services.state,
                project,
                slot,
            )
            .await;
            None
        }
        Command::MoveTabToWindow { tab, target, label } => {
            let opened = std::sync::OnceLock::new();
            let result = layout_actions::layout_move_tab_to_window(
                services.events.as_ref(),
                &services.state,
                &services.windows,
                tab,
                target,
                |project, slot| {
                    let result = if !services.state.projects.read().contains_key(&project) {
                        Err(AppError::NotFound(format!("project not open: {project}")))
                    } else if let Some(label) = &label {
                        services
                            .windows
                            .register(label.clone(), project.clone(), slot);
                        opened.get_or_init(|| (project, slot));
                        Ok(label.clone())
                    } else {
                        Err(AppError::Internal(
                            "auxiliary window label was not reserved".into(),
                        ))
                    };
                    std::future::ready(result)
                },
                |closed| {
                    if opened.get().is_some() && label.as_deref() == Some(closed) {
                        services.windows.forget(closed);
                    }
                },
            )
            .await;
            Some(HostReply::Shell(Reply::TabMovedToWindow {
                label,
                result: result.map(|_| opened.into_inner()),
            }))
        }
        Command::CreateProjectGroup {
            name,
            color,
            members,
        } => Some(HostReply::Shell(Reply::ProjectGroupSaved(
            project_actions::project_group_create(
                services.events.as_ref(),
                &services.state,
                name,
                color,
                Some(members),
            )
            .await
            .map(|_| ()),
        ))),
        Command::EditProjectGroup { group, name, color } => {
            let result = async {
                if let Some(name) = name {
                    project_actions::project_group_rename(
                        services.events.as_ref(),
                        &services.state,
                        group.clone(),
                        name,
                    )
                    .await?;
                }
                if let Some(color) = color {
                    project_actions::project_group_set_color(
                        services.events.as_ref(),
                        &services.state,
                        group,
                        color,
                    )
                    .await?;
                }
                Ok(())
            }
            .await;
            Some(HostReply::Shell(Reply::ProjectGroupSaved(result)))
        }
        Command::DeleteProjectGroup(group) => {
            project_actions::project_group_delete(services.events.as_ref(), &services.state, group)
                .await
                .err()
                .map(HostReply::Failed)
        }
        Command::OpenProjectGroup(group) => {
            let result = async {
                project_actions::group_members(&services.state.session.read(), &group)?;
                integrations.flush_view_states(services).await?;
                let worker = services.clone();
                let projects = integrations.projects(services);
                services
                    .tasks
                    .run_nonabortable_result("native-project-group-open", async move {
                        project_actions::project_group_open(
                            worker.events.as_ref(),
                            &worker.state,
                            &projects,
                            group,
                        )
                        .await
                    })
                    .await
            }
            .await;
            Some(HostReply::Shell(Reply::ProjectGroupOpened(result)))
        }
        Command::SetProjectDisplay { project, patch } => {
            Some(HostReply::Shell(Reply::ProjectDisplaySet(
                project_actions::project_set_display(
                    services.events.as_ref(),
                    &services.state,
                    project,
                    patch,
                )
                .await,
            )))
        }
        Command::Notify(request) => {
            let task_services = services.clone();
            let result = services
                .tasks
                .run_blocking_result("native-notification", move || {
                    if task_services.state.is_shutting_down() {
                        return Err(stopped());
                    }
                    taide_runtime::notification_actions::notification_notify(
                        &task_services.state,
                        task_services.platform.0.as_ref(),
                        request.category,
                        &request.title,
                        &request.body,
                        || request.any_window_focused,
                    )
                })
                .await;
            Some(HostReply::Shell(Reply::NotificationSent(result)))
        }
        Command::ResolveIdeSave { request, saved } => {
            if let Err(error) =
                taide_runtime::ide_actions::ide_resolve_save(&services.ide, request, saved).await
            {
                log::warn!("native IDE save resolve failed: {:?}", error.kind());
            }
            None
        }
        Command::PublishIdeDiagnostics { project, items } => {
            if let Err(error) =
                taide_runtime::ide_actions::ide_publish_diagnostics(&services.ide, project, items)
                    .await
            {
                log::warn!("native IDE diagnostics push failed: {:?}", error.kind());
            }
            None
        }
        Command::ProcessExternalOpens => {
            let outcomes = crate::external_open::process(services, integrations).await;
            (!outcomes.is_empty())
                .then_some(HostReply::Shell(Reply::ExternalOpensProcessed(outcomes)))
        }
    }
}

fn ensure_slot_move_allowed(
    session: &taide_model::project::SessionState,
    project: &ProjectId,
    (from, slot): (
        &taide_model::ids::ShellSlotId,
        &taide_model::ids::ShellSlotId,
    ),
) -> AppResult<()> {
    let tree = session.shell_slots.as_ref();
    let shown = tree.and_then(|tree| taide_native_ui::snapshot::slot_project(tree, from));
    if from == slot || shown != Some(project) {
        return Err(AppError::InvalidArgument(format!(
            "shell slot {from} does not show project {project} apart from slot {slot}"
        )));
    }
    if !tree.is_some_and(|tree| project_actions::contains_slot(tree, slot)) {
        return Err(AppError::NotFound(format!("shell slot not found: {slot}")));
    }
    Ok(())
}

async fn open_dropped_paths(
    services: &Arc<AppServices>,
    integrations: &HostIntegrations,
    focused: Option<ProjectId>,
    paths: Vec<String>,
) -> Vec<crate::file_drop::Notice> {
    let mut target = focused;
    let mut notices = Vec::new();
    for path in paths {
        let opened = async {
            taide_runtime::project_actions::validate_open_root(std::path::Path::new(&path))?;
            integrations.flush_view_states(services).await?;
            crate::projects::NativeProjects::new(services.clone())
                .open(path.clone())
                .await
        }
        .await;
        if let Ok(project) = opened {
            target = Some(project.id);
            continue;
        }
        let Some(project) = target.clone() else {
            notices.push(crate::file_drop::Notice::OpenProjectFirst);
            continue;
        };
        let result = async {
            integrations.flush_view_states(services).await?;
            open_file_tab(services, project, None, path, true).await
        }
        .await;
        if let Err(error) = result {
            notices.push(crate::file_drop::Notice::Failed(error));
        }
    }
    notices
}

impl NativeApplication {
    pub(crate) fn apply_shell_reply(&mut self, context: &egui::Context, reply: Reply) {
        match reply {
            Reply::TabMovedToWindow { label, result } => {
                if let Some(label) = label {
                    match &result {
                        Ok(Some((project, slot))) => {
                            self.shell_state
                                .auxiliary_windows
                                .adopt(project.clone(), *slot, label)
                        }
                        _ => self.shell_state.auxiliary_windows.release(&label),
                    }
                }
                if let Err(error) = result {
                    self.report(&error);
                }
                context.request_repaint();
            }
            Reply::CopiedText { result } => crate::toast::copy_finished(
                &mut self.toasts,
                &self.locale,
                crate::toast::CopyOrigin::Explorer,
                &result,
                Instant::now(),
            ),
            Reply::SystemFinished { result } => {
                if let Err(error) = result {
                    self.report(&error);
                }
            }
            Reply::ProjectOpenedByPath(result) => {
                self.shell_state.open_path_dialog.finish(result.is_ok());
                if let Err(error) = result {
                    self.report(&error);
                }
                context.request_repaint();
            }
            Reply::DroppedPathsOpened(notices) => {
                for notice in notices {
                    match notice {
                        crate::file_drop::Notice::OpenProjectFirst => {
                            self.notify_open_project_first_on_main()
                        }
                        crate::file_drop::Notice::Failed(error) => self.report_on_main(&error),
                    }
                }
                context.request_repaint();
            }
            Reply::ProjectDisplaySet(result) => {
                self.shell_state
                    .project_display_dialog
                    .finish(result.is_ok());
                if let Err(error) = result {
                    self.report(&error);
                }
                context.request_repaint();
            }
            Reply::ProjectClosed(project) => {
                self.forget_closed_project(&project);
                context.request_repaint();
            }
            Reply::ProjectGroupSaved(result) => {
                self.shell_state.project_group_dialog.finish(result.is_ok());
                if let Err(error) = result {
                    self.report(&error);
                }
                context.request_repaint();
            }
            Reply::ProjectGroupOpened(result) => {
                match result {
                    Ok(result) => {
                        let (opened, skipped) = (
                            result.opened.len().to_string(),
                            result.skipped.len().to_string(),
                        );
                        self.toasts.main().success(
                            presentation::message(
                                &self.locale,
                                "projectGroup.openResult",
                                &[("opened", &opened), ("skipped", &skipped)],
                            ),
                            Instant::now(),
                        );
                    }
                    Err(error) => self.report_on_main(&error),
                }
                context.request_repaint();
            }
            Reply::NotificationSent(result) => match result {
                Ok(taide_model::notification::NotificationDelivery::Delivered)
                    if !self.shell_state.notifications.has_announced_delivery =>
                {
                    self.shell_state.notifications.has_announced_delivery = true;
                    self.toasts.main().info(
                        presentation::message(&self.locale, "notification.enableHint", &[]),
                        Instant::now(),
                    );
                    context.request_repaint();
                }
                Ok(_) => {}
                Err(error) => log::warn!("native notification failed: {:?}", error.kind()),
            },
            Reply::ExternalOpensProcessed(outcomes) => {
                use crate::external_open::Outcome;
                for outcome in outcomes {
                    match outcome {
                        Outcome::OpenProjectFirst => self.notify_open_project_first_on_main(),
                        Outcome::Failed(error) => self.report_on_main(&error),
                        Outcome::WaitRegistered => self.toasts.main().info(
                            presentation::message(&self.locale, "app.externalEditorTabHint", &[]),
                            Instant::now(),
                        ),
                        Outcome::ProjectOpened | Outcome::Opened => {}
                    }
                }
                context.request_repaint();
            }
        }
    }

    pub(crate) fn apply_shell_intent(
        &mut self,
        intent: ShellIntent,
        frame: &eframe::Frame,
        snapshot: &taide_native_ui::snapshot::ShellSnapshot,
    ) {
        match intent {
            ShellIntent::Shell(intent) => match intent {
                taide_native_ui::intents::shell::Intent::MoveProjectToSlot {
                    project,
                    from,
                    slot,
                    edge,
                } => {
                    self.submit(HostCommand::Shell(Command::MoveProjectToSlot {
                        project,
                        from,
                        slot,
                        edge,
                    }));
                }
            },
            ShellIntent::OpenWelcome { project, pane } => {
                self.submit(HostCommand::Shell(Command::OpenWelcome { project, pane }));
            }
            ShellIntent::CopyText(text) => {
                self.submit(HostCommand::Shell(Command::CopyText(text)));
            }
            ShellIntent::RevealPath(path) => {
                self.submit(HostCommand::Shell(Command::RevealPath(path)));
            }
            ShellIntent::MoveTabToWindow { tab, target } => {
                let label = matches!(target, TabWindowTarget::NewAuxiliary)
                    .then(|| self.shell_state.auxiliary_windows.reserve());
                if !self.submit(HostCommand::Shell(Command::MoveTabToWindow {
                    tab,
                    target,
                    label: label.clone(),
                })) && let Some(label) = label
                {
                    self.shell_state.auxiliary_windows.release(&label);
                }
            }
            ShellIntent::OpenPath(path) => {
                self.submit(HostCommand::Shell(Command::OpenPath(path)));
            }
            ShellIntent::CloseProject(project) => self.close_project(project),
            ShellIntent::OpenProjectInSlot {
                project,
                slot,
                edge,
            } => {
                self.submit(HostCommand::Shell(Command::OpenProjectInSlot {
                    project,
                    slot,
                    edge,
                }));
            }
            ShellIntent::SetProjectGroupMembers { group, members } => {
                self.submit(HostCommand::Shell(Command::SetProjectGroupMembers {
                    group,
                    members,
                }));
            }
            ShellIntent::ReorderProjects(ids) => {
                self.submit(HostCommand::Shell(Command::ReorderProjects(ids)));
            }
            ShellIntent::ReorderProjectGroups(ids) => {
                self.submit(HostCommand::Shell(Command::ReorderProjectGroups(ids)));
            }
            ShellIntent::NewProjectGroup(project) => {
                if snapshot.project(&project).is_some() {
                    self.shell_state.project_group_dialog.create(project);
                }
            }
            ShellIntent::OpenProjectGroup(group) => {
                self.submit(HostCommand::Shell(Command::OpenProjectGroup(group)));
            }
            ShellIntent::EditProjectGroup(group) => {
                if let Some(group) = snapshot.groups.iter().find(|item| item.id == group) {
                    self.shell_state.project_group_dialog.edit(group);
                }
            }
            ShellIntent::DeleteProjectGroup(group) => {
                if let Some(group) = snapshot.groups.iter().find(|item| item.id == group) {
                    self.shell_state.project_group_delete.open(group);
                }
            }
            ShellIntent::EditProjectDisplay(project) => {
                if let Some(project) = snapshot.project(&project) {
                    self.shell_state.project_display_dialog.open(project);
                }
            }
            ShellIntent::SetProjectDisplay { project, patch } => {
                self.submit(HostCommand::Shell(Command::SetProjectDisplay {
                    project,
                    patch,
                }));
            }
            ShellIntent::ShowOpenProjectNotice => self.notify_open_project_first(),
            ShellIntent::RequestCloseTab(tab) => self.request_tab_close(tab),
            ShellIntent::RequestCloseTabs(tabs) => self.request_close_tabs(tabs),
            ShellIntent::SelectRecentProject { project, root } => {
                if self.services.state.projects.read().contains_key(&project) {
                    if let Err(error) = self
                        .controller
                        .submit(ShellMutation::ActivateProject(project))
                    {
                        self.report(&error);
                    }
                } else {
                    self.submit(HostCommand::Shell(Command::OpenProject(root)));
                }
            }
            ShellIntent::OpenProjectByPath => self.shell_state.open_path_dialog.open(),
            ShellIntent::OpenFolder => {
                if let Some(path) = (self.shell_state.project_path_picker)(
                    frame,
                    crate::file_dialogs::ProjectPathRequest::Folder,
                ) {
                    match path.into_os_string().into_string() {
                        Ok(path) => {
                            self.submit(HostCommand::Shell(Command::OpenProject(path)));
                        }
                        Err(_) => self
                            .failure_log
                            .warn("native project path is not UTF-8".into()),
                    }
                }
            }
            ShellIntent::OpenFile { project, pane } => {
                let root = self
                    .services
                    .state
                    .projects
                    .read()
                    .get(&project)
                    .map(|project| project.root.clone());
                if let Some(root) = root
                    && let Some(path) = (self.shell_state.project_path_picker)(
                        frame,
                        crate::file_dialogs::ProjectPathRequest::File {
                            directory: root.clone(),
                        },
                    )
                {
                    match path.into_os_string().into_string() {
                        Ok(path) if !crate::external_open::is_within_root(&path, &root) => {
                            self.toasts.error(
                                presentation::message(&self.locale, "app.openFileOutsideRoot", &[]),
                                Instant::now(),
                            );
                        }
                        Ok(path) => {
                            self.submit(HostCommand::Editor(
                                crate::domains::editor::Command::OpenFileTab {
                                    project,
                                    pane: Some(pane),
                                    path,
                                    preview: false,
                                },
                            ));
                        }
                        Err(_) => self
                            .failure_log
                            .warn("native file path is not UTF-8".into()),
                    }
                }
            }
            ShellIntent::Mutate(command) => {
                if let Err(error) = self.controller.submit(command) {
                    self.report(&error);
                }
            }
            ShellIntent::Commands(_)
            | ShellIntent::Editor(_)
            | ShellIntent::ExplorerSearch(_)
            | ShellIntent::Git(_)
            | ShellIntent::TerminalAgent(_)
            | ShellIntent::Settings(_)
            | ShellIntent::Preview(_) => {}
        }
    }

    pub(crate) fn tick_shell_menus(&mut self, context: &egui::Context) {
        let focused = self.focused_viewport(context);
        self.toasts.focus(focused);
        if self.closing.is_none() && !self.services.state.is_shutting_down() {
            self.shell_state.welcome.tick(
                self.controller.generation(),
                &self.services.state,
                &self.services.tasks,
                context,
            );
        }
        let menu_actions = self.shell_state.app_menu.tick(
            &self.locale,
            &self.services.state,
            &self.services.tasks,
            context,
        );
        for count in self.shell_state.app_menu.take_kept_drafts() {
            self.toasts.main().info(
                presentation::message(
                    &self.locale,
                    "project.clearRecentKeptDrafts",
                    &[("count", &count.to_string())],
                ),
                Instant::now(),
            );
        }
        for action in menu_actions {
            self.run_app_menu_action(context, action);
        }
    }

    pub(crate) fn reconnect_shell(&mut self) {
        self.shell_state
            .auxiliary_windows
            .settle_reserved(&self.services.state.layouts.read(), &self.services.windows);
    }

    pub(crate) fn tick_shell_system_usage(&mut self, context: &egui::Context) {
        let (show_usage, hide_in_zen) = {
            let settings = self.services.state.settings.read();
            (settings.show_system_usage, settings.zen_hide_status_bar)
        };
        let status_mounted = !(self.services.state.session.read().window_chrome.zen && hide_in_zen);
        let usage_visible = status_mounted && show_usage;
        if !status_mounted {
            self.shell_state.system_usage.unmount(Instant::now());
        }
        if self.closing.is_some() || self.is_exit_ready {
            self.shell_state.system_usage.detail_open = false;
        }
        self.shell_state.system_usage.tick(
            &self.services,
            context,
            usage_visible && self.closing.is_none() && !self.is_exit_ready,
            Instant::now(),
        );
    }

    pub(crate) fn show_shell_usage_detail(&mut self, context: &egui::Context) {
        if self.shell_state.system_usage.detail_open
            && taide_native_ui::error_boundary::catch_outside(
                context,
                self.shell.root_boundary(),
                || {
                    crate::system_usage_view::show_detail(
                        context,
                        &self.locale,
                        &self.shell_state.system_usage_appearance,
                        self.shell_state.system_usage.processes(),
                    )
                },
            ) == Some(true)
        {
            self.shell_state.system_usage.detail_open = false;
            context.request_repaint();
        }
    }

    pub(crate) fn show_shell_dialogs(
        &mut self,
        context: &egui::Context,
        snapshot: &taide_native_ui::snapshot::ShellSnapshot,
    ) {
        let root = self.shell.root_boundary();
        let Some(path) = taide_native_ui::error_boundary::catch_outside(context, root, || {
            self.shell_state
                .open_path_dialog
                .show(context, &self.locale)
        }) else {
            return;
        };
        if let Some(path) = path
            && !self.submit(HostCommand::Shell(Command::OpenProjectByPath(path)))
        {
            self.shell_state.open_path_dialog.finish(false);
        }
        if self
            .shell_state
            .project_display_dialog
            .project()
            .is_some_and(|project| snapshot.project(project).is_none())
        {
            self.shell_state.project_display_dialog.close();
        }
        let locale = &self.locale;
        let icons = &mut self.explorer_search_state.explorer_icons;
        let failure_log = &mut self.failure_log;
        let dialog = &mut self.shell_state.project_display_dialog;
        let colors = &self.shell.colors;
        let Some(saved) = taide_native_ui::error_boundary::catch_outside(context, root, || {
            dialog.show(
                context,
                colors,
                &|key| presentation::message(locale, key, &[]),
                &mut |ui, rect, icon, color| {
                    paint_rail_icon(icons, failure_log, ui, rect, icon, color)
                },
            )
        }) else {
            return;
        };
        if let Some((project, patch)) = saved
            && !self.submit(HostCommand::Shell(Command::SetProjectDisplay {
                project,
                patch,
            }))
        {
            self.shell_state.project_display_dialog.finish(false);
        }
        self.project_group_dialogs(context, snapshot);
    }

    /// The rail's group dialogs: creating a group for the project whose menu asked (`app-sidebar.tsx`
    /// 124-128), editing a group (`sortable-project-group-header.tsx` 79-87) and confirming its
    /// deletion (129-144). A group that disappears closes its dialogs, as the header unmounts.
    fn project_group_dialogs(
        &mut self,
        context: &egui::Context,
        snapshot: &taide_native_ui::snapshot::ShellSnapshot,
    ) {
        use taide_native_ui::project_group_dialog::{GroupEdit, Target};
        let stored = |group: &taide_model::ids::ProjectGroupId| {
            snapshot.groups.iter().find(|item| &item.id == group)
        };
        if let Some(Target::Edit(group)) = self.shell_state.project_group_dialog.target()
            && stored(group).is_none()
        {
            self.shell_state.project_group_dialog.close();
        }
        if self
            .shell_state
            .project_group_delete
            .group()
            .is_some_and(|group| stored(group).is_none())
        {
            self.shell_state.project_group_delete.close();
        }
        let root = self.shell.root_boundary();
        let Some(submission) =
            taide_native_ui::error_boundary::catch_outside(context, root, || {
                self.shell_state
                    .project_group_dialog
                    .show(context, &self.shell.colors, &|key| {
                        presentation::message(&self.locale, key, &[])
                    })
            })
        else {
            return;
        };
        if let Some(submission) = submission {
            let color = submission.color.map(str::to_owned);
            let command = match submission.target {
                Target::Create(project) => Some(HostCommand::Shell(Command::CreateProjectGroup {
                    name: submission.name,
                    color,
                    members: vec![project],
                })),
                Target::Edit(group) => stored(&group)
                    .map(|stored| GroupEdit::new(stored, &submission.name, submission.color))
                    .filter(|edit| !edit.is_empty())
                    .map(|edit| {
                        HostCommand::Shell(Command::EditProjectGroup {
                            group,
                            name: edit.name,
                            color: edit.color,
                        })
                    }),
            };
            match command {
                Some(command) => {
                    if !self.submit(command) {
                        self.shell_state.project_group_dialog.finish(false);
                    }
                }
                None => self.shell_state.project_group_dialog.finish(true),
            }
        }
        let deleted = taide_native_ui::error_boundary::catch_outside(context, root, || {
            self.shell_state
                .project_group_delete
                .show(context, &|key, arguments| {
                    presentation::message(&self.locale, key, arguments)
                })
        })
        .flatten();
        if let Some(group) = deleted {
            self.submit(HostCommand::Shell(Command::DeleteProjectGroup(group)));
        }
    }

    /// Original `project_close` first has every window mirror the project's dirty buffers
    /// (`await_project_flush`); the host queue is serial, so the mirrors submitted here land before
    /// the close removes the project root they are written under.
    pub(crate) fn close_project(&mut self, project: ProjectId) {
        if !self.flush_dirty() {
            return;
        }
        let documents: Vec<_> = self
            .files
            .values()
            .map(|file| file.id)
            .collect::<HashSet<_>>()
            .into_iter()
            .filter(|document| self.draft_projects(*document).contains(&project))
            .chain(
                self.untitled
                    .values()
                    .filter(|draft| draft.project == project)
                    .map(|draft| draft.id),
            )
            .collect();
        for document in documents {
            let Ok(snapshot) = self.store.documents().snapshot(document) else {
                continue;
            };
            let projects = self.draft_projects(document);
            if let Some(job) = self
                .editor_state
                .persistence
                .closing_mirror_job(snapshot, projects)
            {
                if !self.submit(HostCommand::Editor(
                    crate::domains::editor::Command::MirrorDraft(job.clone()),
                )) {
                    return;
                }
                self.editor_state.persistence.mirror_started(&job);
            }
        }
        self.submit(HostCommand::Shell(Command::CloseProject(project)));
    }

    /// Original `projectClosed` handling (`ipc-sync-provider.tsx` 313-331): the project's documents
    /// are released, its explorer caches go so a reopen starts from a fresh tree, and peek buffers
    /// it owned are re-resolved. Safe to repeat, since a rail close arrives as reply and event.
    /// While the shell snapshot still shows the project the close waits for a later tick, so a
    /// frame painted from that snapshot cannot reopen what was released.
    pub(crate) fn forget_closed_project(&mut self, project: &ProjectId) {
        let snapshot = self.controller.snapshot();
        if snapshot.project(project).is_some() || snapshot.layouts.contains_key(project) {
            self.shell_state.provider_events.record(
                &taide_model::app_event::AppEvent::ProjectClosed {
                    project_id: project.clone(),
                },
            );
            return;
        }
        self.release_project_documents(project);
        self.retry_unread_files(project);
        self.forget_explorer_search_project(project);
        let explorer = &mut self.explorer_search_state;
        if !explorer.deleting_entry
            && explorer
                .pending_entry_delete
                .as_ref()
                .is_some_and(|confirmation| &confirmation.request.project == project)
        {
            explorer.pending_entry_delete = None;
        }
        let projects = self.services.state.projects.read().clone();
        self.editor_state
            .peek_models
            .reassign_project(project, |path| {
                taide_infra::root_guard::resolve_owning_project(&projects, path)
                    .ok()
                    .map(|(owner, _)| owner)
            });
        self.find_peek_drafts();
    }

    /// Queues the launch's own external-open request for the first tick, as the original drains the
    /// queue when its provider mounts.
    pub fn with_external_open(
        self,
        request: Option<taide_model::agent::ExternalOpenRequest>,
    ) -> Self {
        if let Some(request) = request {
            crate::external_open::queue(&self.services, request);
        }
        self.shell_state.provider_events.request_external_opens();
        self
    }

    /// Serves later native and Tauri launches of the same data directory through the claimed
    /// relay sockets.
    #[cfg(unix)]
    pub fn with_relay(self, relays: crate::single_instance::Relays) -> Self {
        crate::single_instance::serve_relays(
            &self.services,
            &self.shell_state.provider_events,
            relays,
        );
        self
    }

    /// The app-level providers of the original (`ipc-sync-provider.tsx`,
    /// `native-notification-provider.tsx`, `ide-sync-provider.tsx`) reacting to the events
    /// recorded since the last tick. Runs after host replies so a close reply is applied first.
    pub(crate) fn consume_provider_events(&mut self, context: &egui::Context, now: Instant) {
        use crate::provider_events::Event;
        let pending = self.shell_state.provider_events.take();
        if self.is_exit_ready || self.services.state.is_shutting_down() {
            return;
        }
        if self.closing.is_some() {
            for event in pending.events {
                if let Event::ProjectClosed(project) = event {
                    self.shell_state.provider_events.record(
                        &taide_model::app_event::AppEvent::ProjectClosed {
                            project_id: project,
                        },
                    );
                }
            }
            return;
        }
        if pending.raise_main_window {
            context
                .send_viewport_cmd_to(egui::ViewportId::ROOT, egui::ViewportCommand::Visible(true));
            context.send_viewport_cmd_to(egui::ViewportId::ROOT, egui::ViewportCommand::Focus);
        }
        if pending.external_opens && !self.submit(HostCommand::Shell(Command::ProcessExternalOpens))
        {
            self.shell_state.provider_events.request_external_opens();
        }
        for event in pending.events {
            match event {
                Event::Agents { project, agents } => {
                    self.notify_agent_completions(context, &project, &agents, now)
                }
                Event::CommandFinished {
                    session,
                    cwd,
                    exit_code,
                    duration_ms,
                } => self.notify_command_finished(context, &session, cwd, exit_code, duration_ms),
                Event::LspInstallFinished {
                    server,
                    succeeded,
                    message,
                } => {
                    let (category, title) = if succeeded {
                        (
                            taide_model::notification::NotificationCategory::LspInstall,
                            "notification.lspInstallSucceeded",
                        )
                    } else {
                        (
                            taide_model::notification::NotificationCategory::Error,
                            "notification.lspInstallFailed",
                        )
                    };
                    self.notify_event(context, category, None, title, message.unwrap_or(server));
                }
                Event::IdeSave {
                    request,
                    project,
                    path,
                } => self.resolve_ide_save(request, &project, &path),
                Event::IdeDiff(event) => self.accept_claude_diff_event(event),
                Event::ProjectClosed(project) => {
                    self.shell_state.notifications.forget(&project);
                    if !self.services.state.projects.read().contains_key(&project) {
                        self.forget_closed_project(&project);
                    }
                }
            }
        }
        self.push_ide_diagnostics(context, now);
    }

    /// The app's one path to the OS notification center: the project title rule, the code point
    /// cap, the focus input of the settings gate and the host submission. Completion events of
    /// every domain go through here.
    pub(crate) fn notify_event(
        &mut self,
        context: &egui::Context,
        category: taide_model::notification::NotificationCategory,
        project: Option<&ProjectId>,
        fallback_title_key: &str,
        body: String,
    ) {
        use crate::native_notifications::{
            NOTIFICATION_TEXT_MAX_CODE_POINTS, project_title, truncate,
        };
        let title = project_title(
            &self.controller.snapshot().projects,
            project,
            presentation::message(&self.locale, fallback_title_key, &[]),
        );
        let request = crate::native_notifications::Request {
            category,
            title: truncate(&title, NOTIFICATION_TEXT_MAX_CODE_POINTS),
            body: truncate(&body, NOTIFICATION_TEXT_MAX_CODE_POINTS),
            any_window_focused: self.is_any_window_focused(context),
        };
        self.submit(HostCommand::Shell(Command::Notify(request)));
    }

    fn notify_agent_completions(
        &mut self,
        context: &egui::Context,
        project: &ProjectId,
        agents: &[taide_model::agent::DetectedAgent],
        now: Instant,
    ) {
        let completed = self.shell_state.notifications.observe(project, agents, now);
        if completed.is_empty() {
            return;
        }
        let snapshot = self.controller.snapshot();
        for completion in completed {
            let tab = snapshot.layouts.get(project).and_then(|layout| {
                crate::native_notifications::terminal_tab_title(layout, &completion.session)
            });
            let body = crate::native_notifications::agent_body(&self.locale, &completion, tab);
            self.notify_event(
                context,
                crate::native_notifications::agent_category(&completion),
                Some(project),
                "notification.agentCompleted",
                body,
            );
        }
    }

    fn notify_command_finished(
        &mut self,
        context: &egui::Context,
        session: &str,
        cwd: Option<String>,
        exit_code: Option<i32>,
        duration_ms: u32,
    ) {
        use taide_model::notification::NotificationCategory;
        if duration_ms < crate::native_notifications::TASK_COMPLETION_NOTIFY_MIN_DURATION_MS {
            return;
        }
        let succeeded = exit_code.is_none_or(|code| code == 0);
        let snapshot = self.controller.snapshot();
        let owner = crate::native_notifications::session_owner(
            &snapshot.projects,
            &snapshot.layouts,
            session,
        )
        .map(|(project, title)| (project, title.to_owned()));
        let target = match &owner {
            Some((_, title)) => title.clone(),
            None => {
                cwd.unwrap_or_else(|| presentation::message(&self.locale, "terminal.title", &[]))
            }
        };
        let body =
            crate::native_notifications::task_body(&self.locale, &target, exit_code, duration_ms);
        let (category, title) = if succeeded {
            (
                NotificationCategory::TaskCompleted,
                "notification.taskCompletedSucceeded",
            )
        } else {
            (
                NotificationCategory::Error,
                "notification.taskCompletedFailed",
            )
        };
        let project = owner.map(|(project, _)| project);
        self.notify_event(context, category, project.as_ref(), title, body);
    }

    /// Original `ideSaveRequested` (`ide-sync-provider.tsx` 70-129): a file tab of that path in
    /// any tree of the project is saved from the shared document; no tab or a clean buffer answers
    /// `true` (read-only or not), a missing buffer or a dirty read-only one answers `false`.
    fn resolve_ide_save(&mut self, request: String, project: &ProjectId, path: &str) {
        let has_tab = self
            .services
            .state
            .layouts
            .read()
            .get(project)
            .is_some_and(|layout| crate::tabs::project_has_file_tab(layout, path));
        let document = self.files.get(path).map(|file| file.id);
        let saved = match (has_tab, document) {
            (false, _) => true,
            (true, None) => false,
            (true, Some(document)) => match self.store.documents().snapshot(document) {
                Ok(snapshot) if !snapshot.dirty => true,
                Ok(snapshot) if snapshot.metadata.read_only => false,
                Ok(_) => match self.store.save_snapshot(document) {
                    Ok(snapshot) => {
                        if self.submit(HostCommand::Editor(crate::domains::editor::Command::Save {
                            path: path.to_owned(),
                            snapshot,
                        })) {
                            self.shell_state.ide_sync.wait_for_save(document, request);
                            return;
                        }
                        false
                    }
                    Err(_) => false,
                },
                Err(_) => false,
            },
        };
        self.submit(HostCommand::Shell(Command::ResolveIdeSave {
            request,
            saved,
        }));
    }

    /// Answers the IDE save requests that waited on this document's save reply.
    pub(crate) fn finish_ide_saves(&mut self, document: DocumentId, saved: bool) {
        for request in self.shell_state.ide_sync.take_saves(document) {
            self.submit(HostCommand::Shell(Command::ResolveIdeSave {
                request,
                saved,
            }));
        }
    }

    fn push_ide_diagnostics(&mut self, context: &egui::Context, now: Instant) {
        let project = self.controller.snapshot().focused_project().cloned();
        let running = self.services.ide.is_running();
        match self.shell_state.ide_sync.diagnostics_push(
            self.editor_state.lsp_diagnostics.revision(),
            project.as_ref(),
            running,
            now,
        ) {
            crate::ide_sync::Push::Idle => {}
            crate::ide_sync::Push::Wait(delay) => context.request_repaint_after(delay),
            crate::ide_sync::Push::Due(project) => {
                let items = crate::ide_sync::diagnostics(&self.editor_state.lsp_diagnostics);
                self.submit(HostCommand::Shell(Command::PublishIdeDiagnostics {
                    project,
                    items,
                }));
            }
        }
    }

    pub(crate) fn window_scopes(&self) -> Vec<WindowScope> {
        let root = self
            .shell_state
            .auxiliary_pass_root
            .as_ref()
            .unwrap_or(&self.shell.scope);
        let mut scopes = vec![root.clone()];
        if matches!(root, WindowScope::Main) {
            scopes.extend(
                self.shell_state
                    .auxiliary_windows
                    .windows()
                    .iter()
                    .map(crate::auxiliary_windows::Window::scope),
            );
        }
        scopes
    }

    pub(crate) fn active_window_scope(
        &self,
        is_active: impl Fn(&WindowScope) -> bool,
    ) -> Option<WindowScope> {
        self.window_scopes()
            .into_iter()
            .find(|scope| is_active(scope))
    }

    pub(crate) fn is_any_window_focused(&self, context: &egui::Context) -> bool {
        context.input(|input| input.raw.focused)
            || self
                .shell_state
                .auxiliary_windows
                .windows()
                .iter()
                .any(|window| context.input_for(window.viewport, |input| input.raw.focused))
    }

    fn report_on_main(&mut self, error: &AppError) {
        self.toasts
            .main()
            .ipc_error(&self.locale, error, Instant::now());
    }

    fn notify_open_project_first_on_main(&mut self) {
        crate::toast::open_project_first(self.toasts.main(), &self.locale, Instant::now());
    }

    fn is_auxiliary_toast_enabled(&self, viewport: egui::ViewportId) -> bool {
        self.closing.is_none()
            && (self.toast_interaction_enabled() || self.shell_state.overlay_viewport != viewport)
    }

    fn tick_auxiliary_toasts(&mut self, context: &egui::Context, viewport: egui::ViewportId) {
        let enabled = self.is_auxiliary_toast_enabled(viewport);
        if let Some(layer) = self.toasts.auxiliary(viewport) {
            layer.tick(context, Instant::now(), enabled);
        }
    }

    fn show_auxiliary_toasts(
        &mut self,
        context: &egui::Context,
        viewport: egui::ViewportId,
        root: (taide_native_ui::error_boundary::Region, egui::Id),
    ) {
        let enabled = self.is_auxiliary_toast_enabled(viewport);
        let position = self.services.state.settings.read().toast_position.clone();
        let theme = self.toast_theme;
        let Some(layer) = self.toasts.auxiliary(viewport) else {
            return;
        };
        match taide_native_ui::error_boundary::catch_outside(context, root, || {
            layer.show(context, theme, &position, Instant::now(), enabled)
        }) {
            Some(Ok(_)) => {}
            Some(Err(error)) => self.failure_log.warn(format!(
                "native auxiliary toast layer failed: {:?}",
                error.kind()
            )),
            None => drop(layer.take_actions()),
        }
    }

    /// Whether a tab drag is active in any window; web views of every window hide meanwhile, as
    /// each original window covers its frames with a pointer-catching layer while a tab drags.
    pub(crate) fn is_any_window_tab_dragging(&self, context: &egui::Context) -> bool {
        std::iter::once(egui::ViewportId::ROOT)
            .chain(
                self.shell_state
                    .auxiliary_windows
                    .windows()
                    .iter()
                    .map(|window| window.viewport),
            )
            .any(|viewport| taide_native_ui::tab_drag::is_dragging_in(context, viewport))
    }

    pub(crate) fn focused_viewport(&self, context: &egui::Context) -> egui::ViewportId {
        if context.input(|input| input.raw.focused) {
            return egui::ViewportId::ROOT;
        }
        self.shell_state
            .auxiliary_windows
            .windows()
            .iter()
            .find(|window| context.input_for(window.viewport, |input| input.raw.focused))
            .map_or(egui::ViewportId::ROOT, |window| window.viewport)
    }

    pub(crate) fn run_app_menu_action(
        &mut self,
        context: &egui::Context,
        action: crate::app_menu::Action,
    ) {
        use crate::app_menu::{Action, Input};
        let is_live = self.closing.is_none()
            && !self.is_exit_ready
            && !self.services.state.is_shutting_down();
        match action {
            Action::Quit => {
                context.send_viewport_cmd_to(egui::ViewportId::ROOT, egui::ViewportCommand::Close)
            }
            Action::OpenRecent(project) if is_live => {
                self.submit(HostCommand::Shell(Command::OpenRecentProject(project)));
            }
            Action::ClearRecent if is_live => {
                self.submit(HostCommand::Shell(Command::ClearRecentProjects));
            }
            Action::Edit(edit) => {
                let viewport = self.focused_viewport(context);
                match edit.input() {
                    Input::Request(command) => context.send_viewport_cmd_to(viewport, command),
                    Input::Chord(key, modifiers) => self
                        .shell_state
                        .app_menu
                        .queue_chord(viewport, key, modifiers),
                }
                context.request_repaint_of(viewport);
            }
            Action::OpenRecent(_) | Action::ClearRecent | Action::Ignored => {}
        }
    }

    pub(crate) fn overlay_viewport(&mut self, context: &egui::Context) -> egui::ViewportId {
        let windows = self.shell_state.auxiliary_windows.windows();
        if !windows
            .iter()
            .any(|window| window.viewport == self.shell_state.overlay_viewport)
        {
            self.shell_state.overlay_viewport = egui::ViewportId::ROOT;
        }
        let has_overlay = self.commands_state.keybindings.is_open()
            || self.commands_state.palette.is_open()
            || self.is_close_question_open()
            || self.explorer_search_state.pending_entry_delete.is_some()
            || self.shell_state.system_usage.detail_open
            || self.shell_state.open_path_dialog.is_open()
            || self.shell_state.project_display_dialog.is_open()
            || self.shell_state.project_group_dialog.is_open()
            || self.shell_state.project_group_delete.is_open();
        if !has_overlay {
            if context.input(|input| input.raw.focused) {
                self.shell_state.overlay_viewport = egui::ViewportId::ROOT;
            } else if let Some(window) = windows
                .iter()
                .find(|window| context.input_for(window.viewport, |input| input.raw.focused))
            {
                self.shell_state.overlay_viewport = window.viewport;
            }
        }
        self.shell_state.overlay_viewport
    }

    pub(crate) fn show_auxiliary_windows(
        &mut self,
        context: &egui::Context,
        frame: &mut eframe::Frame,
        pass: &mut WindowPass,
    ) -> bool {
        if !matches!(self.shell.scope, WindowScope::Main) {
            return true;
        }
        self.submit_auxiliary_window_returns();
        let is_live = self.closing.is_none()
            && !self.is_exit_ready
            && !self.services.state.is_shutting_down();
        let mut all_proceeded = true;
        for window in self.shell_state.auxiliary_windows.windows().to_vec() {
            if !window.is_alive(&self.services.state.layouts.read()) {
                if is_live {
                    self.close_auxiliary_window(&window.label);
                }
                continue;
            }
            if let Err(error) = self.toasts.mount(window.viewport) {
                self.failure_log.warn(format!(
                    "native auxiliary toast mount failed: {:?}",
                    error.kind()
                ));
            }
            let title = crate::auxiliary_windows::title(
                pass.snapshot
                    .project(&window.project)
                    .map_or(window.project.as_str(), |project| project.name.as_str()),
                APPLICATION_NAME,
            );
            let mut proceeded = true;
            let mut close_requested = false;
            let appearances = self.begin_window_appearances(context, window.viewport);
            self.terminal_agent_state
                .terminal_views
                .detach_immediate(context, window.viewport);
            context.show_viewport_immediate(
                window.viewport,
                crate::auxiliary_windows::builder(title),
                |ui, _| {
                    self.terminal_agent_state
                        .terminal_views
                        .attach_immediate(ui.ctx());
                    ui.ctx().input_mut(|input| {
                        self.shell_state
                            .app_menu
                            .inject(window.viewport, &mut input.events)
                    });
                    self.tick_auxiliary_toasts(ui.ctx(), window.viewport);
                    let root = std::mem::replace(&mut self.shell.scope, window.scope());
                    let root_boundary = self.shell.root_boundary();
                    self.shell_state.auxiliary_pass_root = Some(root.clone());
                    proceeded = self.show_window(ui, frame, pass);
                    self.shell_state.auxiliary_pass_root = None;
                    self.shell.scope = root;
                    self.show_auxiliary_toasts(ui.ctx(), window.viewport, root_boundary);
                    let native_window = eframe::immediate_viewport_window();
                    self.apply_terminal_option_as_alt(ui.ctx(), native_window.as_deref());
                    if let Some((placements, is_enabled)) =
                        pass.auxiliary_web_placements.remove(&window.viewport)
                        && proceeded
                    {
                        let placed = self.show_auxiliary_preview_web_views(
                            ui.ctx(),
                            window.viewport,
                            placements,
                            is_enabled,
                        );
                        pass.auxiliary_web_placed.extend(placed);
                    }
                    close_requested = ui.input(|input| input.viewport().close_requested());
                },
            );
            self.terminal_agent_state
                .terminal_views
                .attach_immediate(context);
            if let Some(appearances) = appearances {
                self.finish_window_appearances(context, appearances);
            }
            if close_requested && is_live {
                self.close_auxiliary_window(&window.label);
            }
            all_proceeded &= proceeded;
        }
        all_proceeded
    }

    pub(crate) fn submit_auxiliary_window_returns(&mut self) {
        for (project, slot) in self.shell_state.auxiliary_windows.pending_returns() {
            if !self.submit(HostCommand::Shell(Command::ReturnAuxiliaryWindowTabs {
                project: project.clone(),
                slot,
            })) {
                return;
            }
            self.shell_state.auxiliary_windows.returned(&project, slot);
        }
    }

    pub(crate) fn close_auxiliary_window(&mut self, label: &str) {
        let Some(window) = self
            .shell_state
            .auxiliary_windows
            .close(label, &self.services.windows)
        else {
            return;
        };
        if self.shell_state.overlay_viewport == window.viewport {
            self.shell_state.overlay_viewport = egui::ViewportId::ROOT;
        }
        self.forget_window_appearances(window.viewport);
        self.forget_auxiliary_web_views(window.viewport);
        self.navigation.forget(window.viewport);
        self.toasts.retain(|viewport| viewport != window.viewport);
        self.terminal_agent_state
            .option_as_alt
            .remove(&window.viewport);
        let layouts = self.services.state.layouts.read();
        let documents: Vec<(TabId, DocumentId)> = window
            .layout(&layouts)
            .map(|layout| crate::tabs::tabs_in(&layout.root))
            .unwrap_or_default()
            .into_iter()
            .filter_map(|tab| {
                let document = match &tab.kind {
                    TabKind::File { path } => self.files.get(path).map(|file| file.id),
                    TabKind::Untitled { .. } => {
                        self.untitled.get(&tab.id).map(|document| document.id)
                    }
                    _ => None,
                }?;
                Some((tab.id.clone(), document))
            })
            .collect();
        drop(layouts);
        let mut undrafted = Vec::new();
        for (tab, document) in documents {
            let projects = self.draft_projects(document);
            if projects.is_empty() {
                undrafted.extend(
                    self.store
                        .documents()
                        .snapshot(document)
                        .is_ok_and(|snapshot| snapshot.dirty)
                        .then_some(tab),
                );
                continue;
            }
            if let Ok(snapshot) = self.store.documents().snapshot(document)
                && let Some(job) = self.editor_state.persistence.mirror_job(snapshot, projects)
                && self.submit(HostCommand::Editor(
                    crate::domains::editor::Command::MirrorDraft(job.clone()),
                ))
            {
                self.editor_state.persistence.mirror_started(&job);
            }
        }
        self.submit_auxiliary_window_returns();
        self.editor_state
            .pending_dirty
            .extend(undrafted.into_iter().map(|tab| (tab, true)));
    }

    /// The menu bar's first `Open Recent` rows, read now like `build_file_submenu`'s
    /// `recent_entries_now` (`menu.rs` 169-181); a failed read builds the empty list.
    #[cfg(any(target_os = "macos", test))]
    pub(crate) fn initial_app_menu_model(&self) -> crate::app_menu::Model {
        let recent = self
            .runtime
            .block_on(taide_runtime::project_actions::project_list_recent(
                &self.services.state,
            ))
            .unwrap_or_else(|error| {
                log::warn!("native recent menu read failed: {:?}", error.kind());
                Vec::new()
            });
        crate::app_menu::Model::new(&self.locale, &recent)
    }
}

impl NativeApplication {
    /// The product entry point: [`NativeApplication::new`] with the keychain service the launch's
    /// data scope selects, so a product launch shares the Tauri app's credentials and an isolated
    /// `--data-dir` launch does not.
    pub fn for_launch(
        context: &eframe::CreationContext<'_>,
        runtime: tokio::runtime::Runtime,
        state: taide_runtime::AppState,
        tasks: taide_runtime::TaskSupervisor,
        helper_executable: std::path::PathBuf,
        warnings: Vec<String>,
        scope: crate::bootstrap::DataScope,
    ) -> AppResult<Self> {
        crate::window_state::record_main_window_created();
        Self::new_with_secret_store(
            context,
            runtime,
            state,
            tasks,
            helper_executable,
            warnings,
            Some(scope.secret_store()),
        )
    }
}

#[cfg(all(test, unix))]
#[path = "../application-data-path-tests.rs"]
mod data_path_tests;
#[cfg(all(test, unix))]
#[path = "../application-dialog-footer-tests.rs"]
mod dialog_footer_tests;
#[cfg(all(test, unix))]
#[path = "../application-document-lifecycle-tests.rs"]
mod document_lifecycle_tests;
#[cfg(all(test, unix))]
#[path = "../application-external-open-tests.rs"]
mod external_open_tests;
#[cfg(all(test, unix))]
#[path = "../application-ide-sync-tests.rs"]
mod ide_sync_tests;
#[cfg(all(test, unix))]
#[path = "../application-ipc-sync-tests.rs"]
mod ipc_sync_tests;
#[cfg(all(test, unix))]
#[path = "../application-layout-autosave-tests.rs"]
mod layout_autosave_tests;
#[cfg(all(test, unix))]
#[path = "../application-lifecycle-parity-tests.rs"]
mod lifecycle_parity_tests;
#[cfg(all(test, unix))]
#[path = "../application-missing-draft-adoption-tests.rs"]
mod missing_draft_adoption_tests;
#[cfg(all(test, unix))]
#[path = "../application-modal-backdrop-tests.rs"]
mod modal_backdrop_tests;
#[cfg(all(test, unix))]
#[path = "../application-notifications-tests.rs"]
pub(in crate::application) mod notifications_tests;
#[cfg(all(test, unix))]
#[path = "../application-pointer-focus-tests.rs"]
mod pointer_focus_tests;
#[cfg(all(test, unix))]
#[path = "../application-project-state-tests.rs"]
mod project_state_tests;
#[cfg(all(test, unix))]
#[path = "../application-shell-dividers-release-tests.rs"]
pub(in crate::application) mod shell_dividers_release_tests;
#[cfg(all(test, unix))]
#[path = "../application-shell-dividers-tests.rs"]
pub(in crate::application) mod shell_dividers_tests;
#[cfg(all(test, unix))]
#[path = "../application-shell-layout-tests.rs"]
mod shell_layout_tests;
#[cfg(all(test, unix))]
#[path = "../application-shell-parity-tests.rs"]
mod shell_parity_tests;
#[cfg(all(test, unix))]
#[path = "../application-shell-tabs-rail-tests.rs"]
mod shell_tabs_rail_tests;
#[cfg(all(test, unix))]
#[path = "../application-status-bar-layout-tests.rs"]
mod status_bar_layout_tests;
#[cfg(all(test, unix))]
#[path = "../application-tab-focus-tests.rs"]
mod tab_focus_tests;
#[cfg(all(test, unix))]
#[path = "../application-welcome-layout-tests.rs"]
mod welcome_layout_tests;
#[cfg(all(test, unix))]
#[path = "../application-widget-foundation-tests.rs"]
mod widget_foundation_tests;
