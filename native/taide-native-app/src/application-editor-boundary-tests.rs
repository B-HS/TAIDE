use std::cell::RefCell;
use std::rc::Rc;

use super::*;
use crate::application::auxiliary_window_tests::{
    Viewports, auxiliary_window, install_viewports, viewport_of,
};
use crate::application::inlay_hints_tests::key;
use crate::application::project_rail_tests::{
    Fixture, insert_project, isolated_state, launch, node_rect, pointer, project_ref, step,
};
use taide_model::layout::{PaneNode, SplitDir};
use taide_model::project::ShellSlotTree;
use taide_native_ui::error_boundary::{
    Region, inject_instance_panic, inject_paint_panic, inject_panic,
};
use taide_native_ui::shell::{
    EXPLORER_DEFAULT_WIDTH, PROJECT_RAIL_WIDTH, TAB_HEIGHT, TITLE_HEIGHT,
};

const DEADLINE: Duration = Duration::from_secs(10);
const LEFT_FILE: &str = "left.txt";
const RIGHT_FILE: &str = "right.txt";
const LEFT_TEXT: &str = "left body\n";
const RIGHT_TEXT: &str = "right body\n";
const PANIC_FRAME_TEXT: &str = "x";
const OTHER_PANE_TEXT: &str = "y";
const RETRIED_TEXT: &str = "z";
const AUXILIARY_SLOT: u32 = 1;
const AUXILIARY_LINE: &str = "auxiliary body";
const ROOT_TOAST: &str = "synthetic failure before the root fallback";
const LEFT_JSON: &str = "left.json";
const RIGHT_JSON: &str = "right.json";
const TRAILING_COMMA_JSON: &str = "{\"value\":1,}";
const SIDEBAR_COMMAND: &str = "view.toggleSidebar";
const FALLBACK_FRAMES: usize = 4;

struct Split {
    fixture: Fixture,
    context: egui::Context,
    project: ProjectId,
    slot: ShellSlotId,
    panes: [PaneId; 2],
    tabs: [TabId; 2],
    paths: [String; 2],
}

fn file_tab(path: &str, title: &str) -> Tab {
    Tab {
        id: TabId::new(),
        kind: TabKind::File { path: path.into() },
        title: title.into(),
        pinned: false,
        preview: false,
        dirty: false,
        view_state: None,
    }
}

fn split(name: &str) -> Split {
    split_files(name, [(LEFT_FILE, LEFT_TEXT), (RIGHT_FILE, RIGHT_TEXT)])
}

fn split_files(name: &str, files: [(&str, &str); 2]) -> Split {
    let mut fixture = Fixture {
        directory: std::env::temp_dir().join(format!(
            "taide-native-editor-boundary-{name}-{}",
            ProjectId::new()
        )),
        application: None,
    };
    let root = fixture.directory.join("alpha");
    std::fs::create_dir_all(fixture.directory.join("data")).unwrap();
    std::fs::create_dir_all(&root).unwrap();
    let root = root.canonicalize().unwrap();
    let paths = files.map(|(file, text)| {
        let path = root.join(file);
        std::fs::write(&path, text).unwrap();
        path.to_str().unwrap().to_owned()
    });
    let tabs = [
        file_tab(&paths[0], files[0].0),
        file_tab(&paths[1], files[1].0),
    ];
    let panes = [PaneId::new(), PaneId::new()];
    let state = isolated_state(fixture.directory.join("data"));
    let project = ProjectId::new();
    insert_project(&state, &project, &root, "alpha", false);
    if let Some(layout) = state.layouts.write().get_mut(&project) {
        layout.focused_pane = panes[0].clone();
        layout.root = PaneNode::Split {
            id: PaneId::new(),
            dir: SplitDir::Horizontal,
            sizes: vec![0.5, 0.5],
            children: panes
                .iter()
                .zip(&tabs)
                .map(|(pane, tab)| PaneNode::Leaf {
                    id: pane.clone(),
                    active: Some(tab.id.clone()),
                    tabs: vec![tab.clone()],
                })
                .collect(),
        };
    }
    let slot = ShellSlotId::new();
    {
        let mut session = state.session.write();
        session.projects = vec![project_ref(&project, &root, "alpha")];
        session.active_project = Some(project.clone());
        session.focused_shell_slot = Some(slot.clone());
        session.shell_slots = Some(ShellSlotTree::Leaf {
            slot_id: slot.clone(),
            project_id: project.clone(),
        });
    }
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    step_until(application, &context, "documents", |application, _| {
        paths
            .iter()
            .all(|path| application.files.contains_key(path))
    });
    Split {
        fixture,
        context,
        project,
        slot,
        panes,
        tabs: tabs.map(|tab| tab.id),
        paths,
    }
}

