use super::auxiliary_window_tests::{
    auxiliary_window, file_tab, install_viewports, step_until, viewport_of,
};
use super::inlay_hints_tests::key;
use super::project_rail_tests::{
    Fixture, insert_project, isolated_state, launch, node_rect, pointer, project_ref, step,
};
use super::*;
use taide_model::layout::PaneNode;
use taide_model::project::{ProjectRef, ShellSlotTree};

const AUX_SLOT: u32 = 1;
const MAIN_FILE: &str = "a.txt";
const AUX_FILE: &str = "b.txt";
const CREATED_FILE: &str = "c.txt";
const SETTLE_FRAMES: usize = 8;
const REVEAL_FAILURE: &str = "native explorer reveal failed:";

fn directories(name: &str) -> (Fixture, std::path::PathBuf, std::path::PathBuf) {
    let fixture = Fixture {
        directory: std::env::temp_dir().join(format!("taide-native-{name}-{}", ProjectId::new())),
        application: None,
    };
    let data = fixture.directory.join("data");
    let root = fixture.directory.join("alpha");
    std::fs::create_dir_all(&data).unwrap();
    (fixture, data, root)
}

fn open_in_slot(state: &AppState, projects: Vec<ProjectRef>, slot: &ShellSlotId) {
    let mut session = state.session.write();
    session.active_project = projects.first().map(|project| project.id.clone());
    session.shell_slots = projects.first().map(|project| ShellSlotTree::Leaf {
        slot_id: slot.clone(),
        project_id: project.id.clone(),
    });
    session.projects = projects;
    session.focused_shell_slot = Some(slot.clone());
}

fn texts(output: &egui::FullOutput) -> Vec<String> {
    output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
            _ => None,
        })
        .collect()
}

fn settle(application: &mut NativeApplication, context: &egui::Context) -> egui::FullOutput {
    (1..SETTLE_FRAMES).for_each(|_| {
        step(application, context, Vec::new());
    });
    step(application, context, Vec::new())
}

#[test]
fn 실제_app_보조_창은_problems를_그리지_않고_탐색기_선택과_새_파일은_그_mount에만_남는다() {
    let (mut fixture, data, root) = directories("explorer-mounts");
    std::fs::create_dir_all(&root).unwrap();
    for name in [MAIN_FILE, AUX_FILE] {
        std::fs::write(root.join(name), "synthetic\n").unwrap();
    }
    let main_path = root.join(MAIN_FILE).to_str().unwrap().to_owned();
    let aux_path = root.join(AUX_FILE).to_str().unwrap().to_owned();
    let created_path = root.join(CREATED_FILE).to_str().unwrap().to_owned();
    let alpha = ProjectId::new();
    let slot = ShellSlotId::new();
    let state = isolated_state(data);
    insert_project(&state, &alpha, &root, "alpha", false);
    {
        let mut layouts = state.layouts.write();
        let layout = layouts.get_mut(&alpha).unwrap();
        layout.shell_view.sidebar_collapsed = false;
        layout.auxiliary_windows =
            vec![auxiliary_window(AUX_SLOT, &file_tab(&root.join(AUX_FILE)))];
    }
    open_in_slot(&state, vec![project_ref(&alpha, &root, "alpha")], &slot);
    let context = launch(&mut fixture, state);
    let viewports = install_viewports(&context);
    let application = fixture.application.as_mut().unwrap();
    let auxiliary = viewport_of(application, &alpha, AUX_SLOT);
    let aux_mount = application
        .shell_state
        .auxiliary_windows
        .find(&alpha, AUX_SLOT)
        .unwrap()
        .explorer
        .clone();
    let selected = |application: &NativeApplication, mount: &ShellSlotId| {
        application
            .explorer_search_state
            .explorers
            .get(mount)
            .and_then(|explorer| explorer.selected.clone())
    };
    step_until(application, &context, "both explorers", |_, output| {
        node_rect(output, MAIN_FILE, egui::Rect::EVERYTHING).is_some()
            && viewports
                .borrow()
                .outputs
                .get(&auxiliary)
                .is_some_and(|output| {
                    node_rect(output, MAIN_FILE, egui::Rect::EVERYTHING).is_some()
                })
    });

    application.editor_state.problems.toggle(&slot);
    let title = presentation::message(&application.locale, "problems.title", &[]);
    let toggle = presentation::message(&application.locale, "problems.toggleAriaLabel", &[]);
    let main_output = step_until(application, &context, "main problems", |_, output| {
        texts(output).contains(&title)
    });
    assert!(node_rect(&main_output, &toggle, egui::Rect::EVERYTHING).is_some());
    let auxiliary_texts = viewports.borrow().texts(auxiliary);
    assert!(!auxiliary_texts.contains(&title), "{auxiliary_texts:?}");
    assert!(
        viewports
            .borrow()
            .outputs
            .get(&auxiliary)
            .is_some_and(|output| node_rect(output, &toggle, egui::Rect::EVERYTHING).is_none())
    );

    let row = node_rect(&main_output, MAIN_FILE, egui::Rect::EVERYTHING).unwrap();
    step(
        application,
        &context,
        pointer(row.center(), egui::PointerButton::Primary),
    );
    step_until(application, &context, "main selection", |application, _| {
        selected(application, &slot).as_deref() == Some(main_path.as_str())
            && selected(application, &aux_mount).as_deref() == Some(aux_path.as_str())
    });
    application
        .services
        .state
        .settings
        .write()
        .explorer_auto_reveal = false;

    let new_file = presentation::message(&application.locale, "explorer.newFile", &[]);
    let button = viewports
        .borrow()
        .outputs
        .get(&auxiliary)
        .and_then(|output| node_rect(output, &new_file, egui::Rect::EVERYTHING))
        .unwrap();
    viewports.borrow_mut().events.insert(
        auxiliary,
        pointer(button.center(), egui::PointerButton::Primary),
    );
    step_until(
        application,
        &context,
        "auxiliary draft",
        |application, _| {
            application
                .explorer_search_state
                .explorers
                .get(&aux_mount)
                .is_some_and(|explorer| explorer.create.is_some())
        },
    );
    assert!(
        application
            .explorer_search_state
            .explorers
            .get(&slot)
            .is_some_and(|explorer| explorer.create.is_none())
    );
    viewports
        .borrow_mut()
        .events
        .insert(auxiliary, vec![egui::Event::Text(CREATED_FILE.into())]);
    step(application, &context, Vec::new());
    viewports
        .borrow_mut()
        .events
        .insert(auxiliary, key(egui::Key::Enter, egui::Modifiers::NONE));
    step_until(
        application,
        &context,
        "auxiliary create",
        |application, _| {
            selected(application, &aux_mount).as_deref() == Some(created_path.as_str())
        },
    );
    assert!(std::path::Path::new(&created_path).is_file());
    assert_eq!(selected(application, &slot), Some(main_path));

    application.forget_explorer_search_project(&alpha);
    assert_eq!(
        application
            .explorer_search_state
            .explorers
            .of_project(&alpha)
            .count(),
        0
    );
    assert!(!application.explorer_search_state.trees.contains_key(&alpha));
}

