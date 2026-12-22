use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::notifications_tests::{frame, frame_until};
use super::*;
use crate::application::Overrides;
use crate::application::project_rail_tests::{Fixture, insert_project, isolated_state};
use taide_layout::service::load_layout;
use taide_model::app_event::AppEvent;
use taide_model::layout::{DropEdge, OpenTabInSplitRequest, PaneNode, ProjectLayout, Tab};
use taide_model::paths::AppPaths;
use taide_runtime::{AppServices, AppState, EventSink, TaskSupervisor};

const FLUSH_INTERVAL: Duration = Duration::from_millis(20);
const SEVERAL_INTERVALS: Duration = Duration::from_millis(200);
const POLL: Duration = Duration::from_millis(1);
const DEADLINE: Duration = Duration::from_secs(10);
const PRODUCT_FLUSH_INTERVAL: Duration = Duration::from_millis(2_000);
const PRODUCT_FLUSH_SPACING_LOWER_BOUND: Duration = Duration::from_millis(1_000);
const HEALTHY_PROJECTS: usize = 8;
pub(super) const MAIN_FILE: &str = "main.txt";
const SIDE_FILE: &str = "side.txt";
const LATER_FILE: &str = "later.txt";
const FILE_TEXT: &str = "synthetic\n";

struct Silent;

impl EventSink for Silent {
    fn publish(&self, _: AppEvent) {}
}

fn fixture(name: &str) -> Fixture {
    let directory = std::env::temp_dir().join(format!(
        "taide-native-layout-autosave-{name}-{}",
        ProjectId::new()
    ));
    std::fs::create_dir_all(directory.join("data")).unwrap();
    let directory = directory.canonicalize().unwrap();
    Fixture {
        directory,
        application: None,
    }
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap()
}

fn launch(
    fixture: &mut Fixture,
    layout_flush_interval: Option<Duration>,
    state: impl FnOnce(&tokio::runtime::Runtime, &TaskSupervisor) -> AppState,
) -> egui::Context {
    let runtime = runtime();
    let tasks = TaskSupervisor::new(runtime.handle().clone());
    let state = state(&runtime, &tasks);
    let context = egui::Context::default();
    fixture.application = Some(
        NativeApplication::new_with_overrides(
            &eframe::CreationContext::_new_kittest(context.clone()),
            runtime,
            state,
            tasks,
            fixture.directory.join("bin/taide"),
            Vec::new(),
            Overrides {
                layout_flush_interval,
                ..Default::default()
            },
        )
        .unwrap(),
    );
    context
}

pub(super) struct Opened {
    pub(super) fixture: Fixture,
    pub(super) context: egui::Context,
    pub(super) project: ProjectId,
    pub(super) root: PathBuf,
}

pub(super) fn open_project(name: &str, layout_flush_interval: Duration) -> Opened {
    let mut fixture = fixture(name);
    let root = fixture.directory.join("alpha");
    std::fs::create_dir_all(&root).unwrap();
    for file in [MAIN_FILE, SIDE_FILE, LATER_FILE] {
        std::fs::write(root.join(file), FILE_TEXT).unwrap();
    }
    let data = fixture.directory.join("data");
    let context = launch(&mut fixture, Some(layout_flush_interval), |_, _| {
        isolated_state(data)
    });
    let application = fixture.application.as_mut().unwrap();
    assert!(
        application.submit(HostCommand::Shell(Command::OpenProjectByPath(
            root.to_str().unwrap().into(),
        )))
    );
    frame_until(application, &context, true, "project open", |application| {
        !application.controller.snapshot().layouts.is_empty()
    });
    let project = application
        .services
        .state
        .session
        .read()
        .active_project
        .clone()
        .unwrap();
    Opened {
        fixture,
        context,
        project,
        root,
    }
}

