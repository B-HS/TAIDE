use std::cell::Cell;
use std::sync::Arc;

use taide_model::error::AppResult;
use taide_model::ids::ProjectId;
use taide_model::locale::ResolvedLocale;
use taide_model::project::Project;
use taide_native_ui::shell::{WelcomeContent, WelcomeRecent, WelcomeShortcutRow};
use taide_native_ui::snapshot::ShellSnapshot;
use taide_native_ui::welcome::{Recent, Shortcuts};
use taide_runtime::{AppState, TaskSupervisor};
use tokio::sync::oneshot;

#[cfg(test)]
pub(crate) use taide_native_ui::welcome::RECENT_DISPLAY_LIMIT;
pub(crate) use taide_native_ui::welcome::RECENT_MENU_LIMIT;

const WORKER_NAME: &str = "native-welcome-recent";

type RecentProjects = Result<Arc<Vec<Project>>, ()>;

/// Recent project list cache for the Welcome surface. It loads on first use and reloads after
/// every shell snapshot change while a Welcome surface is shown, like the original query that is
/// refetched on mount and invalidated by project mutations.
#[derive(Default)]
pub(crate) struct State {
    wanted: Cell<bool>,
    loaded_for: Option<usize>,
    pending: Option<(usize, oneshot::Receiver<RecentProjects>)>,
    recent: Option<RecentProjects>,
    shortcuts: Shortcuts,
}

impl State {
    /// Refetches the recent list the next time a Welcome surface is shown, as a reloaded window
    /// mounts its query again; a fetch still in flight from before the reload is dropped.
    pub(crate) fn invalidate(&mut self) {
        self.loaded_for = None;
        self.pending = None;
    }

    pub(crate) fn tick(
        &mut self,
        snapshot: &Arc<ShellSnapshot>,
        state: &AppState,
        tasks: &TaskSupervisor,
        context: &eframe::egui::Context,
    ) {
        if let Some((generation, receiver)) = &mut self.pending {
            match receiver.try_recv() {
                Ok(result) => {
                    self.loaded_for = Some(*generation);
                    self.recent = Some(result);
                    self.pending = None;
                    context.request_repaint();
                }
                Err(oneshot::error::TryRecvError::Empty) => return,
                Err(oneshot::error::TryRecvError::Closed) => self.pending = None,
            }
        }
        let generation = Arc::as_ptr(snapshot) as usize;
        if !self.wanted.replace(false) || self.loaded_for == Some(generation) {
            return;
        }
        let (sender, receiver) = oneshot::channel();
        let state = state.clone();
        let repaint = context.clone();
        let started = tasks.spawn_transient(WORKER_NAME, async move {
            let result = taide_runtime::project_actions::project_list_recent(&state)
                .await
                .map(Arc::new)
                .map_err(|_| ());
            if sender.send(result).is_ok() {
                repaint.request_repaint();
            }
        });
        if started {
            self.pending = Some((generation, receiver));
        }
    }

    pub(crate) fn clear(&mut self) {
        self.pending = None;
    }

    pub(crate) fn shortcuts(
        &mut self,
        overrides: Option<&str>,
        locale: &ResolvedLocale,
        is_mac: bool,
    ) -> AppResult<Arc<Vec<WelcomeShortcutRow>>> {
        self.shortcuts.rows(overrides, locale, is_mac)
    }

    /// Rail `+` menu rows: recent projects that are not open, limited like the original menu.
    pub(crate) fn rail(&self, open: &[taide_model::project::ProjectRef]) -> Vec<WelcomeRecent> {
        self.wanted.set(true);
        let recent = match &self.recent {
            Some(Ok(projects)) => Some(projects.as_slice()),
            Some(Err(())) | None => None,
        };
        taide_native_ui::welcome::rail(open, recent)
    }

    pub(crate) fn content(
        &self,
        project: Option<&ProjectId>,
        shortcuts: &[WelcomeShortcutRow],
    ) -> WelcomeContent {
        self.wanted.set(true);
        let recent = match &self.recent {
            None => Recent::Loading,
            Some(Err(())) => Recent::Failed,
            Some(Ok(projects)) => Recent::Loaded(projects),
        };
        taide_native_ui::welcome::content(project, recent, shortcuts)
    }
}

#[cfg(test)]
#[path = "welcome-tests.rs"]
mod tests;