#[test]
fn 실제_app_루트가_없는_프로젝트는_누락_안내와_다시_열기를_그리고_트리를_반복_요청하지_않는다() {
    let (mut fixture, data, root) = directories("explorer-root-missing");
    let alpha = ProjectId::new();
    let slot = ShellSlotId::new();
    let state = isolated_state(data);
    insert_project(&state, &alpha, &root, "alpha", true);
    state
        .layouts
        .write()
        .get_mut(&alpha)
        .unwrap()
        .shell_view
        .sidebar_collapsed = false;
    let mut missing = project_ref(&alpha, &root, "alpha");
    missing.root_missing = true;
    open_in_slot(&state, vec![missing], &slot);
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    let message = presentation::message(&application.locale, "explorer.projectRootMissing", &[]);
    let reopen = presentation::message(&application.locale, "explorer.reopenProject", &[]);
    let root_text = root.to_str().unwrap().to_owned();
    step_until(application, &context, "missing screen", |_, output| {
        texts(output).contains(&message)
    });
    let output = settle(application, &context);
    let shown = texts(&output);
    assert!(
        shown.contains(&message) && shown.contains(&root_text),
        "{shown:?}"
    );
    assert!(
        !application
            .explorer_search_state
            .tree_loading
            .contains(&alpha)
    );
    assert!(!application.explorer_search_state.trees.contains_key(&alpha));
    let button = output
        .platform_output
        .accesskit_update
        .as_ref()
        .unwrap()
        .nodes
        .iter()
        .find(|(_, node)| node.label() == Some(reopen.as_str()))
        .map(|(_, node)| node.clone())
        .unwrap();
    assert_eq!(button.role(), egui::accesskit::Role::Button);
    let errors = application.toasts.inspection().len();
    let bounds = button.bounds().unwrap();
    step(
        application,
        &context,
        pointer(
            egui::pos2(
                ((bounds.x0 + bounds.x1) / 2.0) as f32,
                ((bounds.y0 + bounds.y1) / 2.0) as f32,
            ),
            egui::PointerButton::Primary,
        ),
    );
    step_until(
        application,
        &context,
        "closed and reopen failed",
        |application, _| {
            !application
                .services
                .state
                .projects
                .read()
                .contains_key(&alpha)
                && application.toasts.inspection().len() > errors
        },
    );
}

#[test]
fn 실제_app_루트_플래그만_켜진_프로젝트는_다시_열기로_새_id의_트리를_보인다() {
    let (mut fixture, data, root) = directories("explorer-reopen");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join(MAIN_FILE), "synthetic\n").unwrap();
    let alpha = ProjectId::new();
    let slot = ShellSlotId::new();
    let state = isolated_state(data);
    insert_project(&state, &alpha, &root, "alpha", true);
    let mut flagged = project_ref(&alpha, &root, "alpha");
    flagged.root_missing = true;
    open_in_slot(&state, vec![flagged], &slot);
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    let reopen = presentation::message(&application.locale, "explorer.reopenProject", &[]);
    let output = step_until(application, &context, "reopen button", |_, output| {
        node_rect(output, &reopen, egui::Rect::EVERYTHING).is_some()
    });
    let button = node_rect(&output, &reopen, egui::Rect::EVERYTHING).unwrap();
    step(
        application,
        &context,
        pointer(button.center(), egui::PointerButton::Primary),
    );
    let root_text = std::fs::canonicalize(&root)
        .unwrap()
        .to_str()
        .unwrap()
        .to_owned();
    step_until(application, &context, "closed", |application, _| {
        !application
            .services
            .state
            .projects
            .read()
            .contains_key(&alpha)
    });
    step_until(application, &context, "reopened", |application, _| {
        application
            .services
            .state
            .projects
            .read()
            .values()
            .any(|project| project.root == root_text)
    });
    step_until(application, &context, "reopened tree", |_, output| {
        node_rect(output, MAIN_FILE, egui::Rect::EVERYTHING).is_some()
    });
}

