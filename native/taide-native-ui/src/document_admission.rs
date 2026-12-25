use std::time::UNIX_EPOCH;

use taide_infra::root_guard;
use taide_model::error::{AppError, AppResult};
use taide_model::file::MirrorEntry;
use taide_model::ids::ProjectId;
use taide_model::project::Project;
use taide_native_editor::document::{DiskChoice, DocumentId, DocumentKey, EditorError};
use taide_native_editor::store::EditorStore;
use taide_runtime::native_file_actions::NativeOpenedFile;
use taide_runtime::{AppState, TaskOperationLease, TaskSupervisor};
use tokio::sync::OwnedMutexGuard;

pub struct PreparedDocument {
    opened: NativeOpenedFile,
    state: AppState,
    operation: TaskOperationLease,
    guard: OwnedMutexGuard<()>,
    drafts: Vec<ProjectDraft>,
    home: Option<ProjectId>,
    restores_open_document: bool,
}

struct ProjectDraft {
    project: ProjectId,
    mirror: AppResult<Option<MirrorEntry>>,
}

pub struct CommittedDocument {
    pub document: DocumentId,
    pub restored_conflict: Option<bool>,
    /// The project keeping drafts of the document for the tab that opened it.
    pub home: Option<ProjectId>,
    /// Whether `home` keeps an older draft that the document's unsaved edits left on disk.
    pub is_draft_held: bool,
}

pub enum CommittedFile {
    Document(CommittedDocument),
    Refused,
}

pub struct CommittedDiskChoice {
    pub document: DocumentId,
    pub canonical: std::path::PathBuf,
    /// The draft of the file each open project containing it keeps.
    pub drafts: Vec<(ProjectId, Option<MirrorEntry>)>,
    pub dirty: bool,
}

impl PreparedDocument {
    /// Reads and keeps drafts under `project`, whose tab opens the file, when the file lies inside
    /// it. Without this they belong to the innermost open project containing the file.
    pub fn for_project(mut self, project: &ProjectId) -> Self {
        if self.drafts.iter().any(|draft| &draft.project == project) {
            self.home = Some(project.clone());
        }
        self
    }

    pub fn canonical(&self) -> &std::path::Path {
        &self.opened.canonical_path
    }

    pub fn home(&self) -> Option<&ProjectId> {
        self.home.as_ref()
    }

    /// Also restores the draft at home into a document that is open already, for a caller that
    /// knows the document does not carry that draft yet, as when a definition preview read the file
    /// from disk first.
    pub fn restoring_open_document(mut self) -> Self {
        self.restores_open_document = true;
        self
    }

    fn take_mirror(&mut self) -> AppResult<Option<MirrorEntry>> {
        let Some(index) = self
            .drafts
            .iter()
            .position(|draft| Some(&draft.project) == self.home.as_ref())
        else {
            return Ok(None);
        };
        self.drafts.swap_remove(index).mirror
    }

    pub fn commit_file(self, store: &mut EditorStore) -> AppResult<CommittedFile> {
        if self.opened.file.tier != taide_model::file::FileSizeTier::Refused {
            return self.commit_with_notice(store).map(CommittedFile::Document);
        }
        let _operation = self.operation;
        let _guard = self.guard;
        if self.state.is_shutting_down() {
            return Err(admission_stopped());
        }
        Ok(CommittedFile::Refused)
    }

    pub fn commit_observation(
        self,
        store: &mut EditorStore,
        document: DocumentId,
    ) -> AppResult<bool> {
        let _operation = self.operation;
        let _guard = self.guard;
        if self.state.is_shutting_down() {
            return Err(admission_stopped());
        }
        store
            .observe_file(document, &self.opened.canonical_path, self.opened.file)
            .map_err(|error| AppError::Internal(format!("native disk observation: {error:?}")))
    }

    pub fn commit_disk_choice(
        self,
        store: &mut EditorStore,
        document: DocumentId,
        expected_revision: u64,
        choice: DiskChoice,
        events: &dyn taide_runtime::EventSink,
    ) -> AppResult<CommittedDiskChoice> {
        let _operation = self.operation;
        let _guard = self.guard;
        if self.state.is_shutting_down() {
            return Err(admission_stopped());
        }
        let live = store
            .documents()
            .snapshot(document)
            .map_err(|error| AppError::Internal(format!("native disk choice: {error:?}")))?;
        let dirty = choice == DiskChoice::KeepMine && live.dirty;
        let mut layouts = self.state.layouts.read().clone();
        let mut changed = Vec::new();
        for (project, layout) in &mut layouts {
            let tabs = taide_layout::service::all_roots(layout).flat_map(tabs_in)
                .filter(|tab| matches!(&tab.kind, taide_model::layout::TabKind::File { path } if root_guard::canonicalize_lenient(std::path::Path::new(path)).is_ok_and(|path| path == self.opened.canonical_path)))
                .map(|tab| tab.id.clone()).collect::<Vec<_>>();
            if !tabs.is_empty() {
                changed.push(project.clone());
            }
            for tab in tabs {
                taide_layout::service::set_dirty(layout, &tab, dirty)?;
            }
        }
        let dirty = store
            .choose_disk(
                document,
                expected_revision,
                &self.opened.canonical_path,
                self.opened.file,
                choice,
            )
            .map_err(|error| AppError::Internal(format!("native disk choice: {error:?}")))?;
        for project in changed {
            if let Some(layout) = layouts.get_mut(&project) {
                taide_runtime::layout_actions::finish_mutation(
                    events,
                    &self.state,
                    &project,
                    layout,
                );
            }
        }
        *self.state.layouts.write() = layouts;
        Ok(CommittedDiskChoice {
            document,
            canonical: self.opened.canonical_path,
            drafts: self
                .drafts
                .into_iter()
                .filter_map(|draft| Some((draft.project, draft.mirror.ok()?)))
                .collect(),
            dirty,
        })
    }
    pub fn commit(self, store: &mut EditorStore) -> AppResult<DocumentId> {
        Ok(self.commit_with_notice(store)?.document)
    }

