use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use eframe::egui;
use taide_model::ids::{PaneId, ProjectId, ShellSlotId, TabId};
use taide_model::layout::{DropEdge, OpenTabInSplitRequest, PaneNode, Tab, TabKind};
use taide_model::project::ShellSlotTree;
use taide_native_editor::view::ViewId;
use taide_native_ui::shell::{TAB_HEIGHT, TITLE_HEIGHT};

use super::notifications_tests::frame_until;
use crate::application::inlay_hints_tests::key;
use crate::application::project_rail_tests::{
    Fixture, click_label, insert_project, isolated_state, launch, pointer, project_ref, step,
};
use crate::application::selection_ranges_tests::run_palette;
use crate::application::terminal_agent_tests::{screen_text, session};
use crate::application::{NativeApplication, presentation};
use crate::host::HostCommand;

const SETTLED_FRAMES: usize = 6;
const EXECUTABLE_MODE: u32 = 0o700;
const EDITOR_FILE: &str = "editor.txt";
const EDITOR_TEXT: &str = "body\n";
const LATE_FILE: &str = "late.txt";
const REOPENED_FILE: &str = "reopened.txt";
const STYLE_FILE: &str = "style.css";
const STYLE_TEXT: &str = ".card { color: red; }\n";
const BINARY_FILE: &str = "archive.bin";
const BINARY_BYTES: &[u8] = b"\0\0binary";
const PREVIEW_FILE: &str = "table.csv";
const ECHO_SHELL: &str = "/bin/cat";
const ONE_LINE_SHELL: &str = "#!/bin/sh\nread line\n";
const COMMAND: egui::Modifiers = egui::Modifiers::MAC_CMD.plus(egui::Modifiers::COMMAND);
const COMMAND_SHIFT: egui::Modifiers = COMMAND.plus(egui::Modifiers::SHIFT);
const DIALOG_FRAMES: usize = 60;
const CLOSE_ANSWERS: [&str; 2] = ["tab.confirmCloseDirtySave", "tab.confirmCloseDirtyDiscard"];
const PROBLEM_KEYS: [(egui::Key, egui::Modifiers); 2] =
    [(egui::Key::M, COMMAND_SHIFT), (egui::Key::J, COMMAND)];
const LINES_ABOVE: usize = 60;

fn tab(title: &str, kind: TabKind) -> Tab {
    Tab {
        id: TabId::new(),
        kind,
        title: title.into(),
        pinned: false,
        preview: false,
        dirty: false,
        view_state: None,
    }
}

fn file_tab(root: &Path, name: &str) -> Tab {
    tab(
        name,
        TabKind::File {
            path: root.join(name).to_str().unwrap().into(),
        },
    )
}

fn terminal_tab() -> Tab {
    tab(
        "shell",
        TabKind::Terminal {
            session_id: String::new(),
            cwd: None,
        },
    )
}

fn other_tabs(root: &Path) -> Vec<Tab> {
    let path = root.join(EDITOR_FILE).to_str().unwrap().to_owned();
    vec![
        tab("welcome", TabKind::Welcome),
        tab(
            "git-diff",
            TabKind::Diff {
                path: path.clone(),
                staged: false,
                compare_with: None,
                rev: None,
                parent_rev: None,
                before_path: None,
            },
        ),
        tab(
            "claude-diff",
            TabKind::ClaudeDiff {
                request_id: "synthetic-request".into(),
                path,
            },
        ),
        tab("settings", TabKind::Settings),
        file_tab(root, BINARY_FILE),
        file_tab(root, "missing.txt"),
        file_tab(root, PREVIEW_FILE),
    ]
}

struct Scene {
    fixture: Fixture,
    context: egui::Context,
    project: ProjectId,
    root: PathBuf,
    tabs: Vec<Tab>,
}

