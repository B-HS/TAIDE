use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::Value;
use taide_model::ids::{ShellSlotId, TabId};
use taide_model::layout::{AuxWindowLayout, ClosedTab, PaneNode, ProjectLayout, SplitDir, Tab};
use taide_model::project::ShellSlotTree;

use super::*;
use crate::application::auxiliary_window_tests::{Viewports, install_viewports};
use crate::application::project_rail_tests::{
    Fixture, insert_project, isolated_state, launch, project_ref, step,
};
use crate::file_dialogs::{ProjectPathRequest, SaveRequest};
use crate::symbol_sidebar::View;
use taide_native_ui::command_registry::PaletteEntry;

type FolderRequests = Arc<Mutex<Vec<ProjectPathRequest>>>;
type SaveRequests = Arc<Mutex<Vec<SaveRequest>>>;

const DEFAULTS: &str = include_str!("../../taide-native-ui/src/keymap-defaults.json");
const DEADLINE: Duration = Duration::from_secs(10);
const SETTLE_FRAMES: usize = 4;
const HALF: f32 = 50.0;
const PROJECT_NAME: &str = "alpha";
const FILE_TEXT: &str = "synthetic\n";
const TYPED: &str = "typed";
const CAT_SHELL: &str = "/bin/cat";
const TERMINAL_TITLE: &str = "audit-terminal";
const LEFT_FILES: [&str; 3] = ["a.txt", "b.txt", "x.txt"];
const RIGHT_FILE: &str = "c.txt";
const BOTTOM_FILE: &str = "d.txt";
const CLOSED_FILE: &str = "e.txt";
const SENTINEL_KEY: &str = "toggle-sidebar";
const PICKED_FOLDER: &str = "picked";
const REBOUND_OPEN_FOLDER: &str = r#"[{"actionId":"open-folder","key":"y","mods":["mod"]}]"#;
const AUXILIARY_SLOT: u32 = 1;
const OPTION_TEXT: [(&str, &str); 1] = [("z", "Ω")];
const MAIN_WINDOW_ONLY: [&str; 2] = ["view.toggleProblems", "view.togglePanel"];
const MAIN_WINDOW_FILE: &str = "main.txt";
const SAVING_ROWS: [&str; 2] = ["save", "file.saveAll"];
const MAIN_WINDOW_SCREEN: [f32; 2] = [1000.0, 700.0];
const NAVIGATION_ROWS: [&str; 2] = ["navigation.back", "navigation.forward"];
const NAVIGATION_TARGET: &str = LEFT_FILES[1];
const NAVIGATION_LINE: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Focus {
    Nothing,
    Editor,
    Terminal,
    Palette,
    AuxiliaryEditor,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Start {
    Left,
    Right,
    Bottom,
}

#[derive(Clone, Copy, Debug)]
enum Neighbor {
    Next,
    Previous,
}

#[derive(Clone, Copy, Debug)]
enum Expect {
    Palette(&'static str),
    Keybindings,
    ClosesActive,
    TogglesSidebar,
    Shows(View),
    FindWidget,
    Splits,
    Activates(Neighbor),
    Reopens,
    Saves,
    ActivatesTerminal,
    LeavesTerminal,
    AddsTerminal,
    GrowsFont,
    ShrinksFont,
    TogglesZen,
    Focuses(Start),
    MovesActiveTo(Start),
    ClosesAll,
    PicksFolder,
    OpensSettings,
    TogglesWordWrap,
    TogglesProblems,
    OpensUntitled,
    AsksSavePath,
    MovesToNewWindow,
    ClosesWindow,
    EntersFullScreen,
    TogglesPin,
    Navigates(&'static str),
    TypesInPalette(&'static str),
    Unchanged,
}

#[derive(Clone, Debug, PartialEq)]
struct Leaf {
    id: PaneId,
    tabs: Vec<(TabId, bool)>,
    active: Option<TabId>,
}

#[derive(Clone, Debug, PartialEq)]
struct Probe {
    palette: Option<String>,
    keybindings: bool,
    overlay: egui::ViewportId,
    leaves: Vec<Leaf>,
    focused_pane: Option<PaneId>,
    collapsed: bool,
    view: View,
    find: bool,
    font: u32,
    zen: bool,
    disk: String,
    document: Option<String>,
    folder_requests: usize,
    settings: bool,
    word_wrap: bool,
    problems: bool,
    untitled: Vec<PaneId>,
    save_requests: usize,
    windows: Vec<(u32, Vec<TabId>)>,
    pinned: Vec<TabId>,
    window_commands: Vec<(egui::ViewportId, egui::ViewportCommand)>,
    main_window: Option<(Vec<Leaf>, bool, View)>,
}

struct Auxiliary {
    viewports: Rc<RefCell<Viewports>>,
    viewport: egui::ViewportId,
    explorer: ShellSlotId,
}

struct Scene {
    fixture: Fixture,
    context: egui::Context,
    project: ProjectId,
    slot: ShellSlotId,
    panes: [PaneId; 3],
    first_file: std::path::PathBuf,
    folder_requests: FolderRequests,
    save_requests: SaveRequests,
    auxiliary: Option<Auxiliary>,
    window_commands: Vec<(egui::ViewportId, egui::ViewportCommand)>,
}

fn expectation(id: &str, focus: Focus) -> (Start, Expect) {
    if focus == Focus::AuxiliaryEditor && MAIN_WINDOW_ONLY.contains(&id) {
        return (Start::Left, Expect::Unchanged);
    }
    if focus == Focus::AuxiliaryEditor {
        return expectation(id, Focus::Editor);
    }
    let terminal = focus == Focus::Terminal;
    let group = |start, expect| {
        if terminal {
            (Start::Left, Expect::Unchanged)
        } else {
            (start, expect)
        }
    };
    let left = |expect| (Start::Left, expect);
    match id {
        "quick-open" => left(Expect::Palette("")),
        "command-palette" => left(Expect::Palette(">")),
        "workspace-symbol" => left(Expect::Palette("#")),
        "close-tab" => left(Expect::ClosesActive),
        "toggle-sidebar" => left(Expect::TogglesSidebar),
        "find" if focus == Focus::Editor => left(Expect::FindWidget),
        "find" | "search" | "search-replace" => left(Expect::Shows(View::Search)),
        "explorer" => left(Expect::Shows(View::Files)),
        "git" => left(Expect::Shows(View::Git)),
        "split" => left(Expect::Splits),
        "tab-cycle-next" | "editor-next" => left(Expect::Activates(Neighbor::Next)),
        "tab-cycle-prev" | "editor-previous" => left(Expect::Activates(Neighbor::Previous)),
        "reopen-closed-tab" => left(Expect::Reopens),
        "save" if terminal => left(Expect::Unchanged),
        "save" => left(Expect::Saves),
        "toggle-terminal" if terminal => left(Expect::LeavesTerminal),
        "toggle-terminal" => left(Expect::ActivatesTerminal),
        "new-terminal" => left(Expect::AddsTerminal),
        "terminal-jump-to-previous-command" | "terminal-jump-to-next-command" => {
            left(Expect::Unchanged)
        }
        "font-size-up" => left(Expect::GrowsFont),
        "font-size-down" => left(Expect::ShrinksFont),
        "open-keybindings-editor" if matches!(focus, Focus::Nothing | Focus::Palette) => {
            left(Expect::Keybindings)
        }
        "toggle-zen-mode" if matches!(focus, Focus::Nothing | Focus::Palette) => {
            left(Expect::TogglesZen)
        }
        "open-keybindings-editor" | "toggle-zen-mode" => left(Expect::Unchanged),
        "close-all-tabs" if terminal => left(Expect::ClosesActive),
        "close-all-tabs" => left(Expect::ClosesAll),
        "focus-group-left" | "focus-group-1" => group(Start::Right, Expect::Focuses(Start::Left)),
        "focus-group-right" | "focus-group-2" => group(Start::Left, Expect::Focuses(Start::Right)),
        "focus-group-up" => group(Start::Bottom, Expect::Focuses(Start::Right)),
        "focus-group-down" | "focus-group-3" => group(Start::Left, Expect::Focuses(Start::Bottom)),
        "move-tab-to-group-left" => group(Start::Right, Expect::MovesActiveTo(Start::Left)),
        "move-tab-to-group-right" => group(Start::Left, Expect::MovesActiveTo(Start::Right)),
        "focus-group-4" | "focus-group-5" | "focus-group-6" | "focus-group-7" | "focus-group-8"
        | "focus-group-9" => left(Expect::Unchanged),
        "open-folder" => left(Expect::PicksFolder),
        "settings.open" => left(Expect::OpensSettings),
        "view.toggleWordWrap" if focus == Focus::Editor => left(Expect::TogglesWordWrap),
        "view.toggleWordWrap" if focus == Focus::Palette => {
            left(Expect::TypesInPalette(option_text("z")))
        }
        "view.toggleWordWrap" => left(Expect::Unchanged),
        "view.toggleProblems" | "view.togglePanel" => left(Expect::TogglesProblems),
        "file.newUntitled" => left(Expect::OpensUntitled),
        "file.saveAs" | "file.saveAll" if terminal => left(Expect::Unchanged),
        "file.saveAs" => left(Expect::AsksSavePath),
        "file.saveAll" => left(Expect::Saves),
        "tab.moveToNewWindow" => left(Expect::MovesToNewWindow),
        "window.close" => left(Expect::ClosesWindow),
        "window.toggleFullScreen" => left(Expect::EntersFullScreen),
        "tab.togglePin" if terminal => left(Expect::Unchanged),
        "tab.togglePin" => left(Expect::TogglesPin),
        "navigation.back" | "navigation.forward" if terminal => left(Expect::Unchanged),
        "navigation.back" | "navigation.forward" => left(Expect::Navigates(NAVIGATION_TARGET)),
        other => panic!("no audit expectation for {other}"),
    }
}

fn option_text(key: &str) -> &'static str {
    OPTION_TEXT
        .iter()
        .find(|(name, _)| *name == key)
        .map(|(_, text)| *text)
        .unwrap_or_else(|| panic!("no macOS option text for {key:?}"))
}

fn stage_events(stage: &Value) -> Vec<egui::Event> {
    let name = stage["key"].as_str().unwrap();
    let key = egui::Key::from_name(name)
        .or_else(|| egui::Key::from_name(&name.to_uppercase()))
        .unwrap_or_else(|| panic!("no egui key for {name:?}"));
    let has = |modifier: &str| {
        stage["mods"]
            .as_array()
            .unwrap()
            .iter()
            .any(|value| value.as_str() == Some(modifier))
    };
    let is_mac = cfg!(target_os = "macos");
    let modifiers = egui::Modifiers {
        alt: has("alt"),
        ctrl: has("ctrl") || has("mod") && !is_mac,
        shift: has("shift"),
        mac_cmd: has("mod") && is_mac,
        command: has("mod"),
    };
    let typed = if modifiers.is_none() && name.chars().count() == 1 {
        Some(egui::Event::Text(name.to_lowercase()))
    } else if is_mac && modifiers == egui::Modifiers::ALT {
        Some(egui::Event::Text(option_text(name).into()))
    } else {
        None
    };
    let mut events = key_events(key, modifiers);
    events.splice(1..1, typed);
    events
}

fn strokes(entry: &Value) -> Vec<Vec<egui::Event>> {
    std::iter::once(entry)
        .chain(entry.get("chord"))
        .map(stage_events)
        .collect()
}

fn default_strokes(id: &str) -> Vec<Vec<egui::Event>> {
    let entries: Vec<Value> = serde_json::from_str(DEFAULTS).unwrap();
    let entry = entries
        .iter()
        .find(|entry| entry["id"] == id)
        .unwrap_or_else(|| panic!("{id} has no default key"));
    strokes(entry)
}

fn press_default(application: &mut NativeApplication, context: &egui::Context, id: &str) {
    for stroke in default_strokes(id) {
        step(application, context, stroke);
    }
}

fn tab(root: &std::path::Path, name: &str) -> Tab {
    let path = root.join(name);
    std::fs::write(&path, FILE_TEXT).unwrap();
    Tab {
        id: TabId::new(),
        kind: TabKind::File {
            path: path.to_str().unwrap().into(),
        },
        title: name.into(),
        pinned: false,
        preview: false,
        dirty: false,
        view_state: None,
    }
}

fn scripted_picker(application: &mut NativeApplication, answer: Option<PathBuf>) -> FolderRequests {
    let requests = FolderRequests::default();
    let recorded = requests.clone();
    application.shell_state.project_path_picker = Arc::new(move |_, request| {
        recorded.lock().unwrap().push(request);
        answer.clone()
    });
    requests
}

fn scripted_save_picker(
    application: &mut NativeApplication,
    answers: Vec<Option<PathBuf>>,
) -> SaveRequests {
    let requests = SaveRequests::default();
    let recorded = requests.clone();
    let answers = Mutex::new(answers.into_iter());
    application.editor_state.save_picker = Arc::new(move |_, request| {
        recorded.lock().unwrap().push(request);
        answers.lock().unwrap().next().flatten()
    });
    requests
}

fn untitled_panes(node: &PaneNode, panes: &mut Vec<PaneId>) {
    match node {
        PaneNode::Leaf { id, tabs, .. } => panes.extend(
            tabs.iter()
                .filter(|tab| matches!(tab.kind, TabKind::Untitled { .. }))
                .map(|_| id.clone()),
        ),
        PaneNode::Split { children, .. } => children
            .iter()
            .for_each(|child| untitled_panes(child, panes)),
    }
}

fn leaf(id: &PaneId, tabs: Vec<Tab>) -> PaneNode {
    PaneNode::Leaf {
        id: id.clone(),
        active: tabs.first().map(|tab| tab.id.clone()),
        tabs,
    }
}

fn launch_scene(focus: Focus, start: Start) -> Scene {
    let directory = std::env::temp_dir()
        .canonicalize()
        .unwrap()
        .join(format!("taide-native-shortcut-audit-{}", ProjectId::new()));
    std::fs::create_dir_all(directory.join("data")).unwrap();
    let mut fixture = Fixture {
        directory,
        application: None,
    };
    let root = fixture.directory.join(PROJECT_NAME);
    std::fs::create_dir_all(&root).unwrap();
    let state = isolated_state(fixture.directory.join("data"));
    let project = ProjectId::new();
    insert_project(&state, &project, &root, PROJECT_NAME, false);
    let panes = [PaneId::new(), PaneId::new(), PaneId::new()];
    let mut left = LEFT_FILES
        .iter()
        .map(|name| tab(&root, name))
        .collect::<Vec<_>>();
    if focus == Focus::Terminal {
        left.insert(
            0,
            Tab {
                id: TabId::new(),
                kind: TabKind::Terminal {
                    session_id: String::new(),
                    cwd: None,
                },
                title: TERMINAL_TITLE.into(),
                pinned: false,
                preview: false,
                dirty: false,
                view_state: None,
            },
        );
    }
    {
        let mut layouts = state.layouts.write();
        let layout = layouts.get_mut(&project).unwrap();
        let tree = PaneNode::Split {
            id: PaneId::new(),
            dir: SplitDir::Vertical,
            children: vec![
                PaneNode::Split {
                    id: PaneId::new(),
                    dir: SplitDir::Horizontal,
                    children: vec![
                        leaf(&panes[0], left),
                        leaf(&panes[1], vec![tab(&root, RIGHT_FILE)]),
                    ],
                    sizes: vec![HALF, HALF],
                },
                leaf(&panes[2], vec![tab(&root, BOTTOM_FILE)]),
            ],
            sizes: vec![HALF, HALF],
        };
        if focus == Focus::AuxiliaryEditor {
            let main_pane = PaneId::new();
            layout.root = leaf(&main_pane, vec![tab(&root, MAIN_WINDOW_FILE)]);
            layout.focused_pane = main_pane;
            layout.auxiliary_windows = vec![AuxWindowLayout {
                slot: AUXILIARY_SLOT,
                root: tree,
                focused_pane: panes[start as usize].clone(),
            }];
        } else {
            layout.root = tree;
            layout.focused_pane = panes[start as usize].clone();
        }
        layout.closed_tabs = vec![ClosedTab {
            tab: tab(&root, CLOSED_FILE),
            pane_id: panes[0].clone(),
            index: 0,
        }];
    }
    let slot = ShellSlotId::new();
    {
        let mut session = state.session.write();
        session.projects = vec![project_ref(&project, &root, PROJECT_NAME)];
        session.active_project = Some(project.clone());
        session.shell_slots = Some(ShellSlotTree::Leaf {
            slot_id: slot.clone(),
            project_id: project.clone(),
        });
        session.focused_shell_slot = Some(slot.clone());
    }
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    application.services.state.settings.write().shell_override = Some(CAT_SHELL.into());
    let folder_requests = scripted_picker(application, None);
    let save_requests = scripted_save_picker(application, Vec::new());
    let auxiliary = (focus == Focus::AuxiliaryEditor).then(|| {
        let window = application
            .shell_state
            .auxiliary_windows
            .find(&project, AUXILIARY_SLOT)
            .expect("the auxiliary window is restored");
        Auxiliary {
            viewports: install_viewports(&context),
            viewport: window.viewport,
            explorer: window.explorer.clone(),
        }
    });
    Scene {
        fixture,
        context,
        project,
        slot,
        panes,
        first_file: root.join(LEFT_FILES[0]),
        folder_requests,
        save_requests,
        auxiliary,
        window_commands: Vec::new(),
    }
}

fn window_commands(output: &egui::FullOutput) -> Vec<(egui::ViewportId, egui::ViewportCommand)> {
    output
        .viewport_output
        .iter()
        .flat_map(|(viewport, output)| {
            output
                .commands
                .iter()
                .filter(|command| {
                    matches!(
                        command,
                        egui::ViewportCommand::Close | egui::ViewportCommand::Fullscreen(_)
                    )
                })
                .map(|command| (*viewport, command.clone()))
        })
        .collect()
}

fn collect_leaves(node: &PaneNode, leaves: &mut Vec<Leaf>) {
    match node {
        PaneNode::Leaf { id, tabs, active } => leaves.push(Leaf {
            id: id.clone(),
            tabs: tabs
                .iter()
                .map(|tab| (tab.id.clone(), matches!(tab.kind, TabKind::Terminal { .. })))
                .collect(),
            active: active.clone(),
        }),
        PaneNode::Split { children, .. } => children
            .iter()
            .for_each(|child| collect_leaves(child, leaves)),
    }
}

impl Scene {
    fn application(&mut self) -> &mut NativeApplication {
        self.fixture.application.as_mut().unwrap()
    }

    fn step(&mut self, events: Vec<egui::Event>) {
        let context = self.context.clone();
        let Some((viewports, viewport)) = self
            .auxiliary
            .as_ref()
            .map(|auxiliary| (auxiliary.viewports.clone(), auxiliary.viewport))
        else {
            let output = step(self.application(), &context, events);
            self.window_commands.extend(window_commands(&output));
            return;
        };
        viewports.borrow_mut().events.insert(viewport, events);
        let application = self.application();
        eframe::App::logic(application, &context, &mut eframe::Frame::_new_kittest());
        let mut output = context.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(MAIN_WINDOW_SCREEN[0], MAIN_WINDOW_SCREEN[1]),
                )),
                focused: false,
                viewports: [egui::ViewportId::ROOT, viewport]
                    .into_iter()
                    .map(|id| (id, egui::ViewportInfo::default()))
                    .collect(),
                ..Default::default()
            },
            |ui| eframe::App::ui(application, ui, &mut eframe::Frame::_new_kittest()),
        );
        output.textures_delta.clear();
        self.window_commands.extend(window_commands(&output));
    }

    fn window_viewport(&self) -> egui::ViewportId {
        self.auxiliary
            .as_ref()
            .map_or(egui::ViewportId::ROOT, |auxiliary| auxiliary.viewport)
    }

    fn window_tree<'layout>(
        &self,
        layout: &'layout ProjectLayout,
    ) -> Option<(&'layout PaneNode, &'layout PaneId)> {
        if self.auxiliary.is_none() {
            return Some((&layout.root, &layout.focused_pane));
        }
        layout
            .auxiliary_windows
            .iter()
            .find(|window| window.slot == AUXILIARY_SLOT)
            .map(|window| (&window.root, &window.focused_pane))
    }

    fn settle(&mut self) {
        for _ in 0..SETTLE_FRAMES {
            self.step(Vec::new());
        }
    }

    fn wait(&mut self, ready: impl Fn(&Scene) -> bool) -> bool {
        let deadline = Instant::now() + DEADLINE;
        loop {
            self.step(Vec::new());
            if ready(self) {
                return true;
            }
            if Instant::now() >= deadline {
                return false;
            }
            crate::idle_step::idle(&self.context);
        }
    }

    fn focus_tree(&mut self) -> egui::Id {
        assert!(
            self.wait(|scene| {
                let application = scene.fixture.application.as_ref().unwrap();
                scene.is_editor_focused(Start::Left)
                    && application
                        .explorer_search_state
                        .trees
                        .contains_key(&scene.project)
            }),
            "the editor and the explorer never settled"
        );
        let tree = egui::Id::new(("native-tree-focus", &self.project));
        self.context.memory_mut(|memory| memory.request_focus(tree));
        assert!(
            self.wait(|scene| scene.context.memory(|memory| memory.has_focus(tree))),
            "the explorer tree never took keyboard focus"
        );
        tree
    }

    fn probe(&self) -> Probe {
        let application = self.fixture.application.as_ref().unwrap();
        let state = &application.services.state;
        let layouts = state.layouts.read();
        let layout = &layouts[&self.project];
        let window = self.window_tree(layout);
        let mut leaves = Vec::new();
        let mut untitled = Vec::new();
        if let Some((root, _)) = window {
            collect_leaves(root, &mut leaves);
            untitled_panes(root, &mut untitled);
        }
        let palette = &application.commands_state.palette;
        let sidebars = &application.explorer_search_state.symbol_sidebars;
        let main_view = sidebars.view(&self.slot);
        let main_window = self.auxiliary.as_ref().map(|_| {
            let mut main_leaves = Vec::new();
            collect_leaves(&layout.root, &mut main_leaves);
            (main_leaves, layout.shell_view.sidebar_collapsed, main_view)
        });
        let (collapsed, view) = match &self.auxiliary {
            Some(auxiliary) => (
                !application
                    .shell_state
                    .auxiliary_windows
                    .find(&self.project, AUXILIARY_SLOT)
                    .is_some_and(|window| window.is_explorer_open),
                sidebars.view(&auxiliary.explorer),
            ),
            None => (layout.shell_view.sidebar_collapsed, main_view),
        };
        Probe {
            palette: palette
                .is_open()
                .then(|| palette.inspection().query.clone()),
            keybindings: application.commands_state.keybindings.is_open(),
            overlay: application.shell_state.overlay_viewport,
            leaves,
            focused_pane: window.map(|(_, focused)| focused.clone()),
            collapsed,
            view,
            find: application
                .editor_state
                .editor_find
                .values()
                .any(|find| find.visible),
            font: state.settings.read().editor_font_size,
            zen: state.session.read().window_chrome.zen,
            disk: std::fs::read_to_string(&self.first_file).unwrap_or_default(),
            document: self.first_file.to_str().and_then(|path| {
                let document = application.files.get(path)?.id;
                let snapshot = application.store.documents().snapshot(document).ok()?;
                Some(snapshot.rope.to_string())
            }),
            folder_requests: self.folder_requests.lock().unwrap().len(),
            settings: window.is_some_and(|(root, _)| {
                crate::tabs::tabs_in(root)
                    .into_iter()
                    .any(|tab| tab.kind == TabKind::Settings)
            }),
            word_wrap: state.settings.read().editor_word_wrap,
            problems: application.editor_state.problems.is_open(&self.slot),
            untitled,
            save_requests: self.save_requests.lock().unwrap().len(),
            windows: layout
                .auxiliary_windows
                .iter()
                .map(|window| {
                    let tabs = crate::tabs::tabs_in(&window.root)
                        .into_iter()
                        .map(|tab| tab.id.clone())
                        .collect();
                    (window.slot, tabs)
                })
                .collect(),
            pinned: std::iter::once(&layout.root)
                .chain(layout.auxiliary_windows.iter().map(|window| &window.root))
                .flat_map(crate::tabs::tabs_in)
                .filter(|tab| tab.pinned)
                .map(|tab| tab.id.clone())
                .collect(),
            window_commands: self.window_commands.clone(),
            main_window,
        }
    }

    fn start_leaf<'probe>(&self, probe: &'probe Probe, start: Start) -> Option<&'probe Leaf> {
        let pane = &self.panes[start as usize];
        probe.leaves.iter().find(|leaf| &leaf.id == pane)
    }

    fn is_editor_focused(&self, start: Start) -> bool {
        let probe = self.probe();
        let active = self
            .start_leaf(&probe, start)
            .and_then(|leaf| leaf.active.clone());
        let application = self.fixture.application.as_ref().unwrap();
        let is_start_tab = |(pane, tab): &(PaneId, TabId)| {
            pane == &self.panes[start as usize] && Some(tab) == active.as_ref()
        };
        if let Some(auxiliary) = &self.auxiliary {
            return application
                .shell_state
                .auxiliary_windows
                .focused_editor(auxiliary.viewport)
                .is_some_and(|focused| is_start_tab(&focused));
        }
        application
            .editor_state
            .focused
            .as_ref()
            .is_some_and(is_start_tab)
            && self.context.memory(|memory| memory.focused()).is_some()
    }

    fn auxiliary_editor_target(&self, start: Start) -> Option<egui::Id> {
        let viewport = self.auxiliary.as_ref()?.viewport;
        let probe = self.probe();
        let active = self.start_leaf(&probe, start)?.active.clone()?;
        let pane = &self.panes[start as usize];
        let application = self.fixture.application.as_ref().unwrap();
        application
            .editor_state
            .editor_keymap_targets
            .iter()
            .find_map(|((target, id), (view, _))| {
                let key = &application.store.views().get(*view)?.key;
                (*target == viewport && &key.pane == pane && key.tab == active).then_some(*id)
            })
    }

    fn is_terminal_focused(&self) -> bool {
        self.fixture
            .application
            .as_ref()
            .unwrap()
            .terminal_agent_state
            .option_as_alt
            .get(&egui::ViewportId::ROOT)
            .is_some_and(|state| state.is_wanted)
    }

    fn is_first_file_dirty(&self) -> bool {
        let probe = self.probe();
        let application = self.fixture.application.as_ref().unwrap();
        let layouts = application.services.state.layouts.read();
        let active = self
            .start_leaf(&probe, Start::Left)
            .and_then(|leaf| leaf.active.clone());
        self.window_tree(&layouts[&self.project])
            .is_some_and(|(root, _)| {
                crate::tabs::tabs_in(root)
                    .into_iter()
                    .any(|tab| Some(&tab.id) == active.as_ref() && tab.dirty)
            })
    }

    fn holds(&self, expect: Expect, start: Start, before: &Probe, after: &Probe) -> bool {
        let start_before = self.start_leaf(before, start);
        let start_after = self.start_leaf(after, start);
        let active_before = start_before.and_then(|leaf| leaf.active.clone());
        let tab_count = |probe: &Probe| {
            probe
                .leaves
                .iter()
                .map(|leaf| leaf.tabs.len())
                .sum::<usize>()
        };
        let terminals = |probe: &Probe| {
            probe
                .leaves
                .iter()
                .flat_map(|leaf| &leaf.tabs)
                .filter(|(_, is_terminal)| *is_terminal)
                .count()
        };
        let active_is_terminal = |leaf: &Leaf| {
            leaf.tabs
                .iter()
                .any(|(id, is_terminal)| *is_terminal && Some(id) == leaf.active.as_ref())
        };
        let is_overlay_here = after.overlay == self.window_viewport();
        match expect {
            Expect::Palette(query) => after.palette.as_deref() == Some(query) && is_overlay_here,
            Expect::Keybindings => after.keybindings && is_overlay_here,
            Expect::ClosesActive => start_after.is_none_or(|leaf| {
                !leaf
                    .tabs
                    .iter()
                    .any(|(id, _)| Some(id) == active_before.as_ref())
            }),
            Expect::TogglesSidebar => after.collapsed != before.collapsed,
            Expect::Shows(view) => after.view == view,
            Expect::FindWidget => after.find,
            Expect::Splits => after.leaves.len() == before.leaves.len() + 1,
            Expect::Activates(neighbor) => {
                let target = start_before.and_then(|leaf| {
                    let count = leaf.tabs.len();
                    let current = leaf
                        .tabs
                        .iter()
                        .position(|(id, _)| Some(id) == leaf.active.as_ref())?;
                    let index = match neighbor {
                        Neighbor::Next => (current + 1) % count,
                        Neighbor::Previous => (current + count - 1) % count,
                    };
                    leaf.tabs.get(index)
                });
                start_after.and_then(|leaf| leaf.active.as_ref()) == target.map(|(id, _)| id)
            }
            Expect::Reopens => tab_count(after) == tab_count(before) + 1,
            Expect::Saves => after.disk != before.disk,
            Expect::ActivatesTerminal => start_after.is_some_and(active_is_terminal),
            Expect::LeavesTerminal => {
                start_after.is_some_and(|leaf| leaf.active.is_some() && !active_is_terminal(leaf))
            }
            Expect::AddsTerminal => terminals(after) == terminals(before) + 1,
            Expect::GrowsFont => after.font > before.font,
            Expect::ShrinksFont => after.font < before.font,
            Expect::TogglesZen => after.zen != before.zen,
            Expect::Focuses(target) => {
                after.focused_pane.as_ref() == Some(&self.panes[target as usize])
            }
            Expect::MovesActiveTo(target) => after
                .leaves
                .iter()
                .find(|leaf| leaf.id == self.panes[target as usize])
                .is_some_and(|leaf| {
                    leaf.tabs
                        .iter()
                        .any(|(id, _)| Some(id) == active_before.as_ref())
                }),
            Expect::ClosesAll => start_after.is_none_or(|leaf| leaf.tabs.is_empty()),
            Expect::PicksFolder => after.folder_requests == before.folder_requests + 1,
            Expect::OpensSettings => after.settings && !before.settings,
            Expect::TogglesWordWrap => {
                after.word_wrap != before.word_wrap && after.document == before.document
            }
            Expect::TogglesProblems => after.problems != before.problems,
            Expect::OpensUntitled => {
                let pane = &self.panes[start as usize];
                let in_start = |probe: &Probe| {
                    probe
                        .untitled
                        .iter()
                        .filter(|untitled| *untitled == pane)
                        .count()
                };
                let is_new_active = start_after
                    .and_then(|leaf| leaf.active.as_ref())
                    .is_some_and(|active| {
                        start_before
                            .is_none_or(|leaf| !leaf.tabs.iter().any(|(id, _)| id == active))
                    });
                after.untitled.len() == before.untitled.len() + 1
                    && in_start(after) == in_start(before) + 1
                    && is_new_active
            }
            Expect::AsksSavePath => after.save_requests == before.save_requests + 1,
            Expect::MovesToNewWindow => active_before.as_ref().is_some_and(|moved| {
                after.windows.len() == before.windows.len() + 1
                    && after.windows.iter().any(|(slot, tabs)| {
                        !before.windows.iter().any(|(old, _)| old == slot)
                            && tabs.as_slice() == std::slice::from_ref(moved)
                    })
            }),
            Expect::ClosesWindow => {
                after.window_commands[before.window_commands.len()..]
                    == [(self.window_viewport(), egui::ViewportCommand::Close)]
            }
            Expect::EntersFullScreen => {
                after.window_commands[before.window_commands.len()..]
                    == [(
                        self.window_viewport(),
                        egui::ViewportCommand::Fullscreen(true),
                    )]
            }
            Expect::TogglesPin => active_before.as_ref().is_some_and(|pinned| {
                !before.pinned.contains(pinned)
                    && after.pinned.contains(pinned)
                    && after.pinned.len() == before.pinned.len() + 1
            }),
            Expect::Navigates(name) => {
                let path = self.first_file.with_file_name(name);
                let application = self.fixture.application.as_ref().unwrap();
                let layouts = application.services.state.layouts.read();
                let active = start_after.and_then(|leaf| leaf.active.as_ref());
                self.window_tree(&layouts[&self.project])
                    .is_some_and(|(root, _)| {
                        crate::tabs::tabs_in(root).into_iter().any(|tab| {
                            Some(&tab.id) == active
                                && matches!(&tab.kind, TabKind::File { path: candidate } if std::path::Path::new(candidate) == path)
                        })
                    })
            }
            Expect::TypesInPalette(text) => {
                after.palette
                    == before
                        .palette
                        .as_ref()
                        .map(|query| format!("{query}{text}"))
                    && after.word_wrap == before.word_wrap
            }
            Expect::Unchanged => unreachable!("an unchanged row is judged by its sentinel"),
        }
    }
}