    /// Admits the file and restores the draft at home into it. A document that is open already stays
    /// as it is unless [`Self::restoring_open_document`] asked for its draft, and even then the
    /// edits it holds stay and leave that draft on disk.
    pub fn commit_with_notice(mut self, store: &mut EditorStore) -> AppResult<CommittedDocument> {
        let mirror = self.take_mirror()?;
        let home = self.home.take();
        let _operation = self.operation;
        let _guard = self.guard;
        if self.state.is_shutting_down() {
            return Err(admission_stopped());
        }
        let existing = store
            .documents()
            .find(&DocumentKey::File(self.opened.canonical_path.clone()));
        let restored = mirror
            .as_ref()
            .filter(|_| existing.is_none() || self.restores_open_document)
            .map(|mirror| mirror.conflict);
        if let (Some(document), Some(mirror), true) =
            (existing, &mirror, self.restores_open_document)
        {
            let current = store
                .documents()
                .snapshot(document)
                .map_err(admission_error)?;
            if current.dirty {
                return Ok(CommittedDocument {
                    document,
                    restored_conflict: None,
                    home,
                    is_draft_held: current.file_text() != mirror.content,
                });
            }
            store
                .observe_file(document, &self.opened.canonical_path, self.opened.file)
                .map_err(admission_error)?;
            let revision = store
                .documents()
                .snapshot(document)
                .map_err(admission_error)?
                .revision;
            let is_restored = store
                .restore_file_draft_if_unchanged(document, revision, &mirror.content)
                .map_err(admission_error)?;
            return Ok(CommittedDocument {
                document,
                restored_conflict: restored.filter(|_| is_restored),
                home,
                is_draft_held: !is_restored,
            });
        }
        let document = store
            .open_file_with_draft(
                self.opened.canonical_path,
                self.opened.file,
                mirror.as_ref().map(|mirror| mirror.content.as_str()),
            )
            .map_err(admission_error)?;
        Ok(CommittedDocument {
            document,
            restored_conflict: restored,
            home,
            is_draft_held: false,
        })
    }
}

fn admission_error(error: EditorError) -> AppError {
    match error {
        EditorError::Refused | EditorError::ReadOnly => {
            AppError::Forbidden(format!("native document policy: {error:?}"))
        }
        _ => AppError::Internal(format!("native document admission: {error:?}")),
    }
}

pub async fn prepare_opened_document(
    state: &AppState,
    tasks: &TaskSupervisor,
    opened: NativeOpenedFile,
) -> AppResult<PreparedDocument> {
    let operation = tasks
        .begin_operation("native-document-admission")
        .ok_or_else(admission_stopped)?;
    let guard = state.begin_owned_mutation().await;
    let state = state.clone();
    tasks
        .run_blocking_result("native-document-validate", move || {
            if state.is_shutting_down() {
                return Err(admission_stopped());
            }
            let projects = state.projects.read().clone();
            let (project, canonical) = root_guard::resolve_owning_project_or_cli_opened(
                &projects,
                &state.cli_opened_paths.read(),
                &opened.canonical_path,
            )?;
            if project != opened.project_id || canonical != opened.canonical_path {
                return Err(AppError::Forbidden(
                    "native file ownership changed before document admission".into(),
                ));
            }
            let metadata = std::fs::metadata(&canonical)?;
            let modified = metadata
                .modified()?
                .duration_since(UNIX_EPOCH)
                .map_err(|error| AppError::Io(error.to_string()))?
                .as_secs_f64()
                * taide_infra::clock::MS_PER_SECOND;
            if metadata.len().min(u64::from(u32::MAX)) != u64::from(opened.file.byte_size)
                || modified != opened.file.modified_ms
            {
                return Err(AppError::Forbidden(
                    "file changed before native document admission".into(),
                ));
            }
            let drafts = projects
                .values()
                .filter(|project| {
                    root_guard::ensure_within_root(std::path::Path::new(&project.root), &canonical)
                        .is_ok_and(|path| path == canonical)
                })
                .map(|project| ProjectDraft {
                    project: project.id.clone(),
                    mirror: project_mirror(&state, project, &canonical),
                })
                .collect();
            let home = opened.project_id.clone();
            Ok(PreparedDocument {
                opened,
                state,
                operation,
                guard,
                drafts,
                home,
                restores_open_document: false,
            })
        })
        .await
}

fn project_mirror(
    state: &AppState,
    project: &Project,
    canonical: &std::path::Path,
) -> AppResult<Option<MirrorEntry>> {
    let root = std::path::Path::new(&project.root);
    let mut mirror = None;
    for entry in taide_file::service::list_mirrors(&state.paths, &project.id)? {
        if root_guard::ensure_within_root(root, std::path::Path::new(&entry.path))
            .is_ok_and(|path| path == canonical)
        {
            if mirror.is_some() {
                return Err(AppError::Forbidden(
                    "multiple native mirrors name the same canonical document".into(),
                ));
            }
            mirror = Some(entry);
        }
    }
    Ok(mirror)
}

fn admission_stopped() -> AppError {
    AppError::Forbidden("native document admission is shutting down".into())
}

fn tabs_in(node: &taide_model::layout::PaneNode) -> Vec<&taide_model::layout::Tab> {
    match node {
        taide_model::layout::PaneNode::Leaf { tabs, .. } => tabs.iter().collect(),
        taide_model::layout::PaneNode::Split { children, .. } => {
            children.iter().flat_map(tabs_in).collect()
        }
    }
}
