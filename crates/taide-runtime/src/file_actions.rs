use std::path::Path;

use taide_file::service::{self, clear_mirror, MirrorEntry, UntitledMirrorEntry};
use taide_infra::language::LanguageOverlay;
use taide_infra::perf::{self, SpanSlot};
use taide_infra::{persist, root_guard};
use taide_model::error::{AppError, AppResult};
use taide_model::file::{MirrorWriteReceipt, OpenedFile};
use taide_model::ids::{ProjectId, TabId};

use super::{AppState, TaskSupervisor};

#[derive(Clone)]
pub struct IdeSaveFile(pub fn(&AppState, &Path, &str) -> AppResult<()>);

/// Resolves a save against open projects or a CLI-opened path, writes it atomically while
/// preserving file mode, marks the self-write, and clears the owning project's hot-exit mirror.
pub fn save_file_within_open_projects(state: &AppState, path: &Path, content: &str) -> AppResult<()> {
    let projects = state.projects.read().clone();
    let (project_id, resolved) = root_guard::resolve_owning_project_or_cli_opened(&projects, &state.cli_opened_paths.read(), path)?;
    save_file_and_clear_mirrors(state, &resolved, content, project_id.as_slice())
}

/// [`save_file_within_open_projects`] that clears the hot-exit mirrors of `drafts` instead of the
/// owning project's, for a caller that knows which projects' drafts the saved text replaces.
pub fn save_file_replacing_drafts(state: &AppState, path: &Path, content: &str, drafts: &[ProjectId]) -> AppResult<()> {
    let projects = state.projects.read().clone();
    let (_, resolved) = root_guard::resolve_owning_project_or_cli_opened(&projects, &state.cli_opened_paths.read(), path)?;
    save_file_and_clear_mirrors(state, &resolved, content, drafts)
}

fn save_file_and_clear_mirrors(state: &AppState, resolved: &Path, content: &str, drafts: &[ProjectId]) -> AppResult<()> {
    persist::write_atomic_preserving_mode(resolved, content.as_bytes())?;
    state.self_writes.mark(resolved);
    drafts
        .iter()
        .try_for_each(|project_id| clear_mirror(&state.paths, project_id, resolved))
}

fn file_shutdown_error() -> AppError {
    AppError::Forbidden("file runtime is shutting down".to_string())
}

pub(crate) async fn run_guarded_file_worker<T: Send + 'static, W: FnOnce() -> AppResult<T> + Send + 'static>(
    state: &AppState,
    tasks: &TaskSupervisor,
    name: &'static str,
    prepare: impl FnOnce(&AppState) -> AppResult<W>,
) -> AppResult<T> {
    let operation = tasks.begin_operation(name).ok_or_else(file_shutdown_error)?;
    let guard = state.begin_owned_mutation().await;
    let work = prepare(state)?;
    tasks
        .run_blocking_result(name, move || {
            let _operation = operation;
            let _guard = guard;
            work()
        })
        .await
}

/// Validates access before loading language overlays and opens the file on a blocking worker.
pub async fn file_open(
    state: &AppState,
    tasks: &TaskSupervisor,
    path: String,
    load_language_overlays: impl FnOnce() -> Vec<LanguageOverlay>,
) -> AppResult<OpenedFile> {
    let _operation = tasks.begin_operation("file-open").ok_or_else(file_shutdown_error)?;
    let _span = perf::span(SpanSlot::FileOpen);
    let projects = state.projects.read().clone();
    let (_, resolved) = root_guard::resolve_owning_project_or_cli_opened(&projects, &state.cli_opened_paths.read(), Path::new(&path))?;
    let editor_config_enabled = state.settings.read().editor_config_enabled;
    let language_overlays = load_language_overlays();
    tasks
        .run_blocking_result("file-open", move || {
            service::open_file(&resolved, &language_overlays, editor_config_enabled)
        })
        .await
}

/// Holds the mutation guard across a blocking atomic save using the shared application state.
pub async fn file_save(state: &AppState, tasks: &TaskSupervisor, path: String, content: String) -> AppResult<()> {
    run_guarded_file_worker(state, tasks, "file-save", |state| {
        let shared_state = state.clone();
        Ok(move || save_file_within_open_projects(&shared_state, Path::new(&path), &content))
    })
    .await
}