fn prepare(scene: &mut Scene, focus: Focus, start: Start, id: &str) -> Result<(), String> {
    scene.settle();
    if let Some((viewports, viewport)) = scene
        .auxiliary
        .as_ref()
        .map(|auxiliary| (auxiliary.viewports.clone(), auxiliary.viewport))
    {
        if !scene.wait(|scene| scene.auxiliary_editor_target(start).is_some()) {
            return Err("the auxiliary editor never registered its keymap target".into());
        }
        let editor = scene.auxiliary_editor_target(start).unwrap();
        viewports.borrow_mut().focus.insert(viewport, editor);
    }
    if focus == Focus::Terminal {
        if !scene.wait(Scene::is_terminal_focused) {
            return Err("terminal never took keyboard focus".into());
        }
    } else if !scene.wait(|scene| scene.is_editor_focused(start)) {
        return Err("editor never took keyboard focus".into());
    }
    let project = scene.project.clone();
    let explorer = scene.auxiliary.as_ref().map_or_else(
        || scene.slot.clone(),
        |auxiliary| auxiliary.explorer.clone(),
    );
    scene
        .application()
        .explorer_search_state
        .symbol_sidebars
        .entry(&project, &explorer)
        .view = View::Outline;
    if SAVING_ROWS.contains(&id) && focus != Focus::Terminal {
        scene.step(vec![egui::Event::Text(TYPED.into())]);
        if !scene.wait(Scene::is_first_file_dirty) {
            return Err("typing never dirtied the file".into());
        }
    }
    if focus == Focus::Palette {
        let entry = if id == "command-palette" {
            PaletteEntry::Files
        } else {
            PaletteEntry::Commands
        };
        let context = scene.context.clone();
        let editor_focus = context.memory(|memory| memory.focused());
        scene
            .application()
            .commands_state
            .palette
            .open(&context, entry);
        if !scene.wait(|scene| {
            let focused = scene.context.memory(|memory| memory.focused());
            scene.probe().palette.is_some() && focused.is_some() && focused != editor_focus
        }) {
            return Err("the palette input never took keyboard focus".into());
        }
    }
    if focus == Focus::Nothing {
        let focused = scene.context.memory(|memory| memory.focused());
        if let Some(focused) = focused {
            scene
                .context
                .memory_mut(|memory| memory.surrender_focus(focused));
        }
        scene.settle();
        if scene.context.memory(|memory| memory.focused()).is_some() {
            return Err("a widget took keyboard focus back".into());
        }
    }
    scene.settle();
    if NAVIGATION_ROWS.contains(&id) {
        seed_navigation(scene, id == NAVIGATION_ROWS[1]);
    }
    Ok(())
}

