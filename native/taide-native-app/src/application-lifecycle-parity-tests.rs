use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use eframe::egui;
use taide_model::app_event::AppEvent;
use taide_model::error::AppError;
use taide_model::ids::{ProjectId, TabId};
use taide_model::paths::AppPaths;
use taide_model::project::Project;
use taide_runtime::{AppServices, AppState, EventSink, TaskSupervisor};

use super::layout_autosave_tests::{
    MAIN_FILE, Opened, hold_changes, open_file, open_project, pane_files, paths, saved,
};
use super::notifications_tests::{frame, frame_until};
use crate::application::{Draft, DraftTarget, NativeApplication, finish_direct_exit, shutdown};

const DRAFT_CONTENT: &str = "unsaved content";
const OUTSIDE_FILE: &str = "outside.txt";
const HOST_PANIC: &str = "synthetic host worker panic";
const HOST_FAILURE_PREFIX: &str = "native host completion failed";
const EXIT_ONLY_FLUSH_INTERVAL: Duration = Duration::from_secs(3_600);
const DEADLINE: Duration = Duration::from_secs(10);
const SCREEN: [f32; 2] = [1000.0, 700.0];
const TYPED: &str = "unsaved ";
const BLOCKED_MIRRORS: &str = "a file where the mirror folder belongs";
const SEARCH_OWNER: &str = "main";
const SEARCH_SESSIONS: [&str; 2] = ["panel", "search-editor:synthetic"];

struct Silent;

impl EventSink for Silent {
    fn publish(&self, _: AppEvent) {}
}

struct Fixture {
    directory: PathBuf,
    project: ProjectId,
    services: Arc<AppServices>,
}

impl Fixture {
    fn new(name: &str) -> Self {
        let project = ProjectId::new();
        let directory =
            std::env::temp_dir().join(format!("taide-native-lifecycle-parity-{name}-{project}"));
        let root = directory.join("root");
        std::fs::create_dir_all(&root).unwrap();
        let services = crate::bootstrap::services(
            AppState::new(AppPaths::new(directory.join("data"))),
            TaskSupervisor::new(tokio::runtime::Handle::current()),
            Arc::new(Silent),
        );
        services.state.projects.write().insert(
            project.clone(),
            Project {
                id: project.clone(),
                root: root.to_str().unwrap().to_owned(),
                name: "synthetic".into(),
                capabilities: Vec::new(),
                root_missing: false,
                last_opened_at: 0.0,
                display: Default::default(),
            },
        );
        services
            .state
            .layouts
            .write()
            .insert(project.clone(), taide_layout::service::default_layout());
        services.state.dirty_layouts.write().insert(project.clone());
        Self {
            directory,
            project,
            services,
        }
    }

    fn untitled(&self, tab: &TabId) -> Draft {
        Draft {
            project: self.project.clone(),
            target: DraftTarget::Untitled(tab.clone()),
            content: DRAFT_CONTENT.into(),
        }
    }

    fn outside_file(&self) -> String {
        self.directory
            .join(OUTSIDE_FILE)
            .to_str()
            .unwrap()
            .to_owned()
    }

    fn assert_preserved(&self, tab: &TabId) {
        let state = &self.services.state;
        let mirrors =
            taide_file::service::list_untitled_mirrors(&state.paths, &self.project).unwrap();
        assert_eq!(
            mirrors.len(),
            1,
            "a failed step must not drop the other drafts"
        );
        assert_eq!(&mirrors[0].tab_id, tab);
        assert_eq!(mirrors[0].content, DRAFT_CONTENT);
        assert!(
            state.paths.layout_file(&self.project).is_file(),
            "a failed step must not skip the exit layout flush"
        );
        assert!(state.dirty_layouts.read().is_empty());
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}

#[tokio::test]
async fn 종료_저장은_한_초안의_mirror가_실패해도_나머지_초안과_배치를_저장하고_그_오류를_보고한다()
{
    let fixture = Fixture::new("draft-failure");
    let services = &fixture.services;
    let saved = TabId::new();
    let outside = fixture.outside_file();
    let root =
        taide_infra::root_guard::project_root(&services.state.projects.read(), &fixture.project)
            .unwrap();
    let expected = taide_infra::root_guard::ensure_within_root(&root, Path::new(&outside))
        .unwrap_err()
        .kind();
    let failing = Draft {
        project: fixture.project.clone(),
        target: DraftTarget::File(outside),
        content: DRAFT_CONTENT.into(),
    };

    let result = shutdown(
        services.clone(),
        None,
        None,
        None,
        vec![failing, fixture.untitled(&saved)],
        Ok(Arc::from(Vec::new())),
    )
    .await;

    assert_eq!(
        result.as_ref().map_err(AppError::kind).unwrap_err(),
        expected
    );
    assert!(
        !services.state.is_shutting_down(),
        "a failed close keeps the services so the window can stay open"
    );
    fixture.assert_preserved(&saved);
    assert!(finish_direct_exit(services, result).await.is_err());
    assert!(services.state.is_shutting_down());
    assert_eq!(services.tasks.tracked_count(), 0);
}

#[tokio::test]
async fn 종료_저장은_host_worker가_실패해도_초안과_배치를_저장하고_그_오류를_보고한다() {
    let fixture = Fixture::new("host-failure");
    let services = &fixture.services;
    let saved = TabId::new();
    let host = tokio::spawn(async { panic!("{HOST_PANIC}") });

    let result = shutdown(
        services.clone(),
        Some(host),
        None,
        None,
        vec![fixture.untitled(&saved)],
        Ok(Arc::from(Vec::new())),
    )
    .await;

    assert!(
        matches!(&result, Err(AppError::Internal(message)) if message.starts_with(HOST_FAILURE_PREFIX))
    );
    fixture.assert_preserved(&saved);
    assert!(finish_direct_exit(services, result).await.is_err());
    assert!(services.state.is_shutting_down());
    assert_eq!(services.tasks.tracked_count(), 0);
}

#[tokio::test]
async fn 종료_정리는_진행중인_검색_세션을_모두_취소한다() {
    let fixture = Fixture::new("search-cancel");
    let services = &fixture.services;
    let sessions = SEARCH_SESSIONS.map(|session| services.search.begin(SEARCH_OWNER, session));

    shutdown(
        services.clone(),
        None,
        None,
        None,
        Vec::new(),
        Ok(Arc::from(Vec::new())),
    )
    .await
    .unwrap();

    assert!(
        sessions
            .iter()
            .all(|cancelled| cancelled.load(Ordering::SeqCst))
    );
    assert!(services.state.is_shutting_down());
    assert_eq!(services.tasks.tracked_count(), 0);
}

pub(super) fn close_frame(application: &mut NativeApplication, context: &egui::Context) {
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(SCREEN[0], SCREEN[1]),
            )),
            focused: true,
            viewports: std::iter::once((
                egui::ViewportId::ROOT,
                egui::ViewportInfo {
                    events: vec![egui::ViewportEvent::Close],
                    ..Default::default()
                },
            ))
            .collect(),
            ..Default::default()
        },
        |ui| {
            eframe::App::logic(application, ui.ctx(), &mut eframe::Frame::_new_kittest());
            eframe::App::ui(application, ui, &mut eframe::Frame::_new_kittest());
        },
    );
    output.textures_delta.clear();
}