fn launch_tabs(name: &str, shell: Option<&str>, tabs: impl FnOnce(&Path) -> Vec<Tab>) -> Scene {
    let directory = std::env::temp_dir()
        .canonicalize()
        .unwrap()
        .join(format!("taide-native-{name}-{}", ProjectId::new()));
    let mut fixture = Fixture {
        directory: directory.clone(),
        application: None,
    };
    let root = directory.join("alpha");
    std::fs::create_dir_all(directory.join("data")).unwrap();
    std::fs::create_dir_all(&root).unwrap();
    for (file, content) in [
        (EDITOR_FILE, EDITOR_TEXT.as_bytes()),
        (LATE_FILE, EDITOR_TEXT.as_bytes()),
        (REOPENED_FILE, EDITOR_TEXT.as_bytes()),
        (STYLE_FILE, STYLE_TEXT.as_bytes()),
        (PREVIEW_FILE, b"a,b\n1,2\n"),
        (BINARY_FILE, BINARY_BYTES),
    ] {
        std::fs::write(root.join(file), content).unwrap();
    }
    let tabs = tabs(&root);
    let project = ProjectId::new();
    let slot = ShellSlotId::new();
    let state = isolated_state(directory.join("data"));
    insert_project(&state, &project, &root, "alpha", false);
    {
        let mut layouts = state.layouts.write();
        let PaneNode::Leaf {
            tabs: leaf, active, ..
        } = &mut layouts.get_mut(&project).unwrap().root
        else {
            panic!("expected leaf")
        };
        *active = Some(tabs[0].id.clone());
        leaf.clone_from(&tabs);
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
    state.settings.write().shell_override = shell.map(str::to_owned);
    let context = launch(&mut fixture, state);
    Scene {
        fixture,
        context,
        project,
        root,
        tabs,
    }
}

fn settle(application: &mut NativeApplication, context: &egui::Context) {
    for _ in 0..SETTLED_FRAMES {
        step(application, context, Vec::new());
        crate::idle_step::idle(context);
    }
}

fn type_text(application: &mut NativeApplication, context: &egui::Context, text: &str) {
    step(
        application,
        context,
        vec![egui::Event::Text(text.to_owned())],
    );
}

fn active_tab(application: &NativeApplication, project: &ProjectId) -> Option<TabId> {
    let layouts = application.services.state.layouts.read();
    let layout = &layouts[project];
    taide_native_ui::snapshot::active_tab(&layout.root, &layout.focused_pane)
        .map(|tab| tab.id.clone())
}

fn until_active(
    application: &mut NativeApplication,
    context: &egui::Context,
    project: &ProjectId,
    tab: &TabId,
) {
    frame_until(application, context, true, "active tab", |application| {
        active_tab(application, project).as_ref() == Some(tab)
            && application.editor_state.pending_tab_close.is_none()
            && application
                .controller
                .snapshot()
                .layouts
                .get(project)
                .and_then(|layout| {
                    taide_native_ui::snapshot::active_tab(&layout.root, &layout.focused_pane)
                })
                .is_some_and(|active| &active.id == tab)
    });
    settle(application, context);
}

fn click_tab(
    application: &mut NativeApplication,
    context: &egui::Context,
    project: &ProjectId,
    tab: &Tab,
) {
    click_label(application, context, &tab.title, |_| {
        egui::Rect::from_min_max(
            egui::pos2(0.0, TITLE_HEIGHT),
            egui::pos2(f32::INFINITY, TITLE_HEIGHT + TAB_HEIGHT),
        )
    });
    until_active(application, context, project, &tab.id);
}

fn body_text(application: &NativeApplication, path: &Path) -> Option<String> {
    let file = application.files.get(path.to_str().unwrap())?;
    Some(
        application
            .store
            .documents()
            .snapshot(file.id)
            .ok()?
            .rope
            .to_string(),
    )
}

fn until_editor(application: &mut NativeApplication, context: &egui::Context, path: &Path) {
    frame_until(application, context, true, "editor body", |application| {
        application
            .files
            .get(path.to_str().unwrap())
            .is_some_and(|file| {
                application
                    .store
                    .views()
                    .for_document(file.id)
                    .any(|view| crate::editor_context_menu::body(context, view.id).is_some())
            })
    });
    settle(application, context);
}

fn assert_typed_into_editor(
    application: &mut NativeApplication,
    context: &egui::Context,
    path: &Path,
    mark: &str,
) {
    type_text(application, context, mark);
    let body = body_text(application, path).unwrap();
    assert!(body.contains(mark), "{mark}: {body}");
}

fn until_typed_into_terminal(
    application: &mut NativeApplication,
    context: &egui::Context,
    project: &ProjectId,
    tab: &TabId,
    mark: &str,
) {
    frame_until(application, context, true, "session", |application| {
        session(application, project, tab).is_some()
    });
    settle(application, context);
    type_text(application, context, mark);
    frame_until(application, context, true, mark, |application| {
        session(application, project, tab)
            .is_some_and(|session| screen_text(&session).replace(' ', "").contains(mark))
    });
}

#[test]
fn 실제_app은_어떤_종류의_탭에_갔다가_눌러_돌아와도_편집기에_바로_입력된다() {
    for index in 0..other_tabs(Path::new("/")).len() {
        let mut scene = launch_tabs("focus-editor-return", None, |root| {
            vec![
                file_tab(root, EDITOR_FILE),
                other_tabs(root).swap_remove(index),
            ]
        });
        let path = scene.root.join(EDITOR_FILE);
        let application = scene.fixture.application.as_mut().unwrap();
        until_editor(application, &scene.context, &path);
        assert_typed_into_editor(application, &scene.context, &path, "[start]");
        let [editor, other] = &scene.tabs[..] else {
            panic!("expected two tabs")
        };
        click_tab(application, &scene.context, &scene.project, other);
        click_tab(application, &scene.context, &scene.project, editor);
        let mark = format!("[{}]", other.title);
        assert_typed_into_editor(application, &scene.context, &path, &mark);
    }
}

#[test]
fn 실제_app은_다른_종류의_탭을_닫아_편집기로_돌아와도_바로_입력된다() {
    for index in 0..other_tabs(Path::new("/")).len() {
        let mut scene = launch_tabs("focus-editor-close", None, |root| {
            vec![
                file_tab(root, EDITOR_FILE),
                other_tabs(root).swap_remove(index),
            ]
        });
        let path = scene.root.join(EDITOR_FILE);
        let application = scene.fixture.application.as_mut().unwrap();
        until_editor(application, &scene.context, &path);
        let other = &scene.tabs[1];
        click_tab(application, &scene.context, &scene.project, other);
        step(application, &scene.context, key(egui::Key::W, COMMAND));
        until_active(
            application,
            &scene.context,
            &scene.project,
            &scene.tabs[0].id,
        );
        let mark = format!("[{}]", other.title);
        assert_typed_into_editor(application, &scene.context, &path, &mark);
    }
}

#[test]
fn 실제_app은_어떤_종류의_탭에_갔다가_돌아와도_터미널에_바로_입력된다() {
    for index in 0..other_tabs(Path::new("/")).len() {
        let mut scene = launch_tabs("focus-terminal-return", Some(ECHO_SHELL), |root| {
            vec![terminal_tab(), other_tabs(root).swap_remove(index)]
        });
        let (context, project) = (scene.context.clone(), scene.project.clone());
        let application = scene.fixture.application.as_mut().unwrap();
        let [terminal, other] = &scene.tabs[..] else {
            panic!("expected two tabs")
        };
        until_typed_into_terminal(application, &context, &project, &terminal.id, "start");
        click_tab(application, &context, &project, other);
        click_tab(application, &context, &project, terminal);
        until_typed_into_terminal(application, &context, &project, &terminal.id, "returned");
    }
}

#[test]
fn 실제_app은_닫은_터미널을_다시_열거나_끝난_셸을_다시_시작하면_바로_입력된다() {
    let mut scene = launch_tabs("focus-terminal-restart", Some(ECHO_SHELL), |_| {
        vec![terminal_tab(), tab("welcome", TabKind::Welcome)]
    });
    let (context, project) = (scene.context.clone(), scene.project.clone());
    let (terminal, welcome) = (scene.tabs[0].clone(), scene.tabs[1].clone());
    let shell = scene.fixture.directory.join("one-line-shell");
    std::fs::write(&shell, ONE_LINE_SHELL).unwrap();
    std::fs::set_permissions(&shell, std::fs::Permissions::from_mode(EXECUTABLE_MODE)).unwrap();
    let application = scene.fixture.application.as_mut().unwrap();
    until_typed_into_terminal(application, &context, &project, &terminal.id, "start");

    step(application, &context, key(egui::Key::W, COMMAND));
    until_active(application, &context, &project, &welcome.id);
    application.services.state.settings.write().shell_override =
        Some(shell.to_str().unwrap().into());
    step(application, &context, key(egui::Key::T, COMMAND_SHIFT));
    let reopened = {
        frame_until(application, &context, true, "reopened", |application| {
            active_tab(application, &project).is_some_and(|active| active != welcome.id)
        });
        active_tab(application, &project).unwrap()
    };
    until_typed_into_terminal(application, &context, &project, &reopened, "reopened");

    step(
        application,
        &context,
        key(egui::Key::Enter, egui::Modifiers::NONE),
    );
    let restart = presentation::message(&application.locale, "terminal.restart", &[]);
    frame_until(application, &context, true, "shell ended", |application| {
        session(application, &project, &reopened).is_some_and(|session| {
            session
                .snapshot(|snapshot| {
                    matches!(
                        snapshot.phase,
                        taide_native_terminal::session::Phase::Exited(_)
                    )
                })
                .unwrap()
        })
    });
    settle(application, &context);
    let ended = session(application, &project, &reopened).unwrap();
    click_label(application, &context, &restart, |_| egui::Rect::EVERYTHING);
    frame_until(application, &context, true, "restarted", |application| {
        session(application, &project, &reopened)
            .is_some_and(|session| !std::sync::Arc::ptr_eq(&session, &ended))
    });
    until_typed_into_terminal(application, &context, &project, &reopened, "restarted");
}

#[test]
fn 실제_app은_팔레트를_쓰는_동안_탭이_바뀌어도_초점을_빼앗지_않고_닫으면_새_탭에_준다() {
    let mut scene = launch_tabs("focus-palette", None, |root| {
        vec![
            tab("welcome", TabKind::Welcome),
            file_tab(root, EDITOR_FILE),
        ]
    });
    let context = scene.context.clone();
    let path = scene.root.join(EDITOR_FILE);
    let application = scene.fixture.application.as_mut().unwrap();
    settle(application, &context);
    application.commands_state.palette.open(
        &context,
        taide_native_ui::command_registry::PaletteEntry::Commands,
    );
    settle(application, &context);
    application
        .runtime
        .handle()
        .clone()
        .block_on(taide_runtime::layout_actions::layout_activate_tab(
            application.services.events.as_ref(),
            &application.services.state,
            scene.tabs[1].id.clone(),
        ))
        .unwrap();
    until_editor(application, &context, &path);
    type_text(application, &context, "palette query");
    assert_eq!(body_text(application, &path).unwrap(), EDITOR_TEXT);
    assert!(
        application
            .commands_state
            .palette
            .inspection()
            .has_input_focus
    );

    step(
        application,
        &context,
        key(egui::Key::Escape, egui::Modifiers::NONE),
    );
    settle(application, &context);
    assert!(!application.commands_state.palette.is_open());
    assert_typed_into_editor(application, &context, &path, "[after]");
}

#[test]
fn 실제_app은_늦게_열린_파일이_사이드바_입력의_초점을_빼앗지_않는다() {
    let mut scene = launch_tabs("focus-sidebar", None, |root| {
        vec![file_tab(root, EDITOR_FILE), file_tab(root, LATE_FILE)]
    });
    let context = scene.context.clone();
    let late = scene.root.join(LATE_FILE);
    let application = scene.fixture.application.as_mut().unwrap();
    application.services.state.settings.write().search_on_type = false;
    until_editor(application, &context, &scene.root.join(EDITOR_FILE));
    step(application, &context, key(egui::Key::F, COMMAND_SHIFT));
    frame_until(application, &context, true, "search input", |_| {
        context.text_edit_focused()
    });
    application
        .runtime
        .handle()
        .clone()
        .block_on(taide_runtime::layout_actions::layout_activate_tab(
            application.services.events.as_ref(),
            &application.services.state,
            scene.tabs[1].id.clone(),
        ))
        .unwrap();
    let state = application.services.state.clone();
    let opening = application
        .runtime
        .handle()
        .clone()
        .block_on(state.begin_owned_mutation());
    settle(application, &context);
    assert!(!application.files.contains_key(late.to_str().unwrap()));
    assert!(context.text_edit_focused());

    drop(opening);
    until_editor(application, &context, &late);
    assert!(context.text_edit_focused());
    type_text(application, &context, "needle");
    assert_eq!(body_text(application, &late).unwrap(), EDITOR_TEXT);
}

fn body(
    application: &NativeApplication,
    context: &egui::Context,
    path: &Path,
) -> (ViewId, egui::Id) {
    let document = application.files[path.to_str().unwrap()].id;
    application
        .store
        .views()
        .for_document(document)
        .find_map(|view| {
            crate::editor_context_menu::body(context, view.id).map(|body| (view.id, body))
        })
        .unwrap()
}

fn click_widget(
    application: &mut NativeApplication,
    context: &egui::Context,
    widget: egui::Id,
    pane: &PaneId,
) {
    let rect = context.read_response(widget).unwrap().rect;
    step(
        application,
        context,
        pointer(rect.center(), egui::PointerButton::Primary),
    );
    frame_until(application, context, true, "focused pane", |application| {
        application
            .controller
            .snapshot()
            .layouts
            .values()
            .any(|layout| &layout.focused_pane == pane)
    });
    settle(application, context);
}

fn focused_pane(application: &NativeApplication, project: &ProjectId) -> PaneId {
    application.services.state.layouts.read()[project]
        .focused_pane
        .clone()
}

fn open_to_side(
    application: &mut NativeApplication,
    context: &egui::Context,
    project: &ProjectId,
    path: &Path,
) -> (PaneId, PaneId) {
    let left = focused_pane(application, project);
    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::OpenFileToSide(OpenTabInSplitRequest {
            project_id: project.clone(),
            target_pane: left.clone(),
            edge: DropEdge::Right,
            kind: TabKind::File {
                path: path.to_str().unwrap().into(),
            },
            title: path.file_name().unwrap().to_str().unwrap().into(),
            preview: false,
        })
    )));
    until_editor(application, context, path);
    let right = focused_pane(application, project);
    assert_ne!(left, right);
    (left, right)
}