fn seed_navigation(scene: &mut Scene, is_forward: bool) {
    let location = |name: &str| crate::navigation_history::Location {
        project: scene.project.clone(),
        path: scene
            .first_file
            .with_file_name(name)
            .to_str()
            .unwrap()
            .into(),
        line: NAVIGATION_LINE,
        column: NAVIGATION_LINE,
    };
    let (start, target) = (location(LEFT_FILES[0]), location(NAVIGATION_TARGET));
    let viewport = scene.window_viewport();
    let now = Instant::now();
    let history = scene.application().navigation.history(viewport);
    let settle = crate::navigation_history::Cause::Settle;
    if !is_forward {
        history.record(target, settle, now);
        history.record(start, settle, now);
        return;
    }
    history.record(start.clone(), settle, now);
    history.record(target, settle, now);
    history.go(crate::navigation_history::Direction::Back, now);
    history.record(start, crate::navigation_history::Cause::Jump, now);
}

fn audit_row(focus: Focus, entry: &Value, sentinel: &Value) -> Result<(), String> {
    let id = entry["id"].as_str().unwrap();
    let (start, expect) = expectation(id, focus);
    let mut scene = launch_scene(focus, start);
    prepare(&mut scene, focus, start, id)?;
    let before = scene.probe();
    for stroke in strokes(entry) {
        scene.step(stroke);
    }
    if let Expect::Unchanged = expect {
        for stroke in strokes(sentinel) {
            scene.step(stroke);
        }
        let flipped = scene.wait(|scene| scene.probe().collapsed != before.collapsed);
        let after = scene.probe();
        let unchanged = Probe {
            collapsed: before.collapsed,
            ..after.clone()
        };
        return if flipped && unchanged == before {
            Ok(())
        } else {
            Err(format!(
                "expected no effect, sentinel flipped={flipped}\nbefore={before:?}\nafter={after:?}"
            ))
        };
    }
    let held = scene.wait(|scene| scene.holds(expect, start, &before, &scene.probe()));
    let after = scene.probe();
    if held && after.main_window == before.main_window {
        return Ok(());
    }
    Err(format!(
        "expected {expect:?} only in this window, held={held}\nbefore={before:?}\nafter={after:?}"
    ))
}