pub(super) fn open_file(
    application: &mut NativeApplication,
    context: &egui::Context,
    project: &ProjectId,
    path: &Path,
) {
    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::OpenFileTab {
            project: project.clone(),
            pane: None,
            path: path.to_str().unwrap().into(),
            preview: false,
        }
    )));
    wait_for_document(application, context, project, path);
}

fn wait_for_document(
    application: &mut NativeApplication,
    context: &egui::Context,
    project: &ProjectId,
    path: &Path,
) {
    let path = path.to_str().unwrap().to_owned();
    frame_until(application, context, true, "file tab", |application| {
        pane_files(&application.services.state.layouts.read()[project].root)
            .concat()
            .contains(&path)
    });
    frame_until(
        application,
        context,
        true,
        "document admitted",
        |application| application.files.contains_key(&path),
    );
}

pub(super) fn pane_files(node: &PaneNode) -> Vec<Vec<String>> {
    match node {
        PaneNode::Leaf { tabs, .. } => vec![
            tabs.iter()
                .filter_map(|tab| match &tab.kind {
                    TabKind::File { path } => Some(path.clone()),
                    _ => None,
                })
                .collect(),
        ],
        PaneNode::Split { children, .. } => children.iter().flat_map(pane_files).collect(),
    }
}

pub(super) fn paths(root: &Path, files: &[&str]) -> Vec<String> {
    files
        .iter()
        .map(|file| root.join(file).to_str().unwrap().to_owned())
        .collect()
}

pub(super) fn saved(application: &NativeApplication, project: &ProjectId) -> ProjectLayout {
    load_layout(&application.services.state.paths, project)
}

fn try_hold_changes<T>(
    application: &NativeApplication,
    work: impl FnOnce(&NativeApplication) -> T,
) -> Option<T> {
    let guard = application
        .runtime
        .block_on(async {
            tokio::time::timeout(
                Duration::ZERO,
                application.services.state.begin_owned_mutation(),
            )
            .await
        })
        .ok()?;
    let result = work(application);
    drop(guard);
    Some(result)
}

pub(super) fn hold_changes<T>(
    application: &mut NativeApplication,
    context: &egui::Context,
    phase: &str,
    work: impl FnOnce(&NativeApplication) -> T,
) -> T {
    let deadline = Instant::now() + DEADLINE;
    let mut work = Some(work);
    loop {
        if let Some(result) =
            try_hold_changes(application, |application| work.take().unwrap()(application))
        {
            return result;
        }
        assert!(
            Instant::now() < deadline,
            "phase={phase}: the mutation guard stays held"
        );
        frame(application, context, true);
        std::thread::sleep(POLL);
    }
}

fn is_dirty(application: &NativeApplication, project: &ProjectId) -> bool {
    application
        .services
        .state
        .dirty_layouts
        .read()
        .contains(project)
}

fn is_clean(application: &NativeApplication, project: &ProjectId) -> bool {
    try_hold_changes(application, |application| !is_dirty(application, project)).unwrap_or(false)
}

fn settle(application: &mut NativeApplication, context: &egui::Context, project: &ProjectId) {
    frame_until(application, context, true, "layout saved", |application| {
        is_clean(application, project)
            && saved(application, project) == application.services.state.layouts.read()[project]
    });
}

fn frame_for(application: &mut NativeApplication, context: &egui::Context, duration: Duration) {
    let deadline = Instant::now() + duration;
    while Instant::now() < deadline {
        frame(application, context, true);
        std::thread::sleep(POLL);
    }
}

fn quiesce(
    application: &mut NativeApplication,
    context: &egui::Context,
    project: &ProjectId,
) -> ProjectLayout {
    let deadline = Instant::now() + DEADLINE;
    loop {
        settle(application, context, project);
        let settled = application.services.state.layouts.read()[project].clone();
        frame_for(application, context, SEVERAL_INTERVALS);
        if application.editor_state.pending_dirty.is_empty()
            && is_clean(application, project)
            && application.services.state.layouts.read()[project] == settled
            && saved(application, project) == settled
        {
            return settled;
        }
        assert!(
            Instant::now() < deadline,
            "phase=quiesce: the layout keeps changing"
        );
    }
}

