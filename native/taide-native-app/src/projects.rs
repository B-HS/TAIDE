use std::collections::hash_map::Entry;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use futures_util::future::BoxFuture;
use taide_git::service::{GitDirs, git_dirs};
use taide_infra::watcher::{self, WatchNotification, WatchScope, WatcherHandle};
use taide_model::app_event::AppEvent;
use taide_model::error::{AppError, AppResult};
use taide_model::ids::ProjectId;
use taide_model::project::{CapabilityKind, Project};
use taide_runtime::project_actions::{self, ProjectLifecyclePort};
use taide_runtime::{AppServices, project_build};

const GIT_DIR_NAME: &str = ".git";
const GIT_INDEX_FILE: &str = "index";
const GIT_HEAD_FILE: &str = "HEAD";
const GIT_REFS_DIR: &str = "refs";
const GIT_PACKED_REFS_FILE: &str = "packed-refs";

pub type HookReconcile = Arc<dyn Fn(Arc<AppServices>) -> BoxFuture<'static, ()> + Send + Sync>;

pub struct NativeProjects {
    services: Arc<AppServices>,
    reconcile_hooks: HookReconcile,
    terminals: Option<Arc<crate::terminal_host::Hub>>,
}

struct Attachment {
    layout: Option<taide_model::layout::ProjectLayout>,
    files: Option<WatcherHandle>,
    git: Option<WatcherHandle>,
}

impl NativeProjects {
    pub fn new(services: Arc<AppServices>) -> Self {
        Self::with_hook_reconcile(
            services,
            Arc::new(|services| Box::pin(crate::agent_hooks::reconcile_installed(services))),
        )
    }

    pub fn with_hook_reconcile(services: Arc<AppServices>, reconcile_hooks: HookReconcile) -> Self {
        Self {
            services,
            reconcile_hooks,
            terminals: None,
        }
    }

    pub fn with_terminals(mut self, terminals: Arc<crate::terminal_host::Hub>) -> Self {
        self.terminals = Some(terminals);
        self
    }

    pub async fn open(&self, path: String) -> AppResult<Project> {
        let _operation = self
            .services
            .tasks
            .begin_operation("native-project-open")
            .ok_or_else(stopped)?;
        let _span = taide_infra::perf::span(taide_infra::perf::SpanSlot::ProjectOpen);
        Ok(project_actions::project_open(
            self.services.events.as_ref(),
            &self.services.state,
            self,
            path,
        )
        .await?
        .project)
    }

    pub async fn restore_watchers(&self) -> AppResult<()> {
        let pending = project_actions::projects_pending_watcher_restore(
            &self.services.state.projects.read(),
            &self.services.state.session.read(),
        );
        let mut first_error = None;
        for (id, _) in pending {
            let project = self.services.state.projects.read().get(&id).cloned();
            let Some(project) = project else {
                continue;
            };
            match self.attach_holding_mutation(&project).await {
                Ok(guard) => {
                    self.services.git.invalidate_status(&id);
                    self.services
                        .events
                        .publish(AppEvent::FsRescanRequired { project_id: id });
                    drop(guard);
                }
                Err(error) if first_error.is_none() => first_error = Some(error),
                Err(_) => {}
            }
        }
        first_error.map_or(Ok(()), Err)
    }

    async fn attach(&self, project: &Project) -> AppResult<()> {
        self.attach_holding_mutation(project).await.map(drop)
    }