#[test]
fn 실제_app은_다른_칸의_찾기_입력을_누르면_본문이_초점을_도로_가져가지_않는다() {
    let mut scene = launch_tabs("focus-other-pane-find", None, |root| {
        vec![file_tab(root, EDITOR_FILE)]
    });
    let (context, project) = (scene.context.clone(), scene.project.clone());
    let (left_path, right_path) = (scene.root.join(EDITOR_FILE), scene.root.join(LATE_FILE));
    let application = scene.fixture.application.as_mut().unwrap();
    until_editor(application, &context, &left_path);
    let (left, right) = open_to_side(application, &context, &project, &right_path);
    let (right_view, right_body) = body(application, &context, &right_path);
    assert!(context.memory(|memory| memory.has_focus(right_body)));
    step(application, &context, key(egui::Key::F, COMMAND));
    settle(application, &context);
    let input = context.memory(|memory| memory.focused()).unwrap();
    assert_ne!(input, right_body);

    let (_, left_body) = body(application, &context, &left_path);
    click_widget(application, &context, left_body, &left);
    assert!(context.memory(|memory| memory.has_focus(left_body)));
    click_widget(application, &context, input, &right);
    type_text(application, &context, "needle");
    let search = &application.editor_state.editor_find[&right_view].search;
    assert!(search.ends_with("needle"), "{search}");
    assert_eq!(body_text(application, &right_path).unwrap(), EDITOR_TEXT);
    assert_eq!(body_text(application, &left_path).unwrap(), EDITOR_TEXT);
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum LeftInput {
    Terminal,
    Find,
    Rename,
    Breadcrumb,
}

const LEFT_INPUTS: [LeftInput; 4] = [
    LeftInput::Terminal,
    LeftInput::Find,
    LeftInput::Rename,
    LeftInput::Breadcrumb,
];
const DIVIDER_CLEARANCE: f32 = 60.0;

struct Split {
    scene: Scene,
    right: PaneId,
    right_path: PathBuf,
    reopened_path: PathBuf,
}

fn split_while_using(input: LeftInput) -> Split {
    let mut scene = launch_tabs("focus-left-input", Some(ECHO_SHELL), |root| {
        vec![match input {
            LeftInput::Terminal => terminal_tab(),
            LeftInput::Rename => file_tab(root, STYLE_FILE),
            LeftInput::Find | LeftInput::Breadcrumb => file_tab(root, EDITOR_FILE),
        }]
    });
    let (context, project) = (scene.context.clone(), scene.project.clone());
    let left_path = scene.root.join(match input {
        LeftInput::Rename => STYLE_FILE,
        LeftInput::Terminal | LeftInput::Find | LeftInput::Breadcrumb => EDITOR_FILE,
    });
    let right_path = scene.root.join(LATE_FILE);
    let reopened_path = scene.root.join(REOPENED_FILE);
    let left_tab = scene.tabs[0].id.clone();
    let application = scene.fixture.application.as_mut().unwrap();
    match input {
        LeftInput::Terminal => {
            until_typed_into_terminal(application, &context, &project, &left_tab, "start");
        }
        LeftInput::Find | LeftInput::Rename | LeftInput::Breadcrumb => {
            until_editor(application, &context, &left_path);
        }
    }
    let (left, right) = open_to_side(application, &context, &project, &right_path);
    let right_tab = active_tab(application, &project).unwrap();
    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::OpenFileTab {
            project: project.clone(),
            pane: Some(right.clone()),
            path: reopened_path.to_str().unwrap().into(),
            preview: false,
        }
    )));
    until_editor(application, &context, &reopened_path);
    step(application, &context, key(egui::Key::W, COMMAND));
    until_active(application, &context, &project, &right_tab);

    let (_, right_body) = body(application, &context, &right_path);
    let divider = context.read_response(right_body).unwrap().rect.left();
    match input {
        LeftInput::Terminal => {
            let center = context.read_response(right_body).unwrap().rect.center();
            step(
                application,
                &context,
                pointer(
                    egui::pos2(divider - DIVIDER_CLEARANCE, center.y),
                    egui::PointerButton::Primary,
                ),
            );
            frame_until(application, &context, true, "left pane", |application| {
                focused_pane(application, &project) == left
            });
            until_typed_into_terminal(application, &context, &project, &left_tab, "again");
        }
        LeftInput::Find => {
            let (_, left_body) = body(application, &context, &left_path);
            click_widget(application, &context, left_body, &left);
            step(application, &context, key(egui::Key::F, COMMAND));
            settle(application, &context);
            assert!(context.text_edit_focused());
        }
        LeftInput::Rename => {
            let (_, left_body) = body(application, &context, &left_path);
            click_widget(application, &context, left_body, &left);
            for pressed in [
                egui::Key::ArrowUp,
                egui::Key::Home,
                egui::Key::ArrowRight,
                egui::Key::ArrowRight,
                egui::Key::F2,
            ] {
                step(application, &context, key(pressed, egui::Modifiers::NONE));
            }
            frame_until(application, &context, true, "rename input", |application| {
                application
                    .editor_state
                    .editor_rename
                    .state
                    .prepared()
                    .is_some()
                    && context.text_edit_focused()
            });
        }
        LeftInput::Breadcrumb => {
            let label = format!(
                "{}: {EDITOR_FILE}",
                presentation::message(&application.locale, "breadcrumbs.dropdownAriaLabel", &[])
            );
            click_label(application, &context, &label, |_| {
                egui::Rect::everything_left_of(divider)
            });
            frame_until(application, &context, true, "left pane", |application| {
                focused_pane(application, &project) == left
            });
            step(
                application,
                &context,
                key(egui::Key::Escape, egui::Modifiers::NONE),
            );
            settle(application, &context);
            assert!(!egui::Popup::is_any_open(&context));
            assert!(context.memory(|memory| memory.focused()).is_some());
        }
    }
    assert_eq!(focused_pane(application, &project), left);
    Split {
        scene,
        right,
        right_path,
        reopened_path,
    }
}

