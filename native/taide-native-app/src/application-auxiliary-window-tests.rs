use std::cell::RefCell;
use std::rc::Rc;

use super::inlay_hints_tests::key;
use super::preview_tests::record_change;
use super::project_rail_tests::{
    Fixture, insert_project, isolated_state, launch, node_rect, pointer, project_ref, step,
};
use super::*;
use taide_model::file::FsChangeKind;
use taide_model::layout::{AuxWindowLayout, PaneNode};
use taide_model::project::ShellSlotTree;

const DEADLINE: Duration = Duration::from_secs(10);
const FIRST_SLOT: u32 = 1;
const SECOND_SLOT: u32 = 2;
const AUXILIARY_SCREEN: [f32; 2] = [1000.0, 700.0];
const OTHER_FILE: &str = "other.txt";
const TAB_BAR_BOTTOM: f32 =
    taide_native_ui::shell::TITLE_HEIGHT + taide_native_ui::shell::TAB_HEIGHT;
const WIDE_SCREEN: [f32; 2] = [1280.0, 800.0];
const FIRST_BRANCH: &str = "synthetic-title";
const NEXT_BRANCH: &str = "synthetic-next";
const LSP_MODE: &str = "--native-inlay-hints";
const LSP_FILE: &str = "current.rs";
const LSP_TEXT: &str = "class\n    method\nend";
const LSP_CANDIDATE: &str = "method";
const DETACHED_HOST_FRAMES: usize = 4;
const FILLER_FILE_COUNT: usize = 60;
const FIRST_FILE: &str = "a.txt";
const LAST_FILE: &str = "z.txt";
const RENAMED_FILE: &str = "renamed.txt";

#[derive(Default)]
pub(super) struct Viewports {
    pub(super) events: HashMap<egui::ViewportId, Vec<egui::Event>>,
    pub(super) close: HashSet<egui::ViewportId>,
    pub(super) focus: HashMap<egui::ViewportId, egui::Id>,
    pub(super) outputs: HashMap<egui::ViewportId, egui::FullOutput>,
}

impl Viewports {
    pub(super) fn texts(&self, viewport: egui::ViewportId) -> Vec<String> {
        self.outputs
            .get(&viewport)
            .map(|output| {
                output
                    .shapes
                    .iter()
                    .filter_map(|clipped| match &clipped.shape {
                        egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                        _ => None,
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    fn shows(&self, viewport: egui::ViewportId, text: &str) -> bool {
        self.texts(viewport).iter().any(|shown| shown == text)
    }
}

pub(super) fn install_viewports(context: &egui::Context) -> Rc<RefCell<Viewports>> {
    let viewports = Rc::new(RefCell::new(Viewports::default()));
    let shared = viewports.clone();
    context.set_embed_viewports(false);
    egui::Context::set_immediate_viewport_renderer(move |context, mut viewport| {
        let id = viewport.ids.this;
        let (events, close, focus) = {
            let mut state = shared.borrow_mut();
            (
                state.events.remove(&id).unwrap_or_default(),
                state.close.remove(&id),
                state.focus.remove(&id),
            )
        };
        let info = egui::ViewportInfo {
            events: if close {
                vec![egui::ViewportEvent::Close]
            } else {
                Vec::new()
            },
            ..Default::default()
        };
        let mut output = context.run_ui(
            egui::RawInput {
                viewport_id: id,
                viewports: std::iter::once((id, info)).collect(),
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(AUXILIARY_SCREEN[0], AUXILIARY_SCREEN[1]),
                )),
                events,
                ..Default::default()
            },
            |ui| {
                if let Some(focus) = focus {
                    ui.memory_mut(|memory| memory.request_focus(focus));
                }
                (viewport.viewport_ui_cb)(ui)
            },
        );
        output.textures_delta.clear();
        shared.borrow_mut().outputs.insert(id, output);
    });
    viewports
}

pub(super) fn step_until(
    application: &mut NativeApplication,
    context: &egui::Context,
    phase: &str,
    ready: impl Fn(&NativeApplication, &egui::FullOutput) -> bool,
) -> egui::FullOutput {
    let deadline = Instant::now() + DEADLINE;
    loop {
        let output = step(application, context, Vec::new());
        if ready(application, &output) {
            return output;
        }
        assert!(Instant::now() < deadline, "phase={phase}");
        crate::idle_step::idle(context);
    }
}

pub(super) fn file_tab(path: &std::path::Path) -> Tab {
    Tab {
        id: TabId::new(),
        kind: TabKind::File {
            path: path.to_str().unwrap().into(),
        },
        title: path.file_name().unwrap().to_str().unwrap().into(),
        pinned: false,
        preview: false,
        dirty: false,
        view_state: None,
    }
}

pub(super) fn auxiliary_window(slot: u32, tab: &Tab) -> AuxWindowLayout {
    let pane = PaneId::new();
    AuxWindowLayout {
        slot,
        root: PaneNode::Leaf {
            id: pane.clone(),
            tabs: vec![tab.clone()],
            active: Some(tab.id.clone()),
        },
        focused_pane: pane,
    }
}

pub(super) fn viewport_of(
    application: &NativeApplication,
    project: &ProjectId,
    slot: u32,
) -> egui::ViewportId {
    application
        .shell_state
        .auxiliary_windows
        .find(project, slot)
        .unwrap_or_else(|| panic!("auxiliary window {slot} is open"))
        .viewport
}

fn shortcut(key_code: egui::Key) -> Vec<egui::Event> {
    key(
        key_code,
        egui::Modifiers::MAC_CMD | egui::Modifiers::COMMAND,
    )
}

#[test]
fn 실제_app_보조_창은_viewport로_복원되어_자기_셸과_키맵과_닫힘을_따른다() {
    let mut fixture = Fixture {
        directory: std::env::temp_dir()
            .join(format!("taide-native-auxiliary-{}", ProjectId::new())),
        application: None,
    };
    let data = fixture.directory.join("data");
    let root = fixture.directory.join("alpha");
    let missing = fixture.directory.join("missing");
    for directory in [&data, &root] {
        std::fs::create_dir_all(directory).unwrap();
    }
    for name in ["notes.txt", "second.txt", "other.txt"] {
        std::fs::write(root.join(name), "synthetic\n").unwrap();
    }
    let is_other =
        |tab: &&Tab| matches!(&tab.kind, TabKind::File { path } if path.ends_with(OTHER_FILE));
    let notes = file_tab(&root.join("notes.txt"));
    let second = file_tab(&root.join("second.txt"));
    let alpha = ProjectId::new();
    let gone = ProjectId::new();
    let slot = ShellSlotId::new();
    let state = isolated_state(data);
    insert_project(&state, &alpha, &root, "alpha", false);
    insert_project(&state, &gone, &missing, "gone", true);
    let main_pane = PaneId::new();
    {
        let mut layouts = state.layouts.write();
        let layout = layouts.get_mut(&alpha).unwrap();
        layout.root = PaneNode::Leaf {
            id: main_pane.clone(),
            tabs: Vec::new(),
            active: None,
        };
        layout.focused_pane = main_pane.clone();
        layout.shell_view.sidebar_collapsed = true;
        layout.auxiliary_windows = vec![
            auxiliary_window(FIRST_SLOT, &notes),
            auxiliary_window(SECOND_SLOT, &second),
        ];
        layouts.get_mut(&gone).unwrap().auxiliary_windows = vec![auxiliary_window(
            FIRST_SLOT,
            &file_tab(&missing.join("gone.txt")),
        )];
    }
    {
        let mut session = state.session.write();
        let mut gone_ref = project_ref(&gone, &missing, "gone");
        gone_ref.root_missing = true;
        session.projects = vec![project_ref(&alpha, &root, "alpha"), gone_ref];
        session.active_project = Some(alpha.clone());
        session.shell_slots = Some(ShellSlotTree::Leaf {
            slot_id: slot.clone(),
            project_id: alpha.clone(),
        });
        session.focused_shell_slot = Some(slot);
    }
    let context = launch(&mut fixture, state);
    let viewports = install_viewports(&context);
    let application = fixture.application.as_mut().unwrap();
    let services = application.services.clone();

    assert_eq!(
        services.windows.label_for(&alpha, FIRST_SLOT).as_deref(),
        Some("editor-1")
    );
    assert_eq!(
        services.windows.label_for(&alpha, SECOND_SLOT).as_deref(),
        Some("editor-2")
    );
    assert!(services.windows.label_for(&gone, FIRST_SLOT).is_none());
    let first = viewport_of(application, &alpha, FIRST_SLOT);
    let second_viewport = viewport_of(application, &alpha, SECOND_SLOT);

    let root_output = step_until(application, &context, "auxiliary explorers", |_, _| {
        let viewports = viewports.borrow();
        [first, second_viewport]
            .iter()
            .all(|viewport| viewports.shows(*viewport, "other.txt"))
    });
    for viewport in [first, second_viewport] {
        let output = root_output
            .viewport_output
            .get(&viewport)
            .expect("the root pass requests each auxiliary viewport");
        assert_eq!(output.parent, egui::ViewportId::ROOT);
        assert!(output.viewport_ui_cb.is_none());
        assert_eq!(output.builder.title.as_deref(), Some("alpha — TAIDE"));
        assert_eq!(
            output.builder.inner_size,
            Some(egui::vec2(
                crate::auxiliary_windows::DEFAULT_SIZE[0],
                crate::auxiliary_windows::DEFAULT_SIZE[1]
            ))
        );
        assert_eq!(
            output.builder.min_inner_size,
            Some(egui::vec2(
                crate::auxiliary_windows::MINIMUM_SIZE[0],
                crate::auxiliary_windows::MINIMUM_SIZE[1]
            ))
        );
        assert_eq!(output.builder.titlebar_shown, Some(false));
    }
    let root_texts: Vec<String> = root_output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
            _ => None,
        })
        .collect();
    assert!(!root_texts.iter().any(|text| text == "other.txt"));
    if application.shell.has_title_bar {
        let separator = presentation::message(&application.locale, "window.titleSeparator", &[]);
        let texts = viewports.borrow().texts(first);
        assert!(
            texts
                .windows(3)
                .any(|texts| *texts == ["notes.txt", separator.as_str(), "alpha"]),
            "{texts:?}"
        );
    }

    viewports
        .borrow_mut()
        .events
        .insert(first, shortcut(egui::Key::B));
    step_until(
        application,
        &context,
        "auxiliary explorer collapse",
        |application, _| {
            !application
                .shell_state
                .auxiliary_windows
                .find(&alpha, FIRST_SLOT)
                .unwrap()
                .is_explorer_open
        },
    );
    step(application, &context, Vec::new());
    assert!(!viewports.borrow().shows(first, "other.txt"));
    assert!(viewports.borrow().shows(second_viewport, "other.txt"));
    assert!(
        services.state.layouts.read()[&alpha]
            .shell_view
            .sidebar_collapsed
    );

    let first_explorer = application
        .shell_state
        .auxiliary_windows
        .find(&alpha, FIRST_SLOT)
        .unwrap()
        .explorer
        .clone();
    application
        .explorer_search_state
        .symbol_sidebars
        .entry(&alpha, &first_explorer)
        .view = crate::symbol_sidebar::View::Outline;
    viewports.borrow_mut().events.insert(
        first,
        key(
            egui::Key::E,
            egui::Modifiers::MAC_CMD | egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
        ),
    );
    step_until(
        application,
        &context,
        "auxiliary explorer key reopens its files view",
        |application, _| {
            application
                .shell_state
                .auxiliary_windows
                .find(&alpha, FIRST_SLOT)
                .unwrap()
                .is_explorer_open
        },
    );
    assert_eq!(
        application
            .explorer_search_state
            .symbol_sidebars
            .entry(&alpha, &first_explorer)
            .view,
        crate::symbol_sidebar::View::Files
    );
    step_until(application, &context, "auxiliary files view", |_, _| {
        viewports.borrow().shows(first, "other.txt")
    });
    assert!(
        services.state.layouts.read()[&alpha]
            .shell_view
            .sidebar_collapsed
    );

    let row = {
        let viewports = viewports.borrow();
        node_rect(
            &viewports.outputs[&second_viewport],
            "other.txt",
            egui::Rect::EVERYTHING,
        )
        .expect("the auxiliary explorer row is accessible")
    };
    viewports.borrow_mut().events.insert(
        second_viewport,
        pointer(row.center(), egui::PointerButton::Primary),
    );
    step_until(
        application,
        &context,
        "auxiliary explorer opens in its own window",
        |_, _| {
            let layouts = services.state.layouts.read();
            layouts[&alpha]
                .auxiliary_windows
                .iter()
                .find(|window| window.slot == SECOND_SLOT)
                .is_some_and(|window| crate::tabs::tabs_in(&window.root).iter().any(is_other))
        },
    );
    assert!(crate::tabs::tabs_in(&services.state.layouts.read()[&alpha].root).is_empty());

    viewports.borrow_mut().close.insert(second_viewport);
    step_until(
        application,
        &context,
        "close request returns tabs",
        |_, _| {
            let layouts = services.state.layouts.read();
            let layout = &layouts[&alpha];
            layout.auxiliary_windows.len() == 1
                && crate::tabs::tabs_in(&layout.root)
                    .iter()
                    .any(|tab| tab.id == second.id)
        },
    );
    let returned = step(application, &context, Vec::new());
    assert!(
        application
            .shell_state
            .auxiliary_windows
            .find(&alpha, SECOND_SLOT)
            .is_none()
    );
    assert!(services.windows.label_for(&alpha, SECOND_SLOT).is_none());
    assert!(!returned.viewport_output.contains_key(&second_viewport));

    viewports
        .borrow_mut()
        .events
        .insert(first, shortcut(egui::Key::W));
    step_until(
        application,
        &context,
        "last tab close closes window",
        |_, _| {
            services.state.layouts.read()[&alpha]
                .auxiliary_windows
                .is_empty()
        },
    );
    let closed = step(application, &context, Vec::new());
    assert!(
        application
            .shell_state
            .auxiliary_windows
            .windows()
            .is_empty()
    );
    assert!(services.windows.label_for(&alpha, FIRST_SLOT).is_none());
    assert!(!closed.viewport_output.contains_key(&first));
    let layouts = services.state.layouts.read();
    let main_tabs = crate::tabs::tabs_in(&layouts[&alpha].root);
    assert!(main_tabs.iter().any(|tab| tab.id == second.id));
    assert!(main_tabs.iter().any(is_other));
    assert!(!main_tabs.iter().any(|tab| tab.id == notes.id));
}

fn is_window_open(application: &NativeApplication, project: &ProjectId, slot: u32) -> bool {
    application
        .shell_state
        .auxiliary_windows
        .find(project, slot)
        .is_some()
}

fn is_explorer_open(application: &NativeApplication, project: &ProjectId, slot: u32) -> bool {
    application
        .shell_state
        .auxiliary_windows
        .find(project, slot)
        .is_some_and(|window| window.is_explorer_open)
}

fn tab_bar() -> egui::Rect {
    egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(f32::INFINITY, TAB_BAR_BOTTOM))
}

