use crate::application::FailureLog;
use crate::application::NativeApplication;
use crate::application::auxiliary_window_tests::{file_tab, step_until};
use crate::application::domains::explorer_search::Reply;
use crate::application::domains::{commands, editor};
use crate::application::project_rail_tests::{
    Fixture, insert_project, isolated_state, launch, project_ref, step,
};
use crate::explorer::RenameRequest;
use crate::host::{HOST_COMMAND_CAPACITY, HostBridge, HostCommand};
use eframe::egui;
use std::collections::HashSet;
use std::sync::Arc;
use std::time::{Duration, Instant};
use taide_model::app_event::AppEvent;
use taide_model::error::{AppError, AppErrorKind, AppResult};
use taide_model::ids::{PaneId, ProjectId, ShellSlotId};
use taide_model::layout::{PaneNode, TabKind};
use taide_model::project::ShellSlotTree;
use taide_native_ui::command_registry::PaletteEntry;
use taide_native_ui::toast::Kind;
use taide_runtime::{AppState, EventSink, TaskSupervisor};

const PROJECT_NAME: &str = "alpha";
const STALLED_HOST_DATA: &str = "stalled-host";
const DEADLINE: Duration = Duration::from_secs(10);
const FIRST_FAILURE: &str = "native first step failed: Internal";
const SECOND_FAILURE: &str = "native second step failed: Internal";
const SYNTHETIC_ERROR: &str = "synthetic failure";
const NEXT_TREE_PAGE: u32 = 1;
const TERMINAL_FONT_FAILURE: &str = "native terminal font load failed:";
const SYNTHETIC_FONT_FAMILY: &str = "Synthetic Failure Mono";
const SETTLE_FRAMES: usize = 4;
const MOVED_FILE: &str = "a.txt";
const MOVE_SOURCE_DIRECTORY: &str = "src";
const MOVE_DESTINATION_DIRECTORY: &str = "dest";
const MOVE_REQUEST_TOKEN: u64 = 1;
const RENAME_FOLLOW_UP_FAILURE: &str = "native rename follow-up failed:";
const EXPLORER_VIEW_FAILURE: &str = "native explorer view failed";

fn launched(name: &str) -> (Fixture, egui::Context) {
    let mut fixture = Fixture {
        directory: std::env::temp_dir().join(format!("taide-native-{name}-{}", ProjectId::new())),
        application: None,
    };
    let data = fixture.directory.join("data");
    std::fs::create_dir_all(&data).unwrap();
    let context = launch(&mut fixture, isolated_state(data));
    (fixture, context)
}

fn logged_with(application: &NativeApplication, prefix: &str) -> usize {
    application
        .failure_log
        .logged
        .iter()
        .filter(|message| message.starts_with(prefix))
        .count()
}

fn synthetic() -> AppError {
    AppError::Internal(SYNTHETIC_ERROR.into())
}

fn error_toasts(application: &NativeApplication) -> usize {
    application
        .toasts
        .inspection()
        .into_iter()
        .filter(|toast| toast.kind == Kind::Error)
        .count()
}

fn focus_project(state: &AppState, project: &ProjectId, root: &std::path::Path) {
    let slot = ShellSlotId::new();
    let mut session = state.session.write();
    session.projects = vec![project_ref(project, root, PROJECT_NAME)];
    session.active_project = Some(project.clone());
    session.shell_slots = Some(ShellSlotTree::Leaf {
        slot_id: slot.clone(),
        project_id: project.clone(),
    });
    session.focused_shell_slot = Some(slot);
}

struct NoEvents;

impl EventSink for NoEvents {
    fn publish(&self, _: AppEvent) {}
}

fn stalled_bridge(directory: &std::path::Path, runtime: &tokio::runtime::Runtime) -> HostBridge {
    let _entered = runtime.enter();
    let data = directory.join(STALLED_HOST_DATA);
    std::fs::create_dir_all(&data).unwrap();
    let services = crate::bootstrap::services(
        isolated_state(data),
        TaskSupervisor::new(runtime.handle().clone()),
        Arc::new(NoEvents),
    );
    HostBridge::connect_with_clipboard_ports(
        services,
        Arc::new(|| {}),
        Arc::new(|_: &str| Ok(())),
        Arc::new(|| Ok(String::new())),
        None,
    )
    .unwrap()
}