/// [`file_save`] that clears the hot-exit mirror of `draft` instead of the owning project's.
pub async fn file_save_replacing_draft(
    state: &AppState,
    tasks: &TaskSupervisor,
    path: String,
    content: String,
    draft: ProjectId,
) -> AppResult<()> {
    run_guarded_file_worker(state, tasks, "file-save", |state| {
        let shared_state = state.clone();
        Ok(move || save_file_replacing_drafts(&shared_state, Path::new(&path), &content, &[draft]))
    })
    .await
}

/// Creates a project entry under the mutation guard and marks the successful self-write.
pub async fn file_create(state: &AppState, path: String, is_dir: bool) -> AppResult<()> {
    let _guard = state.begin_mutation().await;
    let projects = state.projects.read().clone();
    let (_, resolved) = root_guard::resolve_owning_project(&projects, Path::new(&path))?;
    service::create_entry(&resolved, is_dir)?;
    state.self_writes.mark(&resolved);
    Ok(())
}

/// Validates both entry paths, renames under the mutation guard, and marks both self-writes.
pub async fn file_rename(state: &AppState, from: String, to: String) -> AppResult<()> {
    let _guard = state.begin_mutation().await;
    let projects = state.projects.read().clone();
    let (_, resolved_from) = root_guard::resolve_entry_owning_project(&projects, Path::new(&from))?;
    let (_, destination) = root_guard::resolve_entry_owning_project(&projects, Path::new(&to))?;
    service::rename_entry(&resolved_from, &destination)?;
    state.self_writes.mark(&resolved_from);
    state.self_writes.mark(&destination);
    Ok(())
}

/// Deletes an authorized project entry under the mutation guard and marks the self-write.
pub async fn file_delete(state: &AppState, path: String) -> AppResult<()> {
    let _guard = state.begin_mutation().await;
    let projects = state.projects.read().clone();
    let (_, resolved) = root_guard::resolve_entry_owning_project(&projects, Path::new(&path))?;
    service::delete_entry(state.trash.as_ref(), &resolved)?;
    state.self_writes.mark(&resolved);
    Ok(())
}

/// Holds the mutation guard across an authorized blocking copy and marks its destination.
pub async fn file_copy(state: &AppState, tasks: &TaskSupervisor, from: String, to: String) -> AppResult<()> {
    run_guarded_file_worker(state, tasks, "file-copy", |state| {
        let projects = state.projects.read().clone();
        let (_, resolved_from) = root_guard::resolve_owning_project(&projects, Path::new(&from))?;
        let (_, resolved_to) = root_guard::resolve_owning_project(&projects, Path::new(&to))?;
        let shared_state = state.clone();
        Ok(move || {
            service::copy_entry(&resolved_from, &resolved_to)?;
            shared_state.self_writes.mark(&resolved_to);
            Ok(())
        })
    })
    .await
}

/// Writes an authorized dirty mirror on a blocking worker without taking the mutation guard.
pub async fn file_mirror_dirty(
    state: &AppState,
    tasks: &TaskSupervisor,
    project_id: ProjectId,
    path: String,
    content: String,
) -> AppResult<Option<f64>> {
    Ok(file_mirror_dirty_with_receipt(state, tasks, project_id, path, content)
        .await?
        .entry
        .disk_modified_ms)
}

pub async fn file_mirror_dirty_with_receipt(
    state: &AppState,
    tasks: &TaskSupervisor,
    project_id: ProjectId,
    path: String,
    content: String,
) -> AppResult<MirrorWriteReceipt> {
    let _operation = tasks.begin_operation("file-mirror-dirty").ok_or_else(file_shutdown_error)?;
    let projects = state.projects.read().clone();
    let root = root_guard::project_root(&projects, &project_id)?;
    let resolved = root_guard::ensure_draft_within_root(&root, Path::new(&path))?;
    let shared_state = state.clone();
    tasks
        .run_blocking_result("file-mirror-dirty", move || {
            service::mirror_dirty_with_receipt(&shared_state.paths, &project_id, &resolved, &path, &content)
        })
        .await
}

/// Lists mirrors only for an open project.
pub async fn file_list_mirrors(state: &AppState, project_id: ProjectId) -> AppResult<Vec<MirrorEntry>> {
    let projects = state.projects.read().clone();
    root_guard::project_root(&projects, &project_id)?;
    service::list_mirrors(&state.paths, &project_id)
}