fn audit(focus: Focus) {
    let entries: Vec<Value> = serde_json::from_str(DEFAULTS).unwrap();
    let sentinel = entries
        .iter()
        .find(|entry| entry["id"] == SENTINEL_KEY)
        .unwrap()
        .clone();
    let failures = entries
        .iter()
        .filter_map(|entry| {
            audit_row(focus, entry, &sentinel)
                .err()
                .map(|reason| format!("{} ({focus:?}): {reason}", entry["id"]))
        })
        .collect::<Vec<_>>();
    assert!(
        failures.is_empty(),
        "{} of {} shortcuts failed:\n{}",
        failures.len(),
        entries.len(),
        failures.join("\n\n")
    );
}

fn command(shift: bool) -> egui::Modifiers {
    let is_mac = cfg!(target_os = "macos");
    egui::Modifiers {
        alt: false,
        ctrl: !is_mac,
        shift,
        mac_cmd: is_mac,
        command: true,
    }
}

fn key_events(key: egui::Key, modifiers: egui::Modifiers) -> Vec<egui::Event> {
    [true, false]
        .into_iter()
        .map(|pressed| egui::Event::Key {
            key,
            physical_key: Some(key),
            pressed,
            repeat: false,
            modifiers,
        })
        .collect()
}

#[test]
fn 실제_app은_원본에_없는_화면_배율_키로_전체_ui를_확대하거나_축소하지_않는다() {
    for focus in [Focus::Nothing, Focus::Editor] {
        let mut scene = launch_scene(focus, Start::Left);
        prepare(&mut scene, focus, Start::Left, "").unwrap();
        let zoom = scene.context.zoom_factor();
        let font = scene.probe().font;
        for (key, shift) in [
            (egui::Key::Plus, true),
            (egui::Key::Num0, false),
            (egui::Key::Equals, true),
        ] {
            scene.step(key_events(key, command(shift)));
            scene.settle();
            assert_eq!(scene.context.zoom_factor(), zoom, "{focus:?} {key:?}");
        }
        assert_eq!(scene.probe().font, font, "{focus:?}");
        let sentinel = scene.probe().font;
        scene.step(key_events(egui::Key::Equals, command(false)));
        assert!(
            scene.wait(|scene| scene.probe().font > sentinel),
            "{focus:?}: the app font key still grows the editor font"
        );
        assert_eq!(scene.context.zoom_factor(), zoom, "{focus:?}");
    }
}