fn labels(output: &egui::FullOutput) -> Vec<String> {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .map(|update| {
            update
                .nodes
                .iter()
                .filter_map(|(_, node)| node.label().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

pub(super) fn choose_tab_menu(
    application: &mut NativeApplication,
    context: &egui::Context,
    viewports: &Rc<RefCell<Viewports>>,
    viewport: Option<egui::ViewportId>,
    title: &str,
    item: &str,
) -> Vec<String> {
    let send = |application: &mut NativeApplication, events: Vec<egui::Event>| match viewport {
        Some(id) => {
            viewports.borrow_mut().events.insert(id, events);
            step(application, context, Vec::new());
            viewports
                .borrow()
                .outputs
                .get(&id)
                .cloned()
                .unwrap_or_default()
        }
        None => step(application, context, events),
    };
    let deadline = Instant::now() + DEADLINE;
    let tab = loop {
        if let Some(tab) = node_rect(&send(application, Vec::new()), title, tab_bar()) {
            break tab;
        }
        assert!(Instant::now() < deadline, "tab {title}");
        crate::idle_step::idle(context);
    };
    send(
        application,
        pointer(tab.center(), egui::PointerButton::Secondary),
    );
    let deadline = Instant::now() + DEADLINE;
    let (menu, target) = loop {
        let output = send(application, Vec::new());
        if let Some(target) = node_rect(&output, item, egui::Rect::EVERYTHING)
            && !taide_native_ui::ui_menu::is_moving(context)
        {
            break (labels(&output), target);
        }
        assert!(
            Instant::now() < deadline,
            "menu item {item}: {:?}",
            labels(&output)
        );
        crate::idle_step::idle(context);
    };
    send(
        application,
        pointer(target.center(), egui::PointerButton::Primary),
    );
    menu
}

#[test]
fn 실제_app_탭_메뉴는_탭을_새창_기존창_메인창으로_옮기고_보조창_탐색기로_reveal_rename한다() {
    let mut fixture = Fixture {
        directory: std::env::temp_dir()
            .join(format!("taide-native-auxiliary-move-{}", ProjectId::new())),
        application: None,
    };
    let data = fixture.directory.join("data");
    let root = fixture.directory.join("alpha");
    for directory in [&data, &root] {
        std::fs::create_dir_all(directory).unwrap();
    }
    let [a, b, c] = ["a.txt", "b.txt", "c.txt"].map(|name| {
        std::fs::write(root.join(name), "synthetic\n").unwrap();
        file_tab(&root.join(name))
    });
    let a_path = root.join("a.txt").to_str().unwrap().to_owned();
    let alpha = ProjectId::new();
    let slot = ShellSlotId::new();
    let state = isolated_state(data);
    insert_project(&state, &alpha, &root, "alpha", false);
    {
        let mut layouts = state.layouts.write();
        let layout = layouts.get_mut(&alpha).unwrap();
        let PaneNode::Leaf { tabs, active, .. } = &mut layout.root else {
            panic!("expected leaf")
        };
        *tabs = vec![a.clone(), b.clone(), c.clone()];
        *active = Some(a.id.clone());
        layout.shell_view.sidebar_collapsed = true;
    }
    {
        let mut session = state.session.write();
        session.projects = vec![project_ref(&alpha, &root, "alpha")];
        session.active_project = Some(alpha.clone());
        session.shell_slots = Some(ShellSlotTree::Leaf {
            slot_id: slot.clone(),
            project_id: alpha.clone(),
        });
        session.focused_shell_slot = Some(slot);
    }
    let context = launch(&mut fixture, state);
    let viewports = install_viewports(&context);
    let application = fixture.application.as_mut().unwrap();
    let services = application.services.clone();
    let window_tabs = |slot: u32| -> Option<Vec<TabId>> {
        services.state.layouts.read()[&alpha]
            .auxiliary_windows
            .iter()
            .find(|window| window.slot == slot)
            .map(|window| {
                crate::tabs::tabs_in(&window.root)
                    .into_iter()
                    .map(|tab| tab.id.clone())
                    .collect()
            })
    };
    let has_tab = |slot: u32, tab: &TabId| window_tabs(slot).is_some_and(|tabs| tabs.contains(tab));
    let main_tabs = || -> Vec<TabId> {
        crate::tabs::tabs_in(&services.state.layouts.read()[&alpha].root)
            .into_iter()
            .map(|tab| tab.id.clone())
            .collect()
    };
    let message = |key: &str, slot: Option<u32>| {
        let slot = slot.map(|slot| slot.to_string());
        let arguments: Vec<(&str, &str)> =
            slot.iter().map(|slot| ("slot", slot.as_str())).collect();
        presentation::message(&application.locale, key, &arguments)
    };
    let new_window = message("tab.moveToNewWindow", None);
    let main_window = message("tab.moveToMainWindow", None);
    let first_window = message("tab.moveToWindowNumbered", Some(FIRST_SLOT));
    let second_window = message("tab.moveToWindowNumbered", Some(SECOND_SLOT));
    let reveal = message("tab.revealInExplorerView", None);
    let rename = message("tab.rename", None);

    let menu = choose_tab_menu(
        application,
        &context,
        &viewports,
        None,
        "a.txt",
        &new_window,
    );
    assert!(!menu.contains(&main_window), "{menu:?}");
    assert!(!menu.contains(&first_window), "{menu:?}");
    step_until(application, &context, "a new window", |application, _| {
        window_tabs(FIRST_SLOT) == Some(vec![a.id.clone()])
            && is_window_open(application, &alpha, FIRST_SLOT)
    });
    assert_eq!(
        application
            .shell_state
            .auxiliary_windows
            .find(&alpha, FIRST_SLOT)
            .unwrap()
            .label,
        "editor-1"
    );
    assert_eq!(
        services.windows.label_for(&alpha, FIRST_SLOT).as_deref(),
        Some("editor-1")
    );
    let first = viewport_of(application, &alpha, FIRST_SLOT);
    let output = step_until(application, &context, "new window viewport", |_, _| {
        viewports
            .borrow()
            .outputs
            .get(&first)
            .is_some_and(|output| node_rect(output, "a.txt", tab_bar()).is_some())
    });
    assert_eq!(
        output
            .viewport_output
            .get(&first)
            .and_then(|viewport| viewport.builder.title.as_deref()),
        Some("alpha — TAIDE")
    );

    let menu = choose_tab_menu(
        application,
        &context,
        &viewports,
        None,
        "c.txt",
        &first_window,
    );
    assert!(menu.contains(&new_window), "{menu:?}");
    assert!(!menu.contains(&main_window), "{menu:?}");
    step_until(application, &context, "c to window 1", |_, _| {
        has_tab(FIRST_SLOT, &c.id) && !main_tabs().contains(&c.id)
    });

    choose_tab_menu(
        application,
        &context,
        &viewports,
        None,
        "b.txt",
        &new_window,
    );
    step_until(application, &context, "b new window", |application, _| {
        window_tabs(SECOND_SLOT) == Some(vec![b.id.clone()])
            && is_window_open(application, &alpha, SECOND_SLOT)
    });
    assert_eq!(
        services.windows.label_for(&alpha, SECOND_SLOT).as_deref(),
        Some("editor-2")
    );
    assert!(main_tabs().is_empty());
    let second = viewport_of(application, &alpha, SECOND_SLOT);

    let menu = choose_tab_menu(
        application,
        &context,
        &viewports,
        Some(first),
        "c.txt",
        &main_window,
    );
    assert!(
        menu.contains(&new_window) && menu.contains(&second_window),
        "{menu:?}"
    );
    assert!(!menu.contains(&first_window), "{menu:?}");
    step_until(application, &context, "c to main", |_, _| {
        main_tabs() == vec![c.id.clone()] && window_tabs(FIRST_SLOT) == Some(vec![a.id.clone()])
    });

    choose_tab_menu(
        application,
        &context,
        &viewports,
        Some(first),
        "a.txt",
        &second_window,
    );
    step_until(application, &context, "emptied closes", |application, _| {
        window_tabs(FIRST_SLOT).is_none() && !is_window_open(application, &alpha, FIRST_SLOT)
    });
    assert!(services.windows.label_for(&alpha, FIRST_SLOT).is_none());
    assert!(has_tab(SECOND_SLOT, &a.id) && has_tab(SECOND_SLOT, &b.id));
    let closed = step(application, &context, Vec::new());
    assert!(!closed.viewport_output.contains_key(&first));
    assert_eq!(main_tabs(), vec![c.id.clone()]);

    viewports
        .borrow_mut()
        .events
        .insert(second, shortcut(egui::Key::B));
    step_until(
        application,
        &context,
        "explorer collapses",
        |application, _| !is_explorer_open(application, &alpha, SECOND_SLOT),
    );
    let mount = application
        .shell_state
        .auxiliary_windows
        .find(&alpha, SECOND_SLOT)
        .unwrap()
        .explorer
        .clone();
    application
        .explorer_search_state
        .symbol_sidebars
        .entry(&alpha, &mount)
        .view = crate::symbol_sidebar::View::Outline;
    choose_tab_menu(
        application,
        &context,
        &viewports,
        Some(second),
        "a.txt",
        &reveal,
    );
    step_until(
        application,
        &context,
        "auxiliary reveal",
        |application, _| {
            let is_selected = application
                .explorer_search_state
                .explorers
                .of_project(&alpha)
                .any(|explorer| {
                    explorer.selected.as_deref() == Some(a_path.as_str())
                        && explorer.rename.is_none()
                });
            let is_loaded = application
                .explorer_search_state
                .trees
                .get(&alpha)
                .is_some_and(|page| page.rows.iter().any(|row| row.path == a_path));
            is_explorer_open(application, &alpha, SECOND_SLOT) && is_selected && is_loaded
        },
    );
    assert_eq!(
        application
            .explorer_search_state
            .symbol_sidebars
            .entry(&alpha, &mount)
            .view,
        crate::symbol_sidebar::View::Files
    );
    assert!(
        services.state.layouts.read()[&alpha]
            .shell_view
            .sidebar_collapsed
    );

    choose_tab_menu(
        application,
        &context,
        &viewports,
        Some(second),
        "a.txt",
        &rename,
    );
    step_until(
        application,
        &context,
        "auxiliary rename",
        |application, _| {
            application
                .explorer_search_state
                .explorers
                .of_project(&alpha)
                .any(|explorer| {
                    explorer
                        .rename
                        .as_ref()
                        .is_some_and(|draft| draft.row.path == a_path && draft.name == "a.txt")
                })
        },
    );
}

const AUXILIARY_COLLAPSE_X: f32 = 20.0;

#[test]
fn 실제_app_보조_창_탐색기_분리선을_끌어_접으면_그_창_상태에_기록되고_남은_분리선을_끌어_다시_펼친다()
 {
    let mut fixture = Fixture {
        directory: std::env::temp_dir().join(format!(
            "taide-native-auxiliary-explorer-drag-{}",
            ProjectId::new()
        )),
        application: None,
    };
    let data = fixture.directory.join("data");
    let root = fixture.directory.join("alpha");
    for directory in [&data, &root] {
        std::fs::create_dir_all(directory).unwrap();
    }
    std::fs::write(root.join("notes.txt"), "synthetic\n").unwrap();
    std::fs::write(root.join("other.txt"), "synthetic\n").unwrap();
    let notes = file_tab(&root.join("notes.txt"));
    let alpha = ProjectId::new();
    let slot = ShellSlotId::new();
    let state = isolated_state(data);
    insert_project(&state, &alpha, &root, "alpha", false);
    state
        .layouts
        .write()
        .get_mut(&alpha)
        .unwrap()
        .auxiliary_windows = vec![auxiliary_window(FIRST_SLOT, &notes)];
    {
        let mut session = state.session.write();
        session.projects = vec![project_ref(&alpha, &root, "alpha")];
        session.active_project = Some(alpha.clone());
        session.shell_slots = Some(ShellSlotTree::Leaf {
            slot_id: slot.clone(),
            project_id: alpha.clone(),
        });
        session.focused_shell_slot = Some(slot);
    }
    let context = launch(&mut fixture, state);
    let viewports = install_viewports(&context);
    let application = fixture.application.as_mut().unwrap();
    let viewport = viewport_of(application, &alpha, FIRST_SLOT);
    step_until(
        application,
        &context,
        "auxiliary explorer rows",
        |application, _| {
            is_explorer_open(application, &alpha, FIRST_SLOT)
                && viewports.borrow().shows(viewport, "other.txt")
        },
    );
    let drag = |application: &mut NativeApplication, from: egui::Pos2, to: egui::Pos2| {
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        for events in [
            vec![egui::Event::PointerMoved(from)],
            vec![button(from, true)],
            vec![egui::Event::PointerMoved(to)],
            vec![button(to, false)],
        ] {
            viewports.borrow_mut().events.insert(viewport, events);
            step(application, &context, Vec::new());
        }
    };
    let y = (TAB_BAR_BOTTOM + AUXILIARY_SCREEN[1]) / 2.0;

    drag(
        application,
        egui::pos2(auxiliary_explorer_column().right(), y),
        egui::pos2(AUXILIARY_COLLAPSE_X, y),
    );
    step_until(
        application,
        &context,
        "dragged collapse is recorded in that window",
        |application, _| {
            !is_explorer_open(application, &alpha, FIRST_SLOT)
                && !viewports.borrow().shows(viewport, "other.txt")
        },
    );
    assert!(
        !application.services.state.layouts.read()[&alpha]
            .shell_view
            .sidebar_collapsed,
        "the auxiliary collapse stays view-local like the original"
    );

    drag(
        application,
        egui::pos2(0.0, y),
        egui::pos2(auxiliary_explorer_column().right(), y),
    );
    step_until(
        application,
        &context,
        "the separator left by the collapse reopens it",
        |application, _| {
            is_explorer_open(application, &alpha, FIRST_SLOT)
                && viewports.borrow().shows(viewport, "other.txt")
        },
    );
}

fn auxiliary_explorer_column() -> egui::Rect {
    egui::Rect::from_min_max(
        egui::pos2(0.0, TAB_BAR_BOTTOM),
        egui::pos2(
            taide_native_ui::shell::EXPLORER_DEFAULT_WIDTH,
            AUXILIARY_SCREEN[1],
        ),
    )
}

pub(super) fn focused_text_input(
    output: &egui::FullOutput,
) -> Option<(String, [usize; 2], egui::Rect)> {
    let update = output.platform_output.accesskit_update.as_ref()?;
    let (_, node) = update.nodes.iter().find(|(id, _)| *id == update.focus)?;
    if node.role() != egui::accesskit::Role::TextInput {
        return None;
    }
    let selection = node.text_selection()?;
    let anchor = selection.anchor.character_index;
    let focus = selection.focus.character_index;
    let bounds = node.bounds()?;
    Some((
        node.value()?.to_owned(),
        [anchor.min(focus), anchor.max(focus)],
        egui::Rect::from_min_max(
            egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
            egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
        ),
    ))
}

#[test]
fn 실제_app_보조_창_탐색기_reveal_rename은_메인_사이드바가_열려_있어도_그_창에서만_스크롤과_포커스를_받는다()
 {
    let mut fixture = Fixture {
        directory: std::env::temp_dir().join(format!(
            "taide-native-auxiliary-reveal-{}",
            ProjectId::new()
        )),
        application: None,
    };
    let data = fixture.directory.join("data");
    let root = fixture.directory.join("alpha");
    for directory in [&data, &root] {
        std::fs::create_dir_all(directory).unwrap();
    }
    for index in 0..FILLER_FILE_COUNT {
        std::fs::write(root.join(format!("m{index:02}.txt")), "synthetic\n").unwrap();
    }
    let [first, last] = [FIRST_FILE, LAST_FILE].map(|name| {
        std::fs::write(root.join(name), "synthetic\n").unwrap();
        file_tab(&root.join(name))
    });
    let [first_path, last_path] =
        [FIRST_FILE, LAST_FILE].map(|name| root.join(name).to_str().unwrap().to_owned());
    let alpha = ProjectId::new();
    let slot = ShellSlotId::new();
    let state = isolated_state(data);
    insert_project(&state, &alpha, &root, "alpha", false);
    {
        let mut layouts = state.layouts.write();
        let layout = layouts.get_mut(&alpha).unwrap();
        let main_pane = PaneId::new();
        layout.root = PaneNode::Leaf {
            id: main_pane.clone(),
            tabs: Vec::new(),
            active: None,
        };
        layout.focused_pane = main_pane;
        layout.shell_view.sidebar_collapsed = false;
        let pane = PaneId::new();
        layout.auxiliary_windows = vec![AuxWindowLayout {
            slot: FIRST_SLOT,
            root: PaneNode::Leaf {
                id: pane.clone(),
                tabs: vec![first.clone(), last.clone()],
                active: Some(last.id.clone()),
            },
            focused_pane: pane,
        }];
    }
    {
        let mut session = state.session.write();
        session.projects = vec![project_ref(&alpha, &root, "alpha")];
        session.active_project = Some(alpha.clone());
        session.shell_slots = Some(ShellSlotTree::Leaf {
            slot_id: slot.clone(),
            project_id: alpha.clone(),
        });
        session.focused_shell_slot = Some(slot);
    }
    state.settings.write().explorer_auto_reveal = false;
    let context = launch(&mut fixture, state);
    let viewports = install_viewports(&context);
    let application = fixture.application.as_mut().unwrap();
    let auxiliary = viewport_of(application, &alpha, FIRST_SLOT);
    let reveal = presentation::message(&application.locale, "tab.revealInExplorerView", &[]);
    let rename = presentation::message(&application.locale, "tab.rename", &[]);
    let auxiliary_row = |name: &str| {
        viewports
            .borrow()
            .outputs
            .get(&auxiliary)
            .is_some_and(|output| node_rect(output, name, auxiliary_explorer_column()).is_some())
    };
    let is_selected = |application: &NativeApplication, path: &str| {
        let explorers = &application.explorer_search_state.explorers;
        application
            .shell_state
            .auxiliary_windows
            .find(&alpha, FIRST_SLOT)
            .and_then(|window| explorers.get(&window.explorer))
            .is_some_and(|explorer| explorer.selected.as_deref() == Some(path))
            && explorers
                .of_project(&alpha)
                .filter(|explorer| explorer.selected.as_deref() == Some(path))
                .count()
                == 1
    };

    let main_output = step_until(application, &context, "both explorers", |_, output| {
        node_rect(output, "m00.txt", egui::Rect::EVERYTHING).is_some() && auxiliary_row("m00.txt")
    });
    assert!(node_rect(&main_output, LAST_FILE, egui::Rect::EVERYTHING).is_none());
    assert!(!auxiliary_row(LAST_FILE));

    choose_tab_menu(
        application,
        &context,
        &viewports,
        Some(auxiliary),
        LAST_FILE,
        &reveal,
    );
    let main_output = step_until(
        application,
        &context,
        "auxiliary reveal scrolls the auxiliary explorer",
        |application, _| is_selected(application, &last_path) && auxiliary_row(LAST_FILE),
    );
    assert!(node_rect(&main_output, LAST_FILE, egui::Rect::EVERYTHING).is_none());
    assert!(!auxiliary_row(FIRST_FILE));

    choose_tab_menu(
        application,
        &context,
        &viewports,
        Some(auxiliary),
        FIRST_FILE,
        &reveal,
    );
    step_until(
        application,
        &context,
        "auxiliary reveal measures the auxiliary scroll offset",
        |application, _| is_selected(application, &first_path) && auxiliary_row(FIRST_FILE),
    );

    choose_tab_menu(
        application,
        &context,
        &viewports,
        Some(auxiliary),
        FIRST_FILE,
        &rename,
    );
    let whole_name = [0, FIRST_FILE.chars().count()];
    let main_output = step_until(
        application,
        &context,
        "auxiliary rename focuses the auxiliary input",
        |_, _| {
            viewports
                .borrow()
                .outputs
                .get(&auxiliary)
                .and_then(focused_text_input)
                .is_some_and(|(value, selection, rect)| {
                    value == FIRST_FILE
                        && selection == whole_name
                        && auxiliary_explorer_column().contains_rect(rect)
                })
        },
    );
    assert!(focused_text_input(&main_output).is_none());
    assert!(
        node_rect(&main_output, "m00.txt", egui::Rect::EVERYTHING).is_some(),
        "the main explorer keeps showing the same rows"
    );

    viewports
        .borrow_mut()
        .events
        .insert(auxiliary, vec![egui::Event::Text(RENAMED_FILE.into())]);
    step_until(
        application,
        &context,
        "typing goes to the auxiliary rename input",
        |application, _| {
            application
                .explorer_search_state
                .explorers
                .of_project(&alpha)
                .any(|explorer| {
                    explorer.rename.as_ref().is_some_and(|draft| {
                        draft.row.path == first_path && draft.name == RENAMED_FILE
                    })
                })
        },
    );
}

#[test]
fn 실제_app_탐색기_빈_곳_메뉴는_메인_창과_보조_창이_같은_프로젝트를_보여도_연_창에서_끝까지_나타난다()
 {
    const FILE: &str = "other.txt";
    const ROWS_BELOW: f32 = 3.0;
    let mut fixture = Fixture {
        directory: std::env::temp_dir().join(format!(
            "taide-native-auxiliary-blank-menu-{}",
            ProjectId::new()
        )),
        application: None,
    };
    let data = fixture.directory.join("data");
    let root = fixture.directory.join("alpha");
    for directory in [&data, &root] {
        std::fs::create_dir_all(directory).unwrap();
    }
    for name in ["notes.txt", FILE] {
        std::fs::write(root.join(name), "synthetic\n").unwrap();
    }
    let alpha = ProjectId::new();
    let slot = ShellSlotId::new();
    let state = isolated_state(data);
    insert_project(&state, &alpha, &root, "alpha", false);
    {
        let mut layouts = state.layouts.write();
        let layout = layouts.get_mut(&alpha).unwrap();
        layout.shell_view.sidebar_collapsed = false;
        layout.auxiliary_windows = vec![auxiliary_window(
            FIRST_SLOT,
            &file_tab(&root.join("notes.txt")),
        )];
    }
    {
        let mut session = state.session.write();
        session.projects = vec![project_ref(&alpha, &root, "alpha")];
        session.active_project = Some(alpha.clone());
        session.shell_slots = Some(ShellSlotTree::Leaf {
            slot_id: slot.clone(),
            project_id: alpha.clone(),
        });
        session.focused_shell_slot = Some(slot);
    }
    let context = launch(&mut fixture, state);
    let viewports = install_viewports(&context);
    let application = fixture.application.as_mut().unwrap();
    let auxiliary = viewport_of(application, &alpha, FIRST_SLOT);
    let new_file = presentation::message(&application.locale, "explorer.newFile", &[]);
    let send = |application: &mut NativeApplication,
                window: egui::ViewportId,
                events: Vec<egui::Event>| {
        if window == egui::ViewportId::ROOT {
            return step(application, &context, events);
        }
        viewports.borrow_mut().events.insert(window, events);
        step(application, &context, Vec::new());
        viewports.borrow().outputs[&window].clone()
    };
    let until = |application: &mut NativeApplication,
                 window: egui::ViewportId,
                 phase: &str,
                 ready: &dyn Fn(&egui::FullOutput) -> bool| {
        let deadline = Instant::now() + DEADLINE;
        loop {
            let output = send(application, window, Vec::new());
            if ready(&output) {
                return output;
            }
            assert!(Instant::now() < deadline, "{window:?}: {phase}");
            crate::idle_step::idle(&context);
        }
    };
    let row = |output: &egui::FullOutput| node_rect(output, FILE, egui::Rect::EVERYTHING);
    for window in [egui::ViewportId::ROOT, auxiliary] {
        until(
            application,
            window,
            "both explorers list the file",
            &|output| row(output).is_some(),
        );
    }
    for window in [egui::ViewportId::ROOT, auxiliary, egui::ViewportId::ROOT] {
        let output = send(application, window, Vec::new());
        let file = row(&output).unwrap();
        let blank = file.center() + egui::vec2(0.0, file.height() * ROWS_BELOW);
        send(
            application,
            window,
            pointer(blank, egui::PointerButton::Secondary),
        );
        let shown = until(application, window, "the blank menu settles", &|output| {
            paints_text(output, &new_file) && !taide_native_ui::ui_menu::is_moving(&context)
        });
        assert!(node_rect(&shown, &new_file, egui::Rect::EVERYTHING).is_some());
        let others = if window == auxiliary {
            step(application, &context, Vec::new())
        } else {
            viewports.borrow().outputs[&auxiliary].clone()
        };
        assert!(
            !paints_text(&others, &new_file),
            "the menu opened in {window:?} shows in the other window"
        );
        send(
            application,
            window,
            key(egui::Key::Escape, egui::Modifiers::NONE),
        );
        until(application, window, "the blank menu closes", &|output| {
            !paints_text(output, &new_file) && !taide_native_ui::ui_menu::is_moving(&context)
        });
    }
}

fn wide_step(application: &mut NativeApplication, context: &egui::Context) -> egui::FullOutput {
    eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(WIDE_SCREEN[0], WIDE_SCREEN[1]),
            )),
            ..Default::default()
        },
        |ui| eframe::App::ui(application, ui, &mut eframe::Frame::_new_kittest()),
    );
    output.textures_delta.clear();
    output
}