fn copy_directory(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_directory(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

#[test]
fn 실제_app_정상_종료가_없어도_연_탭과_분할이_주기_저장으로_디스크에_남고_그_파일로_새_app이_복원한다()
 {
    let Opened {
        fixture: mut running,
        context,
        project,
        root,
    } = open_project("crash", FLUSH_INTERVAL);
    let application = running.application.as_mut().unwrap();
    open_file(application, &context, &project, &root.join(MAIN_FILE));
    let target_pane = application.services.state.layouts.read()[&project]
        .focused_pane
        .clone();
    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::OpenFileToSide(OpenTabInSplitRequest {
            project_id: project.clone(),
            target_pane,
            edge: DropEdge::Right,
            kind: TabKind::File {
                path: root.join(SIDE_FILE).to_str().unwrap().into(),
            },
            title: SIDE_FILE.into(),
            preview: false,
        })
    )));
    wait_for_document(application, &context, &project, &root.join(SIDE_FILE));
    let expected = vec![paths(&root, &[MAIN_FILE]), paths(&root, &[SIDE_FILE])];
    frame_until(application, &context, true, "split saved", |application| {
        pane_files(&saved(application, &project).root) == expected
    });
    assert!(!application.services.state.is_shutting_down());

    let mut restarted = fixture("restarted");
    let data = restarted.directory.join("data");
    hold_changes(application, &context, "copy data", |application| {
        copy_directory(&application.services.state.paths.data_dir, &data)
    });
    let context = launch(&mut restarted, Some(FLUSH_INTERVAL), |runtime, tasks| {
        let (state, warnings) = runtime
            .block_on(crate::bootstrap::restore(
                crate::bootstrap::LaunchConfig { data_dir: data },
                tasks,
            ))
            .unwrap();
        assert!(warnings.is_empty(), "{warnings:?}");
        state
    });
    let application = restarted.application.as_mut().unwrap();
    frame_until(
        application,
        &context,
        true,
        "restored documents",
        |application| {
            expected
                .concat()
                .iter()
                .all(|path| application.files.contains_key(path))
        },
    );
    assert_eq!(
        application
            .services
            .state
            .session
            .read()
            .active_project
            .as_ref(),
        Some(&project)
    );
    assert_eq!(
        pane_files(&application.controller.snapshot().layouts[&project].root),
        expected
    );
}

#[test]
fn 실제_app_기본_실행도_주기_저장을_시작해_저장되지_않은_layout을_디스크에_쓴다() {
    let mut fixture = fixture("default");
    let project = ProjectId::new();
    let root = fixture.directory.join("alpha");
    std::fs::create_dir_all(&root).unwrap();
    let data = fixture.directory.join("data");
    let context = launch(&mut fixture, None, |_, _| {
        let state = isolated_state(data);
        insert_project(&state, &project, &root, "alpha", false);
        state.dirty_layouts.write().insert(project.clone());
        state
    });
    let application = fixture.application.as_mut().unwrap();
    let file = application.services.state.paths.layout_file(&project);
    frame_until(application, &context, true, "first save", |_| {
        file.is_file()
    });
    let first = std::fs::metadata(&file).unwrap().modified().unwrap();
    hold_changes(application, &context, "mark dirty", |application| {
        application
            .services
            .state
            .dirty_layouts
            .write()
            .insert(project.clone())
    });
    frame_until(application, &context, true, "second save", |application| {
        is_clean(application, &project)
    });
    let second = std::fs::metadata(&file).unwrap().modified().unwrap();
    assert!(
        second.duration_since(first).unwrap() >= PRODUCT_FLUSH_SPACING_LOWER_BOUND,
        "the default launch waits for the product interval before the next periodic save"
    );
    assert_eq!(
        crate::application_ports::LAYOUT_FLUSH_INTERVAL,
        PRODUCT_FLUSH_INTERVAL
    );
}