fn step_until(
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

fn view(application: &NativeApplication, path: &str, tab: &TabId) -> ViewId {
    application
        .store
        .views()
        .for_document(application.files[path].id)
        .find(|view| &view.key.tab == tab)
        .unwrap()
        .id
}

fn text(application: &NativeApplication, path: &str) -> String {
    application
        .store
        .documents()
        .snapshot(application.files[path].id)
        .unwrap()
        .rope
        .to_string()
}

fn label(application: &NativeApplication, key: &str) -> String {
    presentation::message(&application.locale, key, &[])
}

fn alert(output: &egui::FullOutput) -> Option<egui::Rect> {
    let update = output.platform_output.accesskit_update.as_ref()?;
    update.nodes.iter().find_map(|(_, node)| {
        (node.role() == egui::accesskit::Role::Alert)
            .then(|| node.bounds())
            .flatten()
            .map(|bounds| {
                egui::Rect::from_min_max(
                    egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                    egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
                )
            })
    })
}

fn has_text(output: &egui::FullOutput, text: &str) -> bool {
    output.shapes.iter().any(
        |clipped| matches!(&clipped.shape, egui::Shape::Text(shape) if shape.galley.text() == text),
    )
}

fn body_rect(context: &egui::Context, view: ViewId) -> Option<egui::Rect> {
    let body = crate::editor_context_menu::body(context, view)?;
    context.read_response(body).map(|response| response.rect)
}

fn type_into(
    application: &mut NativeApplication,
    context: &egui::Context,
    view: ViewId,
    text: &str,
) -> egui::FullOutput {
    let body = crate::editor_context_menu::body(context, view).expect("mounted editor body");
    context.memory_mut(|memory| memory.request_focus(body));
    step(application, context, Vec::new());
    step(application, context, vec![egui::Event::Text(text.into())])
}

fn is_tab_dirty(application: &NativeApplication, project: &ProjectId, tab: &TabId) -> bool {
    crate::tabs::tabs_in(&application.controller.snapshot().layouts[project].root)
        .iter()
        .any(|candidate| &candidate.id == tab && candidate.dirty)
}

fn has_mirror(
    application: &NativeApplication,
    project: &ProjectId,
    path: &str,
    content: &str,
) -> bool {
    taide_file::service::list_mirrors(&application.services.state.paths, project)
        .unwrap()
        .iter()
        .any(|mirror| mirror.path == path && mirror.content == content)
}

#[test]
fn 실제_app은_편집기_그리기_panic을_그_pane만_fallback으로_바꾸고_입력_편집을_hot_exit_mirror로_저장하며_다른_pane과_탭바와_사이드바를_유지한다()
 {
    let mut split = split("panic");
    let context = split.context.clone();
    let application = split.fixture.application.as_mut().unwrap();
    let [left_path, right_path] = &split.paths;
    let [left_tab, right_tab] = &split.tabs;
    let panel = egui::Rect::from_min_max(
        egui::pos2(PROJECT_RAIL_WIDTH, 0.0),
        egui::pos2(PROJECT_RAIL_WIDTH + EXPLORER_DEFAULT_WIDTH, f32::INFINITY),
    );
    step_until(
        application,
        &context,
        "editors and explorer",
        |application, output| {
            let left = view(application, left_path, left_tab);
            let right = view(application, right_path, right_tab);
            body_rect(&context, left).is_some()
                && body_rect(&context, right).is_some()
                && node_rect(output, RIGHT_FILE, panel).is_some()
        },
    );
    let left = view(application, left_path, left_tab);
    let right = view(application, right_path, right_tab);
    let left_body = body_rect(&context, left).unwrap();
    let right_body = body_rect(&context, right).unwrap();
    let body = crate::editor_context_menu::body(&context, left).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    step(application, &context, Vec::new());
    assert!(application.editor_state.editor_find.contains_key(&left));
    assert!(application.editor_state.editor_find.contains_key(&right));
    inject_instance_panic(&context, Region::EditorArea, egui::Id::new(&split.panes[0]));
    let output = step(
        application,
        &context,
        vec![egui::Event::Text(PANIC_FRAME_TEXT.into())],
    );
    for key in [
        Region::EditorArea.label_key(),
        "errorBoundary.description",
        "common.retry",
    ] {
        assert!(has_text(&output, &label(application, key)), "{key}");
    }
    let fallback = alert(&output).expect("editor area fallback is an alert");
    assert!(
        fallback.contains_rect(left_body),
        "{fallback:?} {left_body:?}"
    );
    assert!(
        !fallback.intersects(right_body),
        "{fallback:?} {right_body:?}"
    );
    let edited = format!("{PANIC_FRAME_TEXT}{LEFT_TEXT}");
    assert_eq!(text(application, left_path), edited);
    assert_eq!(text(application, right_path), RIGHT_TEXT);
    assert!(!application.editor_state.editor_find.contains_key(&left));
    assert!(application.editor_state.editor_find.contains_key(&right));
    assert!(body_rect(&context, right).is_some());
    for title in [LEFT_FILE, RIGHT_FILE] {
        assert!(
            node_rect(&output, title, egui::Rect::EVERYTHING).is_some(),
            "{title}"
        );
    }
    step_until(
        application,
        &context,
        "hot-exit mirror",
        |application, output| {
            alert(output).is_some()
                && is_tab_dirty(application, &split.project, left_tab)
                && has_mirror(application, &split.project, left_path, &edited)
        },
    );
    let output = type_into(application, &context, right, OTHER_PANE_TEXT);
    assert!(alert(&output).is_some());
    assert_eq!(
        text(application, right_path),
        format!("{OTHER_PANE_TEXT}{RIGHT_TEXT}")
    );
    assert!(has_text(
        &output,
        &format!("{OTHER_PANE_TEXT}{}", RIGHT_TEXT.trim_end())
    ));
    assert_eq!(text(application, left_path), edited);
    let row = node_rect(&output, RIGHT_FILE, panel).expect("explorer row");
    let output = step(
        application,
        &context,
        pointer(row.center(), egui::PointerButton::Primary),
    );
    assert!(alert(&output).is_some());
    assert_eq!(
        application
            .explorer_search_state
            .explorers
            .get(&split.slot)
            .unwrap()
            .selected
            .as_deref(),
        Some(right_path.as_str())
    );
}

#[test]
fn 실제_app은_편집기_fallback_재시도로_그_pane_편집기를_새로_mount하고_문서와_선택을_유지한다() {
    let mut split = split("retry");
    let context = split.context.clone();
    let application = split.fixture.application.as_mut().unwrap();
    let [left_path, _] = &split.paths;
    let [left_tab, _] = &split.tabs;
    step_until(application, &context, "editor", |application, _| {
        body_rect(&context, view(application, left_path, left_tab)).is_some()
    });
    let left = view(application, left_path, left_tab);
    let body = crate::editor_context_menu::body(&context, left).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    step(application, &context, Vec::new());
    inject_instance_panic(&context, Region::EditorArea, egui::Id::new(&split.panes[0]));
    let output = step(
        application,
        &context,
        vec![egui::Event::Text(PANIC_FRAME_TEXT.into())],
    );
    assert!(alert(&output).is_some());
    let output = step(application, &context, Vec::new());
    assert!(alert(&output).is_some());
    assert!(body_rect(&context, left).is_none());
    let retry = node_rect(
        &output,
        &label(application, "common.retry"),
        egui::Rect::EVERYTHING,
    )
    .expect("fallback retry button");
    step(
        application,
        &context,
        pointer(retry.center(), egui::PointerButton::Primary),
    );
    let output = step_until(application, &context, "remount", |_, output| {
        alert(output).is_none() && body_rect(&context, left).is_some()
    });
    assert!(!has_text(
        &output,
        &label(application, "errorBoundary.editorArea")
    ));
    assert_eq!(
        text(application, left_path),
        format!("{PANIC_FRAME_TEXT}{LEFT_TEXT}")
    );
    type_into(application, &context, left, RETRIED_TEXT);
    assert_eq!(
        text(application, left_path),
        format!("{PANIC_FRAME_TEXT}{RETRIED_TEXT}{LEFT_TEXT}")
    );
}

fn has_problem_widget(
    application: &mut NativeApplication,
    context: &egui::Context,
    project: &ProjectId,
    view: ViewId,
) -> bool {
    let mut provider = crate::editor_problems::Provider {
        scope: &application.shell.scope,
        state: &mut application.editor_state.editor_problems,
        diagnostics: &application.editor_state.lsp_diagnostics,
        project: Some(project.clone()),
        commands: &mut Vec::new(),
        viewport: context.viewport_id(),
    };
    taide_native_ui::editor_problems::Provider::current(&mut provider, &application.store, view)
        .is_some()
}

#[test]
fn 실제_app은_편집기_그리기_panic에서_그_pane_view의_문제_위젯과_ai_편집_세션을_닫고_다른_pane_세션을_유지한다()
 {
    let mut split = split_files(
        "sessions",
        [
            (LEFT_JSON, TRAILING_COMMA_JSON),
            (RIGHT_JSON, TRAILING_COMMA_JSON),
        ],
    );
    let context = split.context.clone();
    let project = split.project.clone();
    let application = split.fixture.application.as_mut().unwrap();
    step_until(application, &context, "editors", |application, _| {
        split
            .paths
            .iter()
            .zip(&split.tabs)
            .all(|(path, tab)| body_rect(&context, view(application, path, tab)).is_some())
    });
    let views = [0, 1].map(|index| view(application, &split.paths[index], &split.tabs[index]));
    step_until(application, &context, "diagnostics", |application, _| {
        let problems = application
            .editor_state
            .lsp_diagnostics
            .problems(&application.store);
        split.paths.iter().all(|path| {
            problems
                .iter()
                .any(|entry| entry.document == application.files[path].id)
        })
    });
    for tab in &split.tabs {
        application.editor_state.document_edits.push((
            tab.clone(),
            DocumentEdit::Problem(taide_native_editor::problem_navigation::Command::Next),
        ));
    }
    let deadline = Instant::now() + DEADLINE;
    while !views
        .iter()
        .all(|view| has_problem_widget(application, &context, &project, *view))
    {
        assert!(Instant::now() < deadline);
        step(application, &context, Vec::new());
        crate::idle_step::idle(&context);
    }
    for (view, path) in views.iter().zip(&split.paths) {
        application
            .editor_state
            .editor_completion
            .inline_edit
            .open(
                &application.store,
                project.clone(),
                *view,
                *view,
                path.clone(),
            )
            .unwrap();
    }
    let is_ai_edit_open = |application: &NativeApplication, view: ViewId| {
        application
            .editor_state
            .editor_completion
            .inline_edit
            .is_open(&application.store, &application.services, view)
    };
    assert!(views.iter().all(|view| is_ai_edit_open(application, *view)));
    inject_instance_panic(&context, Region::EditorArea, egui::Id::new(&split.panes[0]));
    let output = step(application, &context, Vec::new());
    assert!(alert(&output).is_some());
    let [left, right] = views;
    assert!(!has_problem_widget(application, &context, &project, left));
    assert!(!is_ai_edit_open(application, left));
    assert!(has_problem_widget(application, &context, &project, right));
    assert!(is_ai_edit_open(application, right));
    for path in &split.paths {
        assert_eq!(text(application, path), TRAILING_COMMA_JSON);
    }
}

struct AuxiliaryShell {
    fixture: Fixture,
    context: egui::Context,
    viewports: Rc<RefCell<Viewports>>,
    project: ProjectId,
    pane: PaneId,
    viewport: egui::ViewportId,
}

fn shows(viewports: &RefCell<Viewports>, viewport: egui::ViewportId, text: &str) -> bool {
    viewports
        .borrow()
        .texts(viewport)
        .iter()
        .any(|shown| shown == text)
}

fn auxiliary_shell(name: &str) -> AuxiliaryShell {
    let mut fixture = Fixture {
        directory: std::env::temp_dir().join(format!(
            "taide-native-editor-boundary-{name}-{}",
            ProjectId::new()
        )),
        application: None,
    };
    let data = fixture.directory.join("data");
    let root = fixture.directory.join("alpha");
    for directory in [&data, &root] {
        std::fs::create_dir_all(directory).unwrap();
    }
    std::fs::write(root.join(LEFT_FILE), format!("{AUXILIARY_LINE}\n")).unwrap();
    std::fs::write(root.join(RIGHT_FILE), RIGHT_TEXT).unwrap();
    let tab = file_tab(root.join(LEFT_FILE).to_str().unwrap(), LEFT_FILE);
    let window = auxiliary_window(AUXILIARY_SLOT, &tab);
    let pane = window.focused_pane.clone();
    let project = ProjectId::new();
    let slot = ShellSlotId::new();
    let state = isolated_state(data);
    insert_project(&state, &project, &root, "alpha", false);
    if let Some(layout) = state.layouts.write().get_mut(&project) {
        layout.auxiliary_windows = vec![window];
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
    let viewport = viewport_of(
        fixture.application.as_ref().unwrap(),
        &project,
        AUXILIARY_SLOT,
    );
    AuxiliaryShell {
        fixture,
        context,
        viewports,
        project,
        pane,
        viewport,
    }
}

#[test]
fn 실제_app은_보조_창_편집기_그리기_panic을_그_창_pane만_fallback으로_바꾸고_탭바와_탐색기를_유지하며_재시도로_새로_mount한다()
 {
    let mut shell = auxiliary_shell("auxiliary");
    let context = shell.context.clone();
    let viewports = shell.viewports.clone();
    let (auxiliary, pane) = (shell.viewport, shell.pane.clone());
    let application = shell.fixture.application.as_mut().unwrap();
    let shows = |text: &str| shows(&viewports, auxiliary, text);
    let editor_area = label(application, "errorBoundary.editorArea");
    let retry_label = label(application, "common.retry");
    step_until(application, &context, "auxiliary editor", |_, _| {
        shows(AUXILIARY_LINE) && shows(RIGHT_FILE)
    });
    inject_instance_panic(&context, Region::EditorArea, egui::Id::new(&pane));
    let root_output = step(application, &context, Vec::new());
    assert!(alert(&root_output).is_none());
    let tab_bar = egui::Rect::from_min_max(
        egui::pos2(EXPLORER_DEFAULT_WIDTH, TITLE_HEIGHT),
        egui::pos2(f32::INFINITY, TITLE_HEIGHT + TAB_HEIGHT),
    );
    for _ in 0..2 {
        assert!(shows(&editor_area));
        assert!(shows(&label(application, "errorBoundary.description")));
        assert!(!shows(AUXILIARY_LINE));
        assert!(shows(RIGHT_FILE));
        {
            let outputs = viewports.borrow();
            let output = &outputs.outputs[&auxiliary];
            assert!(alert(output).is_some());
            assert!(node_rect(output, LEFT_FILE, tab_bar).is_some());
        }
        step(application, &context, Vec::new());
    }
    let retry = node_rect(
        &viewports.borrow().outputs[&auxiliary],
        &retry_label,
        egui::Rect::EVERYTHING,
    )
    .expect("auxiliary fallback retry button");
    viewports.borrow_mut().events.insert(
        auxiliary,
        pointer(retry.center(), egui::PointerButton::Primary),
    );
    step(application, &context, Vec::new());
    step_until(application, &context, "auxiliary remount", |_, _| {
        shows(AUXILIARY_LINE) && !shows(&editor_area)
    });
    assert!(alert(&viewports.borrow().outputs[&auxiliary]).is_none());
}

#[test]
fn 실제_app은_보조_창_탭바_그리기_panic을_그_창_편집기_영역만_fallback으로_바꾸고_탐색기와_메인_창을_유지하며_재시도로_새로_mount한다()
 {
    let mut shell = auxiliary_shell("auxiliary-area");
    let context = shell.context.clone();
    let viewports = shell.viewports.clone();
    let (auxiliary, project) = (shell.viewport, shell.project.clone());
    let application = shell.fixture.application.as_mut().unwrap();
    let shows = |text: &str| shows(&viewports, auxiliary, text);
    let editor_area = label(application, "errorBoundary.editorArea");
    let retry_label = label(application, "common.retry");
    step_until(application, &context, "auxiliary editor", |_, _| {
        shows(AUXILIARY_LINE) && shows(RIGHT_FILE)
    });
    let tab_bar = egui::Rect::from_min_max(
        egui::pos2(EXPLORER_DEFAULT_WIDTH, TITLE_HEIGHT),
        egui::pos2(f32::INFINITY, TITLE_HEIGHT + TAB_HEIGHT),
    );
    let tab = node_rect(&viewports.borrow().outputs[&auxiliary], LEFT_FILE, tab_bar)
        .expect("auxiliary tab");
    taide_native_ui::error_boundary::inject_paint_panic(
        &context,
        Region::EditorArea,
        egui::Id::new((&project, AUXILIARY_SLOT)),
    );
    let root_output = step(application, &context, Vec::new());
    assert!(alert(&root_output).is_none());
    for _ in 0..2 {
        assert!(shows(&editor_area));
        assert!(!shows(AUXILIARY_LINE));
        assert!(shows(RIGHT_FILE));
        {
            let outputs = viewports.borrow();
            let output = &outputs.outputs[&auxiliary];
            let fallback = alert(output).expect("auxiliary editor area fallback");
            assert!(fallback.contains(tab.center()), "{fallback:?} {tab:?}");
            assert!(node_rect(output, LEFT_FILE, tab_bar).is_none());
        }
        step(application, &context, Vec::new());
    }
    let retry = node_rect(
        &viewports.borrow().outputs[&auxiliary],
        &retry_label,
        egui::Rect::EVERYTHING,
    )
    .expect("auxiliary fallback retry button");
    viewports.borrow_mut().events.insert(
        auxiliary,
        pointer(retry.center(), egui::PointerButton::Primary),
    );
    step(application, &context, Vec::new());
    step_until(application, &context, "auxiliary remount", |_, _| {
        shows(AUXILIARY_LINE) && !shows(&editor_area)
    });
    let outputs = viewports.borrow();
    assert!(alert(&outputs.outputs[&auxiliary]).is_none());
    assert!(node_rect(&outputs.outputs[&auxiliary], LEFT_FILE, tab_bar).is_some());
}

#[test]
fn 실제_app은_루트_panic을_창_전체_fallback으로_바꾸고_그_frame_입력_편집을_hot_exit_mirror로_저장하며_재시도로_창을_다시_적재한다()
 {
    let mut split = split("root");
    let context = split.context.clone();
    let application = split.fixture.application.as_mut().unwrap();
    let [left_path, right_path] = &split.paths;
    let [left_tab, right_tab] = &split.tabs;
    step_until(application, &context, "editors", |application, _| {
        body_rect(&context, view(application, left_path, left_tab)).is_some()
            && body_rect(&context, view(application, right_path, right_tab)).is_some()
    });
    let left = view(application, left_path, left_tab);
    let right = view(application, right_path, right_tab);
    let right_body = body_rect(&context, right).unwrap();
    let output = type_into(application, &context, right, OTHER_PANE_TEXT);
    let typed = format!("{OTHER_PANE_TEXT}{RIGHT_TEXT}");
    assert_eq!(text(application, right_path), typed);
    assert!(has_text(&output, typed.trim_end()));
    application.toasts.error(ROOT_TOAST.into(), Instant::now());
    let body = crate::editor_context_menu::body(&context, left).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    step(application, &context, Vec::new());
    assert!(!application.toasts.inspection().is_empty());
    inject_panic(&context, Region::App);
    let output = step(
        application,
        &context,
        vec![egui::Event::Text(PANIC_FRAME_TEXT.into())],
    );
    for key in [
        Region::App.label_key(),
        "errorBoundary.description",
        "common.retry",
    ] {
        assert!(has_text(&output, &label(application, key)), "{key}");
    }
    let fallback = alert(&output).expect("root fallback is an alert");
    let window = egui::Rect::from_min_max(egui::Pos2::ZERO, right_body.max);
    assert!(fallback.contains_rect(window), "{fallback:?} {window:?}");
    for title in [LEFT_FILE, RIGHT_FILE] {
        assert!(
            node_rect(&output, title, egui::Rect::EVERYTHING).is_none(),
            "{title}"
        );
    }
    let edited = format!("{PANIC_FRAME_TEXT}{LEFT_TEXT}");
    assert_eq!(text(application, left_path), edited);
    assert_eq!(text(application, right_path), typed);
    let output = step_until(
        application,
        &context,
        "hot-exit mirror under the root fallback",
        |application, output| {
            alert(output).is_some()
                && body_rect(&context, left).is_none()
                && is_tab_dirty(application, &split.project, left_tab)
                && has_mirror(application, &split.project, left_path, &edited)
        },
    );
    let retry = node_rect(
        &output,
        &label(application, "common.retry"),
        egui::Rect::EVERYTHING,
    )
    .expect("root fallback retry button");
    step(
        application,
        &context,
        pointer(retry.center(), egui::PointerButton::Primary),
    );
    step_until(application, &context, "window reload", |_, output| {
        alert(output).is_none() && body_rect(&context, left).is_some()
    });
    assert!(application.toasts.inspection().is_empty());
    assert_eq!(text(application, left_path), edited);
    assert_eq!(text(application, right_path), typed);
    assert!(is_tab_dirty(application, &split.project, left_tab));
    let output = type_into(application, &context, left, RETRIED_TEXT);
    let retried = format!("{PANIC_FRAME_TEXT}{RETRIED_TEXT}{LEFT_TEXT}");
    assert_eq!(text(application, left_path), retried);
    assert!(has_text(&output, retried.trim_end()));
}

#[test]
fn 실제_app은_보조_창_루트_panic을_그_창_전체_fallback으로_바꾸고_메인_창을_유지하며_재시도로_그_창만_다시_적재한다()
 {
    let mut shell = auxiliary_shell("root-auxiliary");
    let context = shell.context.clone();
    let viewports = shell.viewports.clone();
    let auxiliary = shell.viewport;
    let instance = egui::Id::new((&shell.project, AUXILIARY_SLOT));
    let application = shell.fixture.application.as_mut().unwrap();
    let shows = |text: &str| shows(&viewports, auxiliary, text);
    let app_label = label(application, Region::App.label_key());
    step_until(application, &context, "auxiliary editor", |_, _| {
        shows(AUXILIARY_LINE) && shows(RIGHT_FILE)
    });
    application.toasts.error(ROOT_TOAST.into(), Instant::now());
    inject_instance_panic(&context, Region::App, instance);
    let main = step(application, &context, Vec::new());
    assert!(alert(&main).is_none());
    assert!(!has_text(&main, &app_label));
    let chrome = egui::Rect::from_min_max(
        egui::Pos2::ZERO,
        egui::pos2(EXPLORER_DEFAULT_WIDTH, TITLE_HEIGHT + TAB_HEIGHT),
    );
    for _ in 0..2 {
        assert!(shows(&app_label));
        assert!(shows(&label(application, "errorBoundary.description")));
        assert!(!shows(AUXILIARY_LINE));
        assert!(!shows(RIGHT_FILE));
        {
            let outputs = viewports.borrow();
            let fallback = alert(&outputs.outputs[&auxiliary]).expect("auxiliary root fallback");
            assert!(fallback.contains_rect(chrome), "{fallback:?}");
        }
        step(application, &context, Vec::new());
    }
    let retry = node_rect(
        &viewports.borrow().outputs[&auxiliary],
        &label(application, "common.retry"),
        egui::Rect::EVERYTHING,
    )
    .expect("auxiliary root fallback retry button");
    viewports.borrow_mut().events.insert(
        auxiliary,
        pointer(retry.center(), egui::PointerButton::Primary),
    );
    step(application, &context, Vec::new());
    step_until(application, &context, "auxiliary window reload", |_, _| {
        shows(AUXILIARY_LINE) && shows(RIGHT_FILE) && !shows(&app_label)
    });
    assert!(alert(&viewports.borrow().outputs[&auxiliary]).is_none());
    assert!(!application.toasts.inspection().is_empty());
}

fn command_shift() -> egui::Modifiers {
    let command = if cfg!(target_os = "macos") {
        egui::Modifiers::MAC_CMD | egui::Modifiers::COMMAND
    } else {
        egui::Modifiers::CTRL | egui::Modifiers::COMMAND
    };
    command | egui::Modifiers::SHIFT
}

fn open_palette_command(
    application: &mut NativeApplication,
    context: &egui::Context,
    command: &str,
) -> String {
    step(application, context, key(egui::Key::P, command_shift()));
    step_until(application, context, "command palette", |application, _| {
        application.commands_state.palette.is_open()
            && application
                .commands_state
                .palette
                .inspection()
                .has_input_focus
    });
    let title = crate::command_registry::registry()
        .unwrap()
        .command(command)
        .unwrap()
        .label(&application.locale);
    step(application, context, vec![egui::Event::Text(title.clone())]);
    step_until(
        application,
        context,
        "palette command",
        |application, output| {
            has_text(output, &title)
                && application
                    .commands_state
                    .palette
                    .inspection()
                    .rows
                    .iter()
                    .any(|row| row.is_selected && row.key == command)
        },
    );
    title
}

fn assert_root_fallback(
    application: &NativeApplication,
    output: &egui::FullOutput,
    window: egui::Rect,
) {
    for key in [
        Region::App.label_key(),
        "errorBoundary.description",
        "common.retry",
    ] {
        assert!(has_text(output, &label(application, key)), "{key}");
    }
    let fallback = alert(output).expect("root fallback is an alert");
    assert!(fallback.contains_rect(window), "{fallback:?} {window:?}");
}

fn retry_root(application: &mut NativeApplication, context: &egui::Context) {
    let output = step(application, context, Vec::new());
    let retry = node_rect(
        &output,
        &label(application, "common.retry"),
        egui::Rect::EVERYTHING,
    )
    .expect("root fallback retry button");
    step(
        application,
        context,
        pointer(retry.center(), egui::PointerButton::Primary),
    );
    step_until(application, context, "window reload", |_, output| {
        alert(output).is_none()
    });
}

#[test]
fn 실제_app은_팔레트_그리기_panic을_창_전체_fallback으로_바꾸고_그_pass_명령을_버리며_fallback_동안_toast와_단축키를_멈추고_재시도로_복귀한다()
 {
    let mut split = split("root-palette");
    let context = split.context.clone();
    let project = split.project.clone();
    let application = split.fixture.application.as_mut().unwrap();
    let [left_path, right_path] = &split.paths;
    let [left_tab, right_tab] = &split.tabs;
    step_until(application, &context, "editors", |application, _| {
        body_rect(&context, view(application, left_path, left_tab)).is_some()
            && body_rect(&context, view(application, right_path, right_tab)).is_some()
    });
    let right_body = body_rect(&context, view(application, right_path, right_tab)).unwrap();
    let window = egui::Rect::from_min_max(egui::Pos2::ZERO, right_body.max);
    let services = application.services.clone();
    let collapsed = || {
        services.state.layouts.read()[&project]
            .shell_view
            .sidebar_collapsed
    };
    let was_collapsed = collapsed();
    application.toasts.error(ROOT_TOAST.into(), Instant::now());
    step(
        application,
        &context,
        key(egui::Key::T, egui::Modifiers::ALT),
    );
    step_until(application, &context, "toast", |_, output| {
        has_text(output, ROOT_TOAST)
    });
    let title = open_palette_command(application, &context, SIDEBAR_COMMAND);

    inject_paint_panic(&context, Region::App, egui::Id::NULL);
    let output = step(
        application,
        &context,
        key(egui::Key::Enter, egui::Modifiers::NONE),
    );
    assert_root_fallback(application, &output, window);
    assert!(!has_text(&output, &title));
    assert!(!has_text(&output, ROOT_TOAST));
    assert!(application.commands_state.palette_commands.is_empty());
    let was_open = application.commands_state.palette.is_open();
    for _ in 0..FALLBACK_FRAMES {
        let output = step(application, &context, key(egui::Key::P, command_shift()));
        assert_root_fallback(application, &output, window);
        assert!(!has_text(&output, ROOT_TOAST));
        assert_eq!(application.commands_state.palette.is_open(), was_open);
        assert_eq!(collapsed(), was_collapsed);
    }
    assert!(!application.toasts.inspection().is_empty());

    retry_root(application, &context);
    assert!(application.toasts.inspection().is_empty());
    assert!(!application.commands_state.palette.is_open());
    assert_eq!(collapsed(), was_collapsed);
    open_palette_command(application, &context, SIDEBAR_COMMAND);
    step(
        application,
        &context,
        key(egui::Key::Enter, egui::Modifiers::NONE),
    );
    step_until(
        application,
        &context,
        "palette command after retry",
        |_, _| collapsed() != was_collapsed,
    );
}

#[test]
fn 실제_app은_셸_panic의_루트_fallback_동안_열린_팔레트를_그리지_않고_그_입력을_처리하지_않으며_재시도로_닫는다()
 {
    let mut split = split("root-overlays");
    let context = split.context.clone();
    let project = split.project.clone();
    let application = split.fixture.application.as_mut().unwrap();
    let [left_path, right_path] = &split.paths;
    let [left_tab, right_tab] = &split.tabs;
    step_until(application, &context, "editors", |application, _| {
        body_rect(&context, view(application, left_path, left_tab)).is_some()
            && body_rect(&context, view(application, right_path, right_tab)).is_some()
    });
    let right_body = body_rect(&context, view(application, right_path, right_tab)).unwrap();
    let window = egui::Rect::from_min_max(egui::Pos2::ZERO, right_body.max);
    let services = application.services.clone();
    let collapsed = || {
        services.state.layouts.read()[&project]
            .shell_view
            .sidebar_collapsed
    };
    let was_collapsed = collapsed();
    let title = open_palette_command(application, &context, SIDEBAR_COMMAND);

    inject_panic(&context, Region::App);
    let output = step(application, &context, Vec::new());
    assert_root_fallback(application, &output, window);
    assert!(!has_text(&output, &title));
    assert!(application.commands_state.palette.is_open());
    for _ in 0..FALLBACK_FRAMES {
        let output = step(
            application,
            &context,
            key(egui::Key::Enter, egui::Modifiers::NONE),
        );
        assert_root_fallback(application, &output, window);
        assert!(!has_text(&output, &title));
        assert!(application.commands_state.palette.is_open());
        assert!(application.commands_state.palette_commands.is_empty());
        assert_eq!(collapsed(), was_collapsed);
    }

    retry_root(application, &context);
    assert!(!application.commands_state.palette.is_open());
    assert_eq!(collapsed(), was_collapsed);
    step_until(
        application,
        &context,
        "remounted editor",
        |application, _| body_rect(&context, view(application, left_path, left_tab)).is_some(),
    );
}

#[test]
fn 실제_app은_루트_fallback_동안_열린_대화상자를_그리지_않고_재시도의_창_다시_적재로_닫는다() {
    let mut split = split("root-dialog");
    let context = split.context.clone();
    let application = split.fixture.application.as_mut().unwrap();
    let [left_path, right_path] = &split.paths;
    let [left_tab, right_tab] = &split.tabs;
    step_until(application, &context, "editors", |application, _| {
        body_rect(&context, view(application, left_path, left_tab)).is_some()
            && body_rect(&context, view(application, right_path, right_tab)).is_some()
    });
    let right_body = body_rect(&context, view(application, right_path, right_tab)).unwrap();
    let window = egui::Rect::from_min_max(egui::Pos2::ZERO, right_body.max);
    let title = label(application, "sidebar.openByPathTitle");
    application.shell_state.open_path_dialog.open();
    step_until(application, &context, "open path dialog", |_, output| {
        has_text(output, &title)
    });

    inject_panic(&context, Region::App);
    for _ in 0..FALLBACK_FRAMES {
        let output = step(
            application,
            &context,
            key(egui::Key::Enter, egui::Modifiers::NONE),
        );
        assert_root_fallback(application, &output, window);
        assert!(!has_text(&output, &title));
        assert!(application.shell_state.open_path_dialog.is_open());
    }

    retry_root(application, &context);
    assert!(!application.shell_state.open_path_dialog.is_open());
    let output = step(application, &context, Vec::new());
    assert!(!has_text(&output, &title));
}

#[test]
fn 실제_app은_루트_fallback_동안_사용량_상세와_키바인딩_편집기를_그리지_않고_재시도_뒤에_상세는_다시_그리고_편집기는_창_다시_적재로_닫는다()
 {
    let mut split = split("root-overlay-kinds");
    let context = split.context.clone();
    let application = split.fixture.application.as_mut().unwrap();
    let [left_path, right_path] = &split.paths;
    let [left_tab, right_tab] = &split.tabs;
    step_until(application, &context, "editors", |application, _| {
        body_rect(&context, view(application, left_path, left_tab)).is_some()
            && body_rect(&context, view(application, right_path, right_tab)).is_some()
    });
    let right_body = body_rect(&context, view(application, right_path, right_tab)).unwrap();
    let window = egui::Rect::from_min_max(egui::Pos2::ZERO, right_body.max);

    let usage = label(application, "window.systemUsageDetailTitle");
    application.shell_state.system_usage.detail_open = true;
    step_until(application, &context, "usage detail", |_, output| {
        has_text(output, &usage)
    });
    inject_panic(&context, Region::App);
    for _ in 0..FALLBACK_FRAMES {
        let output = step(application, &context, Vec::new());
        assert_root_fallback(application, &output, window);
        assert!(!has_text(&output, &usage));
        assert!(application.shell_state.system_usage.detail_open);
    }
    retry_root(application, &context);
    step_until(
        application,
        &context,
        "usage detail after retry",
        |_, output| has_text(output, &usage),
    );
    application.shell_state.system_usage.detail_open = false;

    let keymap = label(application, "settings.keymapEditorTitle");
    application.commands_state.keybindings.open(&context);
    step_until(application, &context, "keybinding editor", |_, output| {
        has_text(output, &keymap)
    });
    inject_panic(&context, Region::App);
    for _ in 0..FALLBACK_FRAMES {
        let output = step(application, &context, Vec::new());
        assert_root_fallback(application, &output, window);
        assert!(!has_text(&output, &keymap));
        assert!(application.commands_state.keybindings.is_open());
    }
    retry_root(application, &context);
    assert!(!application.commands_state.keybindings.is_open());
    let output = step(application, &context, Vec::new());
    assert!(!has_text(&output, &keymap));
}

#[test]
fn 실제_app의_분할된_칸에서_찾기를_열면_그_칸_편집기_위에만_겹치고_두_본문의_자리와_줄은_그대로다()
{
    const CLOSE_GLYPH: &str = "\u{ea76}";
    const SLIDE_FRAMES: usize = 20;
    let mut split = split("find");
    let context = split.context.clone();
    let application = split.fixture.application.as_mut().unwrap();
    let [left_path, right_path] = &split.paths;
    let [left_tab, right_tab] = &split.tabs;
    step_until(application, &context, "editors", |application, _| {
        [(left_path, left_tab), (right_path, right_tab)]
            .iter()
            .all(|(path, tab)| body_rect(&context, view(application, path, tab)).is_some())
    });
    let views = [
        view(application, left_path, left_tab),
        view(application, right_path, right_tab),
    ];
    let body = crate::editor_context_menu::body(&context, views[0]).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    step(application, &context, Vec::new());
    let places = |application: &NativeApplication| {
        views.map(|view| {
            let geometry = application
                .editor_state
                .surface
                .links
                .geometry(view)
                .unwrap();
            (geometry.rect, geometry.caret_rect(0).unwrap().top())
        })
    };
    let before = places(application);
    let closes = |output: &egui::FullOutput| {
        output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) if text.galley.text() == CLOSE_GLYPH => Some(text.pos),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let command = egui::Modifiers::MAC_CMD | egui::Modifiers::COMMAND;
    step(application, &context, key(egui::Key::F, command));
    for _ in 0..SLIDE_FRAMES {
        step(application, &context, Vec::new());
    }
    let output = step(application, &context, Vec::new());
    assert_eq!(places(application), before);
    let closes = closes(&output);
    assert_eq!(closes.len(), 1);
    assert!(before[0].0.contains(closes[0]), "{closes:?} {before:?}");
    let scroll = views.map(|view| application.store.views().get(view).unwrap().scroll.y);
    assert_eq!(scroll, [33.0, 0.0]);
}