fn title_shows(output: &egui::FullOutput, text: &str) -> bool {
    output.shapes.iter().any(|clipped| {
        matches!(&clipped.shape, egui::Shape::Text(shape)
            if shape.galley.text() == text
                && shape.visual_bounding_rect().bottom() <= taide_native_ui::shell::TITLE_HEIGHT)
    })
}

#[cfg(target_os = "macos")]
#[test]
fn 실제_app_제목줄은_프로젝트_git_branch를_읽고_git_변경_뒤_다시_읽는다() {
    let mut fixture = Fixture {
        directory: std::env::temp_dir()
            .join(format!("taide-native-title-branch-{}", ProjectId::new())),
        application: None,
    };
    let data = fixture.directory.join("data");
    let root = fixture.directory.join("alpha");
    let git = root.join(".git");
    for directory in [&data, &git.join("objects"), &git.join("refs").join("heads")] {
        std::fs::create_dir_all(directory).unwrap();
    }
    let head = |branch: &str| {
        std::fs::write(git.join("HEAD"), format!("ref: refs/heads/{branch}\n")).unwrap()
    };
    head(FIRST_BRANCH);
    std::fs::write(root.join("notes.txt"), "synthetic\n").unwrap();
    let notes = file_tab(&root.join("notes.txt"));
    let alpha = ProjectId::new();
    let slot = ShellSlotId::new();
    let state = isolated_state(data);
    insert_project(&state, &alpha, &root, "alpha", false);
    {
        let mut layouts = state.layouts.write();
        let PaneNode::Leaf { tabs, active, .. } = &mut layouts.get_mut(&alpha).unwrap().root else {
            panic!("expected leaf")
        };
        *tabs = vec![notes.clone()];
        *active = Some(notes.id.clone());
    }
    {
        let mut session = state.session.write();
        session.projects = vec![project_ref(&alpha, &root, "alpha")];
        session.active_project = Some(alpha.clone());
        session.shell_slots = Some(ShellSlotTree::Leaf {
            slot_id: slot.clone(),
            project_id: alpha.clone(),
        });
        session.focused_shell_slot = Some(slot);
    }
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    let wait_branch = |application: &mut NativeApplication, branch: &str| {
        let deadline = Instant::now() + DEADLINE;
        loop {
            let output = wide_step(application, &context);
            if application.git_state.title_branch(&alpha) == Some(branch)
                && title_shows(&output, branch)
            {
                return;
            }
            assert!(Instant::now() < deadline, "branch {branch}");
            crate::idle_step::idle(&context);
        }
    };

    wait_branch(application, FIRST_BRANCH);
    let narrow = step(application, &context, Vec::new());
    assert!(!title_shows(&narrow, FIRST_BRANCH));

    head(NEXT_BRANCH);
    application
        .services
        .events
        .publish(AppEvent::GitStatusChanged {
            project_id: alpha.clone(),
        });
    wait_branch(application, NEXT_BRANCH);
}