#[test]
fn 실제_app은_재지정한_자동완성_키로만_제안을_열고_옛_기본_키는_무시한다() {
    const REBOUND: &str =
        r#"[{"actionId":"monaco.editor.action.triggerSuggest","key":"y","mods":["mod"]}]"#;
    let mut scene = launch_scene(Focus::Editor, Start::Left);
    prepare(&mut scene, Focus::Editor, Start::Left, "").unwrap();
    let path = scene.first_file.to_str().unwrap().to_owned();
    let application = scene.application();
    let document = application.files[&path].id;
    let view = application
        .store
        .views()
        .for_document(document)
        .next()
        .unwrap()
        .id;
    application.services.state.settings.write().keymap_overrides = Some(REBOUND.into());
    let requested = |scene: &Scene| {
        let application = scene.fixture.application.as_ref().unwrap();
        application
            .editor_state
            .editor_completion
            .request(&application.store, view)
            .is_some()
    };
    scene.settle();
    scene.step(key_events(egui::Key::Space, egui::Modifiers::CTRL));
    scene.settle();
    assert!(
        !requested(&scene),
        "the old default still opens suggestions"
    );
    scene.step(key_events(egui::Key::Y, command(false)));
    assert!(
        scene.wait(requested),
        "the rebound key never opened suggestions"
    );
}