    async fn attach_holding_mutation(
        &self,
        project: &Project,
    ) -> AppResult<tokio::sync::MutexGuard<'_, ()>> {
        let services = self.services.clone();
        let pending_project = project.clone();
        let reconcile_hooks = self.reconcile_hooks.clone();
        let pending = project_build::run_project_build(&self.services.tasks, move || {
            let state = &services.state;
            let id = &pending_project.id;
            let layout = (!state.layouts.read().contains_key(id))
                .then(|| taide_layout::service::load_layout(&state.paths, id));
            let files = if state.watchers.read().contains_key(id) {
                None
            } else {
                optional_watcher(build_files(&services, &pending_project), "file")
            };
            let git = if state.git_watchers.read().contains_key(id) {
                None
            } else {
                build_git(&services, &pending_project)
            };
            if let Err(error) = refresh_lockfile(&services) {
                log::warn!(
                    "native project IDE lockfile refresh failed: {:?}",
                    error.kind()
                );
            }
            let hook_services = services.clone();
            services
                .tasks
                .spawn_transient("agent-hooks-attach", async move {
                    (reconcile_hooks)(hook_services).await;
                });
            Ok::<_, AppError>(Attachment { layout, files, git })
        })
        .await?;
        let guard = self.services.state.begin_mutation().await;
        if !is_open(&self.services, project) {
            return Err(stopped());
        }
        let Attachment { layout, files, git } = pending.value?;
        if let Some(layout) = layout {
            self.services
                .state
                .layouts
                .write()
                .entry(project.id.clone())
                .or_insert(layout);
        }
        if let Some(files) = files {
            self.services
                .state
                .watchers
                .write()
                .entry(project.id.clone())
                .or_insert(files);
        }
        if let Some(git) = git {
            register_git(&self.services, project, git);
        }
        Ok(guard)
    }
}

impl ProjectLifecyclePort for NativeProjects {
    fn detected_kinds(&self, root: &Path) -> Vec<CapabilityKind> {
        let mut kinds = Vec::new();
        if root.join(GIT_DIR_NAME).is_dir() {
            kinds.push(CapabilityKind::Git);
        }
        kinds.push(CapabilityKind::Terminal);
        kinds
    }

    async fn attach_project_capabilities(&self, project: &Project) -> AppResult<()> {
        self.attach(project).await
    }

    async fn await_project_flush(&self, _: &ProjectId) {
        if let Err(error) = crate::host::flush_layouts(&self.services).await {
            log::warn!("native project rollback layout flush failed: {error}");
        }
    }

    fn detach_all(&self, project: &ProjectId) {
        self.services.state.layouts.write().remove(project);
        self.services.state.watchers.write().remove(project);
        self.services.state.git_watchers.write().remove(project);
        self.services.terminal.kill_project(project);
        if let Some(terminals) = &self.terminals {
            terminals.discard_project(project);
        }
        self.services.git.remove(project);
        self.services.tree.remove(project);
        if let Err(error) = refresh_lockfile(&self.services) {
            log::warn!("native project rollback IDE lockfile refresh failed: {error}");
        }
    }
}

fn is_open(services: &AppServices, project: &Project) -> bool {
    !services.state.is_shutting_down()
        && services
            .state
            .projects
            .read()
            .get(&project.id)
            .is_some_and(|live| live.root == project.root && !live.root_missing)
}

fn register_git(services: &AppServices, project: &Project, handle: WatcherHandle) {
    match services
        .state
        .git_watchers
        .write()
        .entry(project.id.clone())
    {
        Entry::Vacant(slot) => {
            slot.insert(handle);
        }
        Entry::Occupied(_) => return,
    }
    services.git.invalidate_status(&project.id);
    for event in [
        AppEvent::GitStatusChanged {
            project_id: project.id.clone(),
        },
        AppEvent::GitRefsChanged {
            project_id: project.id.clone(),
        },
    ] {
        services.events.publish(event);
    }
}

fn watch_new_repository(services: &Arc<AppServices>, project: &Project) {
    if services.state.git_watchers.read().contains_key(&project.id)
        || !Path::new(&project.root).join(GIT_DIR_NAME).exists()
    {
        return;
    }
    let (services, project) = (services.clone(), project.clone());
    let tasks = services.tasks.clone();
    tasks.spawn_transient("native-git-watch", async move {
        let (building, repository) = (services.clone(), project.clone());
        let build = project_build::run_project_build(&services.tasks, move || {
            build_git(&building, &repository)
        })
        .await;
        let Some(git) = build.ok().and_then(|build| build.value) else {
            return;
        };
        let _guard = services.state.begin_mutation().await;
        if is_open(&services, &project) {
            register_git(&services, &project, git);
        }
    });
}

