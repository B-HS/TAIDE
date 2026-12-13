use std::collections::{BTreeMap, HashMap, HashSet};

use egui::Context;
use serde_json::{Value, json};
use taide_model::ids::{PaneId, ProjectId};
use taide_model::layout::{DropEdge, PaneNode, TabKind};
use taide_model::project::WindowChromePatch;
use taide_native_ui::command_palette::{Action, FileIndex, Palette, Scope};
use taide_native_ui::command_registry::{CommandContext, PaletteEntry, Run, WindowKind, registry};
use taide_native_ui::commands::ShellMutation;
use taide_native_ui::intents::commands::Intent;
use taide_native_ui::keymap::{Decision, Route, Windows};
use taide_native_ui::snapshot::ShellSnapshot;

use crate::ResponsePayload;
use crate::remote_surfaces::{RemoteActions, Strings};
use crate::shell::{Call, mutation_call};

const LISTING_COMMAND: &str = "search_list_files";

#[derive(Default)]
pub struct State {
    palette: Option<Palette>,
    keymap: Windows,
}

struct Listing {
    revision: u64,
    paths: Vec<String>,
}

/// The quick-open file listings (`projectFilesQueryOptions`): one `search_list_files` per project,
/// a fresh revision per accepted listing, and a failed listing that stays failed until the palette
/// observes the project again (`retry: 0`, refetched when the query is enabled anew).
#[derive(Default)]
pub struct ProjectFiles {
    listings: HashMap<ProjectId, Listing>,
    pending: BTreeMap<u32, ProjectId>,
    failed: HashSet<ProjectId>,
    observed: Option<ProjectId>,
    revision: u64,
}

impl ProjectFiles {
    pub fn call(project: &ProjectId) -> Call {
        Call {
            command: LISTING_COMMAND,
            args: json!({"projectId": project}),
        }
    }

    /// Records which project the palette observes and returns the one whose listing to request.
    pub fn observe(&mut self, project: Option<&ProjectId>) -> Option<ProjectId> {
        if self.observed.as_ref() != project {
            self.observed = project.cloned();
            self.failed.clear();
        }
        let project = project?;
        let is_known = self.listings.contains_key(project)
            || self.failed.contains(project)
            || self.pending.values().any(|pending| pending == project);
        (!is_known).then(|| project.clone())
    }

    pub fn sent(&mut self, seq: u32, project: ProjectId) {
        self.pending.insert(seq, project);
    }

    pub fn failed(&mut self, project: ProjectId) {
        self.failed.insert(project);
    }

    pub fn response(&mut self, seq: u32, result: &Result<ResponsePayload, Value>) -> bool {
        let Some(project) = self.pending.remove(&seq) else {
            return false;
        };
        let paths = match result {
            Ok(ResponsePayload::Json(value)) => serde_json::from_value(value.clone()).ok(),
            Ok(ResponsePayload::Binary(_)) | Err(_) => None,
        };
        match paths {
            Some(paths) => {
                self.revision = self.revision.saturating_add(1);
                self.listings.insert(
                    project,
                    Listing {
                        revision: self.revision,
                        paths,
                    },
                );
            }
            None => {
                self.failed.insert(project);
            }
        }
        true
    }

    /// Forgets listings the closed connection rejected, so the next observation asks again.
    pub fn disconnected(&mut self) {
        self.pending.clear();
    }

    pub fn index(&self, project: Option<&ProjectId>) -> FileIndex<'_> {
        let listing = project.and_then(|project| self.listings.get(project));
        FileIndex {
            root: None,
            paths: listing.map(|listing| listing.paths.as_slice()),
            revision: listing.map_or(0, |listing| listing.revision),
            is_pending: project
                .is_some_and(|project| listing.is_none() && !self.failed.contains(project)),
            is_refreshing: false,
        }
    }
}