fn is_typed_into_pane(
    application: &mut NativeApplication,
    context: &egui::Context,
    project: &ProjectId,
    (pane, path): (&PaneId, &Path),
) -> bool {
    let mark = "[typed]";
    type_text(application, context, mark);
    settle(application, context);
    &focused_pane(application, project) == pane
        && body_text(application, path).unwrap().contains(mark)
}

#[test]
fn 실제_app은_왼쪽_칸에_입력하다가_닫은_탭을_오른쪽_칸에_다시_열면_바로_입력된다() {
    let mut lost = Vec::new();
    for input in LEFT_INPUTS {
        let Split {
            mut scene,
            right,
            reopened_path,
            ..
        } = split_while_using(input);
        let (context, project) = (scene.context.clone(), scene.project.clone());
        let application = scene.fixture.application.as_mut().unwrap();
        step(application, &context, key(egui::Key::T, COMMAND_SHIFT));
        until_editor(application, &context, &reopened_path);
        if !is_typed_into_pane(application, &context, &project, (&right, &reopened_path)) {
            lost.push(input);
        }
    }
    assert_eq!(lost, []);
}

#[test]
fn 실제_app은_왼쪽_칸에_입력하다가_키보드로_오른쪽_칸에_옮겨도_바로_입력된다() {
    let mut lost = Vec::new();
    for input in LEFT_INPUTS {
        let Split {
            mut scene,
            right,
            right_path,
            ..
        } = split_while_using(input);
        let (context, project) = (scene.context.clone(), scene.project.clone());
        let application = scene.fixture.application.as_mut().unwrap();
        match input {
            LeftInput::Terminal => run_palette(application, &context, "editor.focusGroupRight"),
            LeftInput::Find | LeftInput::Rename | LeftInput::Breadcrumb => {
                for pressed in [egui::Key::K, egui::Key::ArrowRight] {
                    step(application, &context, key(pressed, COMMAND));
                }
            }
        }
        frame_until(application, &context, true, "right pane", |application| {
            focused_pane(application, &project) == right
        });
        settle(application, &context);
        if !is_typed_into_pane(application, &context, &project, (&right, &right_path)) {
            lost.push(input);
        }
    }
    assert_eq!(lost, []);
}