#[cfg(target_os = "macos")]
#[test]
fn 실제_app_보조_창_제목줄_branch는_메인에_보이지_않는_프로젝트도_읽는다() {
    let mut fixture = Fixture {
        directory: std::env::temp_dir().join(format!(
            "taide-native-auxiliary-branch-{}",
            ProjectId::new()
        )),
        application: None,
    };
    let data = fixture.directory.join("data");
    let main_root = fixture.directory.join("alpha");
    let root = fixture.directory.join("beta");
    let git = root.join(".git");
    for directory in [
        &data,
        &main_root,
        &git.join("objects"),
        &git.join("refs").join("heads"),
    ] {
        std::fs::create_dir_all(directory).unwrap();
    }
    std::fs::write(
        git.join("HEAD"),
        format!("ref: refs/heads/{FIRST_BRANCH}\n"),
    )
    .unwrap();
    std::fs::write(root.join("notes.txt"), "synthetic\n").unwrap();
    let notes = file_tab(&root.join("notes.txt"));
    let alpha = ProjectId::new();
    let beta = ProjectId::new();
    let slot = ShellSlotId::new();
    let state = isolated_state(data);
    insert_project(&state, &alpha, &main_root, "alpha", false);
    insert_project(&state, &beta, &root, "beta", false);
    state
        .layouts
        .write()
        .get_mut(&beta)
        .unwrap()
        .auxiliary_windows = vec![auxiliary_window(FIRST_SLOT, &notes)];
    {
        let mut session = state.session.write();
        session.projects = vec![
            project_ref(&alpha, &main_root, "alpha"),
            project_ref(&beta, &root, "beta"),
        ];
        session.active_project = Some(alpha.clone());
        session.shell_slots = Some(ShellSlotTree::Leaf {
            slot_id: slot.clone(),
            project_id: alpha.clone(),
        });
        session.focused_shell_slot = Some(slot);
    }
    let context = launch(&mut fixture, state);
    let viewports = install_viewports(&context);
    let application = fixture.application.as_mut().unwrap();
    assert!(application.shell.has_title_bar);
    let viewport = viewport_of(application, &beta, FIRST_SLOT);

    step_until(
        application,
        &context,
        "auxiliary-only project branch",
        |application, _| {
            application.git_state.title_branch(&beta) == Some(FIRST_BRANCH)
                && viewports.borrow().shows(viewport, "notes.txt")
        },
    );
}

