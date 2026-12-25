use std::future::Future;
use std::path::PathBuf;
use std::task::{Context, Poll, Waker};

use taide_model::file::REFUSED_FILE_BYTES;
use taide_model::ids::ProjectId;
use taide_model::paths::AppPaths;
use taide_model::project::Project;
use taide_native_editor::store::{EditorLimits, EditorStore};
use taide_native_ui::document_admission::prepare_opened_document;
use taide_runtime::native_file_actions::open_document_file;
use taide_runtime::{AppState, TaskSupervisor};

const DOCUMENT_COUNT: usize = 4;
const VIEW_COUNT: usize = 8;
const HISTORY_COUNT: usize = 2;

struct Fixture {
    dir: PathBuf,
    file: PathBuf,
    state: AppState,
    project: ProjectId,
}

impl Fixture {
    fn new() -> Self {
        let dir =
            std::env::temp_dir().join(format!("taide-document-admission-{}", ProjectId::new()));
        let root = dir.join("project");
        std::fs::create_dir_all(&root).unwrap();
        let file = root.join("main.rs");
        std::fs::write(&file, "한글\r\n日本語").unwrap();
        let state = AppState::new(AppPaths::new(dir.join("data")));
        let project = ProjectId::new();
        state.projects.write().insert(
            project.clone(),
            Project {
                id: project.clone(),
                root: root.to_str().unwrap().into(),
                name: "admission fixture".into(),
                capabilities: Vec::new(),
                root_missing: false,
                last_opened_at: 0.0,
                display: Default::default(),
            },
        );
        Self {
            dir,
            file,
            state,
            project,
        }
    }

    async fn opened(
        &self,
        tasks: &TaskSupervisor,
    ) -> taide_runtime::native_file_actions::NativeOpenedFile {
        open_document_file(
            &self.state,
            tasks,
            self.file.to_str().unwrap().into(),
            Vec::new,
        )
        .await
        .unwrap()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.dir).unwrap();
    }
}

fn store() -> EditorStore {
    EditorStore::new(EditorLimits {
        max_documents: DOCUMENT_COUNT,
        max_views: VIEW_COUNT,
        max_undo_groups: HISTORY_COUNT,
        max_document_bytes: REFUSED_FILE_BYTES as usize,
    })
    .unwrap()
}

#[tokio::test]
async fn 실제_파일_admission은_commit까지_root와_작업_소유를_유지하고_drop에서_회수한다() {
    let fixture = Fixture::new();
    let tasks = TaskSupervisor::new(tokio::runtime::Handle::current());
    let prepared = prepare_opened_document(&fixture.state, &tasks, fixture.opened(&tasks).await)
        .await
        .unwrap();
    let mut waiting = Box::pin(fixture.state.begin_mutation());
    let mut context = Context::from_waker(Waker::noop());
    assert!(matches!(waiting.as_mut().poll(&mut context), Poll::Pending));
    assert!(tasks.tracked_count() > 0);
    let mut store = store();
    let document = prepared.commit(&mut store).unwrap();
    assert_eq!(
        store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string(),
        "한글\r\n日本語"
    );
    assert!(matches!(
        waiting.as_mut().poll(&mut context),
        Poll::Ready(_)
    ));
    drop(waiting);
    let prepared = prepare_opened_document(&fixture.state, &tasks, fixture.opened(&tasks).await)
        .await
        .unwrap();
    assert_eq!(prepared.commit(&mut store).unwrap(), document);
    let prepared = prepare_opened_document(&fixture.state, &tasks, fixture.opened(&tasks).await)
        .await
        .unwrap();
    drop(prepared);
    assert_eq!(tasks.tracked_count(), 0);
    assert_eq!(store.documents().len(), 1);
}

#[tokio::test]
async fn 실제_파일_admission은_닫힌_root_외부_변경과_shutdown을_거절한다() {
    let fixture = Fixture::new();
    let tasks = TaskSupervisor::new(tokio::runtime::Handle::current());
    let opened = fixture.opened(&tasks).await;
    let removed = fixture
        .state
        .projects
        .write()
        .remove(&fixture.project)
        .unwrap();
    assert!(
        prepare_opened_document(&fixture.state, &tasks, opened)
            .await
            .is_err()
    );
    fixture
        .state
        .projects
        .write()
        .insert(fixture.project.clone(), removed);
    let opened = fixture.opened(&tasks).await;
    std::fs::write(&fixture.file, "changed synthetic file length").unwrap();
    assert!(
        prepare_opened_document(&fixture.state, &tasks, opened)
            .await
            .is_err()
    );
    let prepared = prepare_opened_document(&fixture.state, &tasks, fixture.opened(&tasks).await)
        .await
        .unwrap();
    fixture.state.begin_shutdown();
    let mut store = store();
    assert!(prepared.commit(&mut store).is_err());
    assert!(store.documents().is_empty());
    assert_eq!(tasks.tracked_count(), 0);
}