fn list_files(project: ProjectId) -> HostCommand {
    HostCommand::Commands(commands::Command::ListProjectFiles(project))
}

#[test]
fn 원본_표면이_없는_native_실패는_같은_문구를_한_번만_기록한다() {
    let mut log = FailureLog::default();
    log.warn(FIRST_FAILURE.into());
    log.warn(FIRST_FAILURE.into());
    assert_eq!(log.logged, HashSet::from([FIRST_FAILURE.to_owned()]));
    log.warn(SECOND_FAILURE.into());
    log.warn(FIRST_FAILURE.into());
    assert_eq!(
        log.logged,
        HashSet::from([FIRST_FAILURE.to_owned(), SECOND_FAILURE.to_owned()])
    );
}

#[test]
fn 실제_app_종료_주체가_결과없이_멈추면_기록하고_오류를_알린_뒤_종료를_다시_받는다() {
    let (mut fixture, context) = launched("failure-log-exit");
    let application = fixture.application.as_mut().unwrap();
    step(application, &context, Vec::new());
    let toasts = application.toasts.inspection().len();
    let (sender, receiver) = tokio::sync::oneshot::channel::<AppResult<()>>();
    drop(sender);
    application.closing = Some(receiver);
    step(application, &context, Vec::new());
    assert!(application.closing.is_none());
    assert!(!application.is_exit_ready);
    assert!(
        application
            .failure_log
            .logged
            .contains("native exit owner stopped before completion")
    );
    assert_eq!(application.toasts.inspection().len(), toasts + 1);
}

#[test]
fn 실제_app_탐색기_다음_페이지_실패는_루트_사용불가_인라인이고_펼치기_실패는_기록만_남긴다() {
    let (mut fixture, context) = launched("failure-log-explorer");
    let application = fixture.application.as_mut().unwrap();
    step(application, &context, Vec::new());
    let toasts = application.toasts.inspection().len();
    let project = ProjectId::new();
    insert_project(
        &application.services.state,
        &project,
        &fixture.directory,
        PROJECT_NAME,
        false,
    );
    application.apply_explorer_search_reply(
        &context,
        Reply::Tree {
            project: project.clone(),
            offset: NEXT_TREE_PAGE,
            result: Err(synthetic()),
        },
    );
    assert!(
        application
            .explorer_search_state
            .tree_failures
            .contains(&project)
    );
    application.apply_explorer_search_reply(
        &context,
        Reply::TreeToggled {
            project: project.clone(),
            path: SYNTHETIC_ERROR.into(),
            result: Err(synthetic()),
        },
    );
    application.apply_explorer_search_reply(
        &context,
        Reply::TreeToggled {
            project,
            path: SYNTHETIC_ERROR.into(),
            result: Err(synthetic()),
        },
    );
    assert_eq!(
        application.failure_log.logged,
        HashSet::from([format!(
            "native explorer toggle failed: {:?}",
            AppErrorKind::Internal
        )])
    );
    step(application, &context, Vec::new());
    assert_eq!(application.toasts.inspection().len(), toasts);
}

#[test]
fn 실제_app_터미널_글꼴_적재_실패는_상태줄_없이_한_번만_기록한다() {
    let (mut fixture, context) = launched("failure-log-terminal-font");
    let application = fixture.application.as_mut().unwrap();
    step(application, &context, Vec::new());
    application.services.tasks.stop_all();
    application
        .services
        .state
        .settings
        .write()
        .terminal_font_family = Some(SYNTHETIC_FONT_FAMILY.into());
    let deadline = Instant::now() + DEADLINE;
    while logged_with(application, TERMINAL_FONT_FAILURE) == 0 {
        step(application, &context, Vec::new());
        assert!(
            Instant::now() < deadline,
            "{:?}",
            application.failure_log.logged
        );
        crate::idle_step::idle(&context);
    }
    (0..SETTLE_FRAMES).for_each(|_| {
        step(application, &context, Vec::new());
    });
    assert_eq!(logged_with(application, TERMINAL_FONT_FAILURE), 1);
}