#[test]
fn 실제_app_보조_창에서만_열린_파일도_lsp_동기화와_응답_수락을_받는다() {
    let mut fixture = Fixture {
        directory: std::env::temp_dir()
            .join(format!("taide-native-auxiliary-lsp-{}", ProjectId::new())),
        application: None,
    };
    let data = fixture.directory.join("data");
    let bin = fixture.directory.join("bin");
    let source = fixture.directory.join("alpha");
    for directory in [&data, &bin, &source] {
        std::fs::create_dir_all(directory).unwrap();
    }
    std::fs::write(source.join(LSP_FILE), LSP_TEXT).unwrap();
    let root = source.canonicalize().unwrap();
    let file = root.join(LSP_FILE);
    let path = file.to_str().unwrap().to_owned();
    let tab = file_tab(&file);
    let project = ProjectId::new();
    let slot = ShellSlotId::new();
    let state = isolated_state(data);
    insert_project(&state, &project, &root, "alpha", false);
    {
        let mut layouts = state.layouts.write();
        let layout = layouts.get_mut(&project).unwrap();
        let pane = PaneId::new();
        layout.root = PaneNode::Leaf {
            id: pane.clone(),
            tabs: Vec::new(),
            active: None,
        };
        layout.focused_pane = pane;
        layout.auxiliary_windows = vec![auxiliary_window(FIRST_SLOT, &tab)];
    }
    {
        let mut session = state.session.write();
        session.projects = vec![project_ref(&project, &root, "alpha")];
        session.active_project = Some(project.clone());
        session.shell_slots = Some(ShellSlotTree::Leaf {
            slot_id: slot.clone(),
            project_id: project.clone(),
        });
        session.focused_shell_slot = Some(slot);
    }
    let context = launch(&mut fixture, state);
    let viewports = install_viewports(&context);
    let application = fixture.application.as_mut().unwrap();
    let viewport = viewport_of(application, &project, FIRST_SLOT);
    step_until(
        application,
        &context,
        "auxiliary document",
        |application, _| application.files.contains_key(&path),
    );
    let document = application.files[&path].id;
    super::inlay_hints_tests::connect_lsp_mock(application, &context, &bin, LSP_MODE);

    super::inlay_hints_tests::wait(
        application,
        &context,
        "auxiliary-only document binding",
        |application| {
            let snapshot = application.store.documents().snapshot(document).unwrap();
            application.editor_state.lsp.as_ref().is_some_and(|lsp| {
                !lsp.completion_providers(&project, &snapshot).is_empty()
                    && !lsp.inlay_hint_providers(&project, &snapshot).is_empty()
            })
        },
    );
    let view = super::inlay_hints_tests::body_view(application, &path, &tab.id);
    super::inlay_hints_tests::wait(
        application,
        &context,
        "auxiliary inlay hints accepted",
        |application| {
            application
                .editor_state
                .editor_inlay_hints
                .display(
                    &application.store,
                    viewport,
                    view,
                    application.editor_state.editor_inlay_hint_colors,
                )
                .is_some_and(|hints| !hints.items.is_empty())
        },
    );

    let caret = LSP_TEXT.find("\nend").unwrap();
    application
        .store
        .set_view_state(
            view,
            taide_native_editor::view::SelectionSet {
                primary: 0,
                selections: vec![taide_native_editor::view::Selection {
                    anchor: caret,
                    head: caret,
                }],
            },
            Default::default(),
            Vec::new(),
        )
        .unwrap();
    let editor = application
        .editor_state
        .editor_keymap_targets
        .iter()
        .find_map(|((target_viewport, id), (target, _))| {
            (*target_viewport == viewport && *target == view).then_some(*id)
        })
        .expect("the auxiliary editor registers its keymap target");
    viewports.borrow_mut().focus.insert(viewport, editor);
    application.editor_state.document_edits.push((
        tab.id.clone(),
        DocumentEdit::Completion(taide_native_editor::completion::Command::Trigger),
    ));
    super::inlay_hints_tests::wait(
        application,
        &context,
        "auxiliary completion accepted",
        |application| {
            application
                .editor_state
                .editor_completion
                .candidates(&application.store, view)
                .is_some_and(|items| {
                    items
                        .iter()
                        .any(|candidate| candidate.item.label == LSP_CANDIDATE)
                })
        },
    );
    assert_eq!(
        application
            .editor_state
            .editor_completion
            .request(&application.store, view)
            .map(|request| request.viewport),
        Some(viewport)
    );
}

pub(super) struct SingleWindow {
    pub(super) fixture: Fixture,
    pub(super) context: egui::Context,
    pub(super) viewports: Rc<RefCell<Viewports>>,
    pub(super) project: ProjectId,
    main: Tab,
    pub(super) notes: Tab,
}

pub(super) fn single_window(name: &str) -> SingleWindow {
    let mut fixture = Fixture {
        directory: std::env::temp_dir().join(format!(
            "taide-native-auxiliary-{name}-{}",
            ProjectId::new()
        )),
        application: None,
    };
    let data = fixture.directory.join("data");
    let root = fixture.directory.join("alpha");
    for directory in [&data, &root] {
        std::fs::create_dir_all(directory).unwrap();
    }
    for name in ["main.txt", "notes.txt"] {
        std::fs::write(root.join(name), "synthetic\n").unwrap();
    }
    let main = file_tab(&root.join("main.txt"));
    let notes = file_tab(&root.join("notes.txt"));
    let project = ProjectId::new();
    let slot = ShellSlotId::new();
    let state = isolated_state(data);
    insert_project(&state, &project, &root, "alpha", false);
    {
        let mut layouts = state.layouts.write();
        let layout = layouts.get_mut(&project).unwrap();
        let pane = PaneId::new();
        layout.root = PaneNode::Leaf {
            id: pane.clone(),
            tabs: vec![main.clone()],
            active: Some(main.id.clone()),
        };
        layout.focused_pane = pane;
        layout.auxiliary_windows = vec![auxiliary_window(FIRST_SLOT, &notes)];
    }
    {
        let mut session = state.session.write();
        session.projects = vec![project_ref(&project, &root, "alpha")];
        session.active_project = Some(project.clone());
        session.shell_slots = Some(ShellSlotTree::Leaf {
            slot_id: slot.clone(),
            project_id: project.clone(),
        });
        session.focused_shell_slot = Some(slot);
    }
    let context = launch(&mut fixture, state);
    let viewports = install_viewports(&context);
    let application = fixture.application.as_mut().unwrap();
    let viewport = viewport_of(application, &project, FIRST_SLOT);
    step_until(application, &context, "auxiliary window shown", |_, _| {
        viewports.borrow().shows(viewport, "notes.txt")
    });
    SingleWindow {
        fixture,
        context,
        viewports,
        project,
        main,
        notes,
    }
}

#[test]
fn 실제_app_메인_패스가_dirty_반영에_실패해도_보조_창_viewport를_유지한다() {
    let mut window = single_window("flush");
    let application = window.fixture.application.as_mut().unwrap();
    let viewport = viewport_of(application, &window.project, FIRST_SLOT);
    let bridge = application.bridge.take();
    application
        .editor_state
        .pending_dirty
        .insert(window.main.id.clone(), false);
    window.viewports.borrow_mut().outputs.clear();
    let failed = step(application, &window.context, Vec::new());
    let is_flush_refused = application
        .editor_state
        .pending_dirty
        .contains_key(&window.main.id);
    application.bridge = bridge;

    assert!(is_flush_refused);
    assert!(failed.viewport_output.contains_key(&viewport));
    assert!(window.viewports.borrow().shows(viewport, "notes.txt"));
    assert!(is_window_open(application, &window.project, FIRST_SLOT));
    step_until(
        application,
        &window.context,
        "dirty flush resumes",
        |application, output| {
            !application
                .editor_state
                .pending_dirty
                .contains_key(&window.main.id)
                && output.viewport_output.contains_key(&viewport)
        },
    );
}

#[test]
fn 실제_app_보조_창_닫기의_탭_복귀는_host_제출이_실패하면_다시_보낸다() {
    let mut window = single_window("return");
    let application = window.fixture.application.as_mut().unwrap();
    let services = application.services.clone();
    let viewport = viewport_of(application, &window.project, FIRST_SLOT);
    let bridge = application.bridge.take();
    window.viewports.borrow_mut().close.insert(viewport);
    let mut detached = step(application, &window.context, Vec::new());
    for _ in 0..DETACHED_HOST_FRAMES {
        detached = step(application, &window.context, Vec::new());
    }
    let is_return_pending = services.state.layouts.read()[&window.project]
        .auxiliary_windows
        .iter()
        .any(|auxiliary| auxiliary.slot == FIRST_SLOT);
    application.bridge = bridge;

    assert!(!is_window_open(application, &window.project, FIRST_SLOT));
    assert!(!detached.viewport_output.contains_key(&viewport));
    assert!(
        services
            .windows
            .label_for(&window.project, FIRST_SLOT)
            .is_none()
    );
    assert!(is_return_pending);
    step_until(
        application,
        &window.context,
        "tab return resubmitted",
        |_, _| {
            let layouts = services.state.layouts.read();
            let layout = &layouts[&window.project];
            layout.auxiliary_windows.is_empty()
                && crate::tabs::tabs_in(&layout.root)
                    .iter()
                    .any(|tab| tab.id == window.notes.id)
        },
    );
    assert!(!is_window_open(application, &window.project, FIRST_SLOT));
}

fn main_unfocused_step(
    application: &mut NativeApplication,
    context: &egui::Context,
) -> egui::FullOutput {
    eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(AUXILIARY_SCREEN[0], AUXILIARY_SCREEN[1]),
            )),
            focused: false,
            ..Default::default()
        },
        |ui| eframe::App::ui(application, ui, &mut eframe::Frame::_new_kittest()),
    );
    output.textures_delta.clear();
    output
}

fn menu_request(
    application: &mut NativeApplication,
    context: &egui::Context,
    viewports: &RefCell<Viewports>,
    menu: &std::sync::mpsc::Sender<String>,
    viewport: egui::ViewportId,
    (id, command, delivered): (&str, egui::ViewportCommand, egui::Event),
) -> egui::FullOutput {
    menu.send(id.into()).unwrap();
    let routed = main_unfocused_step(application, context);
    let commands = |target| {
        routed
            .viewport_output
            .get(&target)
            .map_or(Vec::new(), |output| output.commands.clone())
    };
    assert!(commands(viewport).contains(&command), "{id}");
    assert!(!commands(egui::ViewportId::ROOT).contains(&command), "{id}");
    viewports
        .borrow_mut()
        .events
        .insert(viewport, vec![delivered]);
    main_unfocused_step(application, context);
    viewports
        .borrow_mut()
        .outputs
        .remove(&viewport)
        .expect("the auxiliary pass ran")
}

#[test]
fn 실제_app_메뉴_편집은_포커스된_보조_창_편집기로만_간다() {
    const ORIGINAL: &str = "synthetic\n";
    const SELECTED: &str = "synthetic";
    const PASTED: &str = "pasted\n";
    let mut window = single_window("menu-edit");
    let application = window.fixture.application.as_mut().unwrap();
    let viewport = viewport_of(application, &window.project, FIRST_SLOT);
    let [TabKind::File { path: notes }, TabKind::File { path: main }] =
        [&window.notes.kind, &window.main.kind]
    else {
        panic!("both windows show file tabs");
    };
    let text = |application: &NativeApplication, path: &str| {
        application
            .store
            .documents()
            .snapshot(application.files[path].id)
            .unwrap()
            .rope
            .to_string()
    };
    let (menu, events) = std::sync::mpsc::channel();
    application.shell_state.app_menu.connect(
        Box::new(super::app_menu_tests::Recording::default()),
        events,
    );
    step_until(
        application,
        &window.context,
        "auxiliary editor",
        |application, _| {
            application.files.contains_key(notes)
                && application.files.contains_key(main)
                && application
                    .editor_state
                    .editor_keymap_targets
                    .keys()
                    .any(|(target, _)| *target == viewport)
        },
    );
    let view = super::inlay_hints_tests::body_view(application, notes, &window.notes.id);
    let editor = application
        .editor_state
        .editor_keymap_targets
        .iter()
        .find_map(|((target_viewport, id), (target, _))| {
            (*target_viewport == viewport && *target == view).then_some(*id)
        })
        .expect("the auxiliary editor registers its keymap target");
    window.viewports.borrow_mut().focus.insert(viewport, editor);
    application
        .store
        .set_view_state(
            view,
            taide_native_editor::view::SelectionSet {
                primary: 0,
                selections: vec![taide_native_editor::view::Selection {
                    anchor: 0,
                    head: SELECTED.len(),
                }],
            },
            Default::default(),
            Vec::new(),
        )
        .unwrap();
    main_unfocused_step(application, &window.context);

    let copied = menu_request(
        application,
        &window.context,
        &window.viewports,
        &menu,
        viewport,
        (
            crate::app_menu::COPY_ID,
            egui::ViewportCommand::RequestCopy,
            egui::Event::Copy,
        ),
    );
    assert!(
        copied
            .platform_output
            .commands
            .contains(&egui::OutputCommand::CopyText(SELECTED.into())),
        "{:?}",
        copied.platform_output.commands
    );
    assert_eq!(text(application, notes), ORIGINAL);

    menu_request(
        application,
        &window.context,
        &window.viewports,
        &menu,
        viewport,
        (
            crate::app_menu::PASTE_ID,
            egui::ViewportCommand::RequestPaste,
            egui::Event::Paste(PASTED.trim_end().into()),
        ),
    );
    assert_eq!(text(application, notes), PASTED);

    for (id, expected) in [
        (crate::app_menu::UNDO_ID, ORIGINAL),
        (crate::app_menu::REDO_ID, PASTED),
    ] {
        menu.send(id.into()).unwrap();
        main_unfocused_step(application, &window.context);
        assert_eq!(text(application, notes), expected, "{id}");
    }

    menu.send(crate::app_menu::SELECT_ALL_ID.into()).unwrap();
    main_unfocused_step(application, &window.context);
    let selection = &application.store.views().get(view).unwrap().selection;
    let primary = selection.selections[selection.primary];
    assert_eq!(
        (
            primary.anchor.min(primary.head),
            primary.anchor.max(primary.head)
        ),
        (0, PASTED.len())
    );

    let cut = menu_request(
        application,
        &window.context,
        &window.viewports,
        &menu,
        viewport,
        (
            crate::app_menu::CUT_ID,
            egui::ViewportCommand::RequestCut,
            egui::Event::Cut,
        ),
    );
    assert!(
        cut.platform_output
            .commands
            .contains(&egui::OutputCommand::CopyText(PASTED.into())),
        "{:?}",
        cut.platform_output.commands
    );
    assert_eq!(text(application, notes), "");
    assert_eq!(text(application, main), ORIGINAL);
}