#[test]
fn 실제_app_트리_조회_실패는_누락_화면으로_멈추고_watcher_갱신_성공에_복귀하며_툴바_실패는_표시하지_않는다()
 {
    let (mut fixture, data, root) = directories("explorer-tree-failure");
    std::fs::create_dir_all(root.parent().unwrap()).unwrap();
    std::fs::write(&root, "not a directory\n").unwrap();
    let alpha = ProjectId::new();
    let slot = ShellSlotId::new();
    let state = isolated_state(data);
    insert_project(&state, &alpha, &root, "alpha", false);
    state
        .layouts
        .write()
        .get_mut(&alpha)
        .unwrap()
        .shell_view
        .sidebar_collapsed = false;
    open_in_slot(&state, vec![project_ref(&alpha, &root, "alpha")], &slot);
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    let message = presentation::message(&application.locale, "explorer.projectRootMissing", &[]);
    step_until(
        application,
        &context,
        "tree failure",
        |application, output| {
            application
                .explorer_search_state
                .tree_failures
                .contains(&alpha)
                && texts(output).contains(&message)
        },
    );
    let output = settle(application, &context);
    assert!(
        !application
            .explorer_search_state
            .tree_loading
            .contains(&alpha)
    );
    let errors = application.toasts.inspection().len();
    let logged = application.failure_log.logged.clone();
    let refresh = presentation::message(&application.locale, "explorer.refresh", &[]);
    let button = node_rect(&output, &refresh, egui::Rect::EVERYTHING).unwrap();
    step(
        application,
        &context,
        pointer(button.center(), egui::PointerButton::Primary),
    );
    settle(application, &context);
    assert_eq!(application.failure_log.logged, logged);
    assert_eq!(application.toasts.inspection().len(), errors);
    assert!(
        application
            .explorer_search_state
            .tree_failures
            .contains(&alpha)
    );

    std::fs::remove_file(&root).unwrap();
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join(MAIN_FILE), "synthetic\n").unwrap();
    application
        .explorer_search_state
        .tree_changes
        .merge(alpha.clone(), None);
    step_until(
        application,
        &context,
        "tree restored",
        |application, output| {
            !application
                .explorer_search_state
                .tree_failures
                .contains(&alpha)
                && node_rect(output, MAIN_FILE, egui::Rect::EVERYTHING).is_some()
        },
    );
}

#[test]
fn 실제_app_활성_파일_자동_reveal은_설정과_사이드바_보임을_따르고_조용히_실패한다() {
    let (mut fixture, data, root) = directories("explorer-auto-reveal");
    let deep = root.join("src/deep");
    std::fs::create_dir_all(&deep).unwrap();
    for path in [deep.join("a.txt"), root.join("b.txt"), root.join("c.txt")] {
        std::fs::write(path, "synthetic\n").unwrap();
    }
    let path_of = |path: std::path::PathBuf| path.to_str().unwrap().to_owned();
    let [deep_path, b_path, c_path] =
        [deep.join("a.txt"), root.join("b.txt"), root.join("c.txt")].map(path_of);
    let alpha = ProjectId::new();
    let slot = ShellSlotId::new();
    let state = isolated_state(data);
    insert_project(&state, &alpha, &root, "alpha", false);
    {
        let mut layouts = state.layouts.write();
        let layout = layouts.get_mut(&alpha).unwrap();
        let pane = PaneId::new();
        let tab = file_tab(&deep.join("a.txt"));
        layout.root = PaneNode::Leaf {
            id: pane.clone(),
            tabs: vec![tab.clone()],
            active: Some(tab.id),
        };
        layout.focused_pane = pane;
        layout.shell_view.sidebar_collapsed = false;
    }
    open_in_slot(&state, vec![project_ref(&alpha, &root, "alpha")], &slot);
    let context = launch(&mut fixture, state);
    let services = fixture.application.as_ref().unwrap().services.clone();
    let application = fixture.application.as_mut().unwrap();
    let selected = |application: &NativeApplication| {
        application
            .explorer_search_state
            .explorers
            .get(&slot)
            .and_then(|explorer| explorer.selected.clone())
    };
    let tree = egui::Id::new(("native-tree-focus", &alpha));
    step_until(
        application,
        &context,
        "reveal active file",
        |application, _| {
            selected(application).as_deref() == Some(deep_path.as_str())
                && application
                    .explorer_search_state
                    .trees
                    .get(&alpha)
                    .is_some_and(|page| page.rows.iter().any(|row| row.path == deep_path))
        },
    );
    assert!(!context.memory(|memory| memory.has_focus(tree)));

    let open = |application: &mut NativeApplication, path: &str| {
        assert!(
            application.submit(HostCommand::Editor(domains::editor::Command::OpenFileTab {
                project: alpha.clone(),
                pane: None,
                path: path.to_owned(),
                preview: false,
            }))
        );
    };
    let is_active = |path: &str| {
        let layouts = services.state.layouts.read();
        let layout = &layouts[&alpha];
        taide_native_ui::snapshot::active_tab(&layout.root, &layout.focused_pane).is_some_and(
            |tab| matches!(&tab.kind, TabKind::File { path: active } if active == path),
        )
    };
    services.state.settings.write().explorer_auto_reveal = false;
    open(application, &b_path);
    step_until(application, &context, "b active", |_, _| is_active(&b_path));
    settle(application, &context);
    assert_eq!(selected(application), Some(deep_path.clone()));
    services.state.settings.write().explorer_auto_reveal = true;
    step_until(application, &context, "select only b", |application, _| {
        selected(application).as_deref() == Some(b_path.as_str())
    });

    application
        .controller
        .submit(ShellMutation::SetSidebarCollapsed {
            project: alpha.clone(),
            collapsed: true,
        })
        .unwrap();
    settle(application, &context);
    open(application, &c_path);
    step_until(application, &context, "c active", |_, _| is_active(&c_path));
    settle(application, &context);
    assert_eq!(selected(application), Some(b_path.clone()));
    application
        .controller
        .submit(ShellMutation::SetSidebarCollapsed {
            project: alpha.clone(),
            collapsed: false,
        })
        .unwrap();
    step_until(
        application,
        &context,
        "reveal after expand",
        |application, _| selected(application).as_deref() == Some(c_path.as_str()),
    );

    let missing = root
        .join("missing-dir/missing.txt")
        .to_str()
        .unwrap()
        .to_owned();
    let errors = application.toasts.inspection().len();
    let is_reveal_logged = |application: &NativeApplication| {
        application
            .failure_log
            .logged
            .iter()
            .any(|message| message.starts_with(REVEAL_FAILURE))
    };
    let reveal = |application: &mut NativeApplication, quiet: bool| {
        application.submit(HostCommand::ExplorerSearch(
            domains::explorer_search::Command::RevealExplorerPath {
                project: alpha.clone(),
                mount: slot.clone(),
                path: missing.clone(),
                rename: false,
                quiet,
            },
        ));
    };
    reveal(application, true);
    settle(application, &context);
    assert!(!is_reveal_logged(application));
    assert_eq!(application.toasts.inspection().len(), errors);
    reveal(application, false);
    step_until(
        application,
        &context,
        "loud reveal failure",
        |application, _| is_reveal_logged(application),
    );
    assert_eq!(application.toasts.inspection().len(), errors);
}