impl State {
    pub fn palette_open(&self) -> bool {
        self.palette.as_ref().is_some_and(Palette::is_open)
    }

    #[cfg(feature = "inspection")]
    pub fn palette_inspection(&self) -> Option<&taide_native_ui::command_palette::Inspection> {
        self.palette.as_ref().map(Palette::inspection)
    }
}

impl State {
    pub fn prepare_palette(
        &mut self,
        theme: Option<&taide_model::theme::ResolvedTheme>,
        locale: Option<&taide_model::locale::ResolvedLocale>,
        is_mac: bool,
    ) {
        if self.palette.is_none()
            && let Some(theme) = theme
        {
            let collation = locale.map_or("en-US", |locale| locale.id.as_str());
            self.palette = Palette::new(theme, collation, is_mac).ok();
        }
    }

    pub fn open_palette(&mut self, context: &Context, entry: PaletteEntry) {
        if let Some(palette) = self.palette.as_mut() {
            palette.open(context, entry);
        }
    }

    fn show_palette(
        &mut self,
        context: &Context,
        snapshot: &ShellSnapshot,
        actions: &mut dyn RemoteActions,
        strings: &Strings,
    ) {
        let (Some(palette), Some(locale)) = (self.palette.as_mut(), strings.locale()) else {
            return;
        };
        let project = snapshot.focused_project().cloned();
        let active_tab = snapshot.focused_tab().cloned();
        let focused_pane = project
            .as_ref()
            .and_then(|project| snapshot.layouts.get(project))
            .map(|layout| layout.focused_pane.clone());
        let active_file = active_tab.as_ref().and_then(|tab| match &tab.kind {
            TabKind::File { path } => Some(path.as_str()),
            _ => None,
        });
        let root = project
            .as_ref()
            .and_then(|project| snapshot.project(project))
            .map(|project| project.root.as_str());
        let command_context = CommandContext {
            active_project: project.clone(),
            focused_shell_slot: snapshot.shell.focused.clone(),
            active_editor_actions: None,
            window: WindowKind::Main,
        };
        let observed = project.as_ref().filter(|_| palette.observes_files());
        actions.observe_project_files(observed);
        let files = FileIndex {
            root,
            ..actions.project_file_index(project.as_ref())
        };
        let allowed = remote_command_ids(&command_context);
        let Ok(output) = palette.show(
            context,
            Scope {
                locale,
                commands: &command_context,
                keymap_overrides: None,
                files,
                active_file,
                allowed_commands: Some(&allowed),
            },
            true,
        ) else {
            return;
        };
        match output.action {
            Some(Action::RunCommand(id)) => {
                if let Some(run) = registry()
                    .ok()
                    .and_then(|registry| registry.command(&id))
                    .and_then(|command| command.runnable(&command_context))
                {
                    self.run(context, actions, snapshot, project, active_tab, run);
                }
            }
            Some(Action::OpenFile(path)) => {
                if let Some(project) = project {
                    let title = path.rsplit('/').next().unwrap_or(&path).to_owned();
                    let args = json!({
                        "projectId": project,
                        "kind": TabKind::File { path },
                        "title": title,
                        "target": focused_pane,
                        "preview": true,
                    });
                    if let Err(error) = actions.invoke("layout_open_tab", args) {
                        actions.notify_error(taide_model::error::AppError::Internal(format!(
                            "layout_open_tab: {error:?}"
                        )));
                    }
                }
            }
            Some(Action::RevealLine(_)) | None => {}
        }
    }