fn after_dialog(application: &mut NativeApplication, context: &egui::Context) {
    for _ in 0..DIALOG_FRAMES {
        step(application, context, Vec::new());
        crate::idle_step::idle(context);
    }
}

fn close_with_question(
    application: &mut NativeApplication,
    context: &egui::Context,
    project: &ProjectId,
    answer: &str,
    next: &TabId,
) {
    step(application, context, key(egui::Key::W, COMMAND));
    after_dialog(application, context);
    let answer = presentation::message(&application.locale, answer, &[]);
    click_label(application, context, &answer, |_| egui::Rect::EVERYTHING);
    until_active(application, context, project, next);
    after_dialog(application, context);
}

#[test]
fn 실제_app은_닫기_질문에_답해_탭을_닫아도_다음_탭의_편집기와_터미널에_바로_입력된다() {
    for answer in CLOSE_ANSWERS {
        let mut scene = launch_tabs("focus-close-question", None, |root| {
            vec![file_tab(root, LATE_FILE), file_tab(root, EDITOR_FILE)]
        });
        let (context, project) = (scene.context.clone(), scene.project.clone());
        let late = scene.root.join(LATE_FILE);
        let application = scene.fixture.application.as_mut().unwrap();
        until_editor(application, &context, &late);
        assert_typed_into_editor(application, &context, &late, "[unsaved]");
        close_with_question(application, &context, &project, answer, &scene.tabs[1].id);
        let path = scene.root.join(EDITOR_FILE);
        assert_typed_into_editor(application, &context, &path, "[next]");

        let mut scene = launch_tabs("focus-close-question-shell", Some(ECHO_SHELL), |root| {
            vec![file_tab(root, LATE_FILE), terminal_tab()]
        });
        let (context, project) = (scene.context.clone(), scene.project.clone());
        let late = scene.root.join(LATE_FILE);
        let application = scene.fixture.application.as_mut().unwrap();
        until_editor(application, &context, &late);
        assert_typed_into_editor(application, &context, &late, "[unsaved]");
        close_with_question(application, &context, &project, answer, &scene.tabs[1].id);
        until_typed_into_terminal(application, &context, &project, &scene.tabs[1].id, "next");
    }
}