const MENU_FILES: [(&str, &str); 3] = [
    ("note.txt", "needle top\n"),
    ("page.html", "<p></p>\n"),
    ("node_modules/pkg/inner.txt", "needle inner\n"),
];
const IGNORED_FOLDER: &str = "node_modules";
pub(super) const ROW_CLICK_INSET: f32 = 8.0;

fn terminal_cwds(application: &NativeApplication, project: &ProjectId) -> Vec<String> {
    let layouts = application.services.state.layouts.read();
    crate::tabs::tabs_in(&layouts[project].root)
        .into_iter()
        .filter_map(|tab| match &tab.kind {
            TabKind::Terminal { cwd, .. } if !tab.preview => cwd.clone(),
            _ => None,
        })
        .collect()
}

pub(super) fn sidebar_node(output: &egui::FullOutput, label: &str) -> Option<egui::Rect> {
    output
        .platform_output
        .accesskit_update
        .as_ref()?
        .nodes
        .iter()
        .filter(|(_, node)| node.label() == Some(label))
        .filter_map(|(_, node)| node.bounds())
        .map(|bounds| {
            egui::Rect::from_min_max(
                egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
            )
        })
        .min_by(|left, right| left.left().total_cmp(&right.left()))
}

fn choose_row_menu(
    application: &mut NativeApplication,
    context: &egui::Context,
    row: &str,
    item: &str,
) {
    let output = step_until(application, context, row, |_, output| {
        sidebar_node(output, row).is_some()
    });
    let row_rect = sidebar_node(&output, row).unwrap();
    let point = egui::pos2(row_rect.left() + ROW_CLICK_INSET, row_rect.center().y);
    step(
        application,
        context,
        pointer(point, egui::PointerButton::Secondary),
    );
    let output = step_until(application, context, item, |_, output| {
        node_rect(output, item, egui::Rect::EVERYTHING).is_some()
            && !taide_native_ui::ui_menu::is_moving(context)
    });
    let item_rect = node_rect(&output, item, egui::Rect::EVERYTHING).unwrap();
    step(
        application,
        context,
        pointer(item_rect.center(), egui::PointerButton::Primary),
    );
}

fn terminal_session_attached(
    application: &NativeApplication,
    project: &ProjectId,
    cwd: &str,
) -> bool {
    let layouts = application.services.state.layouts.read();
    crate::tabs::tabs_in(&layouts[project].root)
        .into_iter()
        .any(|tab| {
            matches!(&tab.kind, TabKind::Terminal { session_id, cwd: Some(tab_cwd) }
                if !session_id.is_empty() && tab_cwd == cwd)
        })
}

fn active_terminal_cwd(
    application: &NativeApplication,
    project: &ProjectId,
    title: &str,
) -> Option<String> {
    let layouts = application.services.state.layouts.read();
    let layout = &layouts[project];
    taide_native_ui::snapshot::active_tab(&layout.root, &layout.focused_pane).and_then(|tab| {
        (!tab.preview && tab.title == title)
            .then(|| match &tab.kind {
                TabKind::Terminal { cwd, .. } => cwd.clone(),
                _ => None,
            })
            .flatten()
    })
}

#[test]
fn 실제_app_터미널에서_열기는_그_폴더를_cwd로_한_고정_터미널_탭을_열고_폴더에서_찾기_요청은_기본_제외_폴더_안만_검색한다()
 {
    use super::search_panel_tests::{
        Launched, click, launch_project, message, role_rect, settle_pointer,
    };
    let Launched {
        mut fixture,
        context,
        project,
        slot,
        root,
    } = launch_project("explorer-menu", &MENU_FILES, false);
    let application = fixture.application.as_mut().unwrap();
    application.services.state.settings.write().search_on_type = false;
    step_until(application, &context, "tree", |_, output| {
        node_rect(output, IGNORED_FOLDER, egui::Rect::EVERYTHING).is_some()
    });
    let folder_text = root.join(IGNORED_FOLDER).to_str().unwrap().to_owned();
    let root_text = root.to_str().unwrap().to_owned();
    let title = message(application, "terminal.title", &[]);
    let open_in_terminal = message(application, "explorer.openInTerminal", &[]);
    let find_in_folder = message(application, "explorer.findInFolder", &[]);
    let before = terminal_cwds(application, &project).len();
    choose_row_menu(application, &context, IGNORED_FOLDER, &open_in_terminal);
    step_until(
        application,
        &context,
        "folder terminal",
        |application, _| {
            terminal_cwds(application, &project).len() == before + 1
                && active_terminal_cwd(application, &project, &title).as_deref()
                    == Some(folder_text.as_str())
        },
    );
    step_until(
        application,
        &context,
        "folder terminal session",
        |application, _| terminal_session_attached(application, &project, &folder_text),
    );
    assert_eq!(
        active_terminal_cwd(application, &project, &title).as_deref(),
        Some(folder_text.as_str())
    );

    choose_row_menu(application, &context, "note.txt", &open_in_terminal);
    step_until(application, &context, "file terminal", |application, _| {
        terminal_cwds(application, &project).len() == before + 2
            && active_terminal_cwd(application, &project, &title).as_deref()
                == Some(root_text.as_str())
    });

    choose_row_menu(application, &context, IGNORED_FOLDER, &find_in_folder);
    let chip = message(
        application,
        "explorer.searchScopeLabel",
        &[("path", IGNORED_FOLDER)],
    );
    step_until(
        application,
        &context,
        "scoped search",
        |application, output| {
            application
                .explorer_search_state
                .symbol_sidebars
                .view(&project, &slot)
                == crate::symbol_sidebar::View::Search
                && texts(output).contains(&chip)
        },
    );
    step(
        application,
        &context,
        vec![egui::Event::Text("needle".into())],
    );
    step(
        application,
        &context,
        key(egui::Key::Enter, egui::Modifiers::NONE),
    );
    let one = message(
        application,
        "search.matchCount",
        &[("count", "1"), ("files", "1")],
    );
    let output = step_until(application, &context, "scoped results", |_, output| {
        texts(output).contains(&one) && texts(output).contains(&"inner.txt".to_owned())
    });
    assert!(!texts(&output).contains(&"note.txt".to_owned()));
    let clear = message(application, "search.clearScope", &[]);
    click(
        application,
        &context,
        node_rect(&output, &clear, egui::Rect::EVERYTHING).unwrap(),
    );
    let placeholder = message(application, "search.placeholder", &[]);
    let output = step_until(application, &context, "unscoped", |_, output| {
        !texts(output).contains(&chip)
    });
    let input = role_rect(&output, egui::accesskit::Role::TextInput, &placeholder).unwrap();
    settle_pointer(application, &context, input.center());
    click(application, &context, input);
    step(
        application,
        &context,
        key(egui::Key::Enter, egui::Modifiers::NONE),
    );
    step_until(application, &context, "unscoped results", |_, output| {
        texts(output).contains(&one)
            && texts(output).contains(&"note.txt".to_owned())
            && !texts(output).contains(&"inner.txt".to_owned())
    });
}