/// Clears an authorized mirror under the mutation guard.
pub async fn file_clear_mirror(state: &AppState, project_id: ProjectId, path: String) -> AppResult<()> {
    let _guard = state.begin_mutation().await;
    let projects = state.projects.read().clone();
    let root = root_guard::project_root(&projects, &project_id)?;
    let resolved = root_guard::ensure_within_root(&root, Path::new(&path))?;
    service::clear_mirror(&state.paths, &project_id, &resolved)
}

pub async fn file_clear_mirror_if_current(
    state: &AppState,
    project_id: ProjectId,
    path: String,
    expected: Option<MirrorEntry>,
) -> AppResult<bool> {
    let _guard = state.begin_mutation().await;
    let projects = state.projects.read().clone();
    let root = root_guard::project_root(&projects, &project_id)?;
    let resolved = root_guard::ensure_within_root(&root, Path::new(&path))?;
    service::clear_mirror_if_current(&state.paths, &project_id, &resolved, expected.as_ref())
}

pub async fn file_clear_mirror_if_receipt(
    state: &AppState,
    project_id: ProjectId,
    path: String,
    expected: MirrorWriteReceipt,
) -> AppResult<bool> {
    let _guard = state.begin_mutation().await;
    let projects = state.projects.read().clone();
    let root = root_guard::project_root(&projects, &project_id)?;
    let resolved = root_guard::ensure_within_root(&root, Path::new(&path))?;
    service::clear_mirror_if_receipt(&state.paths, &project_id, &resolved, &expected)
}

/// Prunes an open project's mirrors under the mutation guard using their existing display paths.
pub async fn file_prune_mirrors(state: &AppState, project_id: ProjectId, keep_paths: Vec<String>) -> AppResult<()> {
    let _guard = state.begin_mutation().await;
    let projects = state.projects.read().clone();
    root_guard::project_root(&projects, &project_id)?;
    service::prune_mirrors(&state.paths, &project_id, &keep_paths)
}

/// Validates the project and tab component before writing an untitled mirror without the mutation guard.
pub async fn file_mirror_untitled(state: &AppState, project_id: ProjectId, tab_id: TabId, content: String) -> AppResult<()> {
    let projects = state.projects.read().clone();
    root_guard::project_root(&projects, &project_id)?;
    root_guard::ensure_safe_component(tab_id.as_str())?;
    service::mirror_untitled(&state.paths, &project_id, &tab_id, &content)
}

/// Lists untitled mirrors only for an open project.
pub async fn file_list_untitled_mirrors(state: &AppState, project_id: ProjectId) -> AppResult<Vec<UntitledMirrorEntry>> {
    let projects = state.projects.read().clone();
    root_guard::project_root(&projects, &project_id)?;
    service::list_untitled_mirrors(&state.paths, &project_id)
}

/// Validates the project and tab component before clearing an untitled mirror under the mutation guard.
pub async fn file_clear_untitled_mirror(state: &AppState, project_id: ProjectId, tab_id: TabId) -> AppResult<()> {
    let _guard = state.begin_mutation().await;
    let projects = state.projects.read().clone();
    root_guard::project_root(&projects, &project_id)?;
    root_guard::ensure_safe_component(tab_id.as_str())?;
    service::clear_untitled_mirror(&state.paths, &project_id, &tab_id)
}

/// Prunes an open project's untitled mirrors under the mutation guard using the supplied keep list.
pub async fn file_prune_untitled_mirrors(state: &AppState, project_id: ProjectId, keep_tab_ids: Vec<TabId>) -> AppResult<()> {
    let _guard = state.begin_mutation().await;
    let projects = state.projects.read().clone();
    root_guard::project_root(&projects, &project_id)?;
    service::prune_untitled_mirrors(&state.paths, &project_id, &keep_tab_ids)
}