#[test]
fn 실제_app은_닫기_질문을_취소하면_치던_편집기에_이어_입력된다() {
    let mut scene = launch_tabs("focus-close-cancel", None, |root| {
        vec![file_tab(root, EDITOR_FILE), file_tab(root, LATE_FILE)]
    });
    let (context, project) = (scene.context.clone(), scene.project.clone());
    let path = scene.root.join(EDITOR_FILE);
    let application = scene.fixture.application.as_mut().unwrap();
    until_editor(application, &context, &path);
    assert_typed_into_editor(application, &context, &path, "[unsaved]");
    close_with_question(
        application,
        &context,
        &project,
        "common.cancel",
        &scene.tabs[0].id,
    );
    assert_typed_into_editor(application, &context, &path, "[cancelled]");
}

#[test]
fn 실제_app은_경로로_열기로_파일_탭이_보이는_프로젝트를_열어도_편집기에_바로_입력된다() {
    let mut scene = launch_tabs("focus-open-path", None, |root| {
        vec![file_tab(root, EDITOR_FILE)]
    });
    let (context, project) = (scene.context.clone(), scene.project.clone());
    let path = scene.root.join(EDITOR_FILE);
    let other = scene.fixture.directory.join("beta");
    std::fs::create_dir_all(&other).unwrap();
    let application = scene.fixture.application.as_mut().unwrap();
    until_editor(application, &context, &path);
    assert!(application.submit(HostCommand::Shell(
        crate::domains::shell::Command::OpenProjectByPath(other.to_str().unwrap().into())
    )));
    let active = |application: &NativeApplication| {
        application
            .services
            .state
            .session
            .read()
            .active_project
            .clone()
    };
    frame_until(
        application,
        &context,
        true,
        "other project",
        |application| active(application).is_some_and(|active| active != project),
    );
    settle(application, &context);

    application.shell_state.open_path_dialog.open();
    after_dialog(application, &context);
    type_text(application, &context, scene.root.to_str().unwrap());
    step(
        application,
        &context,
        key(egui::Key::Enter, egui::Modifiers::NONE),
    );
    frame_until(
        application,
        &context,
        true,
        "opened by path",
        |application| active(application).as_ref() == Some(&project),
    );
    after_dialog(application, &context);
    assert_typed_into_editor(application, &context, &path, "[opened]");
}