#[test]
fn 실제_app_삭제_뒤_부모_갱신이_실패하면_오류_toast로_알린다() {
    use super::search_panel_tests::{Launched, launch_project};
    let Launched {
        mut fixture,
        context,
        project,
        root,
        ..
    } = launch_project("explorer-delete-refresh", &[(MAIN_FILE, "a\n")], false);
    let application = fixture.application.as_mut().unwrap();
    step_until(application, &context, "tree", |_, output| {
        node_rect(output, MAIN_FILE, egui::Rect::EVERYTHING).is_some()
    });
    std::fs::remove_dir_all(&root).unwrap();
    settle(application, &context);
    let errors = |application: &NativeApplication| {
        application
            .toasts
            .inspection()
            .iter()
            .filter(|toast| toast.kind == taide_native_ui::toast::Kind::Error)
            .count()
    };
    let before = errors(application);
    application.apply_explorer_search_lsp_reply(crate::lsp::Reply::ExplorerDeleteFinished {
        request: crate::explorer_delete::Request {
            project,
            path: root.join(MAIN_FILE).to_str().unwrap().to_owned(),
            name: MAIN_FILE.into(),
        },
        result: Ok(Vec::new()),
    });
    step_until(
        application,
        &context,
        "refresh failure toast",
        |application, _| errors(application) > before,
    );
}

