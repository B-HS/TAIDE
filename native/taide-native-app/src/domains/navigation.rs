use std::time::Instant;

use eframe::egui;
use taide_model::error::AppResult;
use taide_model::layout::TabKind;
use taide_native_editor::document::DocumentKey;
use taide_native_editor::view::ViewKey;
use taide_native_ui::commands::ShellMutation;
use taide_native_ui::shell::WindowScope;
use taide_native_ui::snapshot::ShellSnapshot;
use taide_runtime::AppServices;

use crate::application::{NativeApplication, WINDOW_LABEL};
use crate::host::HostCommand;
use crate::navigation_history::{Direction, Location, Sample};
use crate::terminal_tabs::OpenedFileLink;

/// A history move the host opens: the target location in the window that asked for it.
pub struct Request {
    pub(crate) target: Location,
    pub(crate) scope: WindowScope,
    pub(crate) viewport: egui::ViewportId,
}

pub(crate) async fn open(
    services: &AppServices,
    request: &Request,
) -> AppResult<Option<OpenedFileLink>> {
    let Location {
        project,
        path,
        line,
        column,
    } = &request.target;
    let pane = {
        let projects = services.state.projects.read();
        let layouts = services.state.layouts.read();
        let pane = layouts.get(project).and_then(|layout| {
            crate::symbol_sidebar::window_tree(project, layout, &request.scope)
                .map(|(_, pane)| pane.clone())
        });
        let is_present = projects.contains_key(project)
            && taide_runtime::layout_actions::ensure_file_tab_target_exists(
                &projects,
                &services.state.cli_opened_paths.read(),
                &TabKind::File { path: path.clone() },
            )
            .is_ok();
        match pane.filter(|_| is_present) {
            Some(pane) => pane,
            None => return Ok(None),
        }
    };
    super::editor::open_problem(
        services,
        project.clone(),
        Some(pane),
        path.clone(),
        u64::from(*line),
        u64::from(*column),
        request.viewport,
    )
    .await
    .map(Some)
}

impl NativeApplication {
    pub(crate) fn observe_navigation(&mut self, context: &egui::Context, snapshot: &ShellSnapshot) {
        let Some(sample) = self.navigation_sample(context, snapshot) else {
            return;
        };
        self.navigation
            .observe(context.viewport_id(), sample, Instant::now());
    }

    fn navigation_sample(
        &mut self,
        context: &egui::Context,
        snapshot: &ShellSnapshot,
    ) -> Option<Sample> {
        let project = match &self.shell.scope {
            WindowScope::Main => snapshot.focused_project()?,
            WindowScope::Auxiliary { project, .. } => project,
        };
        let layout = snapshot.layouts.get(project)?;
        let (root, pane) = crate::symbol_sidebar::window_tree(project, layout, &self.shell.scope)?;
        let tab = taide_native_ui::snapshot::active_tab(root, pane)?;
        let TabKind::File { path } = &tab.kind else {
            return None;
        };
        let view = self.store.views().find(&ViewKey {
            window: WINDOW_LABEL.into(),
            pane: pane.clone(),
            tab: tab.id.clone(),
        })?;
        let state = self.store.views().get(view)?;
        let document = self.store.documents().snapshot(state.document).ok()?;
        if document.key != DocumentKey::File(path.into()) {
            return None;
        }
        let head = state
            .selection
            .selections
            .get(state.selection.primary)?
            .head;
        let position = taide_native_editor::lsp::byte_to_position(&document, head).ok()?;
        let is_jump = self.navigation.jumps.take(&tab.id)
            | self.editor_state.editor_locations.jumps.take(&tab.id)
            | self.editor_state.editor_problems.jumps.take(&tab.id);
        let is_user = self.navigation.commands.take(&tab.id)
            | context.input(|input| {
                input.raw.events.iter().any(|event| {
                    matches!(
                        event,
                        egui::Event::Key { pressed: true, .. }
                            | egui::Event::PointerButton { pressed: true, .. }
                    )
                })
            });
        Some(Sample {
            location: Location {
                project: project.clone(),
                path: path.clone(),
                line: position.line.saturating_add(1),
                column: position.character.saturating_add(1),
            },
            document: document.id,
            revision: document.revision,
            is_jump,
            is_user,
        })
    }

    pub(crate) fn navigate_history(&mut self, context: &egui::Context, direction: Direction) {
        let viewport = context.viewport_id();
        let target = self
            .navigation
            .history(viewport)
            .go(direction, Instant::now());
        self.request_history_location(viewport, self.shell.scope.clone(), target);
    }

    fn request_history_location(
        &mut self,
        viewport: egui::ViewportId,
        scope: WindowScope,
        mut target: Option<Location>,
    ) {
        while let Some(location) = target {
            if self
                .services
                .state
                .projects
                .read()
                .contains_key(&location.project)
            {
                self.submit(HostCommand::Editor(
                    super::editor::Command::OpenHistoryLocation(Box::new(Request {
                        target: location,
                        scope,
                        viewport,
                    })),
                ));
                return;
            }
            target = self
                .navigation
                .get_mut(viewport)
                .and_then(|history| history.skip(&location, Instant::now()));
        }
    }

    pub(crate) fn apply_history_location_reply(
        &mut self,
        context: &egui::Context,
        request: Request,
        result: AppResult<Option<OpenedFileLink>>,
    ) {
        let now = Instant::now();
        let Some(history) = self
            .navigation
            .get_mut(request.viewport)
            .filter(|history| history.is_moving_to(&request.target))
        else {
            return;
        };
        match result {
            Ok(Some(opened)) => {
                let project = opened.project.clone();
                self.apply_file_link_reply(context, Ok(opened));
                if matches!(request.scope, WindowScope::Main)
                    && self.controller.snapshot().focused_project() != Some(&project)
                    && let Err(error) = self
                        .controller
                        .submit(ShellMutation::ActivateProject(project))
                {
                    self.report(&error);
                }
            }
            Ok(None) => {
                let next = history.skip(&request.target, now);
                self.request_history_location(request.viewport, request.scope, next);
            }
            Err(error) => {
                history.cancel(&request.target);
                self.report(&error);
            }
        }
    }
}