#[test]
fn 실제_app은_문제_패널을_여닫아도_본문과_찾기_입력과_터미널의_초점과_스크롤을_그대로_둔다() {
    for (pressed, modifiers) in PROBLEM_KEYS {
        let mut scene = launch_tabs("focus-problems", Some(ECHO_SHELL), |root| {
            std::fs::write(root.join(EDITOR_FILE), "line\n".repeat(LINES_ABOVE * 2)).unwrap();
            vec![file_tab(root, EDITOR_FILE), terminal_tab()]
        });
        let (context, project) = (scene.context.clone(), scene.project.clone());
        let path = scene.root.join(EDITOR_FILE);
        let application = scene.fixture.application.as_mut().unwrap();
        until_editor(application, &context, &path);
        for _ in 0..LINES_ABOVE {
            step(
                application,
                &context,
                key(egui::Key::ArrowDown, egui::Modifiers::NONE),
            );
        }
        let (view, id) = body(application, &context, &path);
        let scroll =
            |application: &NativeApplication| application.store.views().get(view).unwrap().scroll.y;
        for mark in ["[open]", "[closed]"] {
            let before = scroll(application);
            step(application, &context, key(pressed, modifiers));
            settle(application, &context);
            assert_eq!(body(application, &context, &path), (view, id), "{mark}");
            assert_eq!(scroll(application), before, "{mark}");
            assert_typed_into_editor(application, &context, &path, mark);
        }

        step(application, &context, key(egui::Key::F, COMMAND));
        settle(application, &context);
        for mark in ["found", "again"] {
            step(application, &context, key(pressed, modifiers));
            settle(application, &context);
            type_text(application, &context, mark);
            let search = &application.editor_state.editor_find[&view].search;
            assert!(search.ends_with(mark), "{mark}: {search}");
        }
        step(
            application,
            &context,
            key(egui::Key::Escape, egui::Modifiers::NONE),
        );

        click_tab(application, &context, &project, &scene.tabs[1]);
        until_typed_into_terminal(application, &context, &project, &scene.tabs[1].id, "start");
        for mark in ["shown", "hidden"] {
            step(application, &context, key(pressed, modifiers));
            settle(application, &context);
            until_typed_into_terminal(application, &context, &project, &scene.tabs[1].id, mark);
        }
    }
}