fn label_rects(output: &egui::FullOutput, label: &str) -> Vec<egui::Rect> {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .map(|update| {
            update
                .nodes
                .iter()
                .filter(|(_, node)| node.label() == Some(label))
                .filter_map(|(_, node)| node.bounds())
                .map(|bounds| {
                    egui::Rect::from_min_max(
                        egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                        egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

fn focused_label(output: &egui::FullOutput) -> Option<String> {
    let update = output.platform_output.accesskit_update.as_ref()?;
    update
        .nodes
        .iter()
        .find(|(id, _)| *id == update.focus)
        .and_then(|(_, node)| node.label())
        .map(str::to_owned)
}

/// Waits until the explorer delete alert for `name` is past its sizing pass (its cancel button holds
/// the first focus) and returns where its destructive button is drawn.
pub(super) fn delete_dialog_confirm(
    application: &mut NativeApplication,
    context: &egui::Context,
    name: &str,
) -> egui::Rect {
    use super::search_panel_tests::message;
    let title = message(
        application,
        "explorer.deleteConfirmTitle",
        &[("name", name)],
    );
    let cancel = message(application, "common.cancel", &[]);
    let delete = message(application, "explorer.delete", &[]);
    let output = step_until(application, context, "delete dialog", |_, output| {
        texts(output).contains(&title)
            && focused_label(output).as_deref() == Some(cancel.as_str())
            && label_rects(output, &delete).len() == 1
    });
    label_rects(&output, &delete)[0]
}

#[test]
fn 실제_app_행_메뉴_삭제는_확인한_뒤에만_항목을_휴지통으로_옮기고_부모를_다시_읽는다() {
    use super::project_rail_tests::isolated_trash;
    use super::search_panel_tests::{click, message, project_state};
    const DELETED_TEXT: &str = "a\n";
    const KEPT_TEXT: &str = "b\n";
    let (mut fixture, state, project, _, root) = project_state(
        "explorer-delete-trash",
        &[(MAIN_FILE, DELETED_TEXT), (AUX_FILE, KEPT_TEXT)],
        false,
    );
    let root = std::fs::canonicalize(root).unwrap();
    state.projects.write().get_mut(&project).unwrap().root = root.to_str().unwrap().into();
    state.session.write().projects = vec![project_ref(&project, &root, "alpha")];
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    let trash = isolated_trash(&application.services.state);
    let delete = message(application, "explorer.delete", &[]);
    let title = message(
        application,
        "explorer.deleteConfirmTitle",
        &[("name", MAIN_FILE)],
    );
    choose_row_menu(application, &context, MAIN_FILE, &delete);
    let confirm = delete_dialog_confirm(application, &context, MAIN_FILE);
    assert!(root.join(MAIN_FILE).exists());
    assert!(trash.moved().unwrap().is_empty());

    click(application, &context, confirm);
    step_until(application, &context, "deleted", |application, output| {
        !application.explorer_search_state.deleting_entry
            && !root.join(MAIN_FILE).exists()
            && !texts(output).contains(&title)
            && sidebar_node(output, MAIN_FILE).is_none()
            && sidebar_node(output, AUX_FILE).is_some()
    });
    let moved = trash.moved().unwrap();
    assert_eq!(moved.len(), 1);
    assert_eq!(moved[0].file_name(), Some(std::ffi::OsStr::new(MAIN_FILE)));
    assert_eq!(std::fs::read_to_string(&moved[0]).unwrap(), DELETED_TEXT);
    assert_eq!(
        std::fs::read_to_string(root.join(AUX_FILE)).unwrap(),
        KEPT_TEXT
    );
    assert!(
        !application
            .toasts
            .inspection()
            .iter()
            .any(|toast| toast.kind == taide_native_ui::toast::Kind::Error)
    );
}

#[test]
fn 실제_app_탐색기_메뉴는_공용_메뉴_틀과_menuitem_역할과_단축키와_destructive_삭제와_화살표_이동을_쓴다()
 {
    use super::search_panel_tests::{Launched, launch_project, message};
    let Launched {
        mut fixture,
        context,
        ..
    } = launch_project("explorer-shared-menu", &MENU_FILES, false);
    let application = fixture.application.as_mut().unwrap();
    let delete = message(application, "explorer.delete", &[]);
    let new_file = message(application, "explorer.newFile", &[]);
    let new_folder = message(application, "explorer.newFolder", &[]);
    let output = step_until(application, &context, "tree", |_, output| {
        sidebar_node(output, "note.txt").is_some()
    });
    let row = sidebar_node(&output, "note.txt").unwrap();
    step(
        application,
        &context,
        pointer(
            egui::pos2(row.left() + ROW_CLICK_INSET, row.center().y),
            egui::PointerButton::Secondary,
        ),
    );
    step_until(application, &context, "menu", |_, output| {
        node_rect(output, &delete, egui::Rect::EVERYTHING).is_some()
    });
    let tokens = taide_native_ui::ui_tokens::Tokens::resolve(&context);
    let output = step_until(application, &context, "faded in", |_, output| {
        output.shapes.iter().any(|clipped| {
            matches!(&clipped.shape, egui::Shape::Text(text)
                if text.galley.text() == delete && text.fallback_color == tokens.destructive)
        })
    });
    let menu_items = output
        .platform_output
        .accesskit_update
        .iter()
        .flat_map(|update| update.nodes.iter())
        .filter(|(_, node)| node.role() == egui::accesskit::Role::MenuItem)
        .filter_map(|(_, node)| node.label().map(str::to_owned))
        .collect::<Vec<_>>();
    assert!(menu_items.contains(&delete) && menu_items.contains(&new_file));
    let delete_rect = node_rect(&output, &delete, egui::Rect::EVERYTHING).unwrap();
    let text_color = |wanted: &str| {
        output
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) if text.galley.text() == wanted => {
                    Some(text.fallback_color)
                }
                _ => None,
            })
    };
    assert_eq!(text_color(&delete), Some(tokens.destructive));
    assert_eq!(text_color("⌘⌫"), Some(tokens.muted_foreground));
    fn rects(shape: &egui::Shape, found: &mut Vec<egui::epaint::RectShape>) {
        match shape {
            egui::Shape::Rect(rect) => found.push(rect.clone()),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| rects(shape, found)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    output
        .shapes
        .iter()
        .for_each(|clipped| rects(&clipped.shape, &mut found));
    assert!(found.iter().any(|rect| rect.fill == tokens.menu_background
        && rect.stroke.color == tokens.menu_border
        && rect.rect.contains_rect(delete_rect)));
    assert_eq!(delete_rect.height(), taide_native_ui::ui_menu::HEIGHT);
    step(
        application,
        &context,
        key(egui::Key::ArrowDown, egui::Modifiers::NONE),
    );
    step(
        application,
        &context,
        key(egui::Key::ArrowDown, egui::Modifiers::NONE),
    );
    let output = step(application, &context, Vec::new());
    let focused = output
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| update.nodes.iter().find(|(id, _)| *id == update.focus))
        .and_then(|(_, node)| node.label().map(str::to_owned));
    assert_eq!(focused.as_deref(), Some(new_folder.as_str()));
}

#[test]
fn 실제_app_창보다_긴_탐색기_메뉴는_창_안에서_세로로_스크롤하고_end_키로_마지막_항목을_보인다() {
    use super::search_panel_tests::{Launched, launch_project, message};
    const SHORT_WINDOW: egui::Vec2 = egui::vec2(1280.0, 400.0);
    const DEADLINE: Duration = Duration::from_secs(10);
    const SCROLL_SETTLE_FRAMES: usize = 30;
    const TOLERANCE: f32 = 0.5;
    let Launched {
        mut fixture,
        context,
        ..
    } = launch_project("explorer-short-menu", &MENU_FILES, false);
    let application = fixture.application.as_mut().unwrap();
    let new_file = message(application, "explorer.newFile", &[]);
    let frame = |application: &mut NativeApplication, events: Vec<egui::Event>| {
        eframe::App::logic(application, &context, &mut eframe::Frame::_new_kittest());
        let mut output = context.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SHORT_WINDOW)),
                events,
                ..Default::default()
            },
            |ui| eframe::App::ui(application, ui, &mut eframe::Frame::_new_kittest()),
        );
        output.textures_delta.clear();
        output
    };
    let tokens = taide_native_ui::ui_tokens::Tokens::resolve(&context);
    let menu_frame = |output: &egui::FullOutput, item: egui::Rect| {
        fn rects(shape: &egui::Shape, found: &mut Vec<egui::epaint::RectShape>) {
            match shape {
                egui::Shape::Rect(rect) => found.push(rect.clone()),
                egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| rects(shape, found)),
                _ => {}
            }
        }
        let mut found = Vec::new();
        output
            .shapes
            .iter()
            .for_each(|clipped| rects(&clipped.shape, &mut found));
        found
            .into_iter()
            .find(|rect| {
                rect.fill == tokens.menu_background
                    && rect.stroke.color == tokens.menu_border
                    && rect.rect.contains(item.center())
            })
            .map(|rect| rect.rect)
    };
    let focused = |output: &egui::FullOutput| {
        output
            .platform_output
            .accesskit_update
            .as_ref()
            .and_then(|update| update.nodes.iter().find(|(id, _)| *id == update.focus))
            .filter(|(_, node)| node.role() == egui::accesskit::Role::MenuItem)
            .and_then(|(_, node)| node.bounds())
            .map(|bounds| {
                egui::Rect::from_min_max(
                    egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                    egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
                )
            })
    };
    let deadline = Instant::now() + DEADLINE;
    let mut output = frame(application, Vec::new());
    while sidebar_node(&output, "note.txt").is_none() {
        assert!(Instant::now() < deadline, "tree");
        output = frame(application, Vec::new());
        crate::idle_step::idle(&context);
    }
    let row = sidebar_node(&output, "note.txt").unwrap();
    frame(
        application,
        pointer(
            egui::pos2(row.left() + ROW_CLICK_INSET, row.center().y),
            egui::PointerButton::Secondary,
        ),
    );
    for _ in 0..SCROLL_SETTLE_FRAMES {
        output = frame(application, Vec::new());
    }
    let first = node_rect(&output, &new_file, egui::Rect::EVERYTHING).expect("menu items");
    let menu = menu_frame(&output, first).expect("explorer row menu");
    assert!(
        menu.top() >= -TOLERANCE && menu.bottom() <= SHORT_WINDOW.y + TOLERANCE,
        "the menu fits the window: {menu:?}"
    );
    frame(application, key(egui::Key::End, egui::Modifiers::NONE));
    for _ in 0..SCROLL_SETTLE_FRAMES {
        output = frame(application, Vec::new());
    }
    let last = focused(&output).expect("End focuses the last menu item");
    let menu = menu_frame(&output, last).expect("the focused last item is inside the menu");
    assert!(
        last.top() >= menu.top() - TOLERANCE && last.bottom() <= menu.bottom() + TOLERANCE,
        "the last item is scrolled into view: {last:?} {menu:?}"
    );
}