#[tokio::test]
async fn 거절_파일의_typed_commit은_모델_없이_소유를_회수하고_shutdown을_거절한다() {
    for mode in ["binary", "large", "shutdown"] {
        let fixture = Fixture::new();
        if mode == "large" {
            std::fs::File::create(&fixture.file)
                .unwrap()
                .set_len(REFUSED_FILE_BYTES)
                .unwrap();
        } else {
            std::fs::write(&fixture.file, b"synthetic\0binary").unwrap();
        }
        let tasks = TaskSupervisor::new(tokio::runtime::Handle::current());
        let prepared =
            prepare_opened_document(&fixture.state, &tasks, fixture.opened(&tasks).await)
                .await
                .unwrap();
        let mut waiting = std::pin::pin!(fixture.state.begin_mutation());
        let mut context = Context::from_waker(Waker::noop());
        assert!(matches!(waiting.as_mut().poll(&mut context), Poll::Pending));
        assert!(tasks.tracked_count() > 0);
        if mode == "shutdown" {
            fixture.state.begin_shutdown();
        }
        let mut store = store();
        let result = prepared.commit_file(&mut store);
        if mode == "shutdown" {
            assert!(result.is_err());
        } else {
            assert!(matches!(
                result,
                Ok(taide_native_ui::document_admission::CommittedFile::Refused)
            ));
        }
        assert!(store.documents().is_empty());
        assert!(matches!(
            waiting.as_mut().poll(&mut context),
            Poll::Ready(_)
        ));
        assert_eq!(tasks.tracked_count(), 0);
        if mode == "large" {
            assert_eq!(
                std::fs::metadata(&fixture.file).unwrap().len(),
                REFUSED_FILE_BYTES
            );
        } else {
            assert_eq!(std::fs::read(&fixture.file).unwrap(), b"synthetic\0binary");
        }
    }
}

#[tokio::test]
async fn u32_표시_범위를_넘은_거절_파일도_정상적으로_admission을_회수한다() {
    let fixture = Fixture::new();
    let bytes = u64::from(u32::MAX) + 1;
    std::fs::File::create(&fixture.file)
        .unwrap()
        .set_len(bytes)
        .unwrap();
    let tasks = TaskSupervisor::new(tokio::runtime::Handle::current());
    let opened = fixture.opened(&tasks).await;
    assert_eq!(opened.file.byte_size, u32::MAX);
    assert_eq!(opened.file.tier, taide_model::file::FileSizeTier::Refused);
    let prepared = prepare_opened_document(&fixture.state, &tasks, opened).await;
    assert!(
        prepared.is_ok(),
        "saturated refused metadata must remain admissible"
    );
    let mut store = store();
    assert!(matches!(
        prepared.unwrap().commit_file(&mut store),
        Ok(taide_native_ui::document_admission::CommittedFile::Refused)
    ));
    assert!(store.documents().is_empty());
    assert_eq!(tasks.tracked_count(), 0);
    assert_eq!(std::fs::metadata(&fixture.file).unwrap().len(), bytes);
}

#[tokio::test]
async fn 디스크에서_먼저_읽은_문서에도_초안을_복원하고_고친_문서에는_초안을_디스크에만_남긴다() {
    let mut fixture = Fixture::new();
    fixture.file = fixture.file.canonicalize().unwrap();
    let tasks = TaskSupervisor::new(tokio::runtime::Handle::current());
    let mut store = store();
    let document = prepare_opened_document(&fixture.state, &tasks, fixture.opened(&tasks).await)
        .await
        .unwrap()
        .commit(&mut store)
        .unwrap();
    taide_file::service::mirror_dirty(
        &fixture.state.paths,
        &fixture.project,
        &fixture.file,
        fixture.file.to_str().unwrap(),
        "초안",
    )
    .unwrap();
    let untouched = prepare_opened_document(&fixture.state, &tasks, fixture.opened(&tasks).await)
        .await
        .unwrap()
        .commit_with_notice(&mut store)
        .unwrap();
    assert_eq!(untouched.document, document);
    assert_eq!(untouched.restored_conflict, None);
    assert!(!store.documents().snapshot(document).unwrap().dirty);
    let restored = prepare_opened_document(&fixture.state, &tasks, fixture.opened(&tasks).await)
        .await
        .unwrap()
        .restoring_open_document()
        .commit_with_notice(&mut store)
        .unwrap();
    assert_eq!(restored.document, document);
    assert_eq!(restored.restored_conflict, Some(false));
    assert_eq!(restored.home.as_ref(), Some(&fixture.project));
    assert!(!restored.is_draft_held);
    let current = store.documents().snapshot(document).unwrap();
    assert_eq!(current.rope.to_string(), "초안");
    assert!(current.dirty);

    taide_file::service::mirror_dirty(
        &fixture.state.paths,
        &fixture.project,
        &fixture.file,
        fixture.file.to_str().unwrap(),
        "다른 초안",
    )
    .unwrap();
    let held = prepare_opened_document(&fixture.state, &tasks, fixture.opened(&tasks).await)
        .await
        .unwrap()
        .restoring_open_document()
        .commit_with_notice(&mut store)
        .unwrap();
    assert_eq!(held.restored_conflict, None);
    assert!(held.is_draft_held);
    let kept = store.documents().snapshot(document).unwrap();
    assert_eq!(kept.rope.to_string(), "초안");
}