#[test]
fn 실제_app_배치가_바뀌지_않으면_layout_파일을_다시_쓰지_않는다() {
    let Opened {
        fixture: mut running,
        context,
        project,
        root,
    } = open_project("unchanged", FLUSH_INTERVAL);
    let application = running.application.as_mut().unwrap();
    open_file(application, &context, &project, &root.join(MAIN_FILE));
    let settled = quiesce(application, &context, &project);
    assert_eq!(pane_files(&settled.root), [paths(&root, &[MAIN_FILE])]);
    let file = application.services.state.paths.layout_file(&project);
    let written = std::fs::metadata(&file).unwrap();

    frame_for(application, &context, SEVERAL_INTERVALS);

    let current = std::fs::metadata(&file).unwrap();
    assert_eq!(
        application.services.state.layouts.read()[&project].revision,
        settled.revision
    );
    assert_eq!(
        (current.ino(), current.mtime(), current.mtime_nsec()),
        (written.ino(), written.mtime(), written.mtime_nsec())
    );
}

#[test]
fn 실제_app_저장에_실패한_배치는_새_변경이_없어도_다음_주기에_저장된다() {
    let Opened {
        fixture: mut running,
        context,
        project,
        root,
    } = open_project("retry", FLUSH_INTERVAL);
    let application = running.application.as_mut().unwrap();
    let file = application.services.state.paths.layout_file(&project);
    hold_changes(application, &context, "block layout file", |_| {
        if file.exists() {
            std::fs::remove_file(&file).unwrap();
        }
        std::fs::create_dir_all(&file).unwrap();
    });
    open_file(application, &context, &project, &root.join(MAIN_FILE));
    frame_for(application, &context, SEVERAL_INTERVALS);
    let (dirty, failed) = hold_changes(application, &context, "failed save", |application| {
        (
            is_dirty(application, &project),
            application.services.state.layouts.read()[&project].clone(),
        )
    });
    assert!(dirty);
    assert!(file.is_dir());
    assert_eq!(pane_files(&failed.root), [paths(&root, &[MAIN_FILE])]);

    std::fs::remove_dir(&file).unwrap();
    frame_until(application, &context, true, "retry saved", |application| {
        saved(application, &project) == failed
    });
    assert_eq!(
        application.services.state.layouts.read()[&project].revision,
        failed.revision
    );
}

#[test]
fn 실제_app_종료_저장은_진행중인_주기_저장을_기다려_더_새로운_배치를_디스크에_남긴다() {
    let Opened {
        fixture: mut running,
        context,
        project,
        root,
    } = open_project("overlap", FLUSH_INTERVAL);
    let application = running.application.as_mut().unwrap();
    open_file(application, &context, &project, &root.join(MAIN_FILE));
    quiesce(application, &context, &project);
    let services = application.services.clone();
    let flush = {
        let mut layouts = services.state.layouts.write();
        services.state.dirty_layouts.write().insert(project.clone());
        let deadline = Instant::now() + DEADLINE;
        while !services.state.dirty_layouts.read().is_empty() {
            assert!(Instant::now() < deadline, "the periodic flush starts");
            std::thread::sleep(POLL);
        }
        let exiting = services.clone();
        let flush = application
            .runtime
            .spawn(async move { flush_layouts(&exiting).await });
        std::thread::sleep(SEVERAL_INTERVALS);
        assert!(!flush.is_finished());
        let layout = layouts.get_mut(&project).unwrap();
        let pane = layout.focused_pane.clone();
        taide_layout::service::open_tab(
            layout,
            &pane,
            Tab {
                id: TabId::new(),
                kind: TabKind::File {
                    path: root.join(LATER_FILE).to_str().unwrap().into(),
                },
                title: LATER_FILE.into(),
                pinned: false,
                preview: false,
                dirty: false,
                view_state: None,
            },
            false,
        )
        .unwrap();
        services.state.dirty_layouts.write().insert(project.clone());
        flush
    };
    let deadline = Instant::now() + DEADLINE;
    while !flush.is_finished() {
        assert!(
            Instant::now() < deadline,
            "phase=exit flush: the exit flush never finishes"
        );
        frame(application, &context, true);
        std::thread::sleep(POLL);
    }
    application.runtime.block_on(flush).unwrap().unwrap();
    let expected = [paths(&root, &[MAIN_FILE, LATER_FILE])];
    assert_eq!(
        pane_files(&saved(application, &project).root),
        expected,
        "the exit flush returns with the newest layout on disk"
    );

    let mut application = running.application.take().unwrap();
    eframe::App::on_exit(&mut application);
    assert_eq!(services.tasks.tracked_count(), 0);
    assert_eq!(pane_files(&saved(&application, &project).root), expected);
}