fn text_rect(output: &egui::FullOutput, wanted: &str) -> Option<egui::Rect> {
    output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if text.galley.text() == wanted => {
                Some(text.visual_bounding_rect())
            }
            _ => None,
        })
}

#[test]
fn 실제_app_탐색기는_트리_로딩중에도_대문자_프로젝트명_header와_툴바를_그리고_폴더_행_클릭은_펼치고_접는다()
 {
    use super::search_panel_tests::{Launched, launch_project, message};
    const FOLDER: &str = "src";
    const NESTED: &str = "inner.rs";
    const TOP_FILE: &str = "top.txt";
    const UPPERCASE_PROJECT: &str = "ALPHA";
    const HEADER_HEIGHT: f32 = 32.0;
    let Launched {
        mut fixture,
        context,
        project,
        root,
        ..
    } = launch_project(
        "explorer-loading",
        &[
            ("src/inner.rs", "fn synthetic() {}\n"),
            (TOP_FILE, "synthetic\n"),
        ],
        false,
    );
    let application = fixture.application.as_mut().unwrap();
    let folder_path = root.join(FOLDER).to_str().unwrap().to_owned();
    application
        .explorer_search_state
        .tree_loading
        .insert(project.clone());
    let mut loading = None;
    for _ in 0..SETTLE_FRAMES {
        let output = step(application, &context, Vec::new());
        if application
            .explorer_search_state
            .trees
            .contains_key(&project)
        {
            break;
        }
        loading = Some(output);
    }
    let output = loading.expect("a frame drawn before any tree page arrived");
    let caption = text_rect(&output, UPPERCASE_PROJECT)
        .unwrap_or_else(|| panic!("loading header: {:?}", texts(&output)));
    for key in crate::explorer_toolbar::KEYS {
        let label = message(application, key, &[]);
        let button = sidebar_node(&output, &label).unwrap_or_else(|| panic!("{key}"));
        assert!(button.left() > caption.left(), "{key}");
        assert!(
            (button.center().y - caption.center().y).abs() < HEADER_HEIGHT / 2.0,
            "{key}"
        );
    }
    assert!(sidebar_node(&output, TOP_FILE).is_none());
    assert!(sidebar_node(&output, FOLDER).is_none());

    application
        .explorer_search_state
        .tree_loading
        .remove(&project);
    let output = step_until(application, &context, "tree", |_, output| {
        sidebar_node(output, FOLDER).is_some() && sidebar_node(output, TOP_FILE).is_some()
    });
    assert!(text_rect(&output, UPPERCASE_PROJECT).is_some());
    assert!(sidebar_node(&output, NESTED).is_none());
    let is_expanded = |application: &NativeApplication| {
        application
            .explorer_search_state
            .trees
            .get(&project)
            .and_then(|page| page.rows.iter().find(|row| row.path == folder_path))
            .is_some_and(|row| row.expanded)
    };
    for expanded in [true, false] {
        let output = step(application, &context, Vec::new());
        let row = sidebar_node(&output, FOLDER).unwrap();
        step(
            application,
            &context,
            pointer(
                egui::pos2(row.left() + ROW_CLICK_INSET, row.center().y),
                egui::PointerButton::Primary,
            ),
        );
        step_until(
            application,
            &context,
            if expanded { "expanded" } else { "collapsed" },
            |application, output| {
                is_expanded(application) == expanded
                    && sidebar_node(output, NESTED).is_some() == expanded
            },
        );
    }
}