#[test]
fn 실제_app_보조_창_파일_탭_메뉴의_다시열기는_편집기와_미리보기를_전환한다() {
    const IMAGE_FILE: &str = "pic.png";
    const IMAGE_TEXT: &str = "synthetic-image-bytes";
    let mut fixture = Fixture {
        directory: std::env::temp_dir().join(format!(
            "taide-native-auxiliary-reopen-{}",
            ProjectId::new()
        )),
        application: None,
    };
    let data = fixture.directory.join("data");
    let root = fixture.directory.join("alpha");
    for directory in [&data, &root] {
        std::fs::create_dir_all(directory).unwrap();
    }
    std::fs::write(root.join(IMAGE_FILE), IMAGE_TEXT).unwrap();
    let image = file_tab(&root.join(IMAGE_FILE));
    let image_path = root.join(IMAGE_FILE).to_str().unwrap().to_owned();
    let alpha = ProjectId::new();
    let slot = ShellSlotId::new();
    let state = isolated_state(data);
    insert_project(&state, &alpha, &root, "alpha", false);
    {
        let mut layouts = state.layouts.write();
        let layout = layouts.get_mut(&alpha).unwrap();
        let main_pane = PaneId::new();
        layout.root = PaneNode::Leaf {
            id: main_pane.clone(),
            tabs: Vec::new(),
            active: None,
        };
        layout.focused_pane = main_pane;
        layout.shell_view.sidebar_collapsed = true;
        layout.auxiliary_windows = vec![auxiliary_window(FIRST_SLOT, &image)];
    }
    {
        let mut session = state.session.write();
        session.projects = vec![project_ref(&alpha, &root, "alpha")];
        session.active_project = Some(alpha.clone());
        session.shell_slots = Some(ShellSlotTree::Leaf {
            slot_id: slot.clone(),
            project_id: alpha.clone(),
        });
        session.focused_shell_slot = Some(slot);
    }
    let context = launch(&mut fixture, state);
    let viewports = install_viewports(&context);
    let application = fixture.application.as_mut().unwrap();
    let viewport = viewport_of(application, &alpha, FIRST_SLOT);
    let send = |application: &mut NativeApplication, events: Vec<egui::Event>| {
        viewports.borrow_mut().events.insert(viewport, events);
        step(application, &context, Vec::new());
        viewports
            .borrow()
            .outputs
            .get(&viewport)
            .cloned()
            .unwrap_or_default()
    };
    let wait = |application: &mut NativeApplication,
                phase: &str,
                ready: &dyn Fn(&egui::FullOutput) -> Option<egui::Rect>| {
        let deadline = Instant::now() + DEADLINE;
        loop {
            if let Some(rect) = ready(&send(application, Vec::new()))
                && !taide_native_ui::ui_menu::is_moving(&context)
            {
                return rect;
            }
            assert!(Instant::now() < deadline, "phase={phase}");
            crate::idle_step::idle(&context);
        }
    };
    let submenu_label = presentation::message(&application.locale, "tab.reopenEditorWith", &[]);
    let submenu = |output: &egui::FullOutput| {
        output
            .platform_output
            .accesskit_update
            .as_ref()?
            .nodes
            .iter()
            .filter(|(_, node)| {
                node.label()
                    .is_some_and(|text| text.starts_with(&submenu_label))
            })
            .find_map(|(_, node)| node.bounds())
            .map(|bounds| {
                egui::Rect::from_min_max(
                    egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                    egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
                )
            })
    };

    assert_eq!(
        application.preview_state.open_with.surface(&image_path),
        crate::open_with::Surface::Preview(crate::open_with::PreviewKind::Image)
    );
    for (key, expected) in [
        ("explorer.openWithEditor", crate::open_with::Surface::Editor),
        (
            "explorer.openWithPreview",
            crate::open_with::Surface::Preview(crate::open_with::PreviewKind::Image),
        ),
    ] {
        let tab = wait(application, "auxiliary tab", &|output| {
            node_rect(output, IMAGE_FILE, tab_bar())
        });
        send(
            application,
            pointer(tab.center(), egui::PointerButton::Secondary),
        );
        let parent = wait(application, "reopen submenu", &submenu);
        send(
            application,
            vec![egui::Event::PointerMoved(parent.center())],
        );
        let label = presentation::message(&application.locale, key, &[]);
        let beside = egui::Rect::from_min_max(
            egui::pos2(parent.right(), 0.0),
            egui::pos2(f32::INFINITY, f32::INFINITY),
        );
        let item = wait(application, key, &|output| {
            node_rect(output, &label, beside)
        });
        send(
            application,
            pointer(item.center(), egui::PointerButton::Primary),
        );
        assert_eq!(
            application.preview_state.open_with.surface(&image_path),
            expected,
            "{key}"
        );
        if expected == crate::open_with::Surface::Editor {
            wait(application, "auxiliary editor body", &|_| {
                viewports
                    .borrow()
                    .shows(viewport, IMAGE_TEXT)
                    .then_some(egui::Rect::NOTHING)
            });
        }
    }
}

#[test]
fn 실제_app_보조_창_html_편집기도_emmet_축약식을_공급_수락하고_되돌린다() {
    const EMMET_FILE: &str = "index.html";
    const EMMET_ORIGINAL: &str = "div.foo>span";
    const EMMET_EXPANDED: &str = "<div class=\"foo\"><span></span></div>";
    const EMMET_DETAIL: &str = "Emmet abbreviation";
    let mut fixture = Fixture {
        directory: std::env::temp_dir()
            .join(format!("taide-native-auxiliary-emmet-{}", ProjectId::new())),
        application: None,
    };
    let data = fixture.directory.join("data");
    let source = fixture.directory.join("alpha");
    for directory in [&data, &source] {
        std::fs::create_dir_all(directory).unwrap();
    }
    std::fs::write(source.join(EMMET_FILE), EMMET_ORIGINAL).unwrap();
    let root = source.canonicalize().unwrap();
    let file = root.join(EMMET_FILE);
    let path = file.to_str().unwrap().to_owned();
    let tab = file_tab(&file);
    let project = ProjectId::new();
    let slot = ShellSlotId::new();
    let state = isolated_state(data);
    insert_project(&state, &project, &root, "alpha", false);
    {
        let mut layouts = state.layouts.write();
        let layout = layouts.get_mut(&project).unwrap();
        let pane = PaneId::new();
        layout.root = PaneNode::Leaf {
            id: pane.clone(),
            tabs: Vec::new(),
            active: None,
        };
        layout.focused_pane = pane;
        layout.auxiliary_windows = vec![auxiliary_window(FIRST_SLOT, &tab)];
    }
    {
        let mut session = state.session.write();
        session.projects = vec![project_ref(&project, &root, "alpha")];
        session.active_project = Some(project.clone());
        session.shell_slots = Some(ShellSlotTree::Leaf {
            slot_id: slot.clone(),
            project_id: project.clone(),
        });
        session.focused_shell_slot = Some(slot);
    }
    let context = launch(&mut fixture, state);
    let viewports = install_viewports(&context);
    let application = fixture.application.as_mut().unwrap();
    let viewport = viewport_of(application, &project, FIRST_SLOT);
    application
        .preview_state
        .open_with
        .set(path.clone(), crate::open_with::Mode::Editor);
    step_until(
        application,
        &context,
        "auxiliary html document",
        |application, _| application.files.contains_key(&path),
    );
    let document = application.files[&path].id;
    let view = super::inlay_hints_tests::body_view(application, &path, &tab.id);
    application
        .store
        .set_view_state(
            view,
            taide_native_editor::view::SelectionSet {
                primary: 0,
                selections: vec![taide_native_editor::view::Selection {
                    anchor: EMMET_ORIGINAL.len(),
                    head: EMMET_ORIGINAL.len(),
                }],
            },
            Default::default(),
            Vec::new(),
        )
        .unwrap();
    let editor = application
        .editor_state
        .editor_keymap_targets
        .iter()
        .find_map(|((target_viewport, id), (target, _))| {
            (*target_viewport == viewport && *target == view).then_some(*id)
        })
        .expect("the auxiliary editor registers its keymap target");
    viewports.borrow_mut().focus.insert(viewport, editor);
    application.editor_state.document_edits.push((
        tab.id.clone(),
        DocumentEdit::Completion(taide_native_editor::completion::Command::Trigger),
    ));
    step_until(
        application,
        &context,
        "auxiliary Emmet candidate",
        |application, _| {
            application
                .editor_state
                .editor_completion
                .candidates(&application.store, view)
                .is_some_and(|items| {
                    items
                        .iter()
                        .any(|candidate| candidate.item.detail.as_deref() == Some(EMMET_DETAIL))
                })
        },
    );
    step_until(
        application,
        &context,
        "auxiliary built-in completion settled",
        |application, _| {
            !application
                .editor_state
                .editor_completion
                .pending(&application.store, view)
        },
    );
    step(application, &context, Vec::new());
    assert_eq!(
        application
            .editor_state
            .editor_completion
            .request(&application.store, view)
            .map(|request| request.viewport),
        Some(viewport)
    );
    let text = |application: &NativeApplication| {
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string()
    };
    {
        let mut shared = viewports.borrow_mut();
        shared.focus.insert(viewport, editor);
        shared
            .events
            .insert(viewport, key(egui::Key::Tab, egui::Modifiers::NONE));
    }
    step_until(
        application,
        &context,
        "auxiliary Emmet accepted",
        |application, _| text(application) == EMMET_EXPANDED,
    );
    assert!(application.store.undo(document).unwrap());
    assert_eq!(text(application), EMMET_ORIGINAL);
}