fn optional_watcher(result: AppResult<WatcherHandle>, kind: &str) -> Option<WatcherHandle> {
    match result {
        Ok(handle) => Some(handle),
        Err(error) => {
            log::warn!(
                "native project {kind} watcher start failed: {:?}",
                error.kind()
            );
            None
        }
    }
}

fn build_files(services: &Arc<AppServices>, project: &Project) -> AppResult<WatcherHandle> {
    let callback = services.clone();
    let id = project.id.clone();
    let watched = project.clone();
    let handle = watcher::start_watch(
        PathBuf::from(&project.root),
        WatchScope::Project,
        move |notification| {
            match notification {
                WatchNotification::RescanRequired => {
                    callback.git.invalidate_status(&id);
                    callback.events.publish(AppEvent::FsRescanRequired {
                        project_id: id.clone(),
                    })
                }
                WatchNotification::Changes(changes) => {
                    callback.git.invalidate_status(&id);
                    for change in taide_infra::self_write::resolve_from_app(
                        &callback.state.self_writes,
                        changes,
                    ) {
                        callback.events.publish(AppEvent::FsChanged {
                            project_id: id.clone(),
                            change,
                        });
                    }
                }
            }
            watch_new_repository(&callback, &watched);
        },
    )?;
    let stops = services.state.watcher_stops.clone();
    Ok(handle.with_stop_scheduler(move |job| stops.schedule(job)))
}

fn build_git(services: &Arc<AppServices>, project: &Project) -> Option<WatcherHandle> {
    let dirs = git_dirs(Path::new(&project.root)).ok()?;
    optional_watcher(start_git(services, project, dirs), "Git")
}

fn start_git(
    services: &Arc<AppServices>,
    project: &Project,
    dirs: GitDirs,
) -> AppResult<WatcherHandle> {
    let callback = services.clone();
    let id = project.id.clone();
    let handle = watcher::start_watch(
        dirs.common_dir.clone(),
        WatchScope::GitDir,
        move |notification| {
            let (status, refs) = git_invalidation(&notification, &dirs);
            if status || refs {
                callback.git.invalidate_status(&id);
            }
            if status {
                callback.events.publish(AppEvent::GitStatusChanged {
                    project_id: id.clone(),
                });
            }
            if refs {
                callback.events.publish(AppEvent::GitRefsChanged {
                    project_id: id.clone(),
                });
            }
        },
    )?;
    let stops = services.state.watcher_stops.clone();
    Ok(handle.with_stop_scheduler(move |job| stops.schedule(job)))
}

/// Whether the changed files call for a new status and for new refs, in that order. Only the files
/// of the working tree `dirs` belongs to count, so its siblings' commits do not refresh its status.
pub fn git_invalidation(notification: &WatchNotification, dirs: &GitDirs) -> (bool, bool) {
    let WatchNotification::Changes(changes) = notification else {
        return (true, true);
    };
    let has_change = |is_relevant: &dyn Fn(&Path) -> bool| {
        changes
            .iter()
            .flat_map(|change| &change.paths)
            .any(|path| is_relevant(Path::new(path)))
    };
    let index = dirs.git_dir.join(GIT_INDEX_FILE);
    let head = dirs.git_dir.join(GIT_HEAD_FILE);
    let refs = dirs.common_dir.join(GIT_REFS_DIR);
    let packed_refs = dirs.common_dir.join(GIT_PACKED_REFS_FILE);
    (
        has_change(&|path| path == index),
        has_change(&|path| path == head || path == packed_refs || path.starts_with(&refs)),
    )
}

fn refresh_lockfile(services: &AppServices) -> AppResult<()> {
    let Some((port, token, dir)) = services.ide.lockfile_context() else {
        return Ok(());
    };
    let folders = taide_ide::service::workspace_folders(&services.state.projects.read());
    let content = taide_ide::lockfile::build_lockfile_content(std::process::id(), folders, token);
    taide_ide::lockfile::write_lockfile_atomic(&dir, port, &content)
}

fn stopped() -> AppError {
    AppError::Forbidden("native project is no longer open or its runtime is stopping".into())
}

#[cfg(test)]
#[path = "projects-tests.rs"]
mod tests;