/// Returns authorized project or CLI-opened file bytes without a toolkit response wrapper.
pub async fn file_read_raw(state: &AppState, path: String) -> AppResult<Vec<u8>> {
    let projects = state.projects.read().clone();
    let (_, resolved) = root_guard::resolve_owning_project_or_cli_opened(&projects, &state.cli_opened_paths.read(), Path::new(&path))?;
    service::read_raw(&resolved)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use taide_infra::self_write::resolve_from_app;
    use taide_model::error::AppErrorKind;
    use taide_model::file::{FsChange, FsChangeKind};
    use taide_model::paths::AppPaths;
    use taide_model::project::Project;
    use tokio::sync::oneshot;
    use uuid::Uuid;

    use super::*;
    use crate::TaskSupervisor;

    const OWNER_PROBE_MS: u64 = 20;
    const OWNER_TIMEOUT_MS: u64 = 2_000;

    #[tokio::test]
    async fn 취소된_파일_요청의_worker가_끝날_때까지_guard와_root_owner를_유지한다() {
        let state = AppState::new(AppPaths::new(
            std::env::temp_dir().join(format!("taide-file-owner-{}", Uuid::new_v4())),
        ));
        let tasks = TaskSupervisor::new(tokio::runtime::Handle::current());
        let request_state = state.clone();
        let request_tasks = tasks.clone();
        let (started, started_rx) = oneshot::channel();
        let (release, held) = std::sync::mpsc::channel();
        let request = tokio::spawn(async move {
            run_guarded_file_worker(&request_state, &request_tasks, "synthetic-file", |_| {
                Ok(move || {
                    started.send(()).ok();
                    held.recv().ok();
                    Ok(())
                })
            })
            .await
        });
        tokio::time::timeout(Duration::from_millis(OWNER_TIMEOUT_MS), started_rx)
            .await
            .unwrap()
            .unwrap();
        request.abort();
        assert!(request.await.unwrap_err().is_cancelled());
        assert!(tokio::time::timeout(Duration::from_millis(OWNER_PROBE_MS), state.begin_mutation())
            .await
            .is_err());
        let shutdown = tasks.shutdown();
        tokio::pin!(shutdown);
        assert!(tokio::time::timeout(Duration::from_millis(OWNER_PROBE_MS), &mut shutdown)
            .await
            .is_err());
        release.send(()).unwrap();
        tokio::time::timeout(Duration::from_millis(OWNER_TIMEOUT_MS), shutdown)
            .await
            .unwrap();
        let _guard = state.begin_mutation().await;
        assert_eq!(tasks.tracked_count(), 0);
    }

    #[tokio::test]
    async fn 등록된_파일_worker는_열기_저장_복사_mirror의_결과를_유지한다() {
        let dir = std::env::temp_dir().join(format!("taide-file-worker-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let source = dir.join("source.txt");
        let target = dir.join("target.txt");
        std::fs::write(&source, "old").unwrap();
        let project_id = ProjectId::new();
        let state = AppState::new(AppPaths::new(dir.join("data")));
        state.projects.write().insert(
            project_id.clone(),
            Project {
                id: project_id.clone(),
                root: dir.to_string_lossy().to_string(),
                name: "file-worker-test".to_string(),
                capabilities: Vec::new(),
                root_missing: false,
                last_opened_at: 0.0,
                display: Default::default(),
            },
        );
        let tasks = TaskSupervisor::new(tokio::runtime::Handle::current());
        let source_path = source.to_string_lossy().to_string();
        let target_path = target.to_string_lossy().to_string();

        assert_eq!(
            file_open(&state, &tasks, source_path.clone(), Vec::new).await.unwrap().content,
            "old"
        );
        file_save(&state, &tasks, source_path.clone(), "new".to_string()).await.unwrap();
        file_copy(&state, &tasks, source_path.clone(), target_path.clone()).await.unwrap();
        assert_eq!(std::fs::read_to_string(&target).unwrap(), "new");
        assert!(is_self_write(&state, &std::fs::canonicalize(&target).unwrap()));
        file_mirror_dirty(&state, &tasks, project_id.clone(), source_path, "mirror".to_string())
            .await
            .unwrap();
        assert_eq!(file_list_mirrors(&state, project_id).await.unwrap().len(), 1);
        assert_eq!(tasks.tracked_count(), 0);
        tasks.stop_all();
        let error = file_save(&state, &tasks, target_path, "late".to_string()).await.unwrap_err();
        assert_eq!(error.kind(), AppErrorKind::Forbidden);
        assert_eq!(std::fs::read_to_string(&target).unwrap(), "new");

        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[tokio::test]
    async fn 프로젝트_폴더가_사라져도_초안은_같은_자리에_저장되고_파일_저장은_거절된다() {
        let dir = std::env::temp_dir().join(format!("taide-missing-root-mirror-{}", Uuid::new_v4()));
        let root = dir.join("project");
        std::fs::create_dir_all(&root).unwrap();
        let source = root.join("source.txt");
        std::fs::write(&source, "old").unwrap();
        let project_id = ProjectId::new();
        let state = AppState::new(AppPaths::new(dir.join("data")));
        state.projects.write().insert(
            project_id.clone(),
            Project {
                id: project_id.clone(),
                root: root.to_string_lossy().to_string(),
                name: "missing-root-test".to_string(),
                capabilities: Vec::new(),
                root_missing: false,
                last_opened_at: 0.0,
                display: Default::default(),
            },
        );
        let tasks = TaskSupervisor::new(tokio::runtime::Handle::current());
        let path = source.to_string_lossy().to_string();
        file_mirror_dirty(&state, &tasks, project_id.clone(), path.clone(), "before".to_string())
            .await
            .unwrap();

        std::fs::remove_dir_all(&root).unwrap();
        file_mirror_dirty(&state, &tasks, project_id.clone(), path.clone(), "after".to_string())
            .await
            .unwrap();
        let mirrors = file_list_mirrors(&state, project_id).await.unwrap();
        assert_eq!(mirrors.len(), 1);
        assert_eq!(mirrors[0].content, "after");
        assert!(mirrors[0].source_missing);
        assert!(file_save(&state, &tasks, path, "after".to_string()).await.is_err());
        assert!(!root.exists());

        std::fs::remove_dir_all(&dir).unwrap();
    }

    fn is_self_write(state: &AppState, path: &Path) -> bool {
        resolve_from_app(
            &state.self_writes,
            vec![FsChange {
                kind: FsChangeKind::Modified,
                paths: vec![path.to_string_lossy().into_owned()],
                from_app: false,
            }],
        )[0]
        .from_app
    }

    #[test]
    fn cli_승인_파일만_저장하고_성공_뒤_self_write를_표시한다() {
        let dir = std::env::temp_dir().join(format!("taide-runtime-cli-save-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("테스트 디렉터리 생성");
        let target = dir.join("cli.txt");
        std::fs::write(&target, "old").expect("초기 파일 저장");
        let resolved = std::fs::canonicalize(&target).expect("저장 경로 해석");
        let data_dir = dir.join("data");
        let state = AppState::new(AppPaths::new(data_dir.clone()));

        assert!(save_file_within_open_projects(&state, &target, "new").is_err_and(|error| error.kind() == AppErrorKind::Forbidden));
        assert_eq!(std::fs::read_to_string(&target).expect("거절 뒤 파일 읽기"), "old");
        assert!(!is_self_write(&state, &resolved));

        state.authorize_cli_opened_path(&target);
        save_file_within_open_projects(&state, &target, "new").expect("승인 파일 저장");
        assert_eq!(std::fs::read_to_string(&target).expect("저장 파일 읽기"), "new");
        assert!(is_self_write(&state, &resolved));
        assert!(!data_dir.exists());

        std::fs::remove_dir_all(&dir).expect("테스트 디렉터리 정리");
    }

    #[test]
    fn 원자_저장_실패는_self_write를_표시하지_않고_기존_대상을_보존한다() {
        let dir = std::env::temp_dir().join(format!("taide-runtime-failed-save-{}", Uuid::new_v4()));
        let target = dir.join("directory");
        std::fs::create_dir_all(&target).expect("테스트 디렉터리 생성");
        let sentinel = target.join("sentinel.txt");
        std::fs::write(&sentinel, "old").expect("보존 파일 저장");
        let resolved = std::fs::canonicalize(&target).expect("저장 경로 해석");
        let state = AppState::new(AppPaths::new(dir.join("data")));
        state.authorize_cli_opened_path(&target);

        let error = save_file_within_open_projects(&state, &target, "new").expect_err("디렉터리 덮어쓰기 거절");
        assert_eq!(error.kind(), AppErrorKind::Io);
        assert!(!is_self_write(&state, &resolved));
        assert!(target.is_dir());
        assert_eq!(std::fs::read_to_string(&sentinel).expect("보존 파일 읽기"), "old");
        assert_eq!(std::fs::read_dir(&dir).expect("임시 파일 정리 확인").count(), 1);

        std::fs::remove_dir_all(&dir).expect("테스트 디렉터리 정리");
    }
}