#[test]
fn 실제_app_탐색기_연결_프로그램은_고른_화면으로_고정_탭을_열고_다시_고르면_같은_탭의_화면을_바꾼다()
 {
    use super::search_panel_tests::{Launched, launch_project, message};
    const IMAGE: &str = "pic.png";
    const IMAGE_TEXT: &str = "synthetic image bytes";
    let Launched {
        mut fixture,
        context,
        project,
        root,
        ..
    } = launch_project("explorer-open-with", &[(IMAGE, IMAGE_TEXT)], false);
    let application = fixture.application.as_mut().unwrap();
    let path = root.join(IMAGE).to_str().unwrap().to_owned();
    assert_eq!(
        application.preview_state.open_with.surface(&path),
        crate::open_with::Surface::Preview(crate::open_with::PreviewKind::Image)
    );
    let open_with = message(application, "explorer.openWith", &[]);
    let submenu = |output: &egui::FullOutput| {
        output
            .platform_output
            .accesskit_update
            .as_ref()?
            .nodes
            .iter()
            .filter(|(_, node)| {
                node.label()
                    .is_some_and(|text| text.starts_with(&open_with))
            })
            .find_map(|(_, node)| node.bounds())
            .map(|bounds| {
                egui::Rect::from_min_max(
                    egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                    egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
                )
            })
    };
    let tabs_of_path = |application: &NativeApplication| {
        let layouts = application.services.state.layouts.read();
        crate::tabs::tabs_in(&layouts[&project].root)
            .into_iter()
            .filter(|tab| matches!(&tab.kind, TabKind::File { path: open } if open == &path))
            .map(|tab| (tab.id.clone(), tab.preview))
            .collect::<Vec<_>>()
    };
    let mut opened = None;
    for (key, expected) in [
        ("explorer.openWithEditor", crate::open_with::Surface::Editor),
        (
            "explorer.openWithPreview",
            crate::open_with::Surface::Preview(crate::open_with::PreviewKind::Image),
        ),
    ] {
        let output = step_until(application, &context, IMAGE, |_, output| {
            sidebar_node(output, IMAGE).is_some()
        });
        let row = sidebar_node(&output, IMAGE).unwrap();
        step(
            application,
            &context,
            pointer(
                egui::pos2(row.left() + ROW_CLICK_INSET, row.center().y),
                egui::PointerButton::Secondary,
            ),
        );
        let output = step_until(application, &context, "open with", |_, output| {
            submenu(output).is_some()
        });
        let parent = submenu(&output).unwrap();
        step(
            application,
            &context,
            vec![egui::Event::PointerMoved(parent.center())],
        );
        let label = message(application, key, &[]);
        let beside = egui::Rect::from_min_max(
            egui::pos2(parent.right(), 0.0),
            egui::pos2(f32::INFINITY, f32::INFINITY),
        );
        let output = step_until(application, &context, key, |_, output| {
            node_rect(output, &label, beside).is_some()
        });
        let item = node_rect(&output, &label, beside).unwrap();
        step(
            application,
            &context,
            pointer(item.center(), egui::PointerButton::Primary),
        );
        assert_eq!(
            application.preview_state.open_with.surface(&path),
            expected,
            "{key}"
        );
        let is_editor = expected == crate::open_with::Surface::Editor;
        step_until(application, &context, key, |application, output| {
            let tabs = tabs_of_path(application);
            tabs.len() == 1
                && !tabs[0].1
                && opened.as_ref().is_none_or(|tab| tab == &tabs[0].0)
                && texts(output).contains(&IMAGE_TEXT.to_owned()) == is_editor
        });
        opened = tabs_of_path(application)
            .first()
            .map(|(tab, _)| tab.clone());
    }
}

#[test]
fn 실제_app_탐색기_행_이름_글자와_아이콘_위_클릭은_글자를_고르지_않고_폴더를_펼치고_접으며_파일을_연다()
 {
    use super::search_panel_tests::{Launched, launch_project};
    const FOLDER: &str = "src";
    const NESTED: &str = "inner.rs";
    const ICON_FILE: &str = "icon.txt";
    const NAME_FILE: &str = "name.txt";
    let Launched {
        mut fixture,
        context,
        project,
        root,
        ..
    } = launch_project(
        "explorer-row-name-click",
        &[
            ("src/inner.rs", "fn synthetic() {}\n"),
            (ICON_FILE, "synthetic\n"),
            (NAME_FILE, "synthetic\n"),
        ],
        false,
    );
    let application = fixture.application.as_mut().unwrap();
    let name_in_row = |output: &egui::FullOutput, name: &str| {
        let row = sidebar_node(output, name)?;
        output
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text)
                    if text.galley.text() == name
                        && row.intersects(text.visual_bounding_rect()) =>
                {
                    Some(text.visual_bounding_rect())
                }
                _ => None,
            })
    };
    let icon_in_row = |output: &egui::FullOutput, name: &str| {
        let row = sidebar_node(output, name)?;
        let label = name_in_row(output, name)?;
        output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Mesh(mesh) if mesh.texture_id != egui::TextureId::default() => {
                    Some(mesh.calc_bounds())
                }
                _ => None,
            })
            .filter(|bounds| row.contains_rect(*bounds) && bounds.right() <= label.left())
            .max_by(|left, right| left.left().total_cmp(&right.left()))
    };
    let click_has_text_selection = |application: &mut NativeApplication, point: egui::Pos2| {
        step(
            application,
            &context,
            pointer(point, egui::PointerButton::Primary),
        );
        context.with_plugin(
            |selection: &mut egui::text_selection::LabelSelectionState| selection.has_selection(),
        )
    };
    let is_open = |application: &NativeApplication, name: &str| {
        let file_path = root.join(name).to_str().unwrap().to_owned();
        let layouts = application.services.state.layouts.read();
        crate::tabs::tabs_in(&layouts[&project].root)
            .into_iter()
            .any(|tab| matches!(&tab.kind, TabKind::File { path } if path == &file_path))
    };
    let output = step_until(application, &context, "tree", |_, output| {
        [FOLDER, ICON_FILE, NAME_FILE]
            .into_iter()
            .all(|name| icon_in_row(output, name).is_some())
    });
    assert!(sidebar_node(&output, NESTED).is_none());

    let folder_icon = icon_in_row(&output, FOLDER).unwrap();
    assert_eq!(
        click_has_text_selection(application, folder_icon.center()),
        Some(false)
    );
    step_until(application, &context, "expanded by icon", |_, output| {
        sidebar_node(output, NESTED).is_some()
    });
    let output = step(application, &context, Vec::new());
    let file_icon = icon_in_row(&output, ICON_FILE).unwrap();
    assert_eq!(
        click_has_text_selection(application, file_icon.center()),
        Some(false)
    );
    step_until(application, &context, "opened by icon", |application, _| {
        is_open(application, ICON_FILE)
    });

    let output = step(application, &context, Vec::new());
    let folder_name = name_in_row(&output, FOLDER).unwrap();
    assert_eq!(
        click_has_text_selection(application, folder_name.center()),
        Some(false)
    );
    step_until(application, &context, "collapsed by name", |_, output| {
        sidebar_node(output, NESTED).is_none()
    });
    let output = step(application, &context, Vec::new());
    let file_name = name_in_row(&output, NAME_FILE).unwrap();
    assert_eq!(
        click_has_text_selection(application, file_name.center()),
        Some(false)
    );
    step_until(application, &context, "opened by name", |application, _| {
        is_open(application, NAME_FILE)
    });
}