#[test]
fn 실제_app은_자동완성_기본_키_cmd_i에_ctrl이_더해진_키로는_제안을_열지_않는다() {
    let mut scene = launch_scene(Focus::Editor, Start::Left);
    prepare(&mut scene, Focus::Editor, Start::Left, "").unwrap();
    let path = scene.first_file.to_str().unwrap().to_owned();
    let application = scene.application();
    let document = application.files[&path].id;
    let view = application
        .store
        .views()
        .for_document(document)
        .next()
        .unwrap()
        .id;
    let requested = |scene: &Scene| {
        let application = scene.fixture.application.as_ref().unwrap();
        application
            .editor_state
            .editor_completion
            .request(&application.store, view)
            .is_some()
    };
    scene.settle();
    scene.step(key_events(
        egui::Key::I,
        egui::Modifiers {
            ctrl: true,
            ..command(false)
        },
    ));
    scene.settle();
    assert!(
        !requested(&scene),
        "a key Monaco does not bind still opens suggestions"
    );
    scene.step(key_events(egui::Key::Space, egui::Modifiers::CTRL));
    assert!(
        scene.wait(requested),
        "the default key never opened suggestions"
    );
}

fn launch_without_projects(name: &str) -> (Fixture, egui::Context) {
    let directory = std::env::temp_dir()
        .canonicalize()
        .unwrap()
        .join(format!("taide-native-shortcut-{name}-{}", ProjectId::new()));
    std::fs::create_dir_all(directory.join("data")).unwrap();
    let mut fixture = Fixture {
        directory,
        application: None,
    };
    let state = isolated_state(fixture.directory.join("data"));
    let context = launch(&mut fixture, state);
    (fixture, context)
}