#[test]
fn 실제_app_호스트_실패_응답은_오류_toast로_보이고_실패_기록을_남기지_않는다() {
    let (mut fixture, context) = launched("failure-log-host-reply");
    let application = fixture.application.as_mut().unwrap();
    (0..SETTLE_FRAMES).for_each(|_| {
        step(application, &context, Vec::new());
    });
    let errors = error_toasts(application);
    let logged = application.failure_log.logged.clone();
    assert!(
        application.submit(HostCommand::Editor(editor::Command::NewUntitled {
            project: ProjectId::new(),
            pane: PaneId::new(),
        }))
    );
    let deadline = Instant::now() + DEADLINE;
    while error_toasts(application) == errors {
        step(application, &context, Vec::new());
        assert!(Instant::now() < deadline);
        crate::idle_step::idle(&context);
    }
    assert_eq!(error_toasts(application), errors + 1);
    assert_eq!(application.failure_log.logged, logged);
}

#[test]
fn 실제_app_호스트_큐가_가득_차면_팔레트_파일_조회_실패는_화면_문구없이_기록만_남긴다() {
    let mut fixture = Fixture {
        directory: std::env::temp_dir().join(format!(
            "taide-native-failure-log-palette-{}",
            ProjectId::new()
        )),
        application: None,
    };
    let data = fixture.directory.join("data");
    let root = fixture.directory.join(PROJECT_NAME);
    std::fs::create_dir_all(&data).unwrap();
    std::fs::create_dir_all(&root).unwrap();
    let project = ProjectId::new();
    let state = isolated_state(data);
    insert_project(&state, &project, &root, PROJECT_NAME, false);
    focus_project(&state, &project, &root);
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    (0..SETTLE_FRAMES).for_each(|_| {
        step(application, &context, Vec::new());
    });
    let stalled_runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let running = application
        .bridge
        .replace(stalled_bridge(&fixture.directory, &stalled_runtime));
    {
        let bridge = application.bridge.as_ref().unwrap();
        for _ in 0..HOST_COMMAND_CAPACITY {
            bridge.submit(list_files(ProjectId::new())).unwrap();
        }
        assert!(bridge.submit(list_files(ProjectId::new())).is_err());
    }
    let toasts = application.toasts.inspection().len();
    application
        .commands_state
        .palette
        .open(&context, PaletteEntry::Files);
    (0..SETTLE_FRAMES).for_each(|_| {
        step(application, &context, Vec::new());
    });
    let files = application
        .commands_state
        .palette_files
        .view(Some(&project), None);
    assert!(!files.is_pending && !files.is_refreshing);
    assert_eq!(
        application.toasts.inspection().len(),
        toasts,
        "{:?}",
        application
            .toasts
            .inspection()
            .into_iter()
            .map(|toast| toast.title)
            .collect::<Vec<_>>()
    );
    assert!(
        application.failure_log.logged.contains(&format!(
            "native palette file index failed: {:?}",
            AppErrorKind::Internal
        )),
        "{:?}",
        application.failure_log.logged
    );
    application.commands_state.palette.dismiss(&context);
    drop(std::mem::replace(&mut application.bridge, running));
    drop(stalled_runtime);
}