fn request_close(application: &mut NativeApplication, context: &egui::Context) {
    let deadline = Instant::now() + DEADLINE;
    loop {
        close_frame(application, context);
        if application.closing.is_some() {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "phase=close request: the window close never started the exit flush"
        );
        frame(application, context, true);
    }
}

fn main_document(
    application: &NativeApplication,
    root: &Path,
) -> taide_native_editor::document::DocumentId {
    application.files[root.join(MAIN_FILE).to_str().unwrap()].id
}

fn open_dirty_with_blocked_mirrors(name: &str) -> (Opened, Vec<Vec<String>>) {
    let mut opened = open_project(name, EXIT_ONLY_FLUSH_INTERVAL);
    let (context, project, root) = (
        opened.context.clone(),
        opened.project.clone(),
        opened.root.clone(),
    );
    let application = opened.fixture.application.as_mut().unwrap();
    open_file(application, &context, &project, &root.join(MAIN_FILE));
    let buffers = application.services.state.paths.buffers_dir(&project);
    hold_changes(application, &context, "block mirrors", |_| {
        if buffers.is_dir() {
            std::fs::remove_dir_all(&buffers).unwrap();
        }
        std::fs::write(&buffers, BLOCKED_MIRRORS).unwrap();
    });
    let document = main_document(application, &root);
    let view = application
        .store
        .views()
        .for_document(document)
        .next()
        .unwrap()
        .id;
    assert!(taide_native_editor::editing::type_text(&mut application.store, view, TYPED).unwrap());
    assert!(
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .dirty
    );
    let expected = vec![paths(&root, &[MAIN_FILE])];
    assert_ne!(
        pane_files(&saved(application, &project).root),
        expected,
        "only the exit flush may write the opened tab"
    );
    (opened, expected)
}

#[test]
fn 실제_app_직접_종료는_초안_mirror가_실패해도_배치를_저장하고_서비스를_정리한다() {
    let (mut opened, expected) = open_dirty_with_blocked_mirrors("direct-exit");
    let mut application = opened.fixture.application.take().unwrap();
    let services = application.services.clone();

    eframe::App::on_exit(&mut application);

    assert!(services.state.paths.buffers_dir(&opened.project).is_file());
    assert_eq!(
        pane_files(&saved(&application, &opened.project).root),
        expected,
        "a failed draft mirror must not skip the exit layout flush"
    );
    assert!(services.state.is_shutting_down());
    assert_eq!(services.tasks.tracked_count(), 0);
}

#[test]
fn 실제_app_창_닫기는_초안_mirror가_실패해도_배치를_저장하고_창과_미저장_본문을_유지한다() {
    let (mut opened, expected) = open_dirty_with_blocked_mirrors("window-close");
    let (context, project, root) = (
        opened.context.clone(),
        opened.project.clone(),
        opened.root.clone(),
    );
    let application = opened.fixture.application.as_mut().unwrap();

    request_close(application, &context);
    frame_until(
        application,
        &context,
        true,
        "failed close returns",
        |application| application.closing.is_none(),
    );

    assert!(!application.is_exit_ready);
    assert!(!application.services.state.is_shutting_down());
    assert!(
        application
            .toasts
            .inspection()
            .iter()
            .any(|toast| toast.kind == taide_native_ui::toast::Kind::Error),
        "a close the app refuses must say so"
    );
    assert_eq!(
        pane_files(&saved(application, &project).root),
        expected,
        "a failed draft mirror must not skip the close layout flush"
    );
    let document = main_document(application, &root);
    assert!(
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .dirty
    );

    let mut application = opened.fixture.application.take().unwrap();
    let services = application.services.clone();
    eframe::App::on_exit(&mut application);
    assert!(services.state.is_shutting_down());
    assert_eq!(services.tasks.tracked_count(), 0);
}