    fn run(
        &mut self,
        context: &Context,
        actions: &mut dyn RemoteActions,
        snapshot: &ShellSnapshot,
        project: Option<taide_model::ids::ProjectId>,
        active_tab: Option<taide_model::layout::Tab>,
        run: Run,
    ) {
        let active_pane = project
            .as_ref()
            .and_then(|project| snapshot.layouts.get(project))
            .map(|layout| layout.focused_pane.clone());
        match run {
            Run::OpenPalette(entry) => self.open_palette(context, entry),
            Run::OpenSettingsTab => {
                if let Some(project) = project {
                    let args = json!({
                        "projectId": project,
                        "kind": TabKind::Settings,
                        "title": "settings.json",
                        "target": active_pane,
                        "preview": false,
                    });
                    if let Err(error) = actions.invoke("layout_open_tab", args) {
                        actions.notify_error(taide_model::error::AppError::Internal(format!(
                            "layout_open_tab: {error:?}"
                        )));
                    }
                }
            }
            Run::OpenSettingsFile => {
                if let Some(project) = project {
                    let args = json!({
                        "projectId": project,
                        "kind": TabKind::AppFile { target: taide_model::app::AppFileTarget::Settings },
                        "title": "settings.json",
                        "target": active_pane,
                        "preview": false,
                    });
                    if let Err(error) = actions.invoke("layout_open_tab", args) {
                        actions.notify_error(taide_model::error::AppError::Internal(format!(
                            "layout_open_tab: {error:?}"
                        )));
                    }
                }
            }
            Run::OpenKeybindingsEditor => {
                actions.open_keybindings(context);
            }
            Run::ReopenClosedTab => {
                if let Some(project) = project {
                    self.mutate(actions, ShellMutation::ReopenClosed(project));
                }
            }
            Run::CloseTab => {}
            Run::ToggleSidebar => {
                if let Some(project) = project.clone()
                    && let Some(layout) = snapshot.layouts.get(&project)
                {
                    self.mutate(
                        actions,
                        ShellMutation::SetSidebarCollapsed {
                            project,
                            collapsed: !layout.shell_view.sidebar_collapsed,
                        },
                    );
                }
            }
            Run::Split => {
                if let (Some(pane), Some(tab)) = (active_pane, active_tab) {
                    self.mutate(
                        actions,
                        ShellMutation::SplitTab {
                            pane,
                            edge: DropEdge::Right,
                            tab: tab.id,
                        },
                    );
                }
            }
            Run::ToggleZenMode => {
                let zen = snapshot.shell.window_chrome.zen;
                self.mutate(
                    actions,
                    ShellMutation::SetWindowChrome(WindowChromePatch {
                        zen: Some(!zen),
                        sidebar_rail_collapsed: None,
                    }),
                );
            }
            Run::CycleTab(direction) => {
                if let Some(tab) = cycle_tab(snapshot, direction) {
                    self.mutate(actions, ShellMutation::ActivateTab(tab));
                }
            }
            _ => {}
        }
    }

    pub fn execute(
        &mut self,
        context: &Context,
        actions: &mut dyn RemoteActions,
        snapshot: &ShellSnapshot,
        id: &str,
    ) {
        let command_context = context_for(snapshot);
        let Some(run) = registry()
            .ok()
            .and_then(|registry| registry.command(id))
            .and_then(|command| command.runnable(&command_context))
        else {
            return;
        };
        if !is_supported(&run) {
            return;
        }
        let project = snapshot.focused_project().cloned();
        let active_tab = snapshot.focused_tab().cloned();
        self.run(context, actions, snapshot, project, active_tab, run);
    }

    pub fn route_keymap(
        &mut self,
        context: &Context,
        events: &[egui::Event],
        snapshot: &ShellSnapshot,
        actions: &mut dyn RemoteActions,
        overrides: Option<&str>,
    ) {
        if self.palette_open() {
            return;
        }
        let scope = snapshot
            .focused_tab()
            .map(|tab| taide_native_ui::keymap::Context {
                editor: matches!(
                    tab.kind,
                    TabKind::File { .. } | TabKind::Untitled { .. } | TabKind::AppFile { .. }
                ),
                terminal: matches!(tab.kind, TabKind::Terminal { .. }),
            })
            .unwrap_or_default();
        let mut dispatched = Vec::new();
        for (index, event) in events.iter().enumerate() {
            if !matches!(event, egui::Event::Key { .. }) {
                continue;
            }
            let _ = self.keymap.route(
                Route {
                    context,
                    event,
                    index,
                    scope,
                    composing: false,
                    overrides,
                },
                |decision| {
                    if let Decision::Dispatch(id) = decision {
                        dispatched.push(id.clone());
                        true
                    } else {
                        false
                    }
                },
            );
        }
        for id in dispatched {
            self.execute(context, actions, snapshot, &id);
        }
    }