#[test]
fn 실제_app_탐색기_이동의_mirror_정리_실패는_toast없이_종류만_한_번_기록한다() {
    let mut fixture = Fixture {
        directory: std::env::temp_dir().join(format!(
            "taide-native-failure-log-explorer-move-{}",
            ProjectId::new()
        )),
        application: None,
    };
    let data = fixture.directory.join("data");
    let root = fixture.directory.join(PROJECT_NAME);
    let destination = root.join(MOVE_DESTINATION_DIRECTORY);
    let from = root.join(MOVE_SOURCE_DIRECTORY).join(MOVED_FILE);
    let to = destination.join(MOVED_FILE);
    std::fs::create_dir_all(&data).unwrap();
    std::fs::create_dir_all(from.parent().unwrap()).unwrap();
    std::fs::create_dir_all(&destination).unwrap();
    std::fs::write(&from, SYNTHETIC_ERROR).unwrap();
    let [from_path, to_path] = [&from, &to].map(|path| path.to_str().unwrap().to_owned());
    let project = ProjectId::new();
    let state = isolated_state(data);
    insert_project(&state, &project, &root, PROJECT_NAME, false);
    focus_project(&state, &project, &root);
    {
        let mut layouts = state.layouts.write();
        let layout = layouts.get_mut(&project).unwrap();
        let pane = PaneId::new();
        let tab = file_tab(&from);
        layout.root = PaneNode::Leaf {
            id: pane.clone(),
            tabs: vec![tab.clone()],
            active: Some(tab.id),
        };
        layout.focused_pane = pane;
    }
    taide_file::service::mirror_dirty(
        &state.paths,
        &project,
        &std::fs::canonicalize(&from).unwrap(),
        &from_path,
        SYNTHETIC_ERROR,
    )
    .unwrap();
    let mirror = std::fs::read_dir(state.paths.buffers_dir(&project))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| path.is_file())
        .unwrap();
    std::fs::remove_file(&mirror).unwrap();
    std::fs::create_dir(&mirror).unwrap();
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    (0..SETTLE_FRAMES).for_each(|_| {
        step(application, &context, Vec::new());
    });
    let errors = error_toasts(application);
    application.rename_entry(
        project.clone(),
        RenameRequest {
            token: MOVE_REQUEST_TOKEN,
            mount: None,
            from: from_path,
            to: to_path.clone(),
        },
    );
    let is_followed = |application: &NativeApplication| {
        application
            .services
            .state
            .layouts
            .read()
            .get(&project)
            .and_then(|layout| {
                taide_native_ui::snapshot::active_tab(&layout.root, &layout.focused_pane)
                    .map(|tab| matches!(&tab.kind, TabKind::File { path } if path == &to_path))
            })
            .unwrap_or(false)
    };
    step_until(
        application,
        &context,
        "explorer move followed",
        |application, _| is_followed(application),
    );
    (0..SETTLE_FRAMES).for_each(|_| {
        step(application, &context, Vec::new());
    });
    assert!(to.is_file() && !from.exists());
    assert_eq!(
        logged_with(application, RENAME_FOLLOW_UP_FAILURE),
        1,
        "{:?}",
        application.failure_log.logged
    );
    assert_eq!(error_toasts(application), errors);
}

#[test]
fn 실제_app_탐색기_영역_그리기_실패는_오류_종류만_한_번_기록한다() {
    let mut fixture = Fixture {
        directory: std::env::temp_dir().join(format!(
            "taide-native-failure-log-explorer-view-{}",
            ProjectId::new()
        )),
        application: None,
    };
    let data = fixture.directory.join("data");
    let root = fixture.directory.join(PROJECT_NAME);
    std::fs::create_dir_all(&data).unwrap();
    std::fs::create_dir_all(&root).unwrap();
    let project = ProjectId::new();
    let state = isolated_state(data);
    insert_project(&state, &project, &root, PROJECT_NAME, false);
    focus_project(&state, &project, &root);
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    let toasts = application.toasts.inspection().len();
    application.explorer_search_state.explorer_clipboards =
        crate::explorer_clipboard_owners::ClipboardOwners::exhausted(context.viewport_id());
    step_until(
        application,
        &context,
        "explorer view failure logged",
        |application, _| logged_with(application, EXPLORER_VIEW_FAILURE) > 0,
    );
    (0..SETTLE_FRAMES).for_each(|_| {
        step(application, &context, Vec::new());
    });
    assert_eq!(
        application
            .failure_log
            .logged
            .iter()
            .filter(|message| message.starts_with(EXPLORER_VIEW_FAILURE))
            .collect::<Vec<_>>(),
        [&format!(
            "{EXPLORER_VIEW_FAILURE}: {:?}",
            AppErrorKind::Internal
        )]
    );
    assert_eq!(application.toasts.inspection().len(), toasts);
}