#[test]
fn 실제_app_보조_창에서_탭을_끄는_동안에는_모든_창의_web_view_숨김_판정이_참이다() {
    const TAB_DRAG_TRAVEL: f32 = 24.0;
    let mut window = single_window("tab-drag");
    let application = window.fixture.application.as_mut().unwrap();
    let viewport = viewport_of(application, &window.project, FIRST_SLOT);
    let deadline = Instant::now() + DEADLINE;
    let tab = loop {
        step(application, &window.context, Vec::new());
        let output = window.viewports.borrow().outputs.get(&viewport).cloned();
        if let Some(tab) = output.and_then(|output| node_rect(&output, "notes.txt", tab_bar())) {
            break tab;
        }
        assert!(Instant::now() < deadline, "auxiliary tab");
        crate::idle_step::idle(&window.context);
    };
    let button = |pos, pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    let moved = tab.center() + egui::vec2(TAB_DRAG_TRAVEL, 0.0);
    for events in [
        vec![
            egui::Event::PointerMoved(tab.center()),
            button(tab.center(), true),
        ],
        vec![egui::Event::PointerMoved(moved)],
    ] {
        window
            .viewports
            .borrow_mut()
            .events
            .insert(viewport, events);
        step(application, &window.context, Vec::new());
    }
    assert!(taide_native_ui::tab_drag::is_dragging_in(
        &window.context,
        viewport
    ));
    assert!(!taide_native_ui::tab_drag::is_dragging_in(
        &window.context,
        egui::ViewportId::ROOT
    ));
    assert!(application.is_any_window_tab_dragging(&window.context));

    window
        .viewports
        .borrow_mut()
        .events
        .insert(viewport, vec![button(moved, false)]);
    step(application, &window.context, Vec::new());
    assert!(!application.is_any_window_tab_dragging(&window.context));
}

fn unfocused_until(
    application: &mut NativeApplication,
    context: &egui::Context,
    phase: &str,
    ready: impl Fn(&egui::FullOutput) -> bool,
) -> egui::FullOutput {
    let deadline = Instant::now() + DEADLINE;
    loop {
        let output = main_unfocused_step(application, context);
        if ready(&output) {
            return output;
        }
        assert!(Instant::now() < deadline, "phase={phase}");
        crate::idle_step::idle(context);
    }
}

fn paints_text(output: &egui::FullOutput, text: &str) -> bool {
    output.shapes.iter().any(
        |clipped| matches!(&clipped.shape, egui::Shape::Text(shape) if shape.galley.text() == text),
    )
}

#[test]
fn 실제_app_toast는_동작한_보조_창에만_뜨고_주_창_provider_toast는_주_창에_남으며_창과_함께_사라진다()
 {
    let mut window = single_window("toasts");
    let application = window.fixture.application.as_mut().unwrap();
    let viewport = viewport_of(application, &window.project, FIRST_SLOT);
    main_unfocused_step(application, &window.context);
    main_unfocused_step(application, &window.context);
    assert!(application.toasts.auxiliary(viewport).is_some());

    let error = AppError::Internal("synthetic auxiliary toast".into());
    let failure = crate::toast::describe_error(&application.locale, &error);
    application.report(&error);
    let is_error = |toasts: &crate::toast::Toasts| {
        toasts.is_showing(taide_native_ui::toast::Kind::Error, &failure)
    };
    assert!(is_error(application.toasts.auxiliary(viewport).unwrap()));
    assert!(!is_error(application.toasts.main()));
    let main_output = unfocused_until(application, &window.context, "auxiliary toast", |_| {
        window.viewports.borrow().shows(viewport, &failure)
    });
    assert!(!paints_text(&main_output, &failure));

    let hint = presentation::message(&application.locale, "app.externalEditorTabHint", &[]);
    application.apply_shell_reply(
        &window.context,
        domains::shell::Reply::ExternalOpensProcessed(vec![
            crate::external_open::Outcome::WaitRegistered,
        ]),
    );
    unfocused_until(
        application,
        &window.context,
        "main provider toast",
        |output| paints_text(output, &hint),
    );
    assert!(!window.viewports.borrow().shows(viewport, &hint));

    window.viewports.borrow_mut().close.insert(viewport);
    step_until(
        application,
        &window.context,
        "auxiliary window closed",
        |application, _| !is_window_open(application, &window.project, FIRST_SLOT),
    );
    assert!(application.toasts.auxiliary(viewport).is_none());
    assert!(
        !application
            .toasts
            .is_showing(taide_native_ui::toast::Kind::Error, &failure)
    );
}

#[test]
fn 실제_app_보조_창_html_미리보기는_그_창_pass의_배치로_그_창_web_view를_맞추고_닫힘과_함께_해제한다()
 {
    const PAGE_FILE: &str = "page.html";
    let mut fixture = Fixture {
        directory: std::env::temp_dir().join(format!(
            "taide-native-auxiliary-web-view-{}",
            ProjectId::new()
        )),
        application: None,
    };
    let data = fixture.directory.join("data");
    let root = fixture.directory.join("alpha");
    for directory in [&data, &root] {
        std::fs::create_dir_all(directory).unwrap();
    }
    std::fs::write(root.join("main.txt"), "synthetic\n").unwrap();
    std::fs::write(root.join(PAGE_FILE), "<p>synthetic</p>").unwrap();
    let main = file_tab(&root.join("main.txt"));
    let page_tab = file_tab(&root.join(PAGE_FILE));
    let page = root.join(PAGE_FILE).to_str().unwrap().to_owned();
    let project = ProjectId::new();
    let slot = ShellSlotId::new();
    let state = isolated_state(data);
    insert_project(&state, &project, &root, "alpha", false);
    {
        let mut layouts = state.layouts.write();
        let layout = layouts.get_mut(&project).unwrap();
        let pane = PaneId::new();
        layout.root = PaneNode::Leaf {
            id: pane.clone(),
            tabs: vec![main.clone()],
            active: Some(main.id.clone()),
        };
        layout.focused_pane = pane;
        layout.auxiliary_windows = vec![auxiliary_window(FIRST_SLOT, &page_tab)];
    }
    {
        let mut session = state.session.write();
        session.projects = vec![project_ref(&project, &root, "alpha")];
        session.active_project = Some(project.clone());
        session.shell_slots = Some(ShellSlotTree::Leaf {
            slot_id: slot.clone(),
            project_id: project.clone(),
        });
        session.focused_shell_slot = Some(slot);
    }
    let context = launch(&mut fixture, state);
    let viewports = install_viewports(&context);
    let application = fixture.application.as_mut().unwrap();
    application
        .preview_state
        .open_with
        .set(page.clone(), crate::open_with::Mode::Preview);
    let viewport = viewport_of(application, &project, FIRST_SLOT);
    step_until(
        application,
        &context,
        "helper read settled",
        |application, _| {
            let previews = &application.preview_state.web_previews;
            previews.active_request().is_none() && previews.error(&page).is_some()
        },
    );
    let source = std::path::Path::new(&page);
    let approved = crate::preview_web::approval(&application.services.state, source).unwrap();
    let inject_ready_source = |application: &mut NativeApplication| {
        let (owner, _) = crate::preview_web_resource::Owner::admit(
            application.services.state.clone(),
            source.into(),
            approved.clone(),
        )
        .unwrap();
        let prepared = crate::preview_web::Prepared {
            canonical: approved.canonical.clone(),
            source: crate::preview_web_document::source_url(&approved.canonical).unwrap(),
            html: Arc::new("<p>synthetic</p>".into()),
            owner,
            ticket: None,
        };
        let previews = &mut application.preview_state.web_previews;
        previews.invalidate(&page);
        let request = previews.begin(&page).unwrap();
        previews.accept(request, Ok(prepared), 0);
        assert!(previews.source(&page).is_some());
    };
    let parent_unavailable = format!(
        "native web preview renderer failed: {:?}",
        AppError::Internal(super::domains::preview::AUXILIARY_WEB_PARENT_UNAVAILABLE.into()).kind()
    );

    inject_ready_source(application);
    record_change(application, &project, FsChangeKind::Modified, &page);
    step(application, &context, Vec::new());
    assert!(
        application
            .preview_state
            .web_previews
            .source(&page)
            .is_none()
    );
    assert!(!application.failure_log.logged.contains(&parent_unavailable));

    let deadline = Instant::now() + DEADLINE;
    loop {
        if application
            .preview_state
            .web_previews
            .source(&page)
            .is_none()
        {
            inject_ready_source(application);
        }
        step(application, &context, Vec::new());
        if matches!(
            application.preview_state.web_previews.error(&page),
            Some(crate::preview::Failure::Decode(_))
        ) && application.failure_log.logged.contains(&parent_unavailable)
        {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "phase=auxiliary web parent unavailable"
        );
        crate::idle_step::idle(&context);
    }
    assert!(
        application
            .preview_state
            .web_previews
            .source(&page)
            .is_none()
    );
    assert!(
        application
            .preview_state
            .auxiliary_web_views
            .contains_key(&viewport)
    );
    assert!(application.preview_state.web_views.open_tabs().is_empty());

    viewports.borrow_mut().close.insert(viewport);
    step_until(
        application,
        &context,
        "auxiliary window closed",
        |application, _| !is_window_open(application, &project, FIRST_SLOT),
    );
    assert!(
        !application
            .preview_state
            .auxiliary_web_views
            .contains_key(&viewport)
    );
}

const WINDOW_PREVIEW_THEME: &str = "solarized-light";
const MAIN_PREVIEW_THEME: &str = "dracula";
const BACKDROP_AREA: f32 = AUXILIARY_SCREEN[0] * AUXILIARY_SCREEN[1] / 2.0;

fn settings_tab() -> Tab {
    Tab {
        id: TabId::new(),
        kind: TabKind::Settings,
        title: "Settings".into(),
        pinned: false,
        preview: false,
        dirty: false,
        view_state: None,
    }
}

fn paints_backdrop(output: &egui::FullOutput, fill: egui::Color32) -> bool {
    output.shapes.iter().any(|clipped| {
        matches!(&clipped.shape, egui::Shape::Rect(rect) if rect.fill == fill && rect.rect.area() >= BACKDROP_AREA)
    })
}

fn paints_fill(output: &egui::FullOutput, fill: egui::Color32) -> bool {
    output
        .shapes
        .iter()
        .any(|clipped| matches!(&clipped.shape, egui::Shape::Rect(rect) if rect.fill == fill))
}

fn set_theme_editor(
    application: &mut NativeApplication,
    owner: &crate::settings_view::Owner,
    theme: Option<&str>,
) {
    application
        .settings_state
        .settings_views
        .inspection_mut()
        .get_mut(owner)
        .unwrap()
        .editor = theme.map(|theme| {
        crate::theme_editor::Editor::new(
            owner.clone(),
            theme.into(),
            crate::theme_draft::Mode::Create,
            "Preview copy".into(),
        )
        .unwrap()
    });
}