fn step_until(
    application: &mut NativeApplication,
    context: &egui::Context,
    phase: &str,
    ready: impl Fn(&NativeApplication) -> bool,
) {
    let deadline = Instant::now() + DEADLINE;
    loop {
        step(application, context, Vec::new());
        if ready(application) {
            return;
        }
        assert!(Instant::now() < deadline, "phase={phase}");
        crate::idle_step::idle(context);
    }
}

#[test]
fn 실제_app_프로젝트가_없을_때_cmd_o는_폴더_고르기를_요청하고_고른_폴더를_연다() {
    let (mut fixture, context) = launch_without_projects("open-folder");
    let folder = fixture.directory.join(PICKED_FOLDER);
    std::fs::create_dir_all(&folder).unwrap();
    let application = fixture.application.as_mut().unwrap();
    let requests = scripted_picker(application, Some(folder.clone()));
    for _ in 0..SETTLE_FRAMES {
        step(application, &context, Vec::new());
    }
    step(
        application,
        &context,
        key_events(egui::Key::O, command(false)),
    );
    step_until(
        application,
        &context,
        "the picked folder opens as a project",
        |application| {
            application
                .services
                .state
                .projects
                .read()
                .values()
                .any(|project| std::path::Path::new(&project.root) == folder)
        },
    );
    assert_eq!(*requests.lock().unwrap(), vec![ProjectPathRequest::Folder]);
}