    fn mutate(&self, actions: &mut dyn RemoteActions, mutation: ShellMutation) {
        let call = mutation_call(&mutation);
        if let Err(error) = actions.invoke(call.command, call.args) {
            actions.notify_error(taide_model::error::AppError::Internal(format!(
                "{}: {error:?}",
                call.command
            )));
        }
    }
}

fn context_for(snapshot: &ShellSnapshot) -> CommandContext {
    CommandContext {
        active_project: snapshot.focused_project().cloned(),
        focused_shell_slot: snapshot.shell.focused.clone(),
        active_editor_actions: None,
        window: WindowKind::Main,
    }
}

fn is_supported(run: &Run) -> bool {
    matches!(
        run,
        Run::OpenPalette(_)
            | Run::OpenSettingsTab
            | Run::OpenSettingsFile
            | Run::OpenKeybindingsEditor
            | Run::ReopenClosedTab
            | Run::ToggleSidebar
            | Run::Split
            | Run::ToggleZenMode
            | Run::CycleTab(_)
    )
}

fn remote_command_ids(context: &CommandContext) -> HashSet<String> {
    registry()
        .map(|registry| {
            registry
                .commands()
                .iter()
                .filter(|command| {
                    command
                        .runnable(context)
                        .is_some_and(|run| is_supported(&run))
                })
                .map(|command| command.id.clone())
                .collect()
        })
        .unwrap_or_default()
}

fn cycle_tab(
    snapshot: &ShellSnapshot,
    direction: taide_native_ui::command_registry::TabCycle,
) -> Option<taide_model::ids::TabId> {
    let project = snapshot.focused_project()?;
    let layout = snapshot.layouts.get(project)?;
    let PaneNode::Leaf { tabs, active, .. } = focused_leaf(&layout.root, &layout.focused_pane)?
    else {
        return None;
    };
    if tabs.len() < 2 {
        return None;
    }
    let index = tabs
        .iter()
        .position(|tab| Some(&tab.id) == active.as_ref())?;
    let next = match direction {
        taide_native_ui::command_registry::TabCycle::Next => (index + 1) % tabs.len(),
        taide_native_ui::command_registry::TabCycle::Previous => {
            (index + tabs.len() - 1) % tabs.len()
        }
    };
    tabs.get(next).map(|tab| tab.id.clone())
}

fn focused_leaf<'a>(node: &'a PaneNode, focused: &PaneId) -> Option<&'a PaneNode> {
    match node {
        PaneNode::Leaf { id, .. } => (id == focused).then_some(node),
        PaneNode::Split { children, .. } => children
            .iter()
            .find_map(|child| focused_leaf(child, focused)),
    }
}

pub fn apply_intent(
    state: &mut State,
    actions: &mut dyn RemoteActions,
    _strings: &Strings,
    _snapshot: &ShellSnapshot,
    context: &Context,
    intent: Intent,
) {
    match intent {
        Intent::OpenPalette(entry) => state.open_palette(context, entry),
        Intent::OpenKeybindings => {
            actions.open_keybindings(context);
        }
    }
}

impl State {
    pub fn show(
        &mut self,
        context: &Context,
        snapshot: &ShellSnapshot,
        actions: &mut dyn RemoteActions,
        strings: &Strings,
    ) {
        self.show_palette(context, snapshot, actions, strings);
    }
}