#[test]
fn 실제_app_보조_창_theme_preview는_그_창에만_그려지고_메인_preview_중에도_자기_preview나_확정_테마를_쓴다()
 {
    let mut fixture = Fixture {
        directory: std::env::temp_dir().join(format!(
            "taide-native-auxiliary-theme-preview-{}",
            ProjectId::new()
        )),
        application: None,
    };
    let data = fixture.directory.join("data");
    let root = fixture.directory.join("alpha");
    for directory in [&data, &root] {
        std::fs::create_dir_all(directory).unwrap();
    }
    let main_settings = settings_tab();
    let window_settings = settings_tab();
    let window_layout = auxiliary_window(FIRST_SLOT, &window_settings);
    let project = ProjectId::new();
    let slot = ShellSlotId::new();
    let main_pane = PaneId::new();
    let main_owner = crate::settings_view::Owner {
        project: project.clone(),
        pane: main_pane.clone(),
        tab: main_settings.id.clone(),
    };
    let window_owner = crate::settings_view::Owner {
        project: project.clone(),
        pane: window_layout.focused_pane.clone(),
        tab: window_settings.id.clone(),
    };
    let state = isolated_state(data);
    insert_project(&state, &project, &root, "alpha", false);
    {
        let mut layouts = state.layouts.write();
        let layout = layouts.get_mut(&project).unwrap();
        layout.root = PaneNode::Leaf {
            id: main_pane.clone(),
            tabs: vec![main_settings.clone()],
            active: Some(main_settings.id.clone()),
        };
        layout.focused_pane = main_pane;
        layout.auxiliary_windows = vec![window_layout];
    }
    {
        let mut session = state.session.write();
        session.projects = vec![project_ref(&project, &root, "alpha")];
        session.active_project = Some(project.clone());
        session.shell_slots = Some(ShellSlotTree::Leaf {
            slot_id: slot.clone(),
            project_id: project.clone(),
        });
        session.focused_shell_slot = Some(slot);
    }
    let context = launch(&mut fixture, state.clone());
    let viewports = install_viewports(&context);
    let application = fixture.application.as_mut().unwrap();
    let viewport = viewport_of(application, &project, FIRST_SLOT);
    step_until(
        application,
        &context,
        "settings mounted",
        |application, _| {
            let views = application.settings_state.settings_views.inspection();
            views
                .get(&main_owner)
                .is_some_and(|view| view.viewport == egui::ViewportId::ROOT)
                && views
                    .get(&window_owner)
                    .is_some_and(|view| view.viewport == viewport)
        },
    );
    let theme = |id: &str| taide_runtime::theme_actions::theme_get(&state, id.into()).unwrap();
    let color_of = |theme: &taide_model::theme::ResolvedTheme, token: &str| {
        presentation::color(theme, token).unwrap()
    };
    let resolved = application.settings_state.resolved_theme.clone();
    let window_preview = theme(WINDOW_PREVIEW_THEME);
    let main_preview = theme(MAIN_PREVIEW_THEME);
    let resolved_background = color_of(&resolved, "app.background");
    let window_background = color_of(&window_preview, "app.background");
    let main_background = color_of(&main_preview, "app.background");
    let resolved_input = color_of(&resolved, "panel.inputBackground");
    let window_input = color_of(&window_preview, "panel.inputBackground");
    assert_ne!(resolved_background, window_background);
    assert_ne!(resolved_background, main_background);
    assert_ne!(window_background, main_background);
    assert_ne!(resolved_input, window_input);
    let window_paints = |fill: egui::Color32| {
        viewports
            .borrow()
            .outputs
            .get(&viewport)
            .is_some_and(|output| paints_backdrop(output, fill))
    };

    set_theme_editor(application, &window_owner, Some(WINDOW_PREVIEW_THEME));
    let output = step_until(application, &context, "window preview", |_, _| {
        window_paints(window_background)
    });
    assert!(paints_backdrop(&output, resolved_background));
    assert!(!paints_backdrop(&output, window_background));
    assert!(!window_paints(resolved_background));
    {
        let viewports = viewports.borrow();
        let window_output = &viewports.outputs[&viewport];
        assert!(paints_fill(window_output, window_input));
        assert!(!paints_fill(window_output, resolved_input));
    }
    assert_eq!(application.shell.colors.background, resolved_background);
    assert_eq!(
        context.global_style().visuals.text_edit_bg_color(),
        resolved_input
    );
    assert!(application.settings_state.preview_theme.is_none());

    set_theme_editor(application, &main_owner, Some(MAIN_PREVIEW_THEME));
    step_until(application, &context, "main preview", |_, output| {
        paints_backdrop(output, main_background)
    });
    let output = step(application, &context, Vec::new());
    assert!(paints_backdrop(&output, main_background));
    assert!(window_paints(window_background));
    assert!(!window_paints(main_background));
    assert_eq!(application.shell.colors.background, main_background);

    set_theme_editor(application, &window_owner, None);
    step_until(application, &context, "window resolved", |_, _| {
        window_paints(resolved_background)
    });
    let output = step(application, &context, Vec::new());
    assert!(paints_backdrop(&output, main_background));
    assert!(window_paints(resolved_background));
    assert!(!window_paints(main_background));
    assert!(!window_paints(window_background));
    assert_eq!(application.shell.colors.background, main_background);
}

fn main_unfocused_until(
    application: &mut NativeApplication,
    context: &egui::Context,
    phase: &str,
    ready: impl Fn(&NativeApplication) -> bool,
) {
    let deadline = Instant::now() + DEADLINE;
    while !ready(application) {
        assert!(Instant::now() < deadline, "phase={phase}");
        main_unfocused_step(application, context);
        crate::idle_step::idle(context);
    }
}

#[test]
fn 실제_app_보조_창_저장_단축키는_그_창_탭을_저장하고_untitled_save_as는_그_창_pass에서_묻는다() {
    const ORIGINAL: &str = "synthetic\n";
    const TYPED: &str = "typed";
    let mut window = single_window("save-shortcut");
    let context = window.context.clone();
    let application = window.fixture.application.as_mut().unwrap();
    let viewport = viewport_of(application, &window.project, FIRST_SLOT);
    let [TabKind::File { path: notes }, TabKind::File { path: main }] =
        [&window.notes.kind, &window.main.kind]
    else {
        panic!("both windows show file tabs");
    };
    let asked = Arc::new(std::sync::Mutex::new(Vec::new()));
    let recorded = asked.clone();
    let picker_context = context.clone();
    application.editor_state.save_picker = Arc::new(move |_, _| {
        recorded.lock().unwrap().push(picker_context.viewport_id());
        None
    });
    step_until(
        application,
        &context,
        "auxiliary editor",
        |application, _| {
            application.files.contains_key(notes)
                && application.files.contains_key(main)
                && application
                    .editor_state
                    .editor_keymap_targets
                    .keys()
                    .any(|(target, _)| *target == viewport)
        },
    );
    let view = super::inlay_hints_tests::body_view(application, notes, &window.notes.id);
    let editor = application
        .editor_state
        .editor_keymap_targets
        .iter()
        .find_map(|((target_viewport, id), (target, _))| {
            (*target_viewport == viewport && *target == view).then_some(*id)
        })
        .expect("the auxiliary editor registers its keymap target");
    window.viewports.borrow_mut().focus.insert(viewport, editor);
    main_unfocused_step(application, &context);
    window
        .viewports
        .borrow_mut()
        .events
        .insert(viewport, vec![egui::Event::Text(TYPED.into())]);
    main_unfocused_step(application, &context);
    let document = application.files[notes.as_str()].id;
    let edited = application.store.documents().snapshot(document).unwrap();
    assert!(edited.dirty);
    assert!(edited.rope.to_string().contains(TYPED));

    window
        .viewports
        .borrow_mut()
        .events
        .insert(viewport, shortcut(egui::Key::S));
    main_unfocused_until(application, &context, "auxiliary save", |application| {
        !application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .dirty
    });
    assert_eq!(
        std::fs::read_to_string(notes.as_str()).unwrap(),
        edited.rope.to_string()
    );
    assert_eq!(std::fs::read_to_string(main.as_str()).unwrap(), ORIGINAL);
    assert!(asked.lock().unwrap().is_empty());

    let pane = application.controller.snapshot().layouts[&window.project].auxiliary_windows[0]
        .focused_pane
        .clone();
    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::NewUntitled {
            project: window.project.clone(),
            pane,
        }
    )));
    main_unfocused_until(application, &context, "auxiliary untitled", |application| {
        let snapshot = application.controller.snapshot();
        let PaneNode::Leaf { tabs, active, .. } =
            &snapshot.layouts[&window.project].auxiliary_windows[0].root
        else {
            return false;
        };
        tabs.iter().any(|tab| {
            Some(&tab.id) == active.as_ref()
                && matches!(tab.kind, TabKind::Untitled { .. })
                && application.untitled.contains_key(&tab.id)
        })
    });
    window
        .viewports
        .borrow_mut()
        .events
        .insert(viewport, shortcut(egui::Key::S));
    main_unfocused_until(application, &context, "auxiliary save as", |_| {
        !asked.lock().unwrap().is_empty()
    });
    assert_eq!(*asked.lock().unwrap(), vec![viewport]);
}

#[test]
fn 실제_app_보조_창_닫힘은_debounce_전에_그_창_문서만_mirror하고_메인_창_문서는_기다린다() {
    const MIRROR_DEBOUNCE_HOLD: Duration = Duration::from_secs(60);
    const WINDOW_DRAFT: &str = "window draft ";
    const QUIET_FRAMES: usize = 8;
    let mut fixture = Fixture {
        directory: std::env::temp_dir().join(format!(
            "taide-native-auxiliary-window-flush-{}",
            ProjectId::new()
        )),
        application: None,
    };
    let data = fixture.directory.join("data");
    let root = fixture.directory.join("alpha");
    for directory in [&data, &root] {
        std::fs::create_dir_all(directory).unwrap();
    }
    let root = root.canonicalize().unwrap();
    for name in ["main.txt", "notes.txt"] {
        std::fs::write(root.join(name), "synthetic\n").unwrap();
    }
    let main_tab = file_tab(&root.join("main.txt"));
    let notes_tab = file_tab(&root.join("notes.txt"));
    let project = ProjectId::new();
    let slot = ShellSlotId::new();
    let state = isolated_state(data);
    insert_project(&state, &project, &root, "alpha", false);
    {
        let mut layouts = state.layouts.write();
        let layout = layouts.get_mut(&project).unwrap();
        let pane = PaneId::new();
        layout.root = PaneNode::Leaf {
            id: pane.clone(),
            tabs: vec![main_tab.clone()],
            active: Some(main_tab.id.clone()),
        };
        layout.focused_pane = pane;
        layout.auxiliary_windows = vec![auxiliary_window(FIRST_SLOT, &notes_tab)];
    }
    {
        let mut session = state.session.write();
        session.projects = vec![project_ref(&project, &root, "alpha")];
        session.active_project = Some(project.clone());
        session.shell_slots = Some(ShellSlotTree::Leaf {
            slot_id: slot.clone(),
            project_id: project.clone(),
        });
        session.focused_shell_slot = Some(slot);
    }
    let context = launch(&mut fixture, state);
    let viewports = install_viewports(&context);
    let application = fixture.application.as_mut().unwrap();
    let viewport = viewport_of(application, &project, FIRST_SLOT);
    let held = Instant::now() + MIRROR_DEBOUNCE_HOLD;
    let mut drafts = Vec::new();
    for tab in [&main_tab, &notes_tab] {
        let TabKind::File { path } = &tab.kind else {
            panic!("both windows show file tabs");
        };
        step_until(application, &context, "editor view", |application, _| {
            application.files.contains_key(path)
                && application
                    .store
                    .views()
                    .for_document(application.files[path].id)
                    .any(|view| view.key.tab == tab.id)
        });
        let view = super::inlay_hints_tests::body_view(application, path, &tab.id);
        taide_native_editor::editing::replace_selections(
            &mut application.store,
            view,
            WINDOW_DRAFT,
            None,
        )
        .unwrap();
        let document = application.files[path].id;
        let snapshot = application.store.documents().snapshot(document).unwrap();
        application.editor_state.persistence.changed(
            document,
            snapshot.revision,
            held,
            true,
            Duration::ZERO,
        );
        drafts.push((path.clone(), snapshot.rope.to_string()));
    }
    let [(main, _), (notes, notes_draft)] = drafts.as_slice() else {
        panic!("two drafts");
    };
    let mirrors = |application: &NativeApplication| {
        taide_file::service::list_mirrors(&application.services.state.paths, &project).unwrap()
    };

    viewports.borrow_mut().close.insert(viewport);
    step_until(
        application,
        &context,
        "closing window mirror",
        |application, _| {
            mirrors(application)
                .iter()
                .any(|mirror| &mirror.path == notes && &mirror.content == notes_draft)
        },
    );
    for _ in 0..QUIET_FRAMES {
        step(application, &context, Vec::new());
    }
    assert!(!is_window_open(application, &project, FIRST_SLOT));
    assert!(
        mirrors(application)
            .iter()
            .all(|mirror| &mirror.path != main),
        "the main window is not the one closing"
    );
}