#[test]
fn 실제_app_프로젝트를_닫으면_마지막_배치가_저장되고_기록을_지운_뒤_주기_저장이_폴더를_되살리지_않는다()
 {
    let Opened {
        fixture: mut running,
        context,
        project,
        root,
    } = open_project("closed", FLUSH_INTERVAL);
    let application = running.application.as_mut().unwrap();
    open_file(application, &context, &project, &root.join(MAIN_FILE));
    assert!(application.submit(HostCommand::Shell(Command::CloseProject(project.clone()))));
    frame_until(
        application,
        &context,
        true,
        "project closed",
        |application| {
            !application
                .services
                .state
                .layouts
                .read()
                .contains_key(&project)
        },
    );
    assert_eq!(
        pane_files(&saved(application, &project).root),
        [paths(&root, &[MAIN_FILE])]
    );

    application
        .services
        .state
        .dirty_layouts
        .write()
        .insert(project.clone());
    let directory = application.services.state.paths.project_dir(&project);
    assert!(application.submit(HostCommand::Shell(Command::ClearRecentProjects)));
    frame_until(application, &context, true, "record removed", |_| {
        !directory.exists()
    });
    frame_for(application, &context, SEVERAL_INTERVALS);
    assert!(!directory.exists());
    assert!(!hold_changes(
        application,
        &context,
        "closed project",
        |application| is_dirty(application, &project)
    ));
}

#[tokio::test]
async fn 종료_저장은_한_프로젝트가_실패하거나_이미_닫혔어도_나머지를_저장하고_실패만_다시_저장한다()
{
    let fixture = fixture("partial");
    let services: Arc<AppServices> = crate::bootstrap::services(
        AppState::new(AppPaths::new(fixture.directory.join("data"))),
        TaskSupervisor::new(tokio::runtime::Handle::current()),
        Arc::new(Silent),
    );
    let state = &services.state;
    let healthy: Vec<_> = (0..HEALTHY_PROJECTS).map(|_| ProjectId::new()).collect();
    let blocked = ProjectId::new();
    let closed = ProjectId::new();
    for project in healthy.iter().chain([&blocked]) {
        state
            .layouts
            .write()
            .insert(project.clone(), taide_layout::service::default_layout());
    }
    state
        .dirty_layouts
        .write()
        .extend(healthy.iter().chain([&blocked, &closed]).cloned());
    std::fs::create_dir_all(state.paths.layout_file(&blocked)).unwrap();

    assert!(flush_layouts(&services).await.is_err());
    for project in &healthy {
        assert!(state.paths.layout_file(project).is_file());
    }
    assert_eq!(
        state
            .dirty_layouts
            .read()
            .iter()
            .cloned()
            .collect::<Vec<_>>(),
        vec![blocked.clone()]
    );
    assert!(!state.paths.project_dir(&closed).exists());

    std::fs::remove_dir(state.paths.layout_file(&blocked)).unwrap();
    flush_layouts(&services).await.unwrap();
    assert!(state.paths.layout_file(&blocked).is_file());
    assert!(state.dirty_layouts.read().is_empty());
    services.tasks.shutdown().await;
}