#[test]
fn 실제_app은_재지정한_폴더_열기_키로만_폴더_고르기를_요청하고_키바인딩_편집기에_추가한_행을_보인다()
 {
    let (mut fixture, context) = launch_without_projects("open-folder-rebound");
    let application = fixture.application.as_mut().unwrap();
    let requests = scripted_picker(application, None);
    application.services.state.settings.write().keymap_overrides = Some(REBOUND_OPEN_FOLDER.into());
    for _ in 0..SETTLE_FRAMES {
        step(application, &context, Vec::new());
    }
    step(
        application,
        &context,
        key_events(egui::Key::O, command(false)),
    );
    step(
        application,
        &context,
        key_events(egui::Key::Y, command(false)),
    );
    let observed = requests.clone();
    step_until(
        application,
        &context,
        "the rebound key requests a folder",
        move |_| !observed.lock().unwrap().is_empty(),
    );
    assert_eq!(*requests.lock().unwrap(), vec![ProjectPathRequest::Folder]);
    for key in [egui::Key::K, egui::Key::S] {
        step(application, &context, key_events(key, command(false)));
    }
    step_until(
        application,
        &context,
        "the keybinding editor opens",
        |application| application.commands_state.keybindings.is_open(),
    );
    let visible = application
        .commands_state
        .keybindings
        .inspection_visible_row_ids(&application.locale);
    for addition in taide_native_ui::keymap::NATIVE_ADDITIONS {
        assert!(
            visible.contains(&addition.id),
            "{}: {visible:?}",
            addition.id
        );
    }
}

#[test]
fn 실제_app의_모든_앱_단축키는_포커스가_없을_때_원본_동작을_한다() {
    audit(Focus::Nothing);
}

#[test]
fn 실제_app의_모든_앱_단축키는_편집기_포커스에서_원본_동작을_한다() {
    audit(Focus::Editor);
}

#[test]
fn 실제_app의_모든_앱_단축키는_터미널_포커스에서_원본_동작을_한다() {
    audit(Focus::Terminal);
}

#[test]
fn 실제_app의_모든_앱_단축키는_팔레트_입력칸에_포커스가_있어도_원본_동작을_한다() {
    audit(Focus::Palette);
}

#[test]
fn 실제_app의_모든_앱_단축키는_보조_창_편집기_포커스에서_그_창에만_원본_동작을_한다() {
    audit(Focus::AuxiliaryEditor);
}

#[path = "application-view-toggle-shortcut-tests.rs"]
mod view_toggle_tests;

#[path = "application-file-command-shortcut-tests.rs"]
mod file_command_tests;

#[path = "application-window-tab-shortcut-tests.rs"]
mod window_tab_tests;

#[path = "application-navigation-history-tests.rs"]
mod navigation_history_tests;
