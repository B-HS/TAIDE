use std::collections::{HashMap, HashSet};
use std::ops::ControlFlow;
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui::{self, Ui};
use taide_model::error::{AppError, AppResult};
use taide_model::ids::{PaneId, ProjectId, ShellSlotId, TabId};
use taide_model::layout::{Tab, TabKind};
use taide_native_editor::document::{DiskChoice, DocumentId};
use taide_native_editor::store::{EditorStore, SaveSnapshot};
use taide_native_editor::view::{ViewId, ViewKey};
use taide_native_ui::commands::{ShellIntent, ShellMutation};
use taide_native_ui::conflict_banner::{BannerAction, BannerAppearance, BannerVariant};
use taide_native_ui::document_admission::{PreparedDocument, prepare_opened_document};
use taide_native_ui::editor_surface::{EditorRequest, EditorTokens, FoldControl};
use taide_native_ui::intents::editor::Intent;
use taide_native_ui::shell::WindowScope;
use taide_native_ui::surfaces::editor::{EditorArea, EditorSurfaces};
use taide_runtime::{AppServices, layout_actions, native_file_actions};

use crate::application::{
    AppSurfaces, Draft, DraftTarget, ExitRequest, FileDocument, MAX_DOCUMENTS, NativeApplication,
    PendingFormatSave, PendingTabClose, TabClosePhase, UntitledDocument, WINDOW_LABEL,
    editor_error,
};
use crate::command_registry::{CommandContext, DocumentEdit, FoldCommand};
use crate::git_cache::Invalidation;
use crate::host::{
    HOST_COMMAND_CAPACITY, HostCommand, HostReply, HostWorker, open_file_tab, stopped,
};
use crate::presentation;

const RETAINED_DOCUMENTS: usize = MAX_DOCUMENTS / 2;
const OBSERVED_FILES: usize = HOST_COMMAND_CAPACITY / 2;

pub(crate) type PendingEditorCommands = (Vec<(TabId, DocumentEdit)>, Vec<(TabId, FoldCommand)>);

pub enum Command {
    EditorContextMenu(crate::editor_context_menu::Request),
    EditorRichCopy {
        request: Box<crate::editor_context_menu::Request>,
        text: taide_native_editor::editing::ClipboardText,
        html: String,
    },
    EditorClipboard(Box<crate::editor_context_menu::ClipboardRequest>),
    RunEditorText(Box<crate::editor_context_menu::TerminalRequest>),
    WriteEditorText(crate::editor_context_menu::TerminalDelivery),
    CodeActions {
        project: ProjectId,
        source: taide_native_editor::view::ViewId,
        owner: taide_native_editor::view::ViewId,
        command: taide_native_ui::editor_code_actions::Command,
    },
    RenameEditor {
        project: taide_model::ids::ProjectId,
        source: taide_native_editor::view::ViewId,
        owner: taide_native_editor::view::ViewId,
    },
    FormatEditorInput {
        project: ProjectId,
        source: taide_native_editor::view::ViewId,
        owner: taide_native_editor::view::ViewId,
        input: taide_native_ui::editor_formatting_input::Input,
    },
    OpenDocumentationFile(crate::editor_documentation::FileRequest),
    OpenSymbolLocation(Box<crate::symbol_location_host::Request>),
    ReadPeekModels {
        request: crate::editor_locations::Request,
        paths: Vec<std::path::PathBuf>,
    },
    ReadCompletionClipboard(Box<crate::editor_completion::Request>),
    AutoSave {
        path: String,
        snapshot: SaveSnapshot,
    },
    MirrorDraft(crate::persistence::MirrorJob),
    SaveTracked {
        path: String,
        snapshot: SaveSnapshot,
        epoch: crate::persistence::DraftEpoch,
        drafts: Vec<ProjectId>,
    },
    ObserveFile {
        path: String,
        document: taide_native_editor::document::DocumentId,
    },
    ChooseDisk {
        path: String,
        document: taide_native_editor::document::DocumentId,
        revision: u64,
        choice: taide_native_editor::document::DiskChoice,
    },
    CleanupFileMirror {
        project: ProjectId,
        canonical: std::path::PathBuf,
        expected: Option<taide_model::file::MirrorEntry>,
    },
    NewUntitled {
        project: ProjectId,
        pane: PaneId,
    },
    OpenUntitled(TabId),
    SaveUntitled {
        tab: TabId,
        destination: String,
        snapshot: SaveSnapshot,
    },
    SaveFileAs {
        project: ProjectId,
        pane: PaneId,
        destination: String,
        snapshot: SaveSnapshot,
    },
    CleanupUntitledMirror {
        project: ProjectId,
        tab: TabId,
        expected: Option<taide_model::file::UntitledMirrorEntry>,
    },
    PruneMirrors(ProjectId),
    SaveMissingDraft {
        tab: TabId,
        draft: crate::missing_draft::MissingDraft,
        destination: String,
    },
    CloseTab {
        tab: TabId,
        discard: bool,
    },
    SaveMirroredTab(TabId),
    OpenFileTab {
        project: ProjectId,
        pane: Option<PaneId>,
        path: String,
        preview: bool,
    },
    OpenFileToSide(taide_model::layout::OpenTabInSplitRequest),
    OpenProblem {
        project: ProjectId,
        path: String,
        line: u64,
        column: u64,
        viewport: eframe::egui::ViewportId,
    },
    OpenMarker(crate::editor_problems::Request),
    OpenHistoryLocation(Box<super::navigation::Request>),
    OpenBreadcrumbFile {
        source: crate::breadcrumbs::Source,
        path: String,
        viewport: eframe::egui::ViewportId,
    },
    OpenDocument(String),
    Save {
        path: String,
        snapshot: SaveSnapshot,
    },
    SetDirty {
        tab: TabId,
        dirty: bool,
    },
}

pub enum Reply {
    EditorTerminalTarget(
        taide_model::error::AppResult<crate::editor_context_menu::TerminalDelivery>,
    ),
    EditorClipboard {
        request: Box<crate::editor_context_menu::ClipboardRequest>,
        result: AppResult<Option<String>>,
    },
    DocumentationFileOpened {
        result: AppResult<crate::terminal_tabs::OpenedFileLink>,
    },
    SymbolLocationOpened {
        request: Box<crate::symbol_location_host::Request>,
        result: AppResult<crate::terminal_tabs::OpenedFileLink>,
    },
    PeekModels {
        request: crate::editor_locations::Request,
        files: Vec<AppResult<taide_model::file::OpenedFile>>,
    },
    BreadcrumbOpened {
        result: AppResult<crate::terminal_tabs::OpenedFileLink>,
    },
    ProblemOpened {
        result: AppResult<crate::terminal_tabs::OpenedFileLink>,
    },
    MarkerOpened {
        request: Box<crate::editor_problems::Request>,
        result: AppResult<crate::editor_problems::Opened>,
    },
    HistoryLocationOpened {
        request: Box<super::navigation::Request>,
        result: AppResult<Option<crate::terminal_tabs::OpenedFileLink>>,
    },
    CompletionClipboard {
        request: Box<crate::editor_completion::Request>,
        result: AppResult<String>,
    },
    DraftMirrored {
        job: crate::persistence::MirrorJob,
        result: AppResult<bool>,
    },
    ObservedFile {
        document: taide_native_editor::document::DocumentId,
        path: String,
        result: AppResult<PreparedDocument>,
    },
    DiskChosen {
        document: taide_native_editor::document::DocumentId,
        revision: u64,
        choice: taide_native_editor::document::DiskChoice,
        result: AppResult<PreparedDocument>,
    },
    UntitledOpened {
        tab: TabId,
        result: AppResult<crate::untitled::PreparedUntitled>,
    },
    UntitledSaved {
        tab: TabId,
        result: AppResult<crate::untitled::PreparedUntitledSave>,
    },
    FileSavedAs {
        project: ProjectId,
        pane: PaneId,
        result: AppResult<crate::save::SavedCopy>,
    },
    MissingDraft {
        path: String,
        prepared: crate::missing_draft::PreparedMissingDraft,
    },
    MissingDraftSaved {
        tab: TabId,
        path: String,
        result: AppResult<crate::missing_draft::SavedMissingDraft>,
    },
    Closed {
        tab: TabId,
        result: AppResult<crate::tabs::ClosedNativeTab>,
    },
    MirrorSaved {
        tab: TabId,
        result: AppResult<()>,
    },
    Opened {
        path: String,
        project: Option<ProjectId>,
        result: AppResult<PreparedDocument>,
    },
    Saved {
        snapshot: SaveSnapshot,
        result: AppResult<taide_model::file::OpenedFile>,
    },
}

pub(crate) struct State {
    pub(crate) surface: Surface,
    #[cfg(target_os = "macos")]
    pub(crate) typescript: crate::editor_typescript::State,
    pub(crate) save_picker: crate::file_dialogs::SavePicker,
    pub(crate) lsp: Option<crate::lsp::LspBridge>,
    pub(crate) pending_format_saves: HashMap<DocumentId, PendingFormatSave>,
    pub(crate) workspace_activity: Option<crate::workspace_activity::Activity>,
    pub(crate) workspace_suspended: HashSet<DocumentId>,
    pub(crate) deleted_documents: HashSet<DocumentId>,
    pub(crate) homeless_documents: HashSet<DocumentId>,
    pub(crate) resumed_save_epochs: HashMap<DocumentId, crate::persistence::DraftEpoch>,
    pub(crate) lsp_diagnostics: crate::diagnostics::Store,
    pub(crate) editor_symbols: crate::editor_symbols::State,
    pub(crate) editor_folding: crate::editor_folding::State,
    pub(crate) editor_json: crate::editor_json::State,
    pub(crate) editor_json_validation: crate::editor_json_validation::State,
    pub(crate) problem_opens: Vec<crate::problems::Open>,
    pub(crate) editor_locations: crate::editor_locations::State,
    pub(crate) editor_documentation: crate::editor_documentation::State,
    pub(crate) editor_completion: crate::editor_completion::State,
    pub(crate) editor_highlights: crate::editor_highlights::State,
    pub(crate) editor_inlay_hints: crate::editor_inlay_hints::State,
    pub(crate) editor_code_lenses: crate::editor_code_lenses::State,
    pub(crate) editor_selection_ranges: crate::editor_selection_ranges::State,
    pub(crate) editor_view_state: crate::editor_view_state::State,
    pub(crate) editor_markdown: crate::editor_markdown::State,
    pub(crate) view_state_flush: Arc<crate::editor_view_state_sync::Shared>,
    pub(crate) editor_clipboard: crate::editor_context_menu::Clipboard,
    pub(crate) editor_menu_changes: HashMap<DocumentId, ViewId>,
    pub(crate) editor_terminal_writes: Vec<crate::editor_context_menu::TerminalDelivery>,
    pub(crate) peek_models: crate::peek_models::Models,
    pub(crate) problems: crate::problems::Views,
    pub(crate) editor_formatting: crate::editor_formatting::State,
    pub(crate) editor_rename: crate::editor_rename_controller::Controller,
    pub(crate) editor_code_actions: crate::editor_code_actions_controller::Controller,
    pub(crate) editor_find: HashMap<ViewId, taide_native_ui::editor_find::EditorFind>,
    pub(crate) editor_problems: crate::editor_problems::State,
    pub(crate) find_history: taide_native_ui::editor_find_widget::FindHistory,
    pub(crate) find_appearance: taide_native_ui::editor_find_widget::FindAppearance,
    pub(crate) editor_minimap_colors: taide_native_ui::editor_minimap::EditorMinimapColors,
    pub(crate) editor_diagnostic_colors: taide_native_ui::editor_diagnostics::DiagnosticColors,
    pub(crate) editor_overview_colors: taide_native_ui::editor_overview::OverviewColors,
    pub(crate) editor_problem_colors: taide_native_ui::editor_problems::Colors,
    pub(crate) editor_location_colors: taide_native_ui::editor_locations::Colors,
    pub(crate) editor_documentation_colors: taide_native_ui::editor_documentation::Colors,
    pub(crate) editor_markdown_colors: taide_native_ui::editor_markup::Colors,
    pub(crate) editor_completion_colors: taide_native_ui::editor_completion::Colors,
    pub(crate) editor_ai_edit_colors: taide_native_ui::editor_ai_edit::Colors,
    pub(crate) editor_highlight_colors: crate::editor_highlights::Colors,
    pub(crate) editor_code_action_colors: taide_native_ui::editor_code_actions::Colors,
    pub(crate) editor_inlay_hint_colors: taide_native_ui::editor_inlay_hints::Colors,
    pub(crate) editor_code_lens_colors: taide_native_ui::editor_code_lenses::Colors,
    pub(crate) editor_sticky_scroll: taide_native_ui::editor_sticky_scroll::StickySetting,
    pub(crate) editor_syntax: crate::editor_syntax::EditorSyntax,
    pub(crate) editor_keymap_targets: HashMap<(egui::ViewportId, egui::Id), (ViewId, u64)>,
    pub(crate) banner_appearance: BannerAppearance,
    pub(crate) restore_notices: HashMap<TabId, BannerVariant>,
    pub(crate) loading_file_tabs: HashMap<String, TabId>,
    pub(crate) pending_disk_choice: Option<DocumentId>,
    pub(crate) pending_file_observations: HashMap<DocumentId, String>,
    pub(crate) observing_files: HashSet<DocumentId>,
    pub(crate) untitled_loading: HashSet<TabId>,
    pub(crate) untitled_failed: HashMap<TabId, AppError>,
    pub(crate) saving_untitled: Option<TabId>,
    pub(crate) missing_drafts: HashMap<String, crate::missing_draft::MissingDraft>,
    pub(crate) saving_missing_draft: Option<TabId>,
    pub(crate) loading: HashSet<String>,
    pub(crate) failed: HashMap<String, AppError>,
    pub(crate) refused: HashSet<String>,
    pub(crate) pending_dirty: HashMap<TabId, bool>,
    pub(crate) persistence: crate::persistence::Persistence,
    pub(crate) draft_homes: crate::draft_homes::DraftHomes,
    pub(crate) last_edited_views: HashMap<DocumentId, ViewId>,
    pub(crate) pending_tab_close: Option<PendingTabClose>,
    pub(crate) exit_request: Option<ExitRequest>,
    pub(crate) focused: Option<(PaneId, TabId)>,
    pub(crate) tab_focus: HashMap<egui::ViewportId, crate::tab_focus::TabFocus>,
    pub(crate) document_edits: Vec<(TabId, DocumentEdit)>,
    pub(crate) fold_commands: Vec<(TabId, FoldCommand)>,
}

/// A file document with unsaved changes and the projects whose drafts keep it, if any.
pub(crate) struct UnsavedFile {
    pub(crate) document: DocumentId,
    path: String,
    projects: Vec<ProjectId>,
}

#[derive(Default)]
pub(crate) struct Surface {
    pub(crate) semantic: crate::editor_semantic_tokens::State,
    pub(crate) selection_highlight: crate::editor_selection_highlight::State,
    pub(crate) section_headers: crate::editor_section_headers::State,
    pub(crate) unicode_highlight: crate::editor_unicode_highlight::State,
    pub(crate) links: crate::editor_links::State,
    pub(crate) font_zoom: HashMap<egui::ViewportId, i8>,
    pub(crate) line_preview: Option<crate::line_preview::LinePreview>,
    pub(crate) value_replacements: HashMap<ViewId, ValueReplacement>,
    pub(crate) colors: crate::editor_colors::State,
    pub(crate) editor_area: Option<EditorArea>,
    /// How many times each pane's text editor tab content was remounted after its editor area
    /// boundary caught a panic; it salts the ids the tab content's widgets keep egui state under.
    pub(crate) document_mounts: HashMap<PaneId, u64>,
    pub(crate) message: taide_native_ui::editor_message::Messages,
    pub(crate) problems_paint: Option<ProblemsPaint>,
}

/// What a slot's problems panel paint asked for, applied once its editor area finished painting.
pub(crate) struct ProblemsPaint {
    slot: ShellSlotId,
    viewport: egui::ViewportId,
    painted: AppResult<crate::problems::PanelOutput>,
}

pub(crate) struct ValueReplacement {
    pub(crate) bytes: std::ops::Range<usize>,
    pub(crate) revision: u64,
    pub(crate) until: Instant,
}

const MIN_FONT_ZOOM: i8 = -5;
const MAX_FONT_ZOOM: i8 = 20;
const FONT_ZOOM_STEP: f32 = 0.1;
const VALUE_REPLACEMENT_OUTLINE_WIDTH: f32 = 2.0;
const READ_ONLY_NOTICE_ALPHA: f32 = 0.15;
const READ_ONLY_NOTICE_PADDING: egui::Margin = egui::Margin::symmetric(12, 4);
const READ_ONLY_NOTICE_TEXT_SIZE: f32 = 12.0;
const READ_ONLY_NOTICE_LINE_HEIGHT: f32 = 16.0;
pub(crate) const DIRTY_SAVE_DESTINATION_REFUSED: &str =
    "save the destination's unsaved draft before replacing it";

pub(crate) async fn dispatch(worker: &HostWorker<'_>, command: Command) -> Option<HostReply> {
    let services = worker.services;
    let clipboard = worker.clipboard;
    let read_clipboard = worker.read_clipboard;
    let integrations = worker.integrations;
    let terminals = integrations.terminals.as_ref();
    match command {
        Command::EditorContextMenu(_)
        | Command::EditorRichCopy { .. }
        | Command::FormatEditorInput { .. }
        | Command::RenameEditor { .. }
        | Command::CodeActions { .. } => None,
        Command::RunEditorText(request) => Some(HostReply::Editor(Reply::EditorTerminalTarget(
            crate::editor_context_menu::terminal_target(services, *request).await,
        ))),
        Command::WriteEditorText(delivery) => {
            let result = async {
                let id = delivery.session(services).ok_or_else(|| {
                    AppError::NotFound("native editor terminal target is gone".into())
                })?;
                let session = terminals
                    .and_then(|terminals| terminals.tabs.hub().get(&id))
                    .filter(|session| {
                        session.metadata().project_id() == &delivery.project
                            && !session.is_finished()
                            && session.failure().is_none()
                    })
                    .ok_or_else(|| {
                        AppError::NotFound("native editor terminal session is unavailable".into())
                    })?;
                session.write_raw(services, delivery.payload).await
            }
            .await;
            result.err().map(HostReply::Failed)
        }
        Command::EditorClipboard(request) => {
            let owner = request.clone();
            let state = services.state.clone();
            let writer = clipboard.clone();
            let reader = read_clipboard.clone();
            let html_writer = worker.integrations.html_clipboard.clone();
            let result = services
                .tasks
                .run_blocking_result("native-editor-menu-clipboard", move || {
                    if state.is_shutting_down()
                        || owner.is_cancelled()
                        || !owner.target.is_active(&state)
                    {
                        return Err(stopped());
                    }
                    let result = match &owner.operation {
                        crate::editor_context_menu::ClipboardOperation::Copy(text)
                        | crate::editor_context_menu::ClipboardOperation::Cut(text) => {
                            writer(&text.text)?;
                            None
                        }
                        crate::editor_context_menu::ClipboardOperation::CopyHtml { text, html } => {
                            html_writer(html, &text.text)?;
                            None
                        }
                        crate::editor_context_menu::ClipboardOperation::Paste => {
                            let text = reader()?;
                            if text.len() > taide_model::file::REFUSED_FILE_BYTES as usize {
                                return Err(AppError::InvalidArgument(
                                    "native editor clipboard budget exceeded".into(),
                                ));
                            }
                            Some(text)
                        }
                    };
                    if state.is_shutting_down() || owner.is_cancelled() {
                        return Err(stopped());
                    }
                    Ok(result)
                })
                .await;
            Some(HostReply::Editor(Reply::EditorClipboard {
                request,
                result,
            }))
        }
        Command::OpenDocumentationFile(request) => {
            Some(HostReply::Editor(Reply::DocumentationFileOpened {
                result: request.open(services).await,
            }))
        }
        Command::OpenSymbolLocation(request) => {
            let result = crate::symbol_location_host::open(services, &request).await;
            Some(HostReply::Editor(Reply::SymbolLocationOpened {
                request,
                result,
            }))
        }
        Command::ReadPeekModels { request, paths } => {
            let files = futures_util::future::join_all(paths.into_iter().map(|path| {
                let request = &request;
                async move {
                    if request.is_cancelled() {
                        return Err(AppError::NotFound("native peek request expired".into()));
                    }
                    let path = path
                        .to_str()
                        .ok_or_else(|| {
                            AppError::InvalidArgument("native peek path is invalid".into())
                        })?
                        .to_owned();
                    let plugins = services.plugin.clone();
                    let plugins_dir = services.state.paths.plugins_dir();
                    taide_runtime::file_actions::file_open(
                        &services.state,
                        &services.tasks,
                        path,
                        move || {
                            taide_plugin::service::language_overlays(
                                &taide_plugin::service::ensure_loaded(&plugins, &plugins_dir),
                            )
                        },
                    )
                    .await
                }
            }))
            .await;
            Some(HostReply::Editor(Reply::PeekModels { request, files }))
        }
        Command::ReadCompletionClipboard(request) => {
            let clipboard = read_clipboard.clone();
            let state = services.state.clone();
            let owner = request.clone();
            let result = services
                .tasks
                .run_blocking_result("native-editor-completion-clipboard", move || {
                    if state.is_shutting_down() || owner.is_cancelled() {
                        return Err(stopped());
                    }
                    let text = clipboard()?;
                    if text.len() > taide_model::file::REFUSED_FILE_BYTES as usize {
                        return Err(AppError::InvalidArgument(
                            "native completion clipboard budget exceeded".into(),
                        ));
                    }
                    if state.is_shutting_down() || owner.is_cancelled() {
                        return Err(stopped());
                    }
                    Ok(text)
                })
                .await;
            Some(HostReply::Editor(Reply::CompletionClipboard {
                request,
                result,
            }))
        }
        Command::MirrorDraft(job) => {
            let result = crate::persistence::write_mirror(services, job.clone()).await;
            Some(HostReply::Editor(Reply::DraftMirrored { job, result }))
        }
        Command::SaveTracked {
            path,
            snapshot,
            epoch,
            drafts,
        } => {
            let result = crate::file_sync::save_snapshot_replacing(
                services,
                path,
                snapshot.clone(),
                Some(epoch),
                Some(drafts),
            )
            .await;
            Some(HostReply::Editor(Reply::Saved { snapshot, result }))
        }
        Command::ObserveFile { path, document } => {
            let result = crate::file_sync::prepare_document(services, path.clone()).await;
            Some(HostReply::Editor(Reply::ObservedFile {
                document,
                path,
                result,
            }))
        }
        Command::ChooseDisk {
            path,
            document,
            revision,
            choice,
        } => {
            let result = crate::file_sync::prepare_document(services, path).await;
            Some(HostReply::Editor(Reply::DiskChosen {
                document,
                revision,
                choice,
                result,
            }))
        }
        Command::CleanupFileMirror {
            project,
            canonical,
            expected,
        } => match crate::file_sync::cleanup_mirror(services, project, canonical, expected).await {
            Ok(()) => None,
            Err(error) => Some(HostReply::Failed(error)),
        },
        Command::NewUntitled { project, pane } => {
            let result = async {
                integrations.flush_view_states(services).await?;
                layout_actions::layout_open_untitled(
                    services.events.as_ref(),
                    &services.state,
                    project,
                    Some(pane),
                )
                .await
            }
            .await;
            match result {
                Ok(_) => None,
                Err(error) => Some(HostReply::Failed(error)),
            }
        }
        Command::OpenUntitled(tab) => {
            let result = crate::untitled::prepare(services, tab.clone()).await;
            Some(HostReply::Editor(Reply::UntitledOpened { tab, result }))
        }
        Command::SaveUntitled {
            tab,
            destination,
            snapshot,
        } => {
            let result =
                crate::untitled::prepare_save(services, tab.clone(), destination, snapshot).await;
            Some(HostReply::Editor(Reply::UntitledSaved { tab, result }))
        }
        Command::SaveFileAs {
            project,
            pane,
            destination,
            snapshot,
        } => {
            let result = crate::save::save_copy(services, destination, snapshot).await;
            Some(HostReply::Editor(Reply::FileSavedAs {
                project,
                pane,
                result,
            }))
        }
        Command::CleanupUntitledMirror {
            project,
            tab,
            expected,
        } => match crate::untitled::cleanup_mirror(services, project, tab, expected).await {
            Ok(()) => None,
            Err(error) => Some(HostReply::Failed(error)),
        },
        Command::PruneMirrors(project) => {
            if let Err(error) = crate::mirror_sweep::prune(services, project).await {
                log::warn!("native mirror prune failed: {:?}", error.kind());
            }
            None
        }
        Command::SaveMissingDraft {
            tab,
            draft,
            destination,
        } => {
            let path = draft.mirror.path.clone();
            let result =
                crate::missing_draft::save(services, tab.clone(), draft, destination).await;
            Some(HostReply::Editor(Reply::MissingDraftSaved {
                tab,
                path,
                result,
            }))
        }
        Command::CloseTab { tab, discard } => {
            let result = async {
                integrations.flush_view_states(services).await?;
                let closed = crate::tabs::close(services, tab.clone(), discard).await?;
                crate::external_open::release_closed_tab(
                    services,
                    &integrations.wait_markers,
                    &closed.project,
                    &closed.tab,
                )
                .await;
                if let TabKind::Terminal { session_id, .. } = &closed.tab.kind
                    && let Some(terminals) = terminals
                {
                    terminals.tabs.close(session_id).await?;
                }
                Ok(closed)
            }
            .await;
            Some(HostReply::Editor(Reply::Closed { tab, result }))
        }
        Command::SaveMirroredTab(tab) => {
            let result = crate::tabs::save_mirrored(services, tab.clone()).await;
            Some(HostReply::Editor(Reply::MirrorSaved { tab, result }))
        }
        Command::OpenProblem {
            project,
            path,
            line,
            column,
            viewport,
        } => {
            let result = open_problem(services, project, None, path, line, column, viewport).await;
            Some(HostReply::Editor(Reply::ProblemOpened { result }))
        }
        Command::OpenMarker(request) => {
            let result = open_marker(services, &request).await;
            Some(HostReply::Editor(Reply::MarkerOpened {
                request: Box::new(request),
                result,
            }))
        }
        Command::OpenHistoryLocation(request) => {
            let result = super::navigation::open(services, &request).await;
            Some(HostReply::Editor(Reply::HistoryLocationOpened {
                request,
                result,
            }))
        }
        Command::OpenBreadcrumbFile {
            source,
            path,
            viewport,
        } => {
            let result = crate::breadcrumb_host::open(services, &source, path, viewport).await;
            Some(HostReply::Editor(Reply::BreadcrumbOpened { result }))
        }
        Command::OpenFileTab {
            project,
            pane,
            path,
            preview,
        } => {
            let result = async {
                integrations.flush_view_states(services).await?;
                open_file_tab(services, project, pane, path, preview).await
            }
            .await;
            result.err().map(HostReply::Failed)
        }
        Command::OpenFileToSide(request) => {
            let result = async {
                integrations.flush_view_states(services).await?;
                layout_actions::layout_open_tab_in_split(
                    services.events.as_ref(),
                    &services.state,
                    request,
                )
                .await
            }
            .await;
            match result {
                Ok(_) => None,
                Err(error) => Some(HostReply::Failed(error)),
            }
        }
        Command::OpenDocument(path) => {
            let plugins = services.plugin.clone();
            let plugins_dir = services.state.paths.plugins_dir();
            let opened = native_file_actions::open_document_file(
                &services.state,
                &services.tasks,
                path.clone(),
                move || {
                    taide_plugin::service::language_overlays(&taide_plugin::service::ensure_loaded(
                        &plugins,
                        &plugins_dir,
                    ))
                },
            )
            .await;
            let mut project = None;
            let result = match opened {
                Ok(opened) => {
                    project = opened.project_id.clone();
                    prepare_opened_document(&services.state, &services.tasks, opened).await
                }
                Err(error) => match crate::missing_draft::prepare(
                    &services.state,
                    &services.tasks,
                    path.clone(),
                )
                .await
                {
                    Ok(Some(prepared)) => {
                        return Some(HostReply::Editor(Reply::MissingDraft { path, prepared }));
                    }
                    Ok(None) => Err(error),
                    Err(missing_error) => Err(missing_error),
                },
            };
            Some(HostReply::Editor(Reply::Opened {
                path,
                project,
                result,
            }))
        }
        Command::Save { path, snapshot } | Command::AutoSave { path, snapshot } => {
            let result =
                crate::file_sync::save_snapshot(services, path, snapshot.clone(), None).await;
            Some(HostReply::Editor(Reply::Saved { snapshot, result }))
        }
        Command::SetDirty { tab, dirty } => {
            match layout_actions::layout_set_dirty(
                services.events.as_ref(),
                &services.state,
                tab,
                dirty,
            )
            .await
            {
                Ok(_) => None,
                Err(error) => Some(HostReply::Failed(error)),
            }
        }
    }
}

pub(super) async fn open_problem(
    services: &AppServices,
    project: ProjectId,
    pane: Option<PaneId>,
    path: String,
    line: u64,
    column: u64,
    viewport: eframe::egui::ViewportId,
) -> AppResult<crate::terminal_tabs::OpenedFileLink> {
    let max_position = u64::from(u32::MAX) + 1;
    if line == 0 || column == 0 || line > max_position || column > max_position {
        return Err(AppError::InvalidArgument(
            "native problem position is outside the LSP coordinate range".into(),
        ));
    }
    let title = std::path::Path::new(&path)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(&path)
        .to_owned();
    let layout = layout_actions::layout_open_tab(
        services.events.as_ref(),
        &services.state,
        project.clone(),
        TabKind::File { path: path.clone() },
        title,
        pane.clone(),
        true,
    )
    .await?;
    let pane = pane.unwrap_or_else(|| layout.focused_pane.clone());
    let tab = taide_layout::service::all_roots(&layout)
        .find_map(|root| taide_native_ui::snapshot::active_tab(root, &pane))
        .filter(|tab| matches!(&tab.kind, TabKind::File { path: candidate } if candidate == &path))
        .ok_or_else(|| AppError::NotFound("native problem target file is closed".into()))?
        .id
        .clone();
    Ok(crate::terminal_tabs::OpenedFileLink {
        project,
        pane,
        tab,
        path,
        line: line as f64,
        column: column as f64,
        viewport,
        layout,
    })
}

async fn open_marker(
    services: &AppServices,
    request: &crate::editor_problems::Request,
) -> AppResult<crate::editor_problems::Opened> {
    let source = services
        .state
        .layouts
        .read()
        .get(&request.project)
        .filter(|layout| request.source_is_active(layout))
        .cloned()
        .ok_or_else(|| {
            AppError::NotFound("native problem source editor is closed or inactive".into())
        })?;
    match &request.key {
        taide_native_editor::document::DocumentKey::File(path) => Ok(open_problem(
            services,
            request.project.clone(),
            Some(request.source_key.pane.clone()),
            path.to_string_lossy().into_owned(),
            request.line,
            request.column,
            request.viewport,
        )
        .await?
        .into()),
        taide_native_editor::document::DocumentKey::Untitled(tab) => {
            let (project, target) = {
                let layouts = services.state.layouts.read();
                let project = taide_layout::service::locate_project_with_tab(&layouts, tab)?;
                let target = layouts
                    .get(&project)
                    .cloned()
                    .ok_or_else(|| AppError::NotFound("native problem project is closed".into()))?;
                (project, target)
            };
            let is_untitled = taide_layout::service::all_roots(&target)
                .flat_map(crate::tabs::tabs_in)
                .any(|entry| entry.id == *tab && matches!(entry.kind, TabKind::Untitled { .. }));
            if !is_untitled || !request.allows_destination(&source, &project, &target, tab) {
                return Err(AppError::NotFound(
                    "native problem target is closed or belongs to another window".into(),
                ));
            }
            let layout = layout_actions::layout_activate_tab(
                services.events.as_ref(),
                &services.state,
                tab.clone(),
            )
            .await?;
            let pane = taide_layout::service::all_roots(&layout)
                .find_map(|root| {
                    taide_layout::service::find_tab(root, tab).map(|(pane, _)| pane.clone())
                })
                .ok_or_else(|| AppError::NotFound("native problem target is closed".into()))?;
            if project != request.project {
                taide_runtime::project_actions::project_activate(
                    services.events.as_ref(),
                    &services.state,
                    project.clone(),
                )
                .await?;
            }
            Ok(crate::editor_problems::Opened {
                project,
                pane,
                tab: tab.clone(),
                key: request.key.clone(),
                viewport: request.viewport,
                layout,
            })
        }
        taide_native_editor::document::DocumentKey::AppFile(_) => Err(AppError::InvalidArgument(
            "native problem app-file navigation is not supported".into(),
        )),
        taide_native_editor::document::DocumentKey::Virtual(_) => Err(AppError::InvalidArgument(
            "native problem virtual-document navigation is not supported".into(),
        )),
    }
}

impl NativeApplication {
    pub(crate) fn apply_editor_reply(&mut self, context: &egui::Context, reply: Reply) {
        match reply {
            Reply::PeekModels { request, files } => {
                if self.closing.is_none() && self.editor_state.editor_locations.is_current(&request)
                {
                    for file in files.into_iter().flatten() {
                        let Ok((owner, _)) =
                            taide_infra::root_guard::resolve_owning_project_or_cli_opened(
                                &self.services.state.projects.read(),
                                &self.services.state.cli_opened_paths.read(),
                                std::path::Path::new(&file.path),
                            )
                        else {
                            continue;
                        };
                        if request.mode == taide_native_editor::symbol_locations::Mode::Hover
                            && !request.describes(&self.store, true)
                        {
                            continue;
                        }
                        match self.editor_state.peek_models.admit(
                            &mut self.store,
                            file,
                            Instant::now(),
                        ) {
                            Ok(Some(document)) => {
                                self.editor_state.peek_models.associate(document, owner)
                            }
                            Ok(None) => {}
                            Err(error) => self
                                .failure_log
                                .warn(format!("native peek model failed: {error:?}")),
                        }
                    }
                    self.find_peek_drafts();
                    context.request_repaint();
                }
            }
            Reply::SymbolLocationOpened { request, result } => {
                if self.closing.is_none()
                    && self.editor_state.editor_locations.is_current_open(&request)
                    && request.source.describes(&self.store, true)
                {
                    self.editor_state
                        .editor_locations
                        .cancel_open(request.source.source);
                    match result {
                        Ok(opened)
                            if crate::editor_problems::reply_is_current(
                                &opened,
                                &self.services.state.layouts.read(),
                            ) =>
                        {
                            self.controller.apply_layouts(HashMap::from([(
                                opened.project.clone(),
                                opened.layout.clone(),
                            )]));
                            self.reveals.queue(
                                &opened,
                                &self.services.state.layouts.read(),
                                Instant::now(),
                            );
                            self.editor_state.editor_locations.queue_navigation(
                                &opened,
                                request.target.clone(),
                                Instant::now(),
                            );
                            if request.keep_peek {
                                self.editor_state.editor_locations.rehome(
                                    request.source.source,
                                    &opened,
                                    Instant::now(),
                                );
                            } else if !request.side {
                                self.editor_state
                                    .editor_locations
                                    .close(request.source.source);
                            }
                            context.request_repaint_after(crate::editor_reveal::REVEAL_TTL);
                        }
                        Ok(_) => {}
                        Err(error) => self.report(&error),
                    }
                }
            }
            Reply::ProblemOpened { result } => self.apply_file_link_reply(context, result),
            Reply::HistoryLocationOpened { request, result } => {
                self.apply_history_location_reply(context, *request, result)
            }
            Reply::DocumentationFileOpened { result } | Reply::BreadcrumbOpened { result } => {
                self.apply_current_file_link_reply(context, result)
            }
            Reply::MarkerOpened { request, result } => {
                let owns_source = !matches!(
                    request.key,
                    taide_native_editor::document::DocumentKey::Untitled(_)
                ) || self
                    .services
                    .state
                    .layouts
                    .read()
                    .get(&request.project)
                    .is_some_and(|layout| request.source_is_owned(layout));
                if !owns_source {
                    self.editor_state.editor_problems.failed(&request);
                } else if self.closing.is_none()
                    && !self.services.state.is_shutting_down()
                    && self
                        .editor_state
                        .editor_problems
                        .accepts(&request, &self.store)
                {
                    match result {
                        Ok(opened)
                            if crate::editor_problems::document_reply_is_current(
                                &opened,
                                &self.services.state.layouts.read(),
                            ) =>
                        {
                            match self.editor_state.editor_problems.opened(
                                &request,
                                &opened,
                                &mut self.store,
                                &self.editor_state.lsp_diagnostics,
                            ) {
                                Ok(true) => {
                                    self.controller.apply_layouts(HashMap::from([(
                                        opened.project,
                                        opened.layout,
                                    )]));
                                    context.request_repaint();
                                }
                                Ok(false) => {}
                                Err(error) => self
                                    .failure_log
                                    .warn(format!("native problem marker open failed: {error:?}")),
                            }
                        }
                        Ok(_) => self.editor_state.editor_problems.failed(&request),
                        Err(error) => {
                            self.editor_state.editor_problems.failed(&request);
                            self.report(&error);
                        }
                    }
                }
            }
            Reply::EditorClipboard { request, result } => {
                if self.closing.is_none()
                    && !self.services.state.is_shutting_down()
                    && request.target.is_active(&self.services.state)
                    && self
                        .editor_state
                        .editor_clipboard
                        .finish(&request, &self.store)
                {
                    match result {
                        Ok(text) => {
                            if let Err(error) = self.apply_editor_menu_clipboard(&request, text) {
                                self.report(&error);
                            }
                        }
                        Err(error) => self.report(&error),
                    }
                }
            }
            Reply::CompletionClipboard { request, result } => {
                let active = self
                    .services
                    .state
                    .layouts
                    .read()
                    .get(&request.project)
                    .is_some_and(|layout| {
                        self.active_window_scope(|scope| request.is_active(layout, scope))
                            .is_some()
                    });
                if self.closing.is_none()
                    && active
                    && !self.services.state.is_shutting_down()
                    && self.editor_state.editor_completion.is_current(&request)
                    && request.describes(&self.store)
                {
                    match result {
                        Ok(text) => {
                            self.editor_state.editor_completion.accept_clipboard(
                                &self.store,
                                &request,
                                text,
                            );
                        }
                        Err(error) => {
                            self.editor_state.editor_completion.close(request.source);
                            self.report(&error);
                        }
                    }
                }
            }
            Reply::EditorTerminalTarget(result) => match result {
                Ok(delivery)
                    if self.closing.is_none() && delivery.session(&self.services).is_some() =>
                {
                    self.editor_state.editor_terminal_writes.push(delivery)
                }
                Ok(_) => {}
                Err(error) => self.report(&error),
            },
            Reply::DraftMirrored { job, result } => {
                self.editor_state.persistence.mirror_finished(
                    &job,
                    result.as_ref().is_ok_and(|applied| *applied),
                    Instant::now(),
                );
                if let Err(error) = result {
                    log::warn!("native draft mirror failed: {error}");
                }
            }
            Reply::ObservedFile {
                document,
                path,
                result,
            } => {
                self.editor_state.observing_files.remove(&document);
                if self
                    .store
                    .documents()
                    .snapshot(document)
                    .map(|snapshot| snapshot.key)
                    != Ok(taide_native_editor::document::DocumentKey::File(
                        path.into(),
                    ))
                {
                    return;
                }
                let paths = self
                    .files
                    .iter()
                    .filter(|(_, file)| file.id == document)
                    .map(|(path, _)| path.clone())
                    .collect::<Vec<_>>();
                let prepared = match result {
                    Ok(prepared) => prepared,
                    Err(_) if self.is_unsaved_without_folder(document) => {
                        self.editor_state.persistence.disable_auto_save(document);
                        self.editor_state.homeless_documents.insert(document);
                        return;
                    }
                    Err(error) => {
                        if error.kind() == taide_model::error::AppErrorKind::NotFound {
                            self.editor_state.persistence.disable_auto_save(document);
                        }
                        for path in paths {
                            self.editor_state.failed.insert(path, error.clone());
                        }
                        return;
                    }
                };
                match prepared.commit_observation(&mut self.store, document) {
                    Ok(_) => {
                        self.editor_state.homeless_documents.remove(&document);
                        for path in &paths {
                            self.editor_state.failed.remove(path);
                        }
                        let dirty = self
                            .store
                            .documents()
                            .snapshot(document)
                            .is_ok_and(|snapshot| snapshot.dirty);
                        if !dirty {
                            self.editor_state.persistence.settled(document);
                        }
                        let tabs = self
                            .store
                            .views()
                            .for_document(document)
                            .map(|view| view.key.tab.clone())
                            .collect::<Vec<_>>();
                        for tab in tabs {
                            self.submit(HostCommand::Editor(Command::SetDirty { tab, dirty }));
                        }
                    }
                    Err(error) => {
                        self.failure_log.warn(format!(
                            "native file observation failed: {:?}",
                            error.kind()
                        ));
                    }
                }
            }
            Reply::DiskChosen {
                document,
                revision,
                choice,
                result,
            } => {
                self.editor_state.pending_disk_choice = None;
                match result.and_then(|prepared| {
                    prepared.commit_disk_choice(
                        &mut self.store,
                        document,
                        revision,
                        choice,
                        self.services.events.as_ref(),
                    )
                }) {
                    Ok(committed) => {
                        let homes = self.draft_projects(document);
                        if choice == DiskChoice::ViewDisk {
                            self.editor_state.persistence.settled(document);
                        }
                        let tabs = self
                            .store
                            .views()
                            .for_document(document)
                            .map(|view| view.key.tab.clone())
                            .collect::<Vec<_>>();
                        for tab in tabs {
                            self.editor_state.restore_notices.remove(&tab);
                        }
                        if choice == DiskChoice::ViewDisk {
                            for (project, expected) in committed.drafts {
                                if homes.contains(&project) {
                                    self.submit(HostCommand::Editor(Command::CleanupFileMirror {
                                        project,
                                        canonical: committed.canonical.clone(),
                                        expected,
                                    }));
                                } else if expected.is_some() {
                                    self.mark_unrestored_draft(document, &project);
                                }
                            }
                        }
                    }
                    Err(error) => self
                        .failure_log
                        .warn(format!("native disk choice failed: {:?}", error.kind())),
                }
            }
            Reply::UntitledOpened { tab, result } => {
                self.editor_state.untitled_loading.remove(&tab);
                match result.and_then(|prepared| {
                    let project = prepared.project.clone();
                    prepared
                        .commit(&mut self.store)
                        .map(|id| UntitledDocument { id, project })
                }) {
                    Ok(document) => {
                        let dirty = self
                            .store
                            .documents()
                            .snapshot(document.id)
                            .is_ok_and(|snapshot| snapshot.dirty);
                        self.editor_state.untitled_failed.remove(&tab);
                        self.untitled.insert(tab.clone(), document);
                        self.submit(HostCommand::Editor(Command::SetDirty { tab, dirty }));
                    }
                    Err(error) => {
                        self.editor_state.untitled_failed.insert(tab, error);
                    }
                }
            }
            Reply::UntitledSaved { tab, result } => {
                self.editor_state.saving_untitled = None;
                match result.and_then(|prepared| prepared.commit(&mut self.store)) {
                    Ok(converted) => {
                        self.editor_state.persistence.settled(converted.document);
                        self.editor_state
                            .pending_dirty
                            .remove(&converted.source_tab);
                        self.editor_state
                            .pending_dirty
                            .insert(converted.file_tab.clone(), !converted.clean);
                        self.untitled.remove(&converted.source_tab);
                        self.editor_state
                            .untitled_failed
                            .remove(&converted.source_tab);
                        self.editor_state
                            .untitled_loading
                            .remove(&converted.source_tab);
                        if let Some(previous) = converted.merged_document {
                            self.editor_state.draft_homes.forget_document(previous);
                            self.editor_state.persistence.settled(previous);
                            self.editor_state.last_edited_views.remove(&previous);
                            for file in self.files.values_mut().filter(|file| file.id == previous) {
                                file.id = converted.document;
                            }
                        }
                        let project = taide_infra::root_guard::resolve_owning_project(
                            &self.services.state.projects.read(),
                            &converted.canonical,
                        )
                        .ok()
                        .map(|(project, _)| project);
                        if let Some(project) = &project {
                            self.editor_state.draft_homes.keep(
                                converted.document,
                                project,
                                Some(project.clone()),
                            );
                        }
                        if let Some(path) = converted.canonical.to_str() {
                            self.files.insert(
                                path.into(),
                                FileDocument {
                                    id: converted.document,
                                    project,
                                },
                            );
                            self.editor_state.failed.remove(path);
                            self.editor_state.loading.remove(path);
                        }
                        self.editor_state.focused = None;
                        let file_tab = self
                            .services
                            .state
                            .layouts
                            .read()
                            .values()
                            .flat_map(taide_layout::service::all_roots)
                            .flat_map(crate::tabs::tabs_in)
                            .find(|candidate| candidate.id == converted.file_tab)
                            .cloned();
                        if let Some(pending) = self
                            .editor_state
                            .pending_tab_close
                            .as_mut()
                            .filter(|pending| pending.tab.id == tab)
                            && let Some(file_tab) = file_tab
                        {
                            pending.tab = file_tab;
                            pending.phase = if converted.clean {
                                TabClosePhase::Ready { discard: false }
                            } else {
                                TabClosePhase::Confirm
                            };
                        }
                        self.submit(HostCommand::Editor(Command::CleanupUntitledMirror {
                            project: converted.project,
                            tab: converted.source_tab,
                            expected: converted.mirror,
                        }));
                    }
                    Err(error) => {
                        if let Some(document) = self.untitled.get(&tab) {
                            self.editor_state.persistence.submission_failed(document.id);
                        }
                        self.report(&error);
                        self.abandon_tab_close(&tab);
                    }
                }
            }
            Reply::FileSavedAs {
                project,
                pane,
                result,
            } => match result {
                Ok(saved) => {
                    let key =
                        taide_native_editor::document::DocumentKey::File(saved.canonical.clone());
                    if let Some(document) = self.store.documents().find(&key)
                        && let Err(error) =
                            self.store
                                .refresh_clean_file(document, &saved.canonical, saved.opened)
                    {
                        self.failure_log
                            .warn(format!("native saved copy refresh failed: {error:?}"));
                    }
                    if let Some(path) = saved.canonical.to_str() {
                        self.submit(HostCommand::Editor(Command::OpenFileTab {
                            project,
                            pane: Some(pane),
                            path: path.into(),
                            preview: false,
                        }));
                    }
                }
                Err(error) => self.report(&error),
            },
            Reply::MissingDraft { path, prepared } => {
                self.editor_state.loading.remove(&path);
                self.editor_state.loading_file_tabs.remove(&path);
                match prepared.commit() {
                    Ok(draft) => {
                        self.editor_state.failed.remove(&path);
                        self.editor_state.missing_drafts.insert(path.clone(), draft);
                        let tabs = self.controller.snapshot().layouts.values()
                            .flat_map(taide_layout::service::all_roots).flat_map(crate::tabs::tabs_in)
                            .filter(|tab| matches!(&tab.kind, TabKind::File { path: tab_path } if tab_path == &path))
                            .map(|tab| tab.id.clone()).collect::<Vec<_>>();
                        for tab in tabs {
                            self.submit(HostCommand::Editor(Command::SetDirty {
                                tab,
                                dirty: true,
                            }));
                        }
                    }
                    Err(error) => {
                        self.editor_state.failed.insert(path, error);
                    }
                }
            }
            Reply::MissingDraftSaved { tab, path, result } => {
                self.editor_state.saving_missing_draft = None;
                match result {
                    Ok(saved) => {
                        let key = taide_native_editor::document::DocumentKey::File(
                            saved.destination.clone(),
                        );
                        if let Some(document) = self.store.documents().find(&key)
                            && let Err(error) = self.store.refresh_clean_file(
                                document,
                                &saved.destination,
                                saved.opened,
                            )
                        {
                            self.failure_log
                                .warn(format!("native saved draft refresh failed: {error:?}"));
                        }
                        let paths = self
                            .editor_state
                            .missing_drafts
                            .iter()
                            .filter(|(_, draft)| draft.canonical == saved.source)
                            .map(|(path, _)| path.clone())
                            .collect::<Vec<_>>();
                        for path in paths {
                            self.editor_state.missing_drafts.remove(&path);
                            self.editor_state.failed.remove(&path);
                            self.editor_state.loading.remove(&path);
                        }
                        self.editor_state.failed.remove(&path);
                        if let Some(pending) = self
                            .editor_state
                            .pending_tab_close
                            .as_mut()
                            .filter(|pending| pending.tab.id == tab)
                        {
                            pending.phase = TabClosePhase::Ready { discard: false };
                        }
                    }
                    Err(error) => {
                        self.report(&error);
                        self.abandon_tab_close(&tab);
                        if self.closing.is_none()
                            && !self.services.state.is_shutting_down()
                            && self.editor_state.missing_drafts.contains_key(&path)
                            && self.editor_state.loading.insert(path.clone())
                        {
                            self.editor_state
                                .loading_file_tabs
                                .insert(path.clone(), tab.clone());
                            if !self
                                .submit(HostCommand::Editor(Command::OpenDocument(path.clone())))
                            {
                                self.editor_state.loading.remove(&path);
                                self.editor_state.loading_file_tabs.remove(&path);
                            }
                        }
                    }
                }
            }
            Reply::Closed { tab, result } => {
                let approved = self
                    .editor_state
                    .pending_tab_close
                    .as_ref()
                    .filter(|pending| pending.tab.id == tab)
                    .and_then(|pending| pending.approved_discard);
                let mut batch = if self
                    .editor_state
                    .pending_tab_close
                    .as_ref()
                    .is_some_and(|pending| pending.tab.id == tab)
                {
                    self.editor_state
                        .pending_tab_close
                        .take()
                        .and_then(|pending| pending.batch)
                } else {
                    None
                };
                match result {
                    Ok(closed) => {
                        self.editor_state.restore_notices.remove(&tab);
                        self.editor_state.pending_dirty.remove(&tab);
                        if let Err(error) = self.release_tab(closed, approved) {
                            self.failure_log
                                .warn(format!("native closed tab release failed: {error}"));
                        }
                    }
                    Err(AppError::NotFound(_)) if batch.is_some() => (),
                    Err(error) => self.report_close_failure(batch.as_mut(), &error),
                }
                if let Some(batch) = batch {
                    self.advance_close_batch(batch);
                }
            }
            Reply::MirrorSaved { tab, result } => match result {
                Ok(()) => {
                    self.settle_saved_draft(&tab);
                    self.submit(HostCommand::Editor(Command::SetDirty {
                        tab: tab.clone(),
                        dirty: false,
                    }));
                    if let Some(pending) = self
                        .editor_state
                        .pending_tab_close
                        .as_mut()
                        .filter(|pending| pending.tab.id == tab)
                    {
                        pending.phase = TabClosePhase::Ready { discard: false };
                    }
                }
                Err(error) => {
                    self.report(&error);
                    self.abandon_tab_close(&tab);
                }
            },
            Reply::Opened {
                path,
                project,
                result,
            } => {
                self.editor_state.loading.remove(&path);
                let source_tab = self.editor_state.loading_file_tabs.remove(&path);
                let tab_project = source_tab.as_ref().and_then(|tab| self.tab_project(tab));
                match result.and_then(|prepared| {
                    self.prepare_tab_draft(prepared, tab_project.as_ref())
                        .commit_file(&mut self.store)
                }) {
                    Ok(taide_native_ui::document_admission::CommittedFile::Document(committed)) => {
                        self.editor_state.failed.remove(&path);
                        self.editor_state.refused.remove(&path);
                        self.editor_state.peek_models.adopt(committed.document);
                        self.editor_state.missing_drafts.remove(&path);
                        if let Some(owner) = tab_project.as_ref().or(committed.home.as_ref()) {
                            self.settle_tab_draft(owner, &committed);
                        }
                        if let Some(conflict) = committed.restored_conflict
                            && let Some(tab) = source_tab
                        {
                            self.editor_state.restore_notices.insert(
                                tab,
                                if conflict {
                                    BannerVariant::MirrorRestoredConflict
                                } else {
                                    BannerVariant::MirrorRestored
                                },
                            );
                        }
                        self.files.insert(
                            path,
                            FileDocument {
                                id: committed.document,
                                project,
                            },
                        );
                        let dirty = self.is_unsaved_document(committed.document);
                        let draft_homes = &self.editor_state.draft_homes;
                        let tabs = self.controller.snapshot().layouts.iter()
                            .filter(|(project, _)| dirty || !draft_homes.is_due(committed.document, project, || dirty))
                            .flat_map(|(_, layout)| taide_layout::service::all_roots(layout).flat_map(crate::tabs::tabs_in))
                            .filter(|tab| matches!(&tab.kind, TabKind::File { path: tab_path } if self.files.get(tab_path).is_some_and(|file| file.id == committed.document)))
                            .map(|tab| tab.id.clone()).collect::<Vec<_>>();
                        for tab in tabs {
                            self.submit(HostCommand::Editor(Command::SetDirty { tab, dirty }));
                        }
                    }
                    Ok(taide_native_ui::document_admission::CommittedFile::Refused) => {
                        self.editor_state.failed.remove(&path);
                        self.editor_state.missing_drafts.remove(&path);
                        self.editor_state.refused.insert(path);
                    }
                    Err(error) => {
                        let loaded = self.files.get(&path).map(|file| file.id);
                        if let (Some(document), Some(project)) = (loaded, &tab_project) {
                            self.editor_state.draft_homes.give_up(document, project);
                            self.failure_log
                                .warn(format!("native tab draft was not read: {:?}", error.kind()));
                            return;
                        }
                        self.editor_state.refused.remove(&path);
                        self.editor_state.failed.insert(path, error);
                    }
                }
            }
            Reply::Saved { snapshot, result } => {
                let document = snapshot.document();
                let was_saved = result.is_ok();
                if was_saved {
                    self.reconcile_lsp();
                    if let Some(lsp) = &self.editor_state.lsp
                        && let Err(error) = lsp.saved(document)
                    {
                        log::warn!("native save notification failed: {error}");
                    }
                    for (path, file) in &self.files {
                        if file.id == document
                            && let Some(project) = &file.project
                        {
                            self.git_state
                                .cache
                                .invalidate(project, &Invalidation::file(path.clone()));
                        }
                    }
                }
                let key = snapshot.key().clone();
                match result.and_then(|file| {
                    self.store
                        .mark_saved(snapshot, Some(file.modified_ms))
                        .map_err(editor_error)?;
                    let taide_native_editor::document::DocumentKey::File(canonical) = key else {
                        return Err(editor_error(
                            taide_native_editor::document::EditorError::InvalidIdentity,
                        ));
                    };
                    self.store
                        .observe_file(document, &canonical, file)
                        .map_err(editor_error)?;
                    self.store
                        .documents()
                        .snapshot(document)
                        .map(|snapshot| !snapshot.dirty)
                        .map_err(editor_error)
                }) {
                    Ok(clean) => {
                        self.editor_state.deleted_documents.remove(&document);
                        let tabs: Vec<_> = self
                            .store
                            .views()
                            .for_document(document)
                            .map(|view| view.key.tab.clone())
                            .collect();
                        let dirty = self
                            .store
                            .documents()
                            .snapshot(document)
                            .is_ok_and(|snapshot| snapshot.dirty);
                        for tab in tabs {
                            self.editor_state.restore_notices.remove(&tab);
                            self.submit(HostCommand::Editor(Command::SetDirty { tab, dirty }));
                        }
                        let is_own_draft_left = self
                            .editor_state
                            .pending_tab_close
                            .as_ref()
                            .and_then(|pending| self.file_tab_document(&pending.tab.id))
                            .is_some_and(|(shown, project, _)| {
                                shown == document
                                    && self.editor_state.draft_homes.is_held(document, &project)
                            });
                        if clean && is_own_draft_left {
                            self.abandon_document_close(document);
                        }
                        if let Some(pending) = self.editor_state.pending_tab_close.as_mut()
                            && matches!(pending.phase, TabClosePhase::Saving(Some(id)) if id == document)
                        {
                            if clean {
                                pending.phase = TabClosePhase::Ready { discard: false };
                            } else {
                                pending.phase = TabClosePhase::Confirm;
                                self.failure_log
                                    .warn("native document changed during close save".into());
                            }
                        }
                    }
                    Err(error) => {
                        self.report(&error);
                        self.abandon_document_close(document);
                    }
                }
                if let Ok(snapshot) = self.store.documents().snapshot(document) {
                    let mirror = self.draft_project(document).is_some();
                    let auto_save = if was_saved {
                        self.auto_save_delay(document)
                    } else {
                        Duration::ZERO
                    };
                    self.editor_state.persistence.save_finished(
                        document,
                        Instant::now(),
                        snapshot.dirty,
                        mirror,
                        auto_save,
                    );
                } else {
                    self.editor_state.persistence.settled(document);
                }
                self.finish_ide_saves(document, was_saved);
            }
        }
    }

    pub(crate) fn apply_editor_intent(
        &mut self,
        intent: Intent,
        context: &egui::Context,
        frame: &eframe::Frame,
        snapshot: &taide_native_ui::snapshot::ShellSnapshot,
        command_context: &CommandContext,
        keymap_documents: &HashMap<TabId, DocumentId>,
    ) {
        match intent {
            Intent::EditDocument { tab, edit } => {
                if edit == DocumentEdit::RunSelectedText {
                    let project = command_context.active_project.as_ref();
                    let owner = project
                        .and_then(|project| {
                            crate::symbol_sidebar::window_tree(
                                project,
                                snapshot.layouts.get(project)?,
                                &self.shell.scope,
                            )
                        })
                        .and_then(|(_, pane)| {
                            self.store.views().find(&ViewKey {
                                window: WINDOW_LABEL.into(),
                                pane: pane.clone(),
                                tab: tab.clone(),
                            })
                        });
                    if let Some(owner) = owner {
                        match crate::editor_context_menu::Request::run_selected_text(
                            context,
                            &self.store,
                            owner,
                            project,
                            &self.shell.scope,
                        ) {
                            Ok(request) => {
                                self.submit(HostCommand::Editor(Command::EditorContextMenu(
                                    request,
                                )));
                            }
                            Err(error) => self.report(&editor_error(error)),
                        }
                    }
                    return;
                }
                self.editor_state.document_edits.push((tab, edit));
                context.request_repaint();
            }
            Intent::ChooseIndentation { tab, command } => {
                let focused = self
                    .commands_state
                    .palette
                    .source_focus()
                    .filter(|_| self.commands_state.palette.is_open())
                    .or_else(|| context.memory(|memory| memory.focused()));
                let source = focused
                    .and_then(|id| {
                        self.editor_state
                            .editor_keymap_targets
                            .get(&(context.viewport_id(), id))
                    })
                    .and_then(|(source, _)| {
                        let owner = self
                            .editor_state
                            .editor_locations
                            .preview_owner(*source)
                            .unwrap_or(*source);
                        let owner = self.store.views().get(owner)?;
                        (owner.key.tab == tab)
                            .then(|| self.store.views().get(*source).map(|view| view.document))
                            .flatten()
                    })
                    .or_else(|| keymap_documents.get(&tab).copied());
                let configuration = crate::presentation_refresh::indent_configuration(
                    &self.services.state.settings.read(),
                );
                match source.map(|document| {
                    crate::editor_indentation::Request::new(
                        &mut self.store,
                        document,
                        configuration,
                        command,
                    )
                }) {
                    Some(Ok((request, current_size))) => {
                        self.indentation_request = Some(request);
                        self.commands_state.palette.open_indentation(
                            context,
                            current_size,
                            configuration.defaults.tab_size,
                        );
                    }
                    result => {
                        self.indentation_request = None;
                        self.commands_state.palette.dismiss(context);
                        if let Some(Err(error)) = result {
                            self.failure_log
                                .warn(format!("native indentation request failed: {error:?}"));
                        }
                    }
                }
            }
            Intent::FoldDocument { tab, command } => {
                self.editor_state.fold_commands.push((tab, command));
                context.request_repaint();
            }
            Intent::NewUntitled { project, pane } => {
                self.submit(HostCommand::Editor(Command::NewUntitled { project, pane }));
            }
            Intent::FormatEditor { tab, command } => {
                self.request_editor_formatting(
                    context,
                    &tab,
                    keymap_documents.get(&tab).copied(),
                    command,
                    None,
                );
                context.request_repaint();
            }
            Intent::CodeActions { tab, command } => {
                self.request_editor_code_actions(
                    context,
                    &tab,
                    keymap_documents.get(&tab).copied(),
                    command,
                    None,
                );
                context.request_repaint();
            }
            Intent::RenameEditor { tab } => {
                self.request_editor_rename(
                    context,
                    &tab,
                    keymap_documents.get(&tab).copied(),
                    None,
                );
                context.request_repaint();
            }
            Intent::ToggleEditorStickyScroll => {
                self.editor_state.editor_sticky_scroll.toggle(
                    self.services
                        .state
                        .settings
                        .read()
                        .editor_sticky_scroll_enabled,
                );
                context.request_repaint();
            }
            Intent::UnicodeHighlight(command) => {
                self.editor_state
                    .surface
                    .unicode_highlight
                    .disable(context.viewport_id(), command);
                context.request_repaint();
            }
            Intent::FontZoom(command) => {
                let level = self
                    .editor_state
                    .surface
                    .font_zoom
                    .entry(context.viewport_id())
                    .or_default();
                *level = match command {
                    taide_native_ui::command_registry::FontZoom::In => level.saturating_add(1),
                    taide_native_ui::command_registry::FontZoom::Out => level.saturating_sub(1),
                    taide_native_ui::command_registry::FontZoom::Reset => 0,
                }
                .clamp(MIN_FONT_ZOOM, MAX_FONT_ZOOM);
                context.request_repaint();
            }
            Intent::ToggleInlineSuggestToolbar => {
                taide_native_ui::editor_inline_suggest_toolbar::toggle_always_shown(context);
                context.request_repaint();
            }
            Intent::ToggleTabFocusMode => {
                taide_native_ui::editor_surface::toggle_tab_focus_mode(context);
                context.request_repaint();
            }
            Intent::ToggleProblems { slot } => {
                self.editor_state.problems.toggle(&slot);
                context.request_repaint();
            }
            Intent::ShowOrFocusStandaloneColorPicker { tab } => {
                let Some((_, owner)) =
                    self.focused_editor_source(context, &tab, keymap_documents.get(&tab).copied())
                else {
                    return;
                };
                if let Err(error) = self.editor_state.surface.colors.show_or_focus_standalone(
                    context,
                    &mut self.store,
                    owner,
                    &self.services.tasks,
                ) {
                    self.failure_log
                        .warn(format!("native standalone color picker failed: {error:?}"));
                }
                context.request_repaint();
            }
            Intent::RequestSaveTab(tab) => {
                let document = keymap_documents.get(&tab).copied();
                self.request_tab_save(tab, document, frame);
            }
            Intent::RequestSaveTabAs(tab) => self.save_file_tab_as(&tab, frame),
            Intent::SaveAllTabs => self.save_all_file_tabs(frame),
            Intent::NavigateHistory { forward } => self.navigate_history(
                context,
                if forward {
                    crate::navigation_history::Direction::Forward
                } else {
                    crate::navigation_history::Direction::Back
                },
            ),
        }
    }

    pub(crate) fn intercept_editor_command(
        &mut self,
        command: HostCommand,
    ) -> ControlFlow<bool, HostCommand> {
        if let HostCommand::Editor(Command::EditorContextMenu(request)) = command {
            #[cfg(test)]
            let context = request.context.clone();
            let result = self.run_editor_context_menu(request);
            #[cfg(test)]
            context.data_mut(|data| {
                data.insert_temp(
                    egui::Id::new("native-editor-context-menu-result"),
                    format!("{result:?}"),
                )
            });
            return ControlFlow::Break(match result {
                Ok(handled) => handled,
                Err(error) => {
                    self.report(&error);
                    false
                }
            });
        }
        if let HostCommand::Editor(Command::EditorRichCopy {
            request,
            text,
            html,
        }) = command
        {
            if self.closing.is_some()
                || self.services.state.is_shutting_down()
                || !request.matches(&self.store)
                || !request.is_active(&self.services.state)
            {
                return ControlFlow::Break(false);
            }
            let clipboard = self.editor_state.editor_clipboard.begin(
                *request,
                crate::editor_context_menu::ClipboardOperation::CopyHtml { text, html },
            );
            let submitted = self.submit(HostCommand::Editor(Command::EditorClipboard(Box::new(
                clipboard.clone(),
            ))));
            if !submitted {
                self.editor_state
                    .editor_clipboard
                    .finish(&clipboard, &self.store);
            }
            return ControlFlow::Break(submitted);
        }
        if let HostCommand::Editor(Command::CodeActions {
            project,
            source,
            owner,
            command,
        }) = command
        {
            self.request_editor_code_actions_from_source(
                project,
                source,
                owner,
                crate::editor_code_actions::Invocation {
                    command,
                    automatic: false,
                },
            );
            return ControlFlow::Break(true);
        }
        if let HostCommand::Editor(Command::RenameEditor {
            project,
            source,
            owner,
        }) = command
        {
            self.request_editor_rename_from_source(project, source, owner);
            return ControlFlow::Break(true);
        }
        if let HostCommand::Editor(Command::FormatEditorInput {
            project,
            source,
            owner,
            input,
        }) = command
        {
            return ControlFlow::Break(
                self.request_editor_input_formatting(project, source, owner, input),
            );
        }
        ControlFlow::Continue(command)
    }

    pub(crate) fn prepare_editor_submission(
        &mut self,
        command: HostCommand,
    ) -> ControlFlow<bool, (HostCommand, Option<DocumentId>)> {
        if let HostCommand::Editor(Command::SetDirty { tab, dirty }) = command {
            if self.has_layout_tab(&tab) {
                self.editor_state.pending_dirty.insert(tab, dirty);
            }
            return ControlFlow::Break(true);
        }
        let command = match command {
            HostCommand::Editor(Command::SaveUntitled {
                tab,
                destination,
                snapshot,
            }) => {
                let document = snapshot.document();
                if self
                    .editor_state
                    .pending_format_saves
                    .contains_key(&document)
                {
                    return ControlFlow::Break(false);
                }
                let resumed = self.editor_state.resumed_save_epochs.remove(&document);
                if resumed.as_ref().is_some_and(|epoch| !epoch.is_current()) {
                    return ControlFlow::Break(false);
                }
                let current = self.store.documents().snapshot(document).ok();
                let should_format = self.services.state.settings.read().format_on_save;
                if resumed.is_none()
                    && should_format
                    && let Some(current) = current.filter(|current| {
                        current.key == *snapshot.key()
                            && current.revision == snapshot.revision()
                            && self.editor_state.editor_formatting.is_eligible(current)
                    })
                {
                    let options = match self.save_formatting_options(document) {
                        Ok(options) => options,
                        Err(error) => {
                            self.report_save_failure(error, false);
                            return ControlFlow::Break(false);
                        }
                    };
                    let Some(epoch) = self.editor_state.persistence.begin_save(document) else {
                        return ControlFlow::Break(false);
                    };
                    self.queue_native_save(
                        current,
                        PendingFormatSave::new(destination, false, epoch, Some(tab)),
                        options,
                    );
                    return ControlFlow::Break(true);
                }
                let snapshot = match self.prepare_untitled_cleanup(snapshot) {
                    Ok(snapshot) => snapshot,
                    Err(error) => {
                        self.report_save_failure(error, false);
                        return ControlFlow::Break(false);
                    }
                };
                HostCommand::Editor(Command::SaveUntitled {
                    tab,
                    destination,
                    snapshot,
                })
            }
            other => other,
        };
        let mut tracked_save = None;
        let (save, command) = match command {
            HostCommand::Editor(Command::Save { path, snapshot }) => {
                (Some((path, snapshot, false)), None)
            }
            HostCommand::Editor(Command::AutoSave { path, snapshot }) => {
                (Some((path, snapshot, true)), None)
            }
            other => (None, Some(other)),
        };
        let command = if let Some((path, snapshot, auto_save)) = save {
            let document = snapshot.document();
            if self
                .editor_state
                .pending_format_saves
                .contains_key(&document)
            {
                return ControlFlow::Break(false);
            }
            let (should_format, actions) = {
                let settings = self.services.state.settings.read();
                (
                    settings.format_on_save,
                    crate::lsp::SaveActionFlags {
                        fix_all: !auto_save && settings.fix_all_on_save,
                        organize_imports: !auto_save && settings.organize_imports_on_save,
                    },
                )
            };
            if !self
                .editor_state
                .resumed_save_epochs
                .contains_key(&document)
                && (should_format || actions.fix_all || actions.organize_imports)
                && self
                    .store
                    .documents()
                    .snapshot(document)
                    .is_ok_and(|current| current.dirty && !current.metadata.read_only)
                && (self.editor_state.lsp.is_some()
                    || should_format
                        && self
                            .store
                            .documents()
                            .snapshot(document)
                            .is_ok_and(|current| {
                                self.editor_state.editor_formatting.is_eligible(&current)
                            }))
            {
                self.reconcile_lsp();
                let Some(epoch) = self.editor_state.persistence.begin_save(document) else {
                    return ControlFlow::Break(false);
                };
                let options = match self.save_formatting_options(document) {
                    Ok(options) => options,
                    Err(_) => {
                        self.editor_state.persistence.submission_failed(document);
                        return ControlFlow::Break(false);
                    }
                };
                let current = match self.store.documents().snapshot(document) {
                    Ok(current)
                        if current.revision == snapshot.revision()
                            && &current.key == snapshot.key() =>
                    {
                        current
                    }
                    _ => {
                        self.editor_state.persistence.submission_failed(document);
                        return ControlFlow::Break(false);
                    }
                };
                let native = should_format
                    && self.editor_state.editor_formatting.is_eligible(&current)
                    && self
                        .editor_state
                        .lsp
                        .as_ref()
                        .is_none_or(|lsp| !lsp.has_save_formatter(&current));
                let mut pending =
                    PendingFormatSave::new(path.clone(), auto_save, epoch.clone(), None);
                if native && self.editor_state.lsp.is_none() {
                    self.queue_native_save(current, pending, options);
                    return ControlFlow::Break(true);
                }
                let result = self
                    .editor_state
                    .lsp
                    .as_ref()
                    .expect("save participation has a bridge")
                    .participate(
                        current.clone(),
                        (should_format && !native).then_some(options.clone()),
                        actions,
                    );
                match result {
                    Ok(()) => {
                        pending.native_options = native.then_some(options);
                        self.editor_state
                            .pending_format_saves
                            .insert(document, pending);
                        return ControlFlow::Break(true);
                    }
                    Err(error) => {
                        log::warn!("native save participation failed: {error}");
                        if native {
                            self.queue_native_save(current, pending, options);
                            return ControlFlow::Break(true);
                        }
                        self.editor_state
                            .resumed_save_epochs
                            .insert(document, epoch);
                    }
                }
            }
            let Some(epoch) = self
                .editor_state
                .resumed_save_epochs
                .remove(&document)
                .or_else(|| self.editor_state.persistence.begin_save(document))
            else {
                return ControlFlow::Break(false);
            };
            let view = self.save_view(document);
            let flags = {
                let settings = self.services.state.settings.read();
                taide_native_editor::save_cleanup::CleanupFlags {
                    trim_trailing_whitespace: settings.trim_trailing_whitespace_on_save,
                    insert_final_newline: settings.insert_final_newline_on_save,
                }
            };
            self.editor_state
                .editor_syntax
                .supply_save_cleanup(&mut self.store, document, flags);
            let prepared =
                match crate::save::prepare(&mut self.store, snapshot, view, flags, auto_save) {
                    Ok(Some(prepared)) => prepared,
                    Ok(None) => {
                        self.editor_state.persistence.settled(document);
                        for view in self.store.views().for_document(document) {
                            self.editor_state
                                .pending_dirty
                                .insert(view.key.tab.clone(), false);
                        }
                        return ControlFlow::Break(true);
                    }
                    Err(error) => {
                        self.editor_state.persistence.submission_failed(document);
                        self.report_save_failure(error, auto_save);
                        return ControlFlow::Break(false);
                    }
                };
            if prepared.changed {
                let mirror = self.draft_project(document).is_some();
                self.editor_state.persistence.changed(
                    document,
                    prepared.snapshot.revision(),
                    Instant::now(),
                    mirror,
                    Duration::ZERO,
                );
                let dirty = self
                    .store
                    .documents()
                    .snapshot(document)
                    .is_ok_and(|snapshot| snapshot.dirty);
                for view in self.store.views().for_document(document) {
                    self.editor_state
                        .pending_dirty
                        .insert(view.key.tab.clone(), dirty);
                }
            }
            tracked_save = Some(document);
            HostCommand::Editor(Command::SaveTracked {
                path,
                snapshot: prepared.snapshot,
                epoch,
                drafts: self.draft_projects(document),
            })
        } else if let Some(command) = command {
            command
        } else {
            return ControlFlow::Break(false);
        };
        ControlFlow::Continue((command, tracked_save))
    }
}

impl NativeApplication {
    fn save_view(&self, document: DocumentId) -> Option<ViewId> {
        self.editor_state
            .last_edited_views
            .get(&document)
            .copied()
            .filter(|view| {
                self.store
                    .views()
                    .get(*view)
                    .is_some_and(|view| view.document == document)
            })
            .or_else(|| {
                self.store
                    .views()
                    .for_document(document)
                    .find(|view| {
                        self.editor_state
                            .focused
                            .as_ref()
                            .is_some_and(|(pane, tab)| {
                                &view.key.pane == pane && &view.key.tab == tab
                            })
                    })
                    .map(|view| view.id)
            })
            .or_else(|| {
                self.store
                    .views()
                    .for_document(document)
                    .next()
                    .map(|view| view.id)
            })
    }

    pub(crate) fn focused_editor_source(
        &self,
        context: &egui::Context,
        tab: &TabId,
        fallback: Option<DocumentId>,
    ) -> Option<(ViewId, ViewId)> {
        let focused = self
            .commands_state
            .palette
            .source_focus()
            .filter(|_| self.commands_state.palette.is_open())
            .or_else(|| context.memory(|memory| memory.focused()));
        focused
            .and_then(|id| {
                self.editor_state
                    .editor_keymap_targets
                    .get(&(context.viewport_id(), id))
            })
            .and_then(|(source, _)| {
                let owner = self
                    .editor_state
                    .editor_locations
                    .preview_owner(*source)
                    .unwrap_or(*source);
                let owner_view = self.store.views().get(owner)?;
                (owner_view.key.tab == *tab && self.store.views().get(*source).is_some())
                    .then_some((*source, owner))
            })
            .or_else(|| {
                fallback.and_then(|document| {
                    self.store
                        .views()
                        .for_document(document)
                        .find(|view| view.key.tab == *tab)
                        .map(|view| (view.id, view.id))
                })
            })
    }

    pub(crate) fn request_editor_code_actions(
        &mut self,
        context: &egui::Context,
        tab: &TabId,
        fallback: Option<DocumentId>,
        command: taide_native_ui::editor_code_actions::Command,
        source: Option<(ViewId, ViewId)>,
    ) {
        let Some((source, owner)) =
            source.or_else(|| self.focused_editor_source(context, tab, fallback))
        else {
            return;
        };
        let snapshot = self.controller.snapshot();
        let Some(project) = snapshot.layouts.iter().find_map(|(project, layout)| {
            taide_layout::service::all_roots(layout)
                .any(|root| {
                    crate::tabs::tabs_in(root)
                        .iter()
                        .any(|candidate| candidate.id == *tab)
                })
                .then_some(project.clone())
        }) else {
            return;
        };
        self.request_editor_code_actions_from_source(
            project,
            source,
            owner,
            crate::editor_code_actions::Invocation {
                command,
                automatic: false,
            },
        );
    }

    pub(crate) fn request_editor_code_actions_from_source(
        &mut self,
        project: ProjectId,
        source: ViewId,
        owner: ViewId,
        invocation: crate::editor_code_actions::Invocation,
    ) {
        if self.closing.is_some() || self.is_exit_ready || self.services.state.is_shutting_down() {
            return;
        }
        if source != owner
            && self.editor_state.editor_locations.preview_owner(source) != Some(owner)
        {
            return;
        }
        let shell = self.controller.snapshot();
        if !self.store.views().get(owner).is_some_and(|owner| {
            shell.layouts.get(&project).is_some_and(|layout| {
                taide_layout::service::all_roots(layout).any(|root| {
                    taide_native_ui::snapshot::active_tab(root, &owner.key.pane)
                        .is_some_and(|tab| tab.id == owner.key.tab)
                })
            })
        }) {
            return;
        }
        self.reconcile_lsp();
        let Some(lsp) = &self.editor_state.lsp else {
            return;
        };
        match self.editor_state.editor_code_actions.begin(
            &self.store,
            project,
            source,
            owner,
            invocation,
            lsp,
        ) {
            Ok(true) if source == owner => self.editor_state.surface.message.close(source),
            Ok(true) => self.editor_state.editor_locations.messages.close(source),
            Ok(false) | Err(taide_native_editor::document::EditorError::ReadOnly) => (),
            Err(error) => self
                .failure_log
                .warn(format!("native code action request failed: {error:?}")),
        }
    }

    pub(crate) fn request_editor_rename(
        &mut self,
        context: &egui::Context,
        tab: &TabId,
        fallback: Option<DocumentId>,
        source: Option<(ViewId, ViewId)>,
    ) {
        let Some((source, owner)) =
            source.or_else(|| self.focused_editor_source(context, tab, fallback))
        else {
            return;
        };
        let snapshot = self.controller.snapshot();
        let Some(project) = snapshot.layouts.iter().find_map(|(project, layout)| {
            taide_layout::service::all_roots(layout)
                .any(|root| {
                    crate::tabs::tabs_in(root)
                        .iter()
                        .any(|candidate| candidate.id == *tab)
                })
                .then_some(project.clone())
        }) else {
            return;
        };
        self.request_editor_rename_from_source(project, source, owner);
    }

    pub(crate) fn request_editor_rename_from_source(
        &mut self,
        project: ProjectId,
        source: ViewId,
        owner: ViewId,
    ) {
        if self.closing.is_some() || self.is_exit_ready || self.services.state.is_shutting_down() {
            return;
        }
        if source != owner
            && self.editor_state.editor_locations.preview_owner(source) != Some(owner)
        {
            return;
        }
        let snapshot = self.controller.snapshot();
        let active = self.store.views().get(owner).is_some_and(|owner| {
            snapshot.layouts.get(&project).is_some_and(|layout| {
                taide_layout::service::all_roots(layout).any(|root| {
                    taide_native_ui::snapshot::active_tab(root, &owner.key.pane)
                        .is_some_and(|tab| tab.id == owner.key.tab)
                })
            })
        });
        if !active {
            return;
        }
        self.reconcile_lsp();
        let Some(lsp) = &self.editor_state.lsp else {
            return;
        };
        match self
            .editor_state
            .editor_rename
            .begin(&self.store, project, source, owner, lsp)
        {
            Ok(_) | Err(taide_native_editor::document::EditorError::ReadOnly) => (),
            Err(error) => self
                .failure_log
                .warn(format!("native rename request failed: {error:?}")),
        }
    }

    fn formatted_document(&mut self, document: DocumentId) {
        self.record_document_edit(document);
        self.reconcile_lsp();
    }

    fn record_document_edit(&mut self, document: DocumentId) {
        let Ok(snapshot) = self.store.documents().snapshot(document) else {
            return;
        };
        let auto_save = if self.is_document_shown(document) {
            self.auto_save_delay(document)
        } else {
            Duration::ZERO
        };
        self.editor_state.persistence.changed(
            document,
            snapshot.revision,
            Instant::now(),
            self.draft_project(document).is_some(),
            auto_save,
        );
        for view in self.store.views().for_document(document) {
            self.editor_state
                .pending_dirty
                .insert(view.key.tab.clone(), snapshot.dirty);
        }
    }

    fn is_document_shown(&self, document: DocumentId) -> bool {
        let layouts = self.services.state.layouts.read();
        self.store.views().for_document(document).any(|view| {
            layouts
                .values()
                .flat_map(taide_layout::service::all_roots)
                .filter_map(|root| taide_native_ui::snapshot::active_tab(root, &view.key.pane))
                .any(|tab| tab.id == view.key.tab)
        })
    }

    pub(crate) fn save_formatting_options(
        &mut self,
        document: DocumentId,
    ) -> Result<
        taide_lsp::native::protocol::lsp_types::FormattingOptions,
        taide_native_editor::document::EditorError,
    > {
        let configuration =
            crate::presentation_refresh::indent_configuration(&self.services.state.settings.read());
        let fallback = self.store.configure_indentation(document, configuration)?;
        let current = self.store.documents().snapshot(document)?;
        let indent = current.model_indentation(fallback).formatting_options();
        Ok(taide_lsp::native::protocol::lsp_types::FormattingOptions {
            tab_size: indent.tab_size,
            insert_spaces: indent.insert_spaces,
            ..Default::default()
        })
    }

    fn prepare_untitled_cleanup(
        &mut self,
        snapshot: taide_native_editor::store::SaveSnapshot,
    ) -> Result<taide_native_editor::store::SaveSnapshot, taide_native_editor::document::EditorError>
    {
        let document = snapshot.document();
        let current = self.store.documents().snapshot(document)?;
        if current.key != *snapshot.key() || current.revision != snapshot.revision() {
            return Err(taide_native_editor::document::EditorError::StaleRevision);
        }
        let settings = self.services.state.settings.read();
        let flags = taide_native_editor::save_cleanup::CleanupFlags {
            trim_trailing_whitespace: settings.trim_trailing_whitespace_on_save,
            insert_final_newline: settings.insert_final_newline_on_save,
        };
        drop(settings);
        let view = self.save_view(document);
        self.editor_state
            .editor_syntax
            .supply_save_cleanup(&mut self.store, document, flags);
        let result =
            taide_native_editor::save_cleanup::run(&mut self.store, document, view, flags, false)?;
        if result.changed {
            self.formatted_document(document);
        }
        self.store.save_snapshot(document)
    }

    fn queue_native_save(
        &mut self,
        snapshot: taide_native_editor::document::DocumentSnapshot,
        mut pending: PendingFormatSave,
        options: taide_lsp::native::protocol::lsp_types::FormattingOptions,
    ) {
        let document = snapshot.id;
        pending.native_options = None;
        pending.native_token = Some(
            self.editor_state
                .editor_formatting
                .begin_native_save(snapshot, options),
        );
        self.editor_state
            .pending_format_saves
            .insert(document, pending);
    }

    pub(crate) fn poll_native_formatting(&mut self) {
        for (request, result) in self
            .editor_state
            .editor_formatting
            .tick_native_saves(&self.store, &self.services.tasks)
        {
            if self
                .editor_state
                .pending_format_saves
                .get(&request.snapshot.id)
                .is_none_or(|pending| pending.native_token != Some(request.token))
            {
                continue;
            }
            let result = if self.services.state.settings.read().format_on_save {
                result.map(Some).map_err(|error| {
                    if error != taide_native_editor::document::EditorError::StaleRevision {
                        log::warn!("native JSON save formatter failed: {error:?}");
                    }
                    taide_lsp::native::Failure::StaleRevision
                })
            } else {
                Ok(None)
            };
            self.finish_formatted_save(request.snapshot, result);
        }
        for (request, result) in self
            .editor_state
            .editor_formatting
            .tick_native(&self.services.tasks)
        {
            if self.closing.is_some()
                || self.services.state.is_shutting_down()
                || !request.enabled(&self.services.state.settings.read())
            {
                self.editor_state.editor_formatting.reject(&request);
                continue;
            }
            let providers = self
                .editor_state
                .lsp
                .as_ref()
                .map(|lsp| lsp.formatting_request_providers(&request))
                .unwrap_or_default();
            match self.editor_state.editor_formatting.accept_native(
                &mut self.store,
                &request,
                providers,
                result,
            ) {
                Ok(true) => self.formatted_document(request.snapshot.id),
                Ok(false) => (),
                Err(error) => log::warn!("native JSON formatter edit failed: {error:?}"),
            }
        }
    }

    pub(crate) fn request_editor_formatting(
        &mut self,
        context: &egui::Context,
        tab: &TabId,
        fallback: Option<DocumentId>,
        command: taide_native_editor::formatting::Command,
        source: Option<(ViewId, ViewId)>,
    ) {
        let Some((source, owner)) =
            source.or_else(|| self.focused_editor_source(context, tab, fallback))
        else {
            return;
        };
        if !self
            .store
            .views()
            .get(owner)
            .is_some_and(|owner| owner.key.tab == *tab)
        {
            return;
        }
        let snapshot = self.controller.snapshot();
        let Some(project) = snapshot.layouts.iter().find_map(|(project, layout)| {
            crate::symbol_sidebar::window_tree(project, layout, &self.shell.scope)
                .into_iter()
                .flat_map(|(root, _)| crate::tabs::tabs_in(root))
                .any(|candidate| candidate.id == *tab)
                .then_some(project.clone())
        }) else {
            return;
        };
        let Some(document) = self.store.views().get(source).map(|source| source.document) else {
            return;
        };
        let configuration =
            crate::presentation_refresh::indent_configuration(&self.services.state.settings.read());
        let Ok(fallback) = self.store.configure_indentation(document, configuration) else {
            return;
        };
        self.reconcile_lsp();
        let providers = self
            .store
            .documents()
            .snapshot(document)
            .ok()
            .and_then(|snapshot| {
                self.editor_state
                    .lsp
                    .as_ref()
                    .map(|lsp| lsp.formatting_providers(&project, &snapshot, command))
            })
            .unwrap_or_default();
        match self.editor_state.editor_formatting.begin(
            &self.store,
            crate::editor_formatting::Target {
                project,
                source,
                owner,
            },
            command,
            fallback,
            providers,
        ) {
            Ok(Some(request)) if request.native => context.request_repaint(),
            Ok(Some(request)) => {
                if let Some(lsp) = &self.editor_state.lsp
                    && let Err(error) = lsp.format_editor(request.clone())
                {
                    self.editor_state.editor_formatting.reject(&request);
                    self.failure_log.warn(format!(
                        "native formatting request failed: {:?}",
                        error.kind()
                    ));
                }
            }
            Ok(None) | Err(taide_native_editor::document::EditorError::ReadOnly) => (),
            Err(error) => log::warn!("native formatter request refused: {error:?}"),
        }
    }

    fn request_editor_input_formatting(
        &mut self,
        project: ProjectId,
        source: ViewId,
        owner: ViewId,
        input: taide_native_ui::editor_formatting_input::Input,
    ) -> bool {
        if self.closing.is_some()
            || self.services.state.is_shutting_down()
            || (source != owner
                && self.editor_state.editor_locations.preview_owner(source) != Some(owner))
        {
            return false;
        }
        let Some(owner_view) = self.store.views().get(owner) else {
            return false;
        };
        let shell = self.controller.snapshot();
        let valid_owner = shell.layouts.get(&project).is_some_and(|layout| {
            self.active_window_scope(|scope| {
                crate::symbol_sidebar::window_tree(&project, layout, scope).is_some_and(
                    |(root, _)| {
                        crate::tabs::tabs_in(root).iter().any(|tab| {
                            tab.id == owner_view.key.tab
                                && matches!(
                                    tab.kind,
                                    TabKind::File { .. } | TabKind::Untitled { .. }
                                )
                        })
                    },
                )
            })
            .is_some()
        });
        if !valid_owner {
            return false;
        }
        if !self.store.views().get(source).is_some_and(|source| {
            source.document == input.document
                && self
                    .store
                    .documents()
                    .snapshot(input.document)
                    .is_ok_and(|snapshot| snapshot.revision == input.revision)
        }) {
            return false;
        }
        let settings = self.services.state.settings.read();
        let enabled = match input.kind {
            taide_native_ui::editor_formatting_input::Kind::Type { .. } => {
                settings.editor_format_on_type
            }
            taide_native_ui::editor_formatting_input::Kind::Paste { .. } => {
                settings.editor_format_on_paste
            }
        };
        let configuration = crate::presentation_refresh::indent_configuration(&settings);
        drop(settings);
        if !enabled {
            return false;
        }
        let Ok(fallback) = self
            .store
            .configure_indentation(input.document, configuration)
        else {
            return false;
        };
        self.reconcile_lsp();
        let providers =
            self.store
                .documents()
                .snapshot(input.document)
                .ok()
                .and_then(|snapshot| {
                    self.editor_state.lsp.as_ref().map(|lsp| {
                        lsp.automatic_formatting_providers(&project, &snapshot, &input.kind)
                    })
                })
                .unwrap_or_default();
        match self.editor_state.editor_formatting.begin_automatic(
            &self.store,
            crate::editor_formatting::Target {
                project,
                source,
                owner,
            },
            &input,
            fallback,
            providers,
        ) {
            Ok(Some(request)) if request.native => true,
            Ok(Some(request)) => {
                if let Some(lsp) = &self.editor_state.lsp {
                    if lsp.format_editor(request.clone()).is_ok() {
                        return true;
                    }
                    self.editor_state.editor_formatting.reject(&request);
                }
                false
            }
            Ok(None) | Err(taide_native_editor::document::EditorError::ReadOnly) => false,
            Err(error) => {
                log::warn!("native input formatter request refused: {error:?}");
                false
            }
        }
    }

    pub(crate) fn reconcile_lsp(&mut self) {
        self.editor_state
            .editor_clipboard
            .reconcile(&self.store, &self.services.state);
        if self.closing.is_some() || self.services.state.is_shutting_down() {
            self.editor_state.editor_clipboard.clear();
            self.editor_state.editor_formatting.clear();
            self.editor_state.editor_rename.clear();
            self.editor_state.editor_code_actions.clear();
            return;
        }
        self.editor_state.lsp_diagnostics.retain_documents(
            self.store
                .documents()
                .snapshots()
                .map(|model| model.id)
                .collect(),
        );
        let scopes = self.window_scopes();
        let Some(lsp) = self.editor_state.lsp.as_mut() else {
            self.editor_state
                .editor_formatting
                .reconcile(&self.store, |_| HashSet::new());
            self.editor_state.editor_rename.clear();
            self.editor_state.editor_code_actions.clear();
            self.editor_state.editor_symbols.retain(&HashSet::new());
            self.editor_state.editor_folding.retain(&HashSet::new());
            return;
        };
        self.editor_state
            .editor_formatting
            .reconcile(&self.store, |request| {
                if !request.enabled(&self.services.state.settings.read()) {
                    return HashSet::new();
                }
                lsp.formatting_request_providers(request)
            });
        let rename_shell = self.controller.snapshot();
        self.editor_state
            .editor_rename
            .reconcile(&self.store, lsp, |request| {
                self.store.views().get(request.owner).is_some_and(|owner| {
                    rename_shell
                        .layouts
                        .get(&request.project)
                        .is_some_and(|layout| {
                            taide_layout::service::all_roots(layout).any(|root| {
                                taide_native_ui::snapshot::active_tab(root, &owner.key.pane)
                                    .is_some_and(|tab| tab.id == owner.key.tab)
                            })
                        })
                })
            });
        self.editor_state
            .editor_code_actions
            .reconcile(&self.store, lsp, |request| {
                self.store.views().get(request.owner).is_some_and(|owner| {
                    rename_shell
                        .layouts
                        .get(&request.project)
                        .is_some_and(|layout| {
                            scopes.iter().any(|scope| {
                                crate::symbol_sidebar::window_tree(&request.project, layout, scope)
                                    .is_some_and(|(root, _)| {
                                        taide_native_ui::snapshot::active_tab(root, &owner.key.pane)
                                            .is_some_and(|tab| tab.id == owner.key.tab)
                                    })
                            })
                        })
                }) && (request.source == request.owner
                    || self
                        .editor_state
                        .editor_locations
                        .preview_owner(request.source)
                        == Some(request.owner))
            });
        if let Err(error) = lsp.reconcile_models(&mut self.store) {
            self.failure_log.warn(format!(
                "native language server model reconcile failed: {:?}",
                error.kind()
            ));
            return;
        }
        let shell = self.controller.snapshot();
        if let Err(error) = lsp.retain_projects(
            &shell
                .projects
                .iter()
                .map(|project| project.id.clone())
                .collect(),
        ) {
            self.failure_log.warn(format!(
                "native language server project retain failed: {:?}",
                error.kind()
            ));
            return;
        }
        let mut retained = HashSet::new();
        let mut fold_retained = HashSet::new();
        let visible: Vec<_> = scopes
            .iter()
            .flat_map(|scope| crate::lsp::visible_files(&shell, scope))
            .collect();
        for (project, path) in visible {
            if self.editor_state.loading.contains(path)
                || self.editor_state.failed.contains_key(path)
                || self.editor_state.missing_drafts.contains_key(path)
            {
                continue;
            }
            let Some(file) = self.files.get(path) else {
                continue;
            };
            if !retained.insert((project.clone(), file.id)) {
                continue;
            }
            if let Ok(snapshot) = self.store.documents().snapshot(file.id) {
                if let Err(error) = lsp.sync(project.clone(), snapshot.clone()) {
                    self.failure_log.warn(format!(
                        "native language server sync failed: {:?}",
                        error.kind()
                    ));
                    continue;
                }
                if let Some(request) = self.editor_state.editor_symbols.observe(
                    project,
                    snapshot.clone(),
                    lsp.symbol_providers(project, file.id),
                    Instant::now(),
                ) && let Err(error) = lsp.document_symbols(request.clone())
                {
                    self.editor_state.editor_symbols.failed(&request);
                    self.failure_log.warn(format!(
                        "native document symbols request failed: {:?}",
                        error.kind()
                    ));
                }
                if taide_native_ui::presentation::editor_folding(snapshot.metadata.tier) {
                    fold_retained.insert((project.clone(), file.id));
                    if let Some(request) = self.editor_state.editor_folding.observe(
                        project,
                        snapshot,
                        lsp.symbol_providers(project, file.id),
                        Instant::now(),
                    ) && let Err(error) = lsp.syntax_folding(request.clone())
                    {
                        self.editor_state.editor_folding.failed(&request);
                        self.failure_log.warn(format!(
                            "native syntax folding request failed: {:?}",
                            error.kind()
                        ));
                    }
                }
            }
        }
        for (project, document) in self
            .editor_state
            .editor_locations
            .preview_bindings(&self.store)
        {
            if retained.contains(&(project.clone(), document))
                || !shell.projects.iter().any(|entry| entry.id == project)
            {
                continue;
            }
            let Ok(snapshot) = self.store.documents().snapshot(document) else {
                continue;
            };
            let taide_native_editor::document::DocumentKey::File(path) = &snapshot.key else {
                continue;
            };
            let within_root = taide_infra::root_guard::project_root(
                &self.services.state.projects.read(),
                &project,
            )
            .and_then(|root| taide_infra::root_guard::ensure_within_root(&root, path))
            .is_ok_and(|canonical| canonical == *path);
            if !within_root {
                continue;
            }
            if let Err(error) = lsp.sync(project.clone(), snapshot) {
                self.failure_log.warn(format!(
                    "native language server sync failed: {:?}",
                    error.kind()
                ));
                continue;
            }
            retained.insert((project, document));
        }
        if let Err(error) = lsp.retain_bindings(&retained) {
            self.failure_log.warn(format!(
                "native language server binding retain failed: {:?}",
                error.kind()
            ));
        }
        self.editor_state.editor_symbols.retain(&retained);
        self.editor_state.editor_folding.retain(&fold_retained);
    }

    pub(crate) fn clear_builtin_json(&mut self) {
        self.editor_state.editor_json.clear();
        self.editor_state.editor_json_validation.clear();
        #[cfg(target_os = "macos")]
        {
            self.editor_state.typescript.clear();
            self.editor_state.editor_completion.typescript = None;
            self.editor_state.editor_formatting.typescript = None;
            if let Some(lsp) = self.editor_state.lsp.as_mut() {
                lsp.set_typescript(None);
            }
        }
        self.shell_state.welcome.clear();
        self.editor_state
            .lsp_diagnostics
            .retain_builtin(&self.store, HashSet::new());
        self.editor_state.problem_opens.clear();
        self.editor_state
            .editor_symbols
            .retain_builtin(&HashSet::new());
        self.editor_state
            .editor_folding
            .retain_builtin(&HashSet::new());
    }

    pub(crate) fn reconcile_builtin_json(&mut self, context: &egui::Context) {
        if self.closing.is_some() || self.is_exit_ready || self.services.state.is_shutting_down() {
            self.clear_builtin_json();
            return;
        }
        for open in std::mem::take(&mut self.editor_state.problem_opens) {
            let Ok(snapshot) = self.store.documents().snapshot(open.document) else {
                continue;
            };
            if snapshot.key != open.key || snapshot.revision != open.revision {
                continue;
            }
            let taide_native_editor::document::DocumentKey::Untitled(tab) = &open.key else {
                continue;
            };
            let destination =
                self.controller
                    .snapshot()
                    .layouts
                    .iter()
                    .find_map(|(project, layout)| {
                        let (root, _) =
                            crate::symbol_sidebar::window_tree(project, layout, &self.shell.scope)?;
                        let (pane, _) = taide_layout::service::find_tab(root, tab)?;
                        let actual = crate::tabs::tabs_in(root)
                            .into_iter()
                            .find(|entry| entry.id == *tab)?;
                        matches!(actual.kind, TabKind::Untitled { .. })
                            .then(|| (project.clone(), pane.clone()))
                    });
            let Some((project, pane)) = destination else {
                continue;
            };
            let key = ViewKey {
                window: WINDOW_LABEL.into(),
                pane,
                tab: tab.clone(),
            };
            if let Err(error) = self.store.attach_view(key.clone(), snapshot.id) {
                self.report(&editor_error(error));
                continue;
            }
            let position = taide_native_editor::lsp::Position::new(
                u32::try_from(open.line.saturating_sub(1)).unwrap_or(u32::MAX),
                u32::try_from(open.column.saturating_sub(1)).unwrap_or(u32::MAX),
            );
            let result =
                taide_native_editor::lsp::position_to_byte(&snapshot, position).and_then(|byte| {
                    crate::editor_reveal::reveal_document(
                        &mut self.store,
                        &key,
                        &snapshot,
                        byte..byte,
                    )
                });
            match result {
                Ok(Some(view)) => {
                    if matches!(self.shell.scope, WindowScope::Main)
                        && let Err(error) = self
                            .controller
                            .submit(ShellMutation::ActivateProject(project))
                    {
                        self.report(&error);
                        continue;
                    }
                    for command in [
                        ShellMutation::FocusPane(key.pane.clone()),
                        ShellMutation::ActivateTab(key.tab.clone()),
                    ] {
                        if let Err(error) = self.controller.submit(command) {
                            self.report(&error);
                        }
                    }
                    if let Some(body) = crate::editor_context_menu::body(context, view) {
                        context.memory_mut(|memory| memory.request_focus(body));
                    }
                    context.request_repaint();
                }
                Ok(None) => {}
                Err(error) => self.report(&editor_error(error)),
            }
        }
        let diagnostics = self.editor_state.editor_json_validation.tick(
            &self.store,
            &self.services.tasks,
            context,
            Instant::now(),
        );
        let diagnostic_documents = self.editor_state.editor_json_validation.documents();
        #[cfg(target_os = "macos")]
        let (diagnostics, diagnostic_documents, typescript_symbols) = {
            let session_languages = self
                .editor_state
                .lsp
                .as_ref()
                .map(crate::lsp::LspBridge::session_language_ids)
                .unwrap_or_default();
            let update = self.editor_state.typescript.tick(
                &self.store,
                &self.services.tasks,
                context,
                &session_languages,
                Instant::now(),
            );
            let client = self.editor_state.typescript.client();
            self.editor_state.editor_completion.typescript = client.clone();
            self.editor_state.editor_formatting.typescript = client.clone();
            if let Some(lsp) = self.editor_state.lsp.as_mut() {
                lsp.set_typescript(client);
            }
            (
                diagnostics
                    .into_iter()
                    .chain(update.diagnostics)
                    .collect::<Vec<_>>(),
                diagnostic_documents
                    .into_iter()
                    .chain(self.editor_state.typescript.diagnostic_documents())
                    .collect::<HashSet<_>>(),
                update.symbols,
            )
        };
        self.editor_state
            .lsp_diagnostics
            .retain_builtin(&self.store, diagnostic_documents);
        for (snapshot, result) in diagnostics {
            match result {
                Ok(markers) => {
                    let title = match &snapshot.key {
                        taide_native_editor::document::DocumentKey::File(path) => path
                            .file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .into_owned(),
                        taide_native_editor::document::DocumentKey::Untitled(tab) => self
                            .controller
                            .snapshot()
                            .layouts
                            .values()
                            .flat_map(taide_layout::service::all_roots)
                            .flat_map(crate::tabs::tabs_in)
                            .find(|entry| entry.id == *tab)
                            .map(|entry| entry.title.clone())
                            .unwrap_or_default(),
                        _ => String::new(),
                    };
                    if let Err(error) = self
                        .editor_state
                        .lsp_diagnostics
                        .publish_builtin(&snapshot, markers, title)
                    {
                        self.editor_state
                            .lsp_diagnostics
                            .remove_builtin(snapshot.id);
                        self.report(&editor_error(error));
                    }
                }
                Err(error) => {
                    self.editor_state
                        .lsp_diagnostics
                        .remove_builtin(snapshot.id);
                    self.report(&editor_error(error));
                }
            }
        }
        let completed =
            self.editor_state
                .editor_json
                .tick(&self.store, &self.services.tasks, context);
        let symbol_documents = self.editor_state.editor_json.symbol_documents();
        #[cfg(target_os = "macos")]
        let symbol_documents = symbol_documents
            .into_iter()
            .chain(self.editor_state.typescript.symbol_documents())
            .collect::<HashSet<_>>();
        self.editor_state
            .editor_symbols
            .retain_builtin(&symbol_documents);
        self.editor_state
            .editor_folding
            .retain_builtin(&self.editor_state.editor_json.documents());
        #[cfg(target_os = "macos")]
        for (snapshot, result) in typescript_symbols {
            if let Err(error) = result.and_then(|symbols| {
                self.editor_state
                    .editor_symbols
                    .install_builtin(&snapshot, symbols)
            }) {
                self.editor_state.editor_symbols.fail_builtin(&snapshot);
                self.report(&editor_error(error));
            }
        }
        for (snapshot, result) in completed {
            match result {
                Ok(models) => {
                    if let Some(symbols) = models.symbols
                        && let Err(error) = self
                            .editor_state
                            .editor_symbols
                            .install_builtin(&snapshot, symbols)
                    {
                        self.editor_state.editor_symbols.fail_builtin(&snapshot);
                        self.report(&editor_error(error));
                    }
                    self.editor_state
                        .editor_folding
                        .install_builtin(&snapshot, models.folds);
                }
                Err(error) => {
                    if symbol_documents.contains(&snapshot.id) {
                        self.editor_state.editor_symbols.fail_builtin(&snapshot);
                    }
                    self.report(&editor_error(error));
                }
            }
        }
    }

    pub(crate) fn dispatch_completion(&mut self, context: &egui::Context) {
        for request in self.editor_state.editor_completion.take_queued() {
            let active = self
                .services
                .state
                .layouts
                .read()
                .get(&request.project)
                .is_some_and(|layout| {
                    self.active_window_scope(|scope| request.is_active(layout, scope))
                        .is_some()
                });
            if self.closing.is_some() || !active || !request.describes(&self.store) {
                if self.editor_state.editor_completion.is_current(&request) {
                    self.editor_state.editor_completion.close(request.source);
                }
                continue;
            }
            let providers = self
                .editor_state
                .lsp
                .as_ref()
                .map_or_else(HashSet::new, |lsp| {
                    lsp.completion_providers(&request.project, &request.snapshot)
                });
            if self
                .editor_state
                .editor_completion
                .retarget(&request, &providers)
            {
                continue;
            }
            let repaint = context.clone();
            self.editor_state.editor_completion.supply(
                &self.store,
                &request,
                self.settings_state.settings_views.snippet_catalog().files(),
                &self.services.tasks,
                Arc::new(move || repaint.request_repaint()),
            );
            if request.query_providers.is_empty() {
                if let Err(error) = self.editor_state.editor_completion.accept(
                    &self.store,
                    &request,
                    providers,
                    Ok(crate::editor_completion::Response { groups: Vec::new() }),
                ) {
                    self.failure_log
                        .warn(format!("native editor completion failed: {error:?}"));
                }
            } else if let Some(lsp) = &self.editor_state.lsp
                && let Err(error) = lsp.completion(request.clone())
            {
                self.editor_state.editor_completion.close(request.source);
                self.failure_log.warn(format!(
                    "native completion request failed: {:?}",
                    error.kind()
                ));
            }
        }
        for request in self
            .editor_state
            .editor_completion
            .take_clipboard_requests(&self.store)
        {
            let active = self
                .services
                .state
                .layouts
                .read()
                .get(&request.project)
                .is_some_and(|layout| {
                    self.active_window_scope(|scope| request.is_active(layout, scope))
                        .is_some()
                });
            if self.closing.is_some()
                || !active
                || !self.submit(HostCommand::Editor(Command::ReadCompletionClipboard(
                    Box::new(request.clone()),
                )))
            {
                self.editor_state.editor_completion.close(request.source);
            }
        }
    }

    pub(crate) fn consume_code_action_navigation(
        &mut self,
        finished: crate::editor_code_actions::Finished,
    ) {
        self.consume_editor_command_navigation(
            finished.request.project,
            finished.request.source,
            finished.provider,
            finished.navigation,
        );
    }

    fn consume_editor_command_navigation(
        &mut self,
        project: ProjectId,
        source: taide_native_editor::view::ViewId,
        provider: crate::editor_symbols::ProviderIdentity,
        navigation: crate::editor_code_actions::Navigation,
    ) {
        use taide_lsp::native::protocol::lsp_types;
        use taide_native_editor::symbol_locations::{Kind, Mode};
        let Some(view) = self.store.views().get(source) else {
            return;
        };
        let Ok(snapshot) = self.store.documents().snapshot(view.document) else {
            return;
        };
        let same = crate::editor_locations::file_path(&navigation.uri).is_some_and(|path| {
            snapshot.key == taide_native_editor::document::DocumentKey::File(path)
        });
        let position = if same {
            Some(navigation.position)
        } else {
            None
        };
        let providers = HashSet::from([provider]);
        let Ok(request) = self.editor_state.editor_locations.begin(
            project,
            &self.store,
            source,
            crate::editor_locations::Lookup {
                kind: Kind::References,
                mode: navigation.mode,
            },
            providers.clone(),
            position,
        ) else {
            return;
        };
        let response = crate::editor_locations::Response {
            groups: vec![crate::editor_locations::Group {
                provider,
                targets: navigation.targets,
            }],
        };
        let Ok(Some(model)) = self.editor_state.editor_locations.accept(
            &request,
            &self.store,
            providers,
            Ok(response),
        ) else {
            return;
        };
        if request.mode == Mode::GoTo {
            self.consume_location_model(request, model);
            return;
        }
        if same {
            self.editor_state.editor_locations.show(source);
            return;
        }
        let Some(scope) = self.request_window(&request) else {
            return;
        };
        let Ok((source, token, cancelled)) = self
            .editor_state
            .editor_locations
            .begin_open(&self.store, source)
        else {
            return;
        };
        let viewport = request.viewport;
        let target =
            taide_native_editor::symbol_locations::Target::from_location(lsp_types::Location {
                uri: navigation.uri,
                range: lsp_types::Range::new(navigation.position, navigation.position),
            });
        self.submit(HostCommand::Editor(Command::OpenSymbolLocation(Box::new(
            crate::symbol_location_host::Request {
                source,
                token,
                cancelled,
                target,
                side: false,
                keep_peek: true,
                scope,
                viewport,
            },
        ))));
    }

    fn request_window(&self, request: &crate::editor_locations::Request) -> Option<WindowScope> {
        let layouts = self.services.state.layouts.read();
        let layout = layouts.get(&request.project)?;
        Some(
            self.active_window_scope(|scope| request.is_active(layout, scope))
                .unwrap_or_else(|| self.shell.scope.clone()),
        )
    }

    fn consume_location_model(
        &mut self,
        request: crate::editor_locations::Request,
        model: Arc<taide_native_editor::symbol_locations::Locations>,
    ) {
        use taide_native_editor::symbol_locations::{Kind, Mode};
        if request.mode == Mode::Hover {
            return;
        }
        if model.targets().is_empty() {
            self.editor_state.editor_locations.close(request.source);
            let word =
                taide_native_editor::lsp::position_to_byte(&request.snapshot, request.position)
                    .and_then(|byte| {
                        crate::editor_completion::supply::word_at(&request.snapshot, byte)
                    })
                    .ok()
                    .and_then(|word| request.snapshot.rope.get_byte_slice(word))
                    .map(|word| word.to_string());
            let message = request.kind.no_result_message(word.as_deref());
            let messages = if request.source == request.owner {
                &mut self.editor_state.surface.message
            } else {
                &mut self.editor_state.editor_locations.messages
            };
            if let Err(error) = messages.open(&mut self.store, request.source, message) {
                self.failure_log
                    .warn(format!("native symbol location message failed: {error:?}"));
            }
            return;
        }
        if request.source == request.owner
            && (request.mode == Mode::Peek || model.targets().len() > 1)
        {
            self.editor_state.editor_locations.show(request.source);
            return;
        }
        let Some(target) = model
            .first()
            .and_then(|index| model.targets().get(index))
            .cloned()
        else {
            self.failure_log.warn(format!(
                "native symbol location not found: {:?}",
                request.kind
            ));
            self.editor_state.editor_locations.close(request.source);
            return;
        };
        let same = crate::editor_locations::file_path(&target.uri).is_some_and(|path| {
            request.snapshot.key == taide_native_editor::document::DocumentKey::File(path)
        });
        if same
            && target.selection.start <= request.position
            && request.position <= target.selection.end
            && matches!(
                request.kind,
                Kind::Definition | Kind::Declaration | Kind::TypeDefinition
            )
            && let Some(lsp) = self.editor_state.lsp.as_ref()
        {
            let providers =
                lsp.location_providers(&request.project, &request.snapshot, Kind::References);
            if !providers.is_empty()
                && let Ok(next) = self.editor_state.editor_locations.begin(
                    request.project.clone(),
                    &self.store,
                    request.source,
                    crate::editor_locations::Lookup {
                        kind: Kind::References,
                        mode: request.mode,
                    },
                    providers,
                    Some(request.position),
                )
            {
                if let Err(error) = lsp.symbol_locations(next) {
                    self.failure_log.warn(format!(
                        "native symbol locations request failed: {:?}",
                        error.kind()
                    ));
                }
                return;
            }
        }
        if same && request.mode != Mode::Aside {
            if let Err(error) = self.editor_state.editor_locations.navigate(
                &mut self.store,
                request.source,
                &target,
                Instant::now(),
            ) {
                self.failure_log.warn(format!(
                    "native symbol location navigation failed: {error:?}"
                ));
            }
            self.editor_state.editor_locations.close(request.source);
            return;
        }
        if let Some(scope) = self.request_window(&request) {
            let viewport = request.viewport;
            let side = request.mode == Mode::Aside;
            if let Ok((source, token, cancelled)) = self
                .editor_state
                .editor_locations
                .begin_open(&self.store, request.source)
            {
                self.submit(HostCommand::Editor(Command::OpenSymbolLocation(Box::new(
                    crate::symbol_location_host::Request {
                        source,
                        token,
                        cancelled,
                        target,
                        side,
                        keep_peek: false,
                        scope,
                        viewport,
                    },
                ))));
            }
        }
    }

    fn is_current_code_lens_request(&self, request: &crate::editor_code_lenses::Request) -> bool {
        self.closing.is_none()
            && self.services.state.settings.read().editor_code_lens_enabled
            && request.describes(&self.store)
            && (request.source == request.owner
                || self
                    .editor_state
                    .editor_locations
                    .preview_views()
                    .contains(&request.source))
            && self
                .services
                .state
                .layouts
                .read()
                .get(&request.project)
                .is_some_and(|layout| {
                    self.active_window_scope(|scope| request.is_active(layout, scope))
                        .is_some()
                })
    }

    fn is_current_selection_range_request(
        &self,
        request: &crate::editor_selection_ranges::Request,
    ) -> bool {
        self.closing.is_none()
            && request.describes(&self.store)
            && (request.source == request.owner
                || self
                    .editor_state
                    .editor_locations
                    .preview_views()
                    .contains(&request.source))
            && self
                .services
                .state
                .layouts
                .read()
                .iter()
                .any(|(project, layout)| {
                    self.active_window_scope(|scope| request.is_active(project, layout, scope))
                        .is_some()
                })
    }

    pub(crate) fn poll_lsp(&mut self) {
        if let Some(bindings) = self
            .editor_state
            .lsp
            .as_mut()
            .and_then(crate::lsp::LspBridge::diagnostic_bindings)
        {
            self.editor_state.lsp_diagnostics.reconcile(bindings);
        }
        while let Some(reply) = self
            .editor_state
            .lsp
            .as_mut()
            .and_then(crate::lsp::LspBridge::poll)
        {
            match reply {
                reply @ (crate::lsp::Reply::WorkspaceSymbols { .. }
                | crate::lsp::Reply::ExplorerPasted(_)
                | crate::lsp::Reply::ExplorerCreated(_)
                | crate::lsp::Reply::ExplorerRenamed(_)
                | crate::lsp::Reply::ExplorerDeleteFinished { .. }) => {
                    self.apply_explorer_search_lsp_reply(reply)
                }
                crate::lsp::Reply::SelectionRanges { request, result } => {
                    let providers = request
                        .project
                        .as_ref()
                        .zip(self.editor_state.lsp.as_ref())
                        .map_or_else(HashSet::new, |(project, lsp)| {
                            lsp.selection_range_providers(project, &request.snapshot)
                        });
                    if self.is_current_selection_range_request(&request) {
                        self.editor_state.editor_selection_ranges.accept(
                            &self.store,
                            &request,
                            providers,
                            result,
                        );
                    }
                }
                crate::lsp::Reply::CodeLenses { request, result } => {
                    let providers = self
                        .editor_state
                        .lsp
                        .as_ref()
                        .map_or_else(HashSet::new, |lsp| {
                            lsp.code_lens_providers(&request.project, &request.snapshot)
                        });
                    if self.is_current_code_lens_request(&request) {
                        self.editor_state.editor_code_lenses.accept(
                            &self.store,
                            &request,
                            providers,
                            result,
                            Instant::now(),
                        );
                    }
                }
                crate::lsp::Reply::CodeLensResolved { request, result } => {
                    if self.is_current_code_lens_request(&request.request)
                        && self.editor_state.lsp.as_ref().is_some_and(|lsp| {
                            lsp.code_lens_providers(
                                &request.request.project,
                                &request.request.snapshot,
                            )
                            .contains(&request.provider)
                        })
                    {
                        self.editor_state.editor_code_lenses.resolved(
                            &self.store,
                            &request,
                            result,
                        );
                    }
                }
                crate::lsp::Reply::CodeLensExecuted { request, result } => {
                    if self.is_current_code_lens_request(&request.request)
                        && self.editor_state.lsp.as_ref().is_some_and(|lsp| {
                            lsp.code_lens_providers(
                                &request.request.project,
                                &request.request.snapshot,
                            )
                            .contains(&request.provider)
                        })
                        && self
                            .editor_state
                            .editor_code_lenses
                            .executed(&self.store, &request)
                    {
                        match result {
                            Ok(Some(navigation)) => self.consume_editor_command_navigation(
                                request.request.project,
                                request.request.source,
                                request.provider,
                                navigation,
                            ),
                            Ok(None) => {}
                            Err(error) => self.failure_log.warn(format!(
                                "native code lens command failed: {:?}",
                                error.kind()
                            )),
                        }
                    }
                }
                crate::lsp::Reply::CodeLensRefresh { project, provider } => {
                    self.editor_state.editor_code_lenses.refresh(
                        &project,
                        provider,
                        Instant::now(),
                    );
                }
                crate::lsp::Reply::SemanticTokens { request, result } => {
                    self.editor_state.surface.semantic.accept(
                        &self.store,
                        &request,
                        result,
                        Instant::now(),
                    );
                }
                crate::lsp::Reply::SemanticTokensRefresh { project, provider } => {
                    self.editor_state
                        .surface
                        .semantic
                        .refresh(&project, provider, Instant::now());
                }
                crate::lsp::Reply::InlayHintsRefresh { project, provider } => {
                    self.editor_state.editor_inlay_hints.refresh(
                        &project,
                        provider,
                        Instant::now(),
                    );
                }
                crate::lsp::Reply::InlayHints { request, result } => {
                    let providers = self
                        .editor_state
                        .lsp
                        .as_ref()
                        .map_or_else(HashSet::new, |lsp| {
                            lsp.inlay_hint_providers(&request.project, &request.snapshot)
                        });
                    let active = (request.source == request.owner
                        || self
                            .editor_state
                            .editor_locations
                            .preview_views()
                            .contains(&request.source))
                        && self
                            .services
                            .state
                            .layouts
                            .read()
                            .get(&request.project)
                            .is_some_and(|layout| {
                                self.active_window_scope(|scope| request.is_active(layout, scope))
                                    .is_some()
                            });
                    if active && self.closing.is_none() {
                        let is_retried = result.as_ref().is_ok_and(|response| response.is_outdated)
                            && self
                                .editor_state
                                .editor_inlay_hints
                                .retry(&request, Instant::now());
                        if !is_retried {
                            self.editor_state.editor_inlay_hints.accept(
                                &self.store,
                                &request,
                                providers,
                                result,
                            );
                        }
                    } else {
                        self.editor_state.editor_inlay_hints.reject(&request);
                    }
                }
                crate::lsp::Reply::Highlights { request, result } => {
                    let providers = request
                        .project
                        .as_ref()
                        .zip(self.editor_state.lsp.as_ref())
                        .map_or_else(HashSet::new, |(project, lsp)| {
                            lsp.highlight_providers(project, &request.snapshot)
                        });
                    let active = request.project.as_ref().is_some_and(|project| {
                        self.services
                            .state
                            .layouts
                            .read()
                            .get(project)
                            .is_some_and(|layout| {
                                self.active_window_scope(|scope| request.is_active(layout, scope))
                                    .is_some()
                            })
                    });
                    if active && self.closing.is_none() {
                        self.editor_state.editor_highlights.accept(
                            &self.store,
                            &request,
                            providers,
                            result,
                        );
                    } else {
                        self.editor_state.editor_highlights.reject(&request);
                    }
                }
                crate::lsp::Reply::Completion { request, result } => {
                    let providers = self
                        .editor_state
                        .lsp
                        .as_ref()
                        .map_or_else(HashSet::new, |lsp| {
                            lsp.completion_providers(&request.project, &request.snapshot)
                        });
                    let active = self
                        .services
                        .state
                        .layouts
                        .read()
                        .get(&request.project)
                        .is_some_and(|layout| {
                            self.active_window_scope(|scope| request.is_active(layout, scope))
                                .is_some()
                        });
                    if active && self.closing.is_none() {
                        if let Err(error) = self.editor_state.editor_completion.accept(
                            &self.store,
                            &request,
                            providers,
                            result,
                        ) {
                            self.failure_log
                                .warn(format!("native editor completion failed: {error:?}"));
                        }
                    } else if self.editor_state.editor_completion.is_current(&request) {
                        self.editor_state.editor_completion.close(request.source);
                    }
                }
                crate::lsp::Reply::Documentation { request, result } => {
                    let providers = crate::editor_documentation::providers(
                        self.editor_state.lsp.as_ref(),
                        &request.project,
                        &request.snapshot,
                        request.kind,
                    );
                    let active = self
                        .services
                        .state
                        .layouts
                        .read()
                        .get(&request.project)
                        .is_some_and(|layout| {
                            self.active_window_scope(|scope| request.is_active(layout, scope))
                                .is_some()
                        });
                    if active && self.closing.is_none() {
                        if let Err(error) = self.editor_state.editor_documentation.accept(
                            &self.store,
                            &request,
                            providers,
                            result,
                        ) {
                            self.failure_log
                                .warn(format!("native editor documentation failed: {error:?}"));
                        }
                    } else if self.editor_state.editor_documentation.is_current(&request) {
                        self.editor_state
                            .editor_documentation
                            .close(request.source, request.kind);
                    }
                }
                crate::lsp::Reply::SymbolLocations { request, result } => {
                    let providers =
                        self.editor_state
                            .lsp
                            .as_ref()
                            .map_or_else(HashSet::new, |lsp| {
                                lsp.location_providers(
                                    &request.project,
                                    &request.snapshot,
                                    request.kind,
                                )
                            });
                    let active = self
                        .services
                        .state
                        .layouts
                        .read()
                        .get(&request.project)
                        .is_some_and(|layout| {
                            self.active_window_scope(|scope| request.is_active(layout, scope))
                                .is_some()
                        });
                    if active && self.closing.is_none() {
                        match self.editor_state.editor_locations.accept(
                            &request,
                            &self.store,
                            providers,
                            result,
                        ) {
                            Ok(Some(model)) => self.consume_location_model(request, model),
                            Ok(None) => {}
                            Err(error) => self
                                .failure_log
                                .warn(format!("native symbol locations failed: {error:?}")),
                        }
                    } else {
                        self.editor_state.editor_locations.close_request(&request);
                    }
                }
                crate::lsp::Reply::SyntaxFolding { request, result } => {
                    if let Ok(current) = self.store.documents().snapshot(request.snapshot.id) {
                        let providers = self
                            .editor_state
                            .lsp
                            .as_ref()
                            .map_or_else(HashSet::new, |lsp| {
                                lsp.symbol_providers(&request.project, current.id)
                            });
                        self.editor_state
                            .editor_folding
                            .accept(&request, &current, providers, result);
                    }
                }
                crate::lsp::Reply::DocumentSymbols { request, result } => {
                    if let Ok(current) = self.store.documents().snapshot(request.snapshot.id) {
                        let providers = self
                            .editor_state
                            .lsp
                            .as_ref()
                            .map_or_else(HashSet::new, |lsp| {
                                lsp.symbol_providers(&request.project, current.id)
                            });
                        if let Err(error) = self
                            .editor_state
                            .editor_symbols
                            .accept(&request, &current, providers, result)
                        {
                            self.failure_log
                                .warn(format!("native document symbols failed: {error:?}"));
                        }
                    }
                }
                crate::lsp::Reply::RenamePrepare(event) => {
                    let result = if self.closing.is_some()
                        || self.workspace_busy()
                        || self.is_close_question_open()
                        || self.editor_state.pending_disk_choice.is_some()
                        || self.editor_state.saving_missing_draft.is_some()
                        || self.editor_state.saving_untitled.is_some()
                        || !event.activity.is_active()
                    {
                        Err(AppError::Forbidden(
                            "native workspace editor is busy".into(),
                        ))
                    } else {
                        let paths = self
                            .files
                            .iter()
                            .map(|(path, file)| (path.clone(), file.id))
                            .collect();
                        crate::workspace_rename::prepare_documents(&self.store, &event.from, &paths)
                            .map(|mut documents| {
                                for document in &mut documents {
                                    document.draft_projects =
                                        Some(self.draft_projects(document.snapshot.id));
                                }
                                documents
                            })
                    };
                    if let Ok(documents) = &result {
                        self.editor_state.workspace_activity = Some(event.activity);
                        let mut suspended = documents
                            .iter()
                            .map(|document| document.snapshot.id)
                            .collect::<HashSet<_>>();
                        suspended.extend(self.store.documents().snapshots().filter_map(|document| {
                            matches!(&document.key, taide_native_editor::document::DocumentKey::File(path) if path.starts_with(&event.to)).then_some(document.id)
                        }));
                        self.suspend_workspace_documents(suspended);
                    }
                    let _result = event.completion.send(result);
                }
                crate::lsp::Reply::Renamed(event) => {
                    let displaced = event
                        .documents
                        .iter()
                        .filter_map(|document| {
                            self.store
                                .documents()
                                .find(&taide_native_editor::document::DocumentKey::File(
                                    document.canonical.clone(),
                                ))
                                .filter(|target| *target != document.requested.id)
                                .map(|target| (target, document.requested.id))
                        })
                        .collect::<HashMap<_, _>>();
                    let result = crate::workspace_rename::commit_documents(&mut self.store, &event);
                    for warning in &event.warnings {
                        self.failure_log.warn(format!(
                            "native rename follow-up failed: {:?}",
                            warning.kind()
                        ));
                    }
                    if let Ok(documents) = &result {
                        let files = std::mem::take(&mut self.files);
                        let mut moved_files = Vec::new();
                        for (path, mut file) in files {
                            if let Some(source) = displaced.get(&file.id) {
                                file.id = *source;
                            }
                            if let Some(next) = crate::workspace_rename::moved_path(
                                std::path::Path::new(&path),
                                &event.from,
                                &event.to,
                            ) {
                                moved_files.push((next.to_string_lossy().into_owned(), file));
                            } else {
                                self.files.insert(path, file);
                            }
                        }
                        self.files.extend(moved_files);
                        self.editor_state
                            .loading
                            .retain(|path| !std::path::Path::new(path).starts_with(&event.from));
                        self.editor_state
                            .failed
                            .retain(|path, _| !std::path::Path::new(path).starts_with(&event.from));
                        self.editor_state
                            .loading_file_tabs
                            .retain(|path, _| !std::path::Path::new(path).starts_with(&event.from));
                        self.editor_state
                            .missing_drafts
                            .retain(|path, _| !std::path::Path::new(path).starts_with(&event.from));
                        self.editor_state
                            .missing_drafts
                            .extend(event.survivor_drafts);
                        for document in displaced.keys() {
                            self.editor_state.persistence.settled(*document);
                            self.editor_state.last_edited_views.remove(document);
                            self.editor_state.lsp_diagnostics.remove_document(*document);
                            self.editor_state.observing_files.remove(document);
                            self.editor_state.pending_file_observations.remove(document);
                        }
                        for document in documents {
                            self.editor_state.observing_files.remove(&document.id);
                            self.editor_state
                                .pending_file_observations
                                .remove(&document.id);
                            self.editor_state
                                .lsp_diagnostics
                                .remove_document(document.id);
                            for view in self.store.views().for_document(document.id) {
                                self.editor_state
                                    .pending_dirty
                                    .insert(view.key.tab.clone(), document.dirty);
                            }
                        }
                        self.controller.apply_layouts(event.layouts);
                        self.move_explorer_search_entries(&event.from, &event.to);
                        self.reconcile_lsp();
                    }
                    let _result = event.completion.send(result);
                }
                crate::lsp::Reply::DeletePrepare(event) => {
                    let result = if self.closing.is_some()
                        || self.workspace_busy()
                        || self.is_close_question_open()
                        || self.editor_state.pending_disk_choice.is_some()
                        || self.editor_state.saving_missing_draft.is_some()
                        || self.editor_state.saving_untitled.is_some()
                        || !event.activity.is_active()
                    {
                        Err(AppError::Forbidden(
                            "native workspace editor is busy".into(),
                        ))
                    } else {
                        let additional = self
                            .files
                            .iter()
                            .filter(|(path, _)| std::path::Path::new(path).starts_with(&event.path))
                            .map(|(_, file)| file.id)
                            .collect::<HashSet<_>>();
                        crate::workspace_delete::prepare_documents(
                            &self.store,
                            &event.path,
                            &additional,
                        )
                    };
                    if let Ok(documents) = &result {
                        self.editor_state.workspace_activity = Some(event.activity);
                        self.suspend_workspace_documents(
                            documents.iter().map(|document| document.id).collect(),
                        );
                    }
                    let _result = event.completion.send(result);
                }
                crate::lsp::Reply::ExplorerDeletePrepare(event)
                | crate::lsp::Reply::ExplorerMovePrepare(event) => {
                    let result = if self.closing.is_some()
                        || self.workspace_busy()
                        || self.is_close_question_open()
                        || self.editor_state.pending_disk_choice.is_some()
                        || self.editor_state.saving_missing_draft.is_some()
                        || self.editor_state.saving_untitled.is_some()
                        || !event.activity.is_active()
                    {
                        Err(AppError::Forbidden(
                            "native workspace editor is busy".into(),
                        ))
                    } else {
                        let additional = self
                            .files
                            .iter()
                            .filter(|(path, _)| std::path::Path::new(path).starts_with(&event.path))
                            .map(|(_, file)| file.id)
                            .collect();
                        Ok(crate::explorer_delete::prepare_documents(
                            &self.store,
                            &event.path,
                            &additional,
                        ))
                    };
                    if let Ok(documents) = &result {
                        self.editor_state.workspace_activity = Some(event.activity);
                        self.suspend_workspace_documents(
                            documents.iter().map(|document| document.id).collect(),
                        );
                    }
                    let _result = event.completion.send(result);
                }
                crate::lsp::Reply::ExplorerDeleted(event)
                | crate::lsp::Reply::ExplorerMoved(event) => {
                    self.editor_state
                        .deleted_documents
                        .extend(event.documents.iter().map(|document| document.id));
                    let retained = self
                        .files
                        .iter()
                        .filter(|(path, _)| !std::path::Path::new(path).starts_with(&event.path))
                        .map(|(_, file)| file.id)
                        .collect();
                    let result = crate::explorer_delete::commit_documents(
                        &mut self.store,
                        &event,
                        &retained,
                    );
                    if let Ok(released) = &result {
                        self.files
                            .retain(|path, _| !std::path::Path::new(path).starts_with(&event.path));
                        for document in released {
                            self.editor_state.deleted_documents.remove(document);
                            self.editor_state.persistence.settled(*document);
                            self.editor_state.last_edited_views.remove(document);
                            self.editor_state.lsp_diagnostics.remove_document(*document);
                            self.editor_state.observing_files.remove(document);
                            self.editor_state.pending_file_observations.remove(document);
                        }
                        self.editor_state
                            .loading
                            .retain(|path| !std::path::Path::new(path).starts_with(&event.path));
                        self.editor_state
                            .failed
                            .retain(|path, _| !std::path::Path::new(path).starts_with(&event.path));
                        self.editor_state
                            .loading_file_tabs
                            .retain(|path, _| !std::path::Path::new(path).starts_with(&event.path));
                        self.editor_state
                            .missing_drafts
                            .retain(|path, _| !std::path::Path::new(path).starts_with(&event.path));
                        self.editor_state.missing_drafts.extend(event.drafts);
                        let tabs = event
                            .layouts
                            .values()
                            .flat_map(taide_layout::service::all_roots)
                            .flat_map(crate::tabs::tabs_in)
                            .map(|tab| tab.id.clone())
                            .collect::<HashSet<_>>();
                        self.editor_state
                            .pending_dirty
                            .retain(|tab, _| tabs.contains(tab));
                        self.editor_state
                            .restore_notices
                            .retain(|tab, _| tabs.contains(tab));
                        self.controller.apply_layouts(event.layouts);
                        self.reconcile_lsp();
                    }
                    let _result = event.completion.send(result);
                }
                crate::lsp::Reply::Deleted(event) => {
                    let retained = self
                        .files
                        .iter()
                        .filter(|(path, _)| !std::path::Path::new(path).starts_with(&event.path))
                        .map(|(_, file)| file.id)
                        .collect::<HashSet<_>>();
                    let result = crate::workspace_delete::commit_documents(
                        &mut self.store,
                        &event,
                        &retained,
                    );
                    if let Ok(released) = &result {
                        self.files
                            .retain(|path, _| !std::path::Path::new(path).starts_with(&event.path));
                        for document in released {
                            self.editor_state.persistence.settled(*document);
                            self.editor_state.last_edited_views.remove(document);
                            self.editor_state.lsp_diagnostics.remove_document(*document);
                            self.editor_state.observing_files.remove(document);
                            self.editor_state.pending_file_observations.remove(document);
                        }
                        self.editor_state
                            .loading
                            .retain(|path| !std::path::Path::new(path).starts_with(&event.path));
                        self.editor_state
                            .failed
                            .retain(|path, _| !std::path::Path::new(path).starts_with(&event.path));
                        self.editor_state
                            .loading_file_tabs
                            .retain(|path, _| !std::path::Path::new(path).starts_with(&event.path));
                        self.editor_state
                            .missing_drafts
                            .retain(|path, _| !std::path::Path::new(path).starts_with(&event.path));
                        let tabs = event
                            .layouts
                            .values()
                            .flat_map(taide_layout::service::all_roots)
                            .flat_map(crate::tabs::tabs_in)
                            .map(|tab| tab.id.clone())
                            .collect::<HashSet<_>>();
                        self.editor_state
                            .pending_dirty
                            .retain(|tab, _| tabs.contains(tab));
                        self.editor_state
                            .restore_notices
                            .retain(|tab, _| tabs.contains(tab));
                        self.controller.apply_layouts(event.layouts);
                        self.reconcile_lsp();
                    }
                    let _result = event.completion.send(result);
                }
                crate::lsp::Reply::DocumentQuery { path, completion } => {
                    let document = self
                        .store
                        .documents()
                        .find(&taide_native_editor::document::DocumentKey::File(path))
                        .and_then(|document| self.store.documents().snapshot(document).ok());
                    let _result = completion.send(document);
                }
                crate::lsp::Reply::WorkspaceEdit(event) => {
                    if self.workspace_busy() {
                        let _result = event.completion.send(false);
                        continue;
                    }
                    let outcome = crate::lsp_workspace::apply_open(&mut self.store, &event);
                    for document in outcome.changed {
                        self.record_document_edit(document);
                    }
                    self.reconcile_lsp();
                    let applied = outcome.failure.is_none();
                    if let Some(error) = outcome.failure {
                        self.failure_log
                            .warn(format!("native workspace edit failed: {error:?}"));
                    }
                    let _result = event.completion.send(applied);
                }
                crate::lsp::Reply::Synced { .. } => {}
                crate::lsp::Reply::Failed { error, .. } => self
                    .failure_log
                    .warn(format!("native language server failed: {:?}", error.kind())),
                crate::lsp::Reply::Diagnostics {
                    owner,
                    document,
                    key,
                    diagnostics,
                } => {
                    if let Some(bindings) = self
                        .editor_state
                        .lsp
                        .as_mut()
                        .and_then(crate::lsp::LspBridge::diagnostic_bindings)
                    {
                        self.editor_state.lsp_diagnostics.reconcile(bindings);
                    }
                    if let Ok(snapshot) = self.store.documents().snapshot(document)
                        && snapshot.key == key
                    {
                        self.editor_state.lsp_diagnostics.publish(
                            owner,
                            &snapshot,
                            diagnostics.diagnostics,
                        );
                    }
                }
                crate::lsp::Reply::EditorFormatted { request, result } => {
                    let providers = self
                        .editor_state
                        .lsp
                        .as_ref()
                        .filter(|_| request.enabled(&self.services.state.settings.read()))
                        .map(|lsp| lsp.formatting_request_providers(&request))
                        .unwrap_or_default();
                    match self.editor_state.editor_formatting.accept(
                        &mut self.store,
                        &request,
                        providers,
                        result,
                    ) {
                        Ok(true) => self.formatted_document(request.snapshot.id),
                        Ok(false) => (),
                        Err(error) => log::warn!("native formatter edit failed: {error:?}"),
                    }
                }
                crate::lsp::Reply::Formatted { snapshot, result } => {
                    self.finish_formatted_save(snapshot, result)
                }
            }
        }
    }

    fn finish_formatted_save(
        &mut self,
        snapshot: taide_native_editor::document::DocumentSnapshot,
        result: Result<
            Option<Vec<taide_lsp::native::protocol::lsp_types::TextEdit>>,
            taide_lsp::native::Failure,
        >,
    ) {
        let document = snapshot.id;
        let Some(mut pending) = self.editor_state.pending_format_saves.remove(&document) else {
            return;
        };
        if !pending.epoch.is_current() {
            if pending.untitled.is_some() {
                self.editor_state.saving_untitled = None;
            }
            self.editor_state.persistence.submission_failed(document);
            return;
        }
        let should_format = self.services.state.settings.read().format_on_save;
        if let Some(options) = pending.native_options.take()
            && should_format
        {
            self.queue_native_save(snapshot, pending, options);
            return;
        }
        match result {
            Ok(Some(edits)) => {
                let view = self.save_view(document);
                match taide_native_editor::formatting::apply_edits(
                    &mut self.store,
                    &snapshot,
                    view,
                    edits,
                ) {
                    Ok(true) => {
                        if let Ok(current) = self.store.documents().snapshot(document) {
                            let mirror = self.draft_project(document).is_some();
                            self.editor_state.persistence.changed(
                                document,
                                current.revision,
                                Instant::now(),
                                mirror,
                                Duration::ZERO,
                            );
                            for view in self.store.views().for_document(document) {
                                self.editor_state
                                    .pending_dirty
                                    .insert(view.key.tab.clone(), true);
                            }
                        }
                    }
                    Ok(false) => {}
                    Err(taide_native_editor::document::EditorError::StaleRevision) => {}
                    Err(error) => {
                        log::warn!("native save formatter edit failed: {error:?}")
                    }
                }
            }
            Ok(None) | Err(taide_lsp::native::Failure::StaleRevision) => {}
            Err(error) => log::warn!("native save formatter failed: {error:?}"),
        }
        self.editor_state
            .resumed_save_epochs
            .insert(document, pending.epoch);
        match self.store.save_snapshot(document) {
            Ok(snapshot) => {
                let command = if let Some(tab) = pending.untitled.clone() {
                    HostCommand::Editor(Command::SaveUntitled {
                        tab,
                        destination: pending.path,
                        snapshot,
                    })
                } else if pending.auto_save {
                    HostCommand::Editor(Command::AutoSave {
                        path: pending.path,
                        snapshot,
                    })
                } else {
                    HostCommand::Editor(Command::Save {
                        path: pending.path,
                        snapshot,
                    })
                };
                if !self.submit(command) {
                    if pending.untitled.is_some() {
                        self.editor_state.saving_untitled = None;
                    }
                    self.editor_state.persistence.submission_failed(document);
                    self.abandon_document_close(document);
                }
            }
            Err(error) => {
                self.editor_state.resumed_save_epochs.remove(&document);
                if pending.untitled.is_some() {
                    self.editor_state.saving_untitled = None;
                }
                self.editor_state.persistence.submission_failed(document);
                self.report_save_failure(error, pending.auto_save);
                self.abandon_document_close(document);
            }
        }
    }

    pub(crate) fn workspace_busy(&self) -> bool {
        self.editor_state
            .workspace_activity
            .as_ref()
            .is_some_and(crate::workspace_activity::Activity::is_active)
    }

    fn suspend_workspace_documents(&mut self, documents: HashSet<DocumentId>) {
        for document in documents {
            self.editor_state.workspace_suspended.insert(document);
            self.editor_state.persistence.settled(document);
            if let Some(pending) = self.editor_state.pending_format_saves.remove(&document) {
                pending.epoch.invalidate();
            }
            if let Some(epoch) = self.editor_state.resumed_save_epochs.remove(&document) {
                epoch.invalidate();
            }
        }
    }

    pub(crate) fn run_editor_context_menu(
        &mut self,
        request: crate::editor_context_menu::Request,
    ) -> AppResult<bool> {
        #[cfg(test)]
        {
            let trace = (
                request.invocation.action.id().to_owned(),
                request.matches(&self.store),
                request.is_active(&self.services.state),
            );
            request.context.data_mut(|data| {
                data.insert_temp(
                    egui::Id::new("native-editor-context-menu-invocation"),
                    trace,
                )
            });
        }
        if self.closing.is_some()
            || self.services.state.is_shutting_down()
            || !request.matches(&self.store)
            || !request.is_active(&self.services.state)
        {
            return Ok(false);
        }
        use taide_native_ui::editor_context_menu::Action;
        let source = request.invocation.session.source;
        let owner = request.invocation.session.owner;
        let view =
            self.store.views().get(source).ok_or_else(|| {
                editor_error(taide_native_editor::document::EditorError::NotFound)
            })?;
        let snapshot = self
            .store
            .documents()
            .snapshot(view.document)
            .map_err(editor_error)?;
        match request.invocation.action {
            action @ (Action::Copy | Action::Cut | Action::Paste) => {
                use crate::editor_context_menu::ClipboardOperation;
                let operation = if action == Action::Paste {
                    ClipboardOperation::Paste
                } else {
                    let Some(text) = taide_native_editor::editing::clipboard_text(
                        &self.store,
                        source,
                        request.context.os() == egui::os::OperatingSystem::Windows,
                    )
                    .map_err(editor_error)?
                    else {
                        return Ok(false);
                    };
                    if action == Action::Cut {
                        ClipboardOperation::Cut(text)
                    } else {
                        ClipboardOperation::Copy(text)
                    }
                };
                let clipboard = self.editor_state.editor_clipboard.begin(request, operation);
                let submitted = self.submit(HostCommand::Editor(Command::EditorClipboard(
                    Box::new(clipboard.clone()),
                )));
                if !submitted {
                    self.editor_state
                        .editor_clipboard
                        .finish(&clipboard, &self.store);
                }
                Ok(submitted)
            }
            Action::ToggleMinimap => Ok(self.submit(HostCommand::Settings(
                crate::domains::settings::Command::ToggleEditorMinimap,
            ))),
            Action::RunSelectedText => {
                let selection = view.selection.selections[view.selection.primary];
                let text = if selection.anchor == selection.head {
                    snapshot
                        .rope
                        .line(snapshot.rope.byte_to_line(selection.head))
                        .to_string()
                        .trim_end_matches(['\r', '\n'])
                        .to_owned()
                } else {
                    snapshot
                        .rope
                        .byte_slice(
                            selection.anchor.min(selection.head)
                                ..selection.anchor.max(selection.head),
                        )
                        .to_string()
                };
                let title = presentation::message(&self.locale, "terminal.title", &[]);
                Ok(
                    self.submit(HostCommand::Editor(Command::RunEditorText(Box::new(
                        crate::editor_context_menu::TerminalRequest {
                            target: request,
                            payload: format!("{text}\n"),
                            title,
                        },
                    )))),
                )
            }
            Action::Command(id) => {
                use crate::command_registry::{DocumentEdit, Execution, Run};
                let execution = crate::command_registry::registry()?
                    .command(&format!("monaco.{id}"))
                    .map(|command| command.execution);
                match execution {
                    Some(Execution::Native(Run::Git(command))) => {
                        request.context.request_repaint();
                        return Ok(self.run_git_editor_command(
                            command,
                            source,
                            request.invocation.session.viewport,
                        ));
                    }
                    Some(Execution::Native(Run::RenameEditor)) => {
                        if let Some(project) = request.project {
                            self.request_editor_rename_from_source(project, source, owner);
                            return Ok(true);
                        }
                    }
                    Some(Execution::Native(Run::CodeActions(command))) => {
                        if let Some(project) = request.project {
                            self.request_editor_code_actions_from_source(
                                project,
                                source,
                                owner,
                                crate::editor_code_actions::Invocation {
                                    command,
                                    automatic: false,
                                },
                            );
                            return Ok(true);
                        }
                    }
                    Some(Execution::Native(Run::FormatEditor(command))) => {
                        self.request_editor_formatting(
                            &request.context,
                            &request.owner_key.tab,
                            Some(snapshot.id),
                            command,
                            Some((source, owner)),
                        );
                        return Ok(true);
                    }
                    Some(Execution::Native(Run::EditDocument(DocumentEdit::Cursor(command)))) => {
                        let context = taide_native_editor::line_commands::LineCommandContext {
                            indent: self.editor.indent_options(&snapshot),
                            language: None,
                            syntax: &taide_native_editor::language_configuration::UntokenizedLines,
                            compare: None,
                            transforms: None,
                            word_rules: crate::editor_syntax::language_rules(
                                &snapshot.metadata.language_id,
                            )
                            .or_else(|| crate::editor_syntax::language_rules("plaintext")),
                        };
                        taide_native_editor::cursor_commands::run_cursor_command(
                            &mut self.store,
                            source,
                            command,
                            context,
                        )
                        .map_err(editor_error)?;
                        request.context.request_repaint();
                        return Ok(true);
                    }
                    Some(Execution::Native(Run::EditDocument(DocumentEdit::Location(
                        taide_native_editor::symbol_locations::Command::Request { kind, mode },
                    )))) => {
                        let Some((project, lsp)) =
                            request.project.zip(self.editor_state.lsp.as_ref())
                        else {
                            return Ok(false);
                        };
                        let providers = lsp.location_providers(&project, &snapshot, kind);
                        if providers.is_empty() {
                            return Ok(false);
                        }
                        if mode == taide_native_editor::symbol_locations::Mode::Peek
                            && self
                                .editor_state
                                .editor_locations
                                .current(source)
                                .is_some_and(|session| {
                                    session.shown
                                        && session.request.kind == kind
                                        && session.request.selection == view.selection
                                })
                        {
                            self.editor_state.editor_locations.close(source);
                            return Ok(true);
                        }
                        let mut location = self
                            .editor_state
                            .editor_locations
                            .begin(
                                project,
                                &self.store,
                                source,
                                crate::editor_locations::Lookup { kind, mode },
                                providers,
                                None,
                            )
                            .map_err(editor_error)?;
                        self.editor_state
                            .editor_locations
                            .set_viewport(&mut location, request.invocation.session.viewport);
                        if lsp.symbol_locations(location.clone()).is_err() {
                            self.editor_state.editor_locations.close_request(&location);
                            return Ok(false);
                        }
                        return Ok(true);
                    }
                    _ => {
                        return Err(AppError::Internal(format!(
                            "native editor menu command is unavailable: {id}"
                        )));
                    }
                }
                Ok(false)
            }
        }
    }

    fn apply_editor_menu_clipboard(
        &mut self,
        request: &crate::editor_context_menu::ClipboardRequest,
        text: Option<String>,
    ) -> AppResult<()> {
        use crate::editor_context_menu::ClipboardOperation;
        let source = request.target.invocation.session.source;
        let owner = request.target.invocation.session.owner;
        let view = self
            .store
            .views()
            .get(source)
            .ok_or_else(|| editor_error(taide_native_editor::document::EditorError::NotFound))?
            .clone();
        let snapshot = self
            .store
            .documents()
            .snapshot(view.document)
            .map_err(editor_error)?;
        let mut formatting = None;
        let changed = match &request.operation {
            ClipboardOperation::Copy(copied)
            | ClipboardOperation::CopyHtml { text: copied, .. } => {
                taide_native_ui::editor_surface::remember_clipboard(
                    &request.target.context,
                    copied.clone(),
                );
                false
            }
            ClipboardOperation::Cut(copied) => {
                let changed = taide_native_editor::editing::cut(&mut self.store, source)
                    .map_err(editor_error)?;
                taide_native_ui::editor_surface::remember_clipboard(
                    &request.target.context,
                    copied.clone(),
                );
                changed
            }
            ClipboardOperation::Paste => {
                let text = text.ok_or_else(|| {
                    AppError::Internal("native editor paste response has no text".into())
                })?;
                let selection = view.selection.selections[view.selection.primary];
                let start = taide_native_editor::lsp::byte_to_position(
                    &snapshot,
                    selection.anchor.min(selection.head),
                )
                .map_err(editor_error)?;
                let clipboard = taide_native_ui::editor_surface::clipboard_source(
                    &request.target.context,
                    &text,
                );
                self.store
                    .set_composition(source, None)
                    .map_err(editor_error)?;
                let changed = taide_native_editor::editing::paste(
                    &mut self.store,
                    source,
                    &text,
                    clipboard.as_ref(),
                )
                .map_err(editor_error)?;
                if changed {
                    formatting = taide_native_ui::editor_formatting_input::Input::pasted(
                        &self.store,
                        source,
                        start,
                    )
                    .map_err(editor_error)?;
                }
                changed
            }
        };
        if changed {
            self.editor_state
                .editor_menu_changes
                .insert(snapshot.id, source);
            let current = self
                .store
                .documents()
                .snapshot(snapshot.id)
                .map_err(editor_error)?;
            let tabs: Vec<_> =
                if let taide_native_editor::document::DocumentKey::AppFile(target) = current.key {
                    self.settings_state.app_file_views.changed(snapshot.id);
                    crate::app_file_views::target_tabs(&self.services.state, target)
                } else {
                    self.store
                        .views()
                        .for_document(snapshot.id)
                        .map(|view| view.key.tab.clone())
                        .collect()
                };
            for tab in tabs {
                self.editor_state.pending_dirty.insert(tab, current.dirty);
            }
            if let Some(project) = &request.target.project
                && let Some(input) = formatting
            {
                self.submit(HostCommand::Editor(Command::FormatEditorInput {
                    project: project.clone(),
                    source,
                    owner,
                    input,
                }));
            }
        }
        request.target.context.request_repaint();
        Ok(())
    }

    pub(crate) fn flush_dirty(&mut self) -> bool {
        let queued = std::mem::take(&mut self.editor_state.editor_terminal_writes);
        for delivery in queued {
            if self.closing.is_some() {
                continue;
            }
            let Some(id) = delivery.session(&self.services) else {
                continue;
            };
            if self.has_terminal_agent_session(&id) {
                self.submit(HostCommand::Editor(Command::WriteEditorText(delivery)));
            } else {
                self.editor_state.editor_terminal_writes.push(delivery);
            }
        }
        let pending: Vec<_> = self
            .editor_state
            .pending_dirty
            .iter()
            .map(|(tab, dirty)| (tab.clone(), *dirty))
            .collect();
        for (tab, dirty) in pending {
            if !self.has_layout_tab(&tab) {
                self.editor_state.pending_dirty.remove(&tab);
                continue;
            }
            let dirty = dirty || self.is_tab_draft_held(&tab);
            let result = self
                .bridge
                .as_ref()
                .ok_or_else(|| AppError::Forbidden("native host is closing".into()))
                .and_then(|bridge| {
                    bridge.submit(HostCommand::Editor(Command::SetDirty {
                        tab: tab.clone(),
                        dirty,
                    }))
                });
            if let Err(error) = result {
                self.report_once(&error);
                return false;
            }
            self.editor_state.pending_dirty.remove(&tab);
        }
        true
    }

    pub(crate) fn has_layout_tab(&self, tab: &TabId) -> bool {
        self.services.state.layouts.read().values().any(|layout| {
            taide_layout::service::all_roots(layout)
                .any(|root| taide_layout::service::find_tab(root, tab).is_some())
        })
    }

    pub(crate) fn capture_view_states(&mut self) -> crate::editor_view_state_sync::Captures {
        self.editor_state
            .editor_view_state
            .capture(
                &self.store,
                &self.services.state.layouts.read(),
                WINDOW_LABEL,
            )
            .map(Arc::from)
            .map_err(editor_error)
    }

    pub(crate) fn fulfill_view_states(&mut self) {
        if self.editor_state.view_state_flush.has_pending() {
            let captured = self.capture_view_states();
            self.editor_state.view_state_flush.publish(captured);
        }
    }

    pub(crate) fn request_tab_close(&mut self, tab: TabId) {
        if self.is_close_question_open() {
            return;
        }
        let snapshot = self.controller.snapshot();
        let candidate = snapshot
            .layouts
            .values()
            .flat_map(|layout| {
                crate::tabs::tabs_in(&layout.root).into_iter().chain(
                    layout
                        .auxiliary_windows
                        .iter()
                        .flat_map(|window| crate::tabs::tabs_in(&window.root)),
                )
            })
            .find(|candidate| candidate.id == tab)
            .cloned();
        let Some(tab) = candidate else {
            return;
        };
        if tab.pinned {
            crate::toast::pinned_close_blocked(
                &mut self.toasts,
                &self.locale,
                &tab.title,
                Instant::now(),
            );
            return;
        }
        let dirty = self.is_dirty_close_tab(&tab);
        self.editor_state.pending_tab_close = Some(PendingTabClose {
            tab,
            approved_discard: None,
            batch: None,
            automatic_choice: None,
            phase: if dirty {
                TabClosePhase::Confirm
            } else {
                TabClosePhase::Ready { discard: false }
            },
        });
    }

    fn is_dirty_close_tab(&self, tab: &Tab) -> bool {
        if let TabKind::File { path } = &tab.kind {
            self.editor_state.missing_drafts.contains_key(path)
                || self
                    .tab_document(&tab.id, path)
                    .and_then(|document| self.store.documents().snapshot(document).ok())
                    .map(|doc| doc.dirty)
                    .unwrap_or(tab.dirty)
        } else if matches!(tab.kind, TabKind::Untitled { .. }) {
            self.untitled
                .get(&tab.id)
                .and_then(|document| self.store.documents().snapshot(document.id).ok())
                .map(|snapshot| snapshot.dirty)
                .unwrap_or(tab.dirty)
        } else {
            false
        }
    }

    pub(crate) fn request_close_tabs(&mut self, ids: Vec<TabId>) {
        if self.is_close_question_open() {
            return;
        }
        let snapshot = self.controller.snapshot();
        let tabs = ids
            .iter()
            .filter_map(|id| {
                snapshot
                    .layouts
                    .values()
                    .flat_map(taide_layout::service::all_roots)
                    .flat_map(crate::tabs::tabs_in)
                    .find(|tab| &tab.id == id)
            })
            .map(|tab| {
                let mut tab = tab.clone();
                tab.dirty = self.is_dirty_close_tab(&tab);
                tab
            })
            .collect();
        if let Some(batch) = crate::tab_close_batch::Batch::new(tabs) {
            self.advance_close_batch(batch);
        }
    }

    fn advance_close_batch(&mut self, mut batch: crate::tab_close_batch::Batch) {
        use crate::tab_close_batch::Task;
        let Some(task) = batch.next_task() else {
            if let Some(failure) = batch.failure {
                self.toasts.error(failure, Instant::now());
            }
            return;
        };
        let (tab, phase, approved_discard, automatic_choice) = match task {
            Task::Confirm(tab) => (tab, TabClosePhase::Confirm, None, None),
            Task::Prepare(tab, choice) => (tab, TabClosePhase::Confirm, None, Some(choice)),
            Task::Close(prepared) => (
                prepared.tab,
                TabClosePhase::Ready {
                    discard: prepared.discard,
                },
                prepared.approved,
                None,
            ),
        };
        self.editor_state.pending_tab_close = Some(PendingTabClose {
            tab,
            phase,
            approved_discard,
            automatic_choice,
            batch: Some(batch),
        });
    }

    fn cancel_failed_batch_prepare(&mut self) {
        if self
            .editor_state
            .pending_tab_close
            .as_ref()
            .is_some_and(PendingTabClose::failed_batch_prepare)
        {
            self.editor_state.pending_tab_close = None;
        }
    }

    fn abandon_tab_close(&mut self, tab: &TabId) {
        self.editor_state
            .pending_tab_close
            .take_if(|pending| &pending.tab.id == tab);
    }

    fn abandon_document_close(&mut self, document: DocumentId) {
        self.editor_state.pending_tab_close.take_if(
            |pending| matches!(pending.phase, TabClosePhase::Saving(Some(id)) if id == document),
        );
    }

    fn abandon_unsaved_close(&mut self) {
        self.editor_state
            .pending_tab_close
            .take_if(|pending| pending.is_asking());
    }

    pub(crate) fn request_tab_save(
        &mut self,
        tab: TabId,
        document: Option<DocumentId>,
        frame: &eframe::Frame,
    ) {
        if self.save_settings_app_file(&tab, document) {
            return;
        }
        let snapshot = self.controller.snapshot();
        let tab = snapshot
            .layouts
            .values()
            .flat_map(taide_layout::service::all_roots)
            .flat_map(crate::tabs::tabs_in)
            .find(|candidate| candidate.id == tab);
        let Some(tab) = tab else {
            return;
        };
        if let TabKind::File { path } = &tab.kind
            && document.is_some_and(|id| self.files.get(path).is_none_or(|file| file.id != id))
        {
            return;
        }
        match crate::save::keymap_request(tab, document, &mut self.store) {
            Ok(Some(crate::save::KeymapSave::File { path, snapshot })) => {
                self.submit(HostCommand::Editor(Command::Save { path, snapshot }));
            }
            Ok(Some(crate::save::KeymapSave::Untitled(tab))) => self.save_untitled(&tab, frame),
            Ok(None) => (),
            Err(error) => self.report_save_failure(error, false),
        }
    }

    fn release_tab(
        &mut self,
        closed: crate::tabs::ClosedNativeTab,
        approved: Option<(DocumentId, u64)>,
    ) -> AppResult<()> {
        if matches!(closed.tab.kind, TabKind::AppFile { .. }) {
            return self.release_settings_app_file(&closed.tab);
        }
        if matches!(closed.tab.kind, TabKind::Untitled { .. }) {
            if let Some(document) = self.untitled.get(&closed.tab.id) {
                let id = document.id;
                let views = self
                    .store
                    .views()
                    .for_document(id)
                    .map(|view| view.id)
                    .collect::<Vec<_>>();
                for view in views {
                    self.store.detach_view(view).map_err(editor_error)?;
                }
                if closed.discarded {
                    let expected = approved
                        .filter(|(document, _)| *document == id)
                        .map(|(_, revision)| revision)
                        .unwrap_or(0);
                    self.store
                        .discard_document(id, expected)
                        .map_err(editor_error)?;
                } else {
                    self.store.release_document(id).map_err(editor_error)?;
                }
                self.untitled.remove(&closed.tab.id);
                self.editor_state.persistence.settled(id);
                self.editor_state.last_edited_views.remove(&id);
            }
            self.editor_state.untitled_failed.remove(&closed.tab.id);
            self.editor_state.untitled_loading.remove(&closed.tab.id);
            return Ok(());
        }
        let TabKind::File { path } = &closed.tab.kind else {
            return Ok(());
        };
        self.release_preview_tab(&closed, path);
        if !closed.has_remaining_file {
            let source = self
                .editor_state
                .missing_drafts
                .get(path)
                .map(|draft| draft.canonical.clone());
            if let Some(source) = source {
                self.editor_state
                    .missing_drafts
                    .retain(|_, draft| draft.canonical != source);
            }
        }
        let Some(file) = self.files.get(path) else {
            if !closed.has_remaining_file {
                self.editor_state.failed.remove(path);
                self.editor_state.refused.remove(path);
            }
            return Ok(());
        };
        let document = file.id;
        let views: Vec<_> = self
            .store
            .views()
            .for_document(document)
            .filter(|view| !closed.has_remaining_file || view.key.tab == closed.tab.id)
            .map(|view| view.id)
            .collect();
        for view in views {
            self.store.detach_view(view).map_err(editor_error)?;
        }
        if closed.has_remaining_file {
            if !self.has_file_tab(&closed.project, document) {
                self.editor_state
                    .draft_homes
                    .forget_tabs(document, &closed.project);
            }
            return Ok(());
        }
        if closed.discarded {
            let revision = match approved {
                Some((id, revision)) if id == document => revision,
                Some(_) => {
                    return Err(editor_error(
                        taide_native_editor::document::EditorError::InvalidIdentity,
                    ));
                }
                None => 0,
            };
            self.store
                .discard_document(document, revision)
                .map_err(editor_error)?;
        } else {
            self.store
                .release_document(document)
                .map_err(editor_error)?;
        }
        self.forget_file_document(document);
        self.editor_state.failed.remove(path);
        Ok(())
    }

    fn forget_file_document(&mut self, document: DocumentId) {
        self.files.retain(|_, file| file.id != document);
        self.editor_state.draft_homes.forget_document(document);
        self.editor_state.persistence.settled(document);
        self.editor_state.last_edited_views.remove(&document);
        self.editor_state.lsp_diagnostics.remove_document(document);
        self.editor_state.observing_files.remove(&document);
        self.editor_state.homeless_documents.remove(&document);
        self.editor_state
            .pending_file_observations
            .remove(&document);
    }

    /// Lets go of what a preview tab leaves behind when another file takes its place: its views at
    /// once, and its document only past [`RETAINED_DOCUMENTS`], so going back to a file keeps its
    /// text and scroll while browsing files never fills the store.
    pub(crate) fn tick_editor_replaced_tabs(&mut self) {
        let snapshot = self.controller.snapshot();
        let layouts = self.services.state.layouts.read();
        let tabs = layouts
            .values()
            .chain(snapshot.layouts.values())
            .flat_map(taide_layout::service::all_roots)
            .flat_map(crate::tabs::tabs_in)
            .collect::<Vec<_>>();
        let live = tabs.iter().map(|tab| &tab.id).collect::<HashSet<_>>();
        let files = self
            .files
            .values()
            .map(|file| file.id)
            .collect::<HashSet<_>>();
        let previews = self.editor_state.editor_locations.owned_previews();
        let closing = self
            .editor_state
            .pending_tab_close
            .as_ref()
            .map(|pending| &pending.tab.id);
        let replaced = self
            .store
            .views()
            .iter()
            .filter(|view| {
                files.contains(&view.document)
                    && !live.contains(&view.key.tab)
                    && closing != Some(&view.key.tab)
                    && !previews.contains(&view.id)
            })
            .map(|view| view.id)
            .collect::<Vec<_>>();
        let excess = self
            .store
            .documents()
            .len()
            .saturating_sub(RETAINED_DOCUMENTS);
        let mut unused = Vec::new();
        if excess > 0 {
            let open = tabs
                .iter()
                .filter_map(|tab| match &tab.kind {
                    TabKind::File { path } => self.files.get(path).map(|file| file.id),
                    _ => None,
                })
                .collect::<HashSet<_>>();
            unused.extend(files.into_iter().filter(|document| {
                !open.contains(document)
                    && !self.is_document_saving(*document)
                    && !self.editor_state.observing_files.contains(document)
            }));
            unused.sort_unstable();
        }
        drop(layouts);
        for view in replaced {
            if let Err(error) = self.store.detach_view(view) {
                self.failure_log
                    .warn(format!("native replaced tab view detach failed: {error:?}"));
            }
        }
        let released = unused
            .into_iter()
            .filter(|document| self.store.release_document(*document).is_ok())
            .take(excess)
            .collect::<Vec<_>>();
        for document in released {
            self.forget_file_document(document);
        }
    }

    pub(crate) fn is_document_saving(&self, document: DocumentId) -> bool {
        self.editor_state.persistence.is_saving(document)
            || self
                .editor_state
                .pending_format_saves
                .contains_key(&document)
    }

    pub(crate) fn tab_close_dialog(&mut self, context: &egui::Context, frame: &eframe::Frame) {
        self.cancel_failed_batch_prepare();
        let Some(pending) = self.editor_state.pending_tab_close.as_ref() else {
            return;
        };
        let tab = pending.tab.clone();
        let busy = !matches!(pending.phase, TabClosePhase::Confirm);
        let automatic_choice = pending.automatic_choice;
        let choice = if automatic_choice.is_some() {
            automatic_choice
        } else if matches!(
            pending.phase,
            TabClosePhase::Confirm | TabClosePhase::Saving(_)
        ) {
            let titles = pending
                .batch
                .as_ref()
                .map(|batch| batch.titles().to_vec())
                .unwrap_or_else(|| vec![tab.title.clone()]);
            let Some(choice) = taide_native_ui::error_boundary::catch_outside(
                context,
                self.shell.root_boundary(),
                || crate::close_dialog::show_titles(context, &self.locale, &titles, busy),
            ) else {
                return;
            };
            choice
        } else {
            None
        };
        if let Some(pending) = self.editor_state.pending_tab_close.as_mut() {
            pending.automatic_choice = None;
        }
        if matches!(
            choice,
            Some(
                crate::close_dialog::CloseChoice::Save | crate::close_dialog::CloseChoice::Discard
            )
        ) && self
            .editor_state
            .pending_tab_close
            .as_ref()
            .and_then(|pending| pending.batch.as_ref())
            .is_some_and(|batch| !batch.is_preparing())
        {
            if let Some(mut batch) = self
                .editor_state
                .pending_tab_close
                .take()
                .and_then(|pending| pending.batch)
            {
                batch.choose(choice.unwrap());
                self.advance_close_batch(batch);
            }
            context.request_repaint();
            return;
        }
        match choice {
            Some(crate::close_dialog::CloseChoice::Cancel) => {
                self.editor_state.pending_tab_close = None;
            }
            Some(crate::close_dialog::CloseChoice::Discard) => {
                if self
                    .editor_state
                    .pending_tab_close
                    .as_ref()
                    .is_some_and(|pending| pending.batch.is_some())
                {
                    self.editor_state
                        .pending_dirty
                        .insert(tab.id.clone(), false);
                }
                let approved = if let TabKind::File { path } = &tab.kind {
                    self.files
                        .get(path)
                        .and_then(|file| self.store.documents().snapshot(file.id).ok())
                        .map(|snapshot| (snapshot.id, snapshot.revision))
                } else {
                    self.untitled
                        .get(&tab.id)
                        .and_then(|document| self.store.documents().snapshot(document.id).ok())
                        .map(|snapshot| (snapshot.id, snapshot.revision))
                };
                if let Some(pending) = self.editor_state.pending_tab_close.as_mut() {
                    pending.phase = TabClosePhase::Ready { discard: true };
                    pending.approved_discard = approved;
                }
            }
            Some(crate::close_dialog::CloseChoice::Save) => {
                if matches!(tab.kind, TabKind::Untitled { .. }) {
                    self.save_untitled(&tab.id, frame);
                    self.abandon_unsaved_close();
                    return;
                }
                if let TabKind::File { path } = &tab.kind
                    && self.editor_state.missing_drafts.contains_key(path)
                {
                    self.save_missing_draft(&tab.id, frame);
                    self.abandon_unsaved_close();
                    return;
                }
                let result = match &tab.kind {
                    TabKind::File { path } => {
                        if let Some(id) = self.tab_document(&tab.id, path) {
                            self.store
                                .save_snapshot(id)
                                .map_err(crate::toast::save_error)
                                .map(|snapshot| {
                                    (
                                        Some(id),
                                        HostCommand::Editor(Command::Save {
                                            path: path.clone(),
                                            snapshot,
                                        }),
                                    )
                                })
                        } else {
                            Ok((
                                None,
                                HostCommand::Editor(Command::SaveMirroredTab(tab.id.clone())),
                            ))
                        }
                    }
                    _ => Err(AppError::Forbidden(
                        "native untitled Save As is not connected".into(),
                    )),
                };
                match result {
                    Ok((document, command)) => {
                        if self.submit(command)
                            && let Some(pending) = self.editor_state.pending_tab_close.as_mut()
                        {
                            pending.phase = if document.is_some_and(|id| {
                                self.store
                                    .documents()
                                    .snapshot(id)
                                    .is_ok_and(|snapshot| !snapshot.dirty)
                            }) {
                                TabClosePhase::Ready { discard: false }
                            } else {
                                TabClosePhase::Saving(document)
                            };
                        }
                    }
                    Err(error) => self.report(&error),
                }
                self.abandon_unsaved_close();
            }
            None => {}
        }
        let ready = self
            .editor_state
            .pending_tab_close
            .as_ref()
            .and_then(|pending| {
                if let TabClosePhase::Ready { discard } = pending.phase {
                    return Some((pending.tab.id.clone(), discard));
                }
                None
            });
        if let Some((tab, discard)) = ready {
            if self
                .editor_state
                .pending_tab_close
                .as_ref()
                .and_then(|pending| pending.batch.as_ref())
                .is_some_and(|batch| batch.is_preparing())
            {
                if let Some(pending) = self.editor_state.pending_tab_close.take()
                    && let Some(mut batch) = pending.batch
                {
                    batch.prepared(crate::tab_close_batch::Prepared {
                        tab: pending.tab,
                        discard,
                        approved: pending.approved_discard,
                    });
                    self.advance_close_batch(batch);
                }
                context.request_repaint();
                return;
            }
            if self.flush_dirty()
                && self.submit(HostCommand::Editor(Command::CloseTab { tab, discard }))
            {
                if let Some(pending) = self.editor_state.pending_tab_close.as_mut() {
                    pending.phase = TabClosePhase::Closing;
                }
            } else {
                context.request_repaint();
            }
        }
    }

    pub(crate) fn save_untitled(&mut self, tab: &TabId, frame: &eframe::Frame) {
        if self.editor_state.saving_untitled.is_some()
            || self.editor_state.saving_missing_draft.is_some()
        {
            return;
        }
        let Some(document) = self.untitled.get(tab) else {
            self.failure_log
                .warn("native untitled document is not loaded".into());
            return;
        };
        let document_id = document.id;
        let project = document.project.clone();
        let root = self
            .services
            .state
            .projects
            .read()
            .get(&project)
            .map(|project| project.root.clone());
        let title = self
            .controller
            .snapshot()
            .layouts
            .values()
            .flat_map(taide_layout::service::all_roots)
            .flat_map(crate::tabs::tabs_in)
            .find(|candidate| &candidate.id == tab)
            .map(|candidate| candidate.title.clone());
        let (Some(root), Some(title)) = (root, title) else {
            return;
        };
        let selected = (self.editor_state.save_picker)(
            frame,
            crate::file_dialogs::SaveRequest {
                directory: root.into(),
                name: title,
                title: presentation::message(&self.locale, "tab.saveAsTitle", &[]),
            },
        );
        let Some(selected) = selected else {
            return;
        };
        let target = match taide_infra::root_guard::resolve_owning_project(
            &self.services.state.projects.read(),
            &selected,
        ) {
            Ok((_, target)) => target,
            Err(error) => {
                self.toasts.ipc_error(&self.locale, &error, Instant::now());
                return;
            }
        };
        if let Some(existing) = self
            .store
            .documents()
            .find(&taide_native_editor::document::DocumentKey::File(target))
            && self
                .store
                .documents()
                .snapshot(existing)
                .is_ok_and(|snapshot| snapshot.dirty)
        {
            self.report(&AppError::Forbidden(DIRTY_SAVE_DESTINATION_REFUSED.into()));
            return;
        }
        let destination = match selected.into_os_string().into_string() {
            Ok(path) => path,
            Err(_) => {
                self.failure_log
                    .warn("native untitled save destination is not UTF-8".into());
                return;
            }
        };
        if !self.flush_dirty() {
            return;
        }
        let snapshot = match self.store.save_snapshot(document_id) {
            Ok(snapshot) => snapshot,
            Err(error) => {
                self.report_save_failure(error, false);
                return;
            }
        };
        if self.submit(HostCommand::Editor(Command::SaveUntitled {
            tab: tab.clone(),
            destination,
            snapshot,
        })) {
            self.editor_state.saving_untitled = Some(tab.clone());
            if let Some(pending) = self
                .editor_state
                .pending_tab_close
                .as_mut()
                .filter(|pending| &pending.tab.id == tab)
            {
                pending.phase = TabClosePhase::Saving(Some(document_id));
            }
        }
    }

    pub(crate) fn save_file_tab_as(&mut self, tab: &TabId, frame: &eframe::Frame) {
        let snapshot = self.controller.snapshot();
        let located = snapshot.layouts.iter().find_map(|(project, layout)| {
            taide_layout::service::all_roots(layout).find_map(|root| {
                let (pane, _) = taide_layout::service::find_tab(root, tab)?;
                crate::tabs::tabs_in(root)
                    .into_iter()
                    .find(|candidate| &candidate.id == tab)
                    .map(|candidate| (project.clone(), pane.clone(), candidate.kind.clone()))
            })
        });
        let Some((project, pane, TabKind::File { path })) = located else {
            return;
        };
        if self.editor_state.missing_drafts.contains_key(&path) {
            self.save_missing_draft(tab, frame);
            return;
        }
        let Some(document) = self.files.get(&path).map(|file| file.id) else {
            return;
        };
        let original = std::path::Path::new(&path);
        let (Some(directory), Some(name)) = (
            original.parent(),
            original.file_name().and_then(|name| name.to_str()),
        ) else {
            return;
        };
        let selected = (self.editor_state.save_picker)(
            frame,
            crate::file_dialogs::SaveRequest {
                directory: directory.into(),
                name: name.into(),
                title: presentation::message(&self.locale, "tab.saveAsTitle", &[]),
            },
        );
        let Some(selected) = selected else {
            return;
        };
        let target = match taide_infra::root_guard::resolve_owning_project(
            &self.services.state.projects.read(),
            &selected,
        ) {
            Ok((_, target)) => target,
            Err(error) => {
                self.toasts.ipc_error(&self.locale, &error, Instant::now());
                return;
            }
        };
        if taide_infra::root_guard::canonicalize_lenient(original)
            .is_ok_and(|source| source == target)
        {
            self.request_tab_save(tab.clone(), Some(document), frame);
            return;
        }
        if let Some(existing) =
            self.store
                .documents()
                .find(&taide_native_editor::document::DocumentKey::File(
                    target.clone(),
                ))
            && self
                .store
                .documents()
                .snapshot(existing)
                .is_ok_and(|snapshot| snapshot.dirty)
        {
            self.report(&AppError::Forbidden(DIRTY_SAVE_DESTINATION_REFUSED.into()));
            return;
        }
        let Some(destination) = target.to_str().map(str::to_owned) else {
            self.failure_log
                .warn("native save as destination is not UTF-8".into());
            return;
        };
        if !self.flush_dirty() {
            return;
        }
        match self.store.save_snapshot(document) {
            Ok(snapshot) => {
                self.submit(HostCommand::Editor(Command::SaveFileAs {
                    project,
                    pane,
                    destination,
                    snapshot,
                }));
            }
            Err(error) => self.report_save_failure(error, false),
        }
    }

    pub(crate) fn save_all_file_tabs(&mut self, frame: &eframe::Frame) {
        let snapshot = self.controller.snapshot();
        let file_tabs = snapshot
            .layouts
            .values()
            .flat_map(taide_layout::service::all_roots)
            .flat_map(crate::tabs::tabs_in)
            .filter_map(|tab| {
                let TabKind::File { path } = &tab.kind else {
                    return None;
                };
                if self.editor_state.missing_drafts.contains_key(path) {
                    return None;
                }
                Some((tab.id.clone(), self.files.get(path)?.id))
            })
            .collect::<Vec<_>>();
        let conflicts = file_tabs
            .iter()
            .filter(|(tab, document)| {
                self.store.has_disk_conflict(*document).unwrap_or(false)
                    || self.editor_state.restore_notices.get(tab)
                        == Some(&BannerVariant::MirrorRestoredConflict)
            })
            .map(|(_, document)| *document)
            .collect::<HashSet<_>>();
        let mut requested = HashSet::new();
        for (tab, document) in file_tabs {
            if conflicts.contains(&document)
                || !requested.insert(document)
                || !self
                    .store
                    .documents()
                    .snapshot(document)
                    .is_ok_and(|current| current.dirty)
            {
                continue;
            }
            self.request_tab_save(tab, Some(document), frame);
        }
    }

    pub(crate) fn save_missing_draft(&mut self, tab: &TabId, frame: &eframe::Frame) {
        if self.editor_state.saving_missing_draft.is_some() {
            return;
        }
        let path = self
            .controller
            .snapshot()
            .layouts
            .values()
            .flat_map(taide_layout::service::all_roots)
            .flat_map(crate::tabs::tabs_in)
            .find_map(|candidate| {
                if &candidate.id != tab {
                    return None;
                }
                match &candidate.kind {
                    TabKind::File { path } => Some(path.clone()),
                    _ => None,
                }
            });
        let Some(path) = path else {
            return;
        };
        if self.editor_state.loading.contains(&path) {
            return;
        }
        let Some(draft) = self.editor_state.missing_drafts.get(&path).cloned() else {
            return;
        };
        let original = std::path::Path::new(&path);
        let Some(parent) = original.parent() else {
            return;
        };
        let Some(name) = original.file_name().and_then(|name| name.to_str()) else {
            return;
        };
        let selected = (self.editor_state.save_picker)(
            frame,
            crate::file_dialogs::SaveRequest {
                directory: parent.into(),
                name: name.into(),
                title: presentation::message(&self.locale, "tab.saveAsTitle", &[]),
            },
        );
        let Some(selected) = selected else {
            return;
        };
        let target = match taide_infra::root_guard::resolve_owning_project(
            &self.services.state.projects.read(),
            &selected,
        ) {
            Ok((_, target)) => target,
            Err(error) => {
                self.toasts.ipc_error(&self.locale, &error, Instant::now());
                return;
            }
        };
        if let Some(document) = self
            .store
            .documents()
            .find(&taide_native_editor::document::DocumentKey::File(target))
            && self
                .store
                .documents()
                .snapshot(document)
                .is_ok_and(|snapshot| snapshot.dirty)
        {
            self.report(&AppError::Forbidden(DIRTY_SAVE_DESTINATION_REFUSED.into()));
            return;
        }
        let destination = match selected.into_os_string().into_string() {
            Ok(path) => path,
            Err(_) => {
                self.failure_log
                    .warn("native save destination is not UTF-8".into());
                return;
            }
        };
        if !self.flush_dirty() {
            return;
        }
        if self.submit(HostCommand::Editor(Command::SaveMissingDraft {
            tab: tab.clone(),
            draft,
            destination,
        })) {
            self.editor_state.saving_missing_draft = Some(tab.clone());
            if let Some(pending) = self
                .editor_state
                .pending_tab_close
                .as_mut()
                .filter(|pending| &pending.tab.id == tab)
            {
                pending.phase = TabClosePhase::Saving(None);
            }
        }
    }

    pub(crate) fn release_project_documents(&mut self, project: &ProjectId) {
        let live_tabs = self
            .services
            .state
            .layouts
            .read()
            .values()
            .flat_map(taide_layout::service::all_roots)
            .flat_map(crate::tabs::tabs_in)
            .map(|tab| tab.id.clone())
            .collect::<HashSet<_>>();
        let documents = self
            .files
            .values()
            .filter(|file| {
                file.project.as_ref() == Some(project)
                    || self.editor_state.draft_homes.has_project(file.id, project)
            })
            .map(|file| file.id)
            .chain(
                self.untitled
                    .values()
                    .filter(|draft| &draft.project == project)
                    .map(|draft| draft.id),
            )
            .collect::<HashSet<_>>();
        for document in documents {
            let closed_views = self
                .store
                .views()
                .for_document(document)
                .filter(|view| !live_tabs.contains(&view.key.tab))
                .map(|view| view.id)
                .collect::<Vec<_>>();
            for view in closed_views {
                if let Err(error) = self.store.detach_view(view) {
                    self.report(&editor_error(error));
                }
            }
            let is_undrafted = self.is_unsaved_document(document)
                && !self.draft_projects(document).contains(project);
            if is_undrafted || self.store.views().for_document(document).next().is_some() {
                let owners = self
                    .files
                    .iter()
                    .filter(|(_, file)| file.id == document)
                    .map(|(path, _)| {
                        let owner = taide_infra::root_guard::resolve_owning_project(
                            &self.services.state.projects.read(),
                            std::path::Path::new(path),
                        )
                        .ok()
                        .map(|(owner, _)| owner);
                        (path.clone(), owner)
                    })
                    .collect::<Vec<_>>();
                for (path, owner) in owners {
                    if let Some(file) = self.files.get_mut(&path) {
                        file.project = owner;
                    }
                }
                continue;
            }
            let released = match self.store.documents().snapshot(document) {
                Ok(snapshot) if snapshot.dirty => {
                    self.store.discard_document(document, snapshot.revision)
                }
                Ok(_) => self.store.release_document(document),
                Err(_) => Ok(()),
            };
            if let Err(error) = released {
                self.report(&editor_error(error));
                continue;
            }
            self.untitled.retain(|_, draft| draft.id != document);
            self.forget_file_document(document);
        }
        self.editor_state.draft_homes.forget_project(project);
    }

    /// Drops what the project's file tabs last failed to read, and what no tab shows any more, so
    /// that a project opened again reads its files anew like the remounted original `EditorPane`.
    pub(crate) fn retry_unread_files(&mut self, project: &ProjectId) {
        use crate::tabs::project_has_file_tab;
        let layouts = self.services.state.layouts.read();
        let is_kept = |path: &str| {
            layouts
                .iter()
                .any(|(owner, layout)| owner != project && project_has_file_tab(layout, path))
                && layouts
                    .get(project)
                    .is_none_or(|layout| !project_has_file_tab(layout, path))
        };
        self.editor_state.failed.retain(|path, _| is_kept(path));
        self.editor_state
            .missing_drafts
            .retain(|path, _| is_kept(path));
    }

    /// Every unsaved document a project can keep a draft of. Files outside every project have no
    /// draft; [`NativeApplication::unsaved_outside_files`] asks about those instead.
    pub(crate) fn drafts(&self) -> Vec<Draft> {
        let files = self.unsaved_files().into_iter().flat_map(|file| {
            let content = self.unsaved_text(file.document);
            file.projects.into_iter().filter_map(move |project| {
                Some(Draft {
                    project,
                    target: DraftTarget::File(file.path.clone()),
                    content: content.clone()?,
                })
            })
        });
        let untitled = self.untitled.iter().filter_map(|(tab, document)| {
            Some(Draft {
                project: document.project.clone(),
                target: DraftTarget::Untitled(tab.clone()),
                content: self.unsaved_text(document.id)?,
            })
        });
        files.chain(untitled).collect()
    }

    /// The unsaved files no project keeps a draft of, which a closing app would lose, in path
    /// order: files outside every project, and files whose project still keeps an older draft.
    pub(crate) fn unsaved_outside_files(&self) -> Vec<UnsavedFile> {
        let mut files = self.unsaved_files();
        files.retain(|file| file.projects.is_empty());
        files.sort_unstable_by(|left, right| left.path.cmp(&right.path));
        files
    }

    fn unsaved_files(&self) -> Vec<UnsavedFile> {
        let mut seen = HashSet::new();
        self.files
            .iter()
            .map(|(path, file)| (file.id, path.clone()))
            .chain(
                self.editor_state
                    .peek_models
                    .files()
                    .map(|(document, path, _)| (document, path)),
            )
            .filter(|(document, _)| {
                seen.insert(*document)
                    && self
                        .store
                        .documents()
                        .snapshot(*document)
                        .is_ok_and(|snapshot| snapshot.dirty)
            })
            .map(|(document, path)| UnsavedFile {
                document,
                path,
                projects: self.draft_projects(document),
            })
            .collect()
    }

    fn unsaved_text(&self, document: DocumentId) -> Option<String> {
        self.store
            .documents()
            .snapshot(document)
            .ok()
            .filter(|snapshot| snapshot.dirty)
            .map(|snapshot| snapshot.file_text())
    }

    /// Whether a question about unsaved work covers the windows: closing a tab, or leaving the app
    /// with files no draft can keep.
    pub(crate) fn is_close_question_open(&self) -> bool {
        self.editor_state.pending_tab_close.is_some()
            || matches!(
                self.editor_state.exit_request,
                Some(ExitRequest::Confirm | ExitRequest::Saving)
            )
    }

    /// Asks whether to save the files no draft can keep before the app exits.
    pub(crate) fn exit_dialog(&mut self, context: &egui::Context) {
        let is_saving = match self.editor_state.exit_request {
            Some(ExitRequest::Confirm) => false,
            Some(ExitRequest::Saving) => true,
            Some(ExitRequest::Waiting { .. }) | None => return,
        };
        let files = self.unsaved_outside_files();
        if files.is_empty() {
            return;
        }
        let titles = files
            .iter()
            .map(|file| {
                std::path::Path::new(&file.path).file_name().map_or_else(
                    || file.path.clone(),
                    |name| name.to_string_lossy().into_owned(),
                )
            })
            .collect::<Vec<_>>();
        let Some(Some(choice)) = taide_native_ui::error_boundary::catch_outside(
            context,
            self.shell.root_boundary(),
            || crate::close_dialog::show_titles(context, &self.locale, &titles, is_saving),
        ) else {
            return;
        };
        self.editor_state.exit_request = match choice {
            crate::close_dialog::CloseChoice::Cancel => None,
            crate::close_dialog::CloseChoice::Discard => {
                self.mark_tabs_saved(&files);
                Some(ExitRequest::Waiting {
                    discards_outside_files: true,
                })
            }
            crate::close_dialog::CloseChoice::Save => {
                self.save_outside_files(files);
                Some(ExitRequest::Saving)
            }
        };
        context.request_repaint();
    }

    fn mark_tabs_saved(&mut self, files: &[UnsavedFile]) {
        let documents = files
            .iter()
            .map(|file| file.document)
            .collect::<HashSet<_>>();
        let tabs = self
            .services
            .state
            .layouts
            .read()
            .values()
            .flat_map(taide_layout::service::all_roots)
            .flat_map(crate::tabs::tabs_in)
            .filter(|tab| {
                matches!(&tab.kind, TabKind::File { path }
                    if self.files.get(path).is_some_and(|file| documents.contains(&file.id)))
            })
            .map(|tab| tab.id.clone())
            .collect::<Vec<_>>();
        for tab in tabs {
            self.editor_state.pending_dirty.insert(tab, false);
        }
    }

    fn save_outside_files(&mut self, files: Vec<UnsavedFile>) {
        for UnsavedFile { document, path, .. } in files {
            match self.store.save_snapshot(document) {
                Ok(snapshot) => {
                    self.submit(HostCommand::Editor(Command::Save { path, snapshot }));
                }
                Err(error) => self.report_save_failure(error, false),
            }
        }
    }

    pub(crate) fn choose_disk(&mut self, tab: &TabId, action: BannerAction) {
        if action == BannerAction::Dismiss {
            self.editor_state.restore_notices.remove(tab);
            return;
        }
        if self.editor_state.pending_disk_choice.is_some() || self.is_close_question_open() {
            return;
        }
        let selected = self
            .controller
            .snapshot()
            .layouts
            .values()
            .flat_map(taide_layout::service::all_roots)
            .flat_map(crate::tabs::tabs_in)
            .find_map(|candidate| {
                if &candidate.id != tab {
                    return None;
                }
                match &candidate.kind {
                    TabKind::File { path } => Some(path.clone()),
                    _ => None,
                }
            });
        let Some(path) = selected else {
            return;
        };
        let Some(file) = self.files.get(&path) else {
            return;
        };
        let document = file.id;
        let live = match self.store.documents().snapshot(document) {
            Ok(live) => live,
            Err(error) => {
                self.failure_log
                    .warn(format!("native disk choice snapshot failed: {error:?}"));
                return;
            }
        };
        let choice = match action {
            BannerAction::ViewDisk => DiskChoice::ViewDisk,
            BannerAction::KeepMine => DiskChoice::KeepMine,
            BannerAction::Dismiss => return,
        };
        if !self.flush_dirty() {
            return;
        }
        if self.submit(HostCommand::Editor(Command::ChooseDisk {
            path,
            document,
            revision: live.revision,
            choice,
        })) {
            self.editor_state.pending_disk_choice = Some(document);
        }
    }

    pub(crate) fn queue_project_observations(&mut self, project: &ProjectId) {
        for file in self
            .files
            .values()
            .filter(|file| file.project.as_ref() == Some(project))
        {
            if let Ok(snapshot) = self.store.documents().snapshot(file.id)
                && let taide_native_editor::document::DocumentKey::File(canonical) = snapshot.key
                && let Some(path) = canonical.to_str()
            {
                self.editor_state
                    .pending_file_observations
                    .insert(file.id, path.into());
            }
        }
    }

    /// Rereads the changed files, at most [`OBSERVED_FILES`] at a time: many open files can change at
    /// once (a branch switch), and the host queue must keep room for what the user does meanwhile.
    /// Each answer wakes the next frame, which sends the rest.
    pub(crate) fn flush_observations(&mut self) {
        if self.closing.is_some()
            || self.is_exit_ready
            || self.services.state.is_shutting_down()
            || self.editor_state.pending_disk_choice.is_some()
            || self.is_close_question_open()
            || self.editor_state.saving_untitled.is_some()
            || self.editor_state.saving_missing_draft.is_some()
        {
            return;
        }
        let pending = self
            .editor_state
            .pending_file_observations
            .iter()
            .map(|(document, path)| (*document, path.clone()))
            .collect::<Vec<_>>();
        for (document, path) in pending {
            if self.editor_state.observing_files.contains(&document) {
                continue;
            }
            if self.store.documents().snapshot(document).is_err() {
                self.editor_state
                    .pending_file_observations
                    .remove(&document);
                continue;
            }
            if self.editor_state.observing_files.len() >= OBSERVED_FILES {
                break;
            }
            if self.submit(HostCommand::Editor(Command::ObserveFile { path, document })) {
                self.editor_state
                    .pending_file_observations
                    .remove(&document);
                self.editor_state.observing_files.insert(document);
            } else {
                break;
            }
        }
    }

    pub(crate) fn draft_project(&self, document: DocumentId) -> Option<ProjectId> {
        self.draft_projects(document).into_iter().next()
    }

    pub(crate) fn draft_projects(&self, document: DocumentId) -> Vec<ProjectId> {
        self.untitled
            .values()
            .find(|draft| draft.id == document)
            .map_or_else(
                || self.editor_state.draft_homes.of(document),
                |draft| vec![draft.project.clone()],
            )
    }

    fn is_unsaved_document(&self, document: DocumentId) -> bool {
        self.store
            .documents()
            .snapshot(document)
            .is_ok_and(|snapshot| snapshot.dirty)
    }

    fn tab_project(&self, tab: &TabId) -> Option<ProjectId> {
        self.services
            .state
            .layouts
            .read()
            .iter()
            .find(|(_, layout)| {
                taide_layout::service::all_roots(layout)
                    .any(|root| taide_layout::service::find_tab(root, tab).is_some())
            })
            .map(|(project, _)| project.clone())
    }

    fn tab_document(&self, tab: &TabId, path: &str) -> Option<DocumentId> {
        let document = self.files.get(path)?.id;
        let is_waiting = !self.is_unsaved_document(document)
            && self.tab_project(tab).is_some_and(|project| {
                let homes = &self.editor_state.draft_homes;
                homes.is_due(document, &project, || false) || homes.is_held(document, &project)
            });
        (!is_waiting).then_some(document)
    }

    fn file_tab_document(&self, tab: &TabId) -> Option<(DocumentId, ProjectId, bool)> {
        let layouts = self.services.state.layouts.read();
        layouts.iter().find_map(|(project, layout)| {
            let tab = taide_layout::service::all_roots(layout)
                .flat_map(crate::tabs::tabs_in)
                .find(|candidate| &candidate.id == tab)?;
            let TabKind::File { path } = &tab.kind else {
                return None;
            };
            Some((self.files.get(path)?.id, project.clone(), tab.dirty))
        })
    }

    fn is_tab_draft_held(&self, tab: &TabId) -> bool {
        let is_closing = self
            .editor_state
            .pending_tab_close
            .as_ref()
            .is_some_and(|pending| &pending.tab.id == tab);
        !is_closing
            && self
                .file_tab_document(tab)
                .is_some_and(|(document, project, is_dirty)| {
                    let homes = &self.editor_state.draft_homes;
                    homes.is_held(document, &project)
                        || is_dirty && !homes.has_project(document, &project)
                })
    }

    fn settle_saved_draft(&mut self, tab: &TabId) {
        if let Some((document, project, _)) = self.file_tab_document(tab) {
            let home = Some(project.clone());
            self.editor_state.draft_homes.keep(document, &project, home);
        }
    }

    fn has_file_tab(&self, project: &ProjectId, document: DocumentId) -> bool {
        self.services
            .state
            .layouts
            .read()
            .get(project)
            .into_iter()
            .flat_map(taide_layout::service::all_roots)
            .flat_map(crate::tabs::tabs_in)
            .any(|tab| {
                matches!(&tab.kind, TabKind::File { path }
                    if self.files.get(path).is_some_and(|file| file.id == document))
            })
    }

    fn mark_unrestored_draft(&mut self, document: DocumentId, project: &ProjectId) {
        let tabs = self
            .controller
            .snapshot()
            .layouts
            .get(project)
            .into_iter()
            .flat_map(taide_layout::service::all_roots)
            .flat_map(crate::tabs::tabs_in)
            .filter(|tab| {
                matches!(&tab.kind, TabKind::File { path }
                    if self.files.get(path).is_some_and(|file| file.id == document))
            })
            .map(|tab| tab.id.clone())
            .collect::<Vec<_>>();
        for tab in tabs {
            self.submit(HostCommand::Editor(Command::SetDirty { tab, dirty: true }));
        }
    }

    fn prepare_tab_draft(
        &self,
        prepared: PreparedDocument,
        project: Option<&ProjectId>,
    ) -> PreparedDocument {
        let prepared = match project {
            Some(project) => prepared.for_project(project),
            None => prepared,
        };
        let key = taide_native_editor::document::DocumentKey::File(prepared.canonical().to_owned());
        let is_kept = self
            .store
            .documents()
            .find(&key)
            .zip(prepared.home())
            .is_some_and(|(document, home)| self.draft_projects(document).contains(home));
        if is_kept {
            return prepared;
        }
        prepared.restoring_open_document()
    }

    fn settle_tab_draft(
        &mut self,
        project: &ProjectId,
        committed: &taide_native_ui::document_admission::CommittedDocument,
    ) {
        let document = committed.document;
        if committed.is_draft_held {
            self.editor_state.draft_homes.hold(document, project);
            return;
        }
        self.editor_state
            .draft_homes
            .keep(document, project, committed.home.clone());
        if committed.home.is_some()
            && committed.restored_conflict.is_none()
            && let Ok(snapshot) = self.store.documents().snapshot(document)
            && snapshot.dirty
        {
            self.editor_state.persistence.request_mirror(
                document,
                snapshot.revision,
                Instant::now(),
            );
        }
    }

    pub(crate) fn find_peek_drafts(&mut self) {
        let unknown = self
            .editor_state
            .peek_models
            .files()
            .filter_map(|(document, path, project)| Some((document, path, project?)))
            .filter(|(document, _, project)| {
                !self
                    .editor_state
                    .draft_homes
                    .has_project(*document, project)
            })
            .collect::<Vec<_>>();
        for (document, path, project) in unknown {
            match taide_file::service::has_mirror(
                &self.services.state.paths,
                &project,
                std::path::Path::new(&path),
            ) {
                Ok(false) => {
                    self.editor_state
                        .draft_homes
                        .keep(document, &project, Some(project.clone()))
                }
                Ok(true) | Err(_) => self.editor_state.draft_homes.hold(document, &project),
            }
        }
    }

    /// Whether `document` holds unsaved work of a project whose folder is gone. Its text and its
    /// draft are then all that is left of the work, so the tab keeps showing the text.
    fn is_unsaved_without_folder(&self, document: DocumentId) -> bool {
        self.store
            .documents()
            .snapshot(document)
            .is_ok_and(|snapshot| snapshot.dirty)
            && self.draft_projects(document).into_iter().any(|project| {
                taide_infra::root_guard::project_root(
                    &self.services.state.projects.read(),
                    &project,
                )
                .is_ok_and(|root| taide_infra::root_guard::is_missing_root(&root))
            })
    }

    pub(crate) fn auto_save_delay(&self, document: DocumentId) -> Duration {
        if self.editor_state.peek_models.owns(document) {
            return Duration::ZERO;
        }
        if self.editor_state.deleted_documents.contains(&document)
            || self.editor_state.homeless_documents.contains(&document)
        {
            return Duration::ZERO;
        }
        if self
            .store
            .documents()
            .snapshot(document)
            .is_ok_and(|snapshot| {
                self.editor_state.missing_drafts.values().any(|draft| {
                    snapshot.key
                        == taide_native_editor::document::DocumentKey::File(draft.canonical.clone())
                })
            })
        {
            return Duration::ZERO;
        }
        if self
            .store
            .documents()
            .snapshot(document)
            .is_ok_and(|snapshot| {
                matches!(
                    snapshot.key,
                    taide_native_editor::document::DocumentKey::File(_)
                ) && !snapshot.metadata.read_only
            })
        {
            return Duration::from_millis(u64::from(
                self.services.state.settings.read().auto_save_delay_ms,
            ));
        }
        Duration::ZERO
    }

    pub(crate) fn flush_persistence(&mut self, context: &egui::Context) {
        if self.closing.is_some()
            || self.is_exit_ready
            || self.services.state.is_shutting_down()
            || self.is_close_question_open()
            || self.editor_state.exit_request.is_some()
            || self.editor_state.pending_disk_choice.is_some()
            || self.editor_state.saving_untitled.is_some()
            || self.editor_state.saving_missing_draft.is_some()
        {
            return;
        }
        let now = Instant::now();
        for due in self.editor_state.persistence.due(now) {
            if self.editor_state.observing_files.contains(&due.document) {
                continue;
            }
            let Ok(snapshot) = self.store.documents().snapshot(due.document) else {
                self.editor_state.persistence.settled(due.document);
                continue;
            };
            if due.save {
                if let taide_native_editor::document::DocumentKey::File(canonical) = &snapshot.key
                    && !snapshot.metadata.read_only
                    && !self.auto_save_delay(due.document).is_zero()
                {
                    let path = self
                        .files
                        .iter()
                        .find(|(_, file)| file.id == due.document)
                        .map(|(path, _)| path.clone())
                        .or_else(|| canonical.to_str().map(String::from));
                    if let Some(path) = path {
                        match self.store.save_snapshot(due.document) {
                            Ok(snapshot) => {
                                if !self.submit(HostCommand::Editor(Command::AutoSave {
                                    path,
                                    snapshot,
                                })) {
                                    context
                                        .request_repaint_after(crate::persistence::MIRROR_DEBOUNCE);
                                    return;
                                }
                            }
                            Err(error) => self.report_save_failure(error, true),
                        }
                    }
                    continue;
                }
                self.editor_state
                    .persistence
                    .disable_auto_save(due.document);
            }
            let projects = self.draft_projects(due.document);
            if due.mirror && !projects.is_empty() {
                match self.store.documents().snapshot(due.document) {
                    Ok(snapshot) => {
                        if let Some(job) =
                            self.editor_state.persistence.mirror_job(snapshot, projects)
                        {
                            if !self.submit(HostCommand::Editor(Command::MirrorDraft(job.clone())))
                            {
                                context.request_repaint_after(crate::persistence::MIRROR_DEBOUNCE);
                                return;
                            }
                            self.editor_state.persistence.mirror_started(&job);
                        }
                    }
                    Err(error) => log::warn!("native draft mirror snapshot failed: {error:?}"),
                }
            }
        }
        if let Some(deadline) = self.editor_state.persistence.next_wake() {
            let wait = deadline.saturating_duration_since(now);
            context.request_repaint_after(if wait.is_zero() {
                crate::persistence::MIRROR_DEBOUNCE
            } else {
                wait
            });
        }
    }

    pub(crate) fn tick_editor_language_features(&mut self, context: &egui::Context) {
        self.editor_state.editor_symbols.follow(&self.store);
        self.reconcile_builtin_json(context);
        if self.closing.is_none() && !self.services.state.is_shutting_down() {
            self.editor_state.editor_selection_ranges.tick_native(
                &self.store,
                &self.services.tasks,
                context,
            );
        }
        self.reconcile_lsp();
        self.poll_native_formatting();
        self.dispatch_completion(context);
        if let Some(delay) = self
            .editor_state
            .editor_symbols
            .next_refresh(Instant::now())
        {
            context.request_repaint_after(delay);
        }
        if let Some(delay) = self
            .editor_state
            .editor_folding
            .next_refresh(Instant::now())
        {
            context.request_repaint_after(delay);
        }
        self.poll_lsp();
        if let Some(lsp) = &self.editor_state.lsp
            && let Some(error) = self.editor_state.editor_rename.poll(&mut self.store, lsp)
        {
            self.toasts.ipc_error(&self.locale, &error, Instant::now());
        }
        for (document, view) in self.editor_state.editor_rename.take_edited() {
            if let Some(view) = view {
                self.editor_state.last_edited_views.insert(document, view);
            }
            self.record_document_edit(document);
        }
        if let Some(lsp) = &self.editor_state.lsp {
            self.editor_state
                .editor_code_actions
                .dispatch(lsp, Instant::now());
            if let Some(delay) = self
                .editor_state
                .editor_code_actions
                .next_refresh(Instant::now())
            {
                context.request_repaint_after(delay);
            }
            let (error, finished) = self
                .editor_state
                .editor_code_actions
                .poll(&mut self.store, lsp);
            if let Some(error) = error {
                self.toasts.ipc_error(&self.locale, &error, Instant::now());
            }
            if let Some(finished) = finished {
                self.consume_code_action_navigation(finished);
            }
        }
        if let Some((document, view)) = self.editor_state.editor_code_actions.take_edited() {
            self.editor_state.last_edited_views.insert(document, view);
            self.record_document_edit(document);
        }
    }

    pub(crate) fn tick_editor_suspended_documents(&mut self) {
        if !self.workspace_busy() {
            self.editor_state.workspace_activity = None;
            for document in std::mem::take(&mut self.editor_state.workspace_suspended) {
                if let Ok(snapshot) = self.store.documents().snapshot(document)
                    && snapshot.dirty
                {
                    let mirror = self.draft_project(document).is_some();
                    let auto_save = self.auto_save_delay(document);
                    self.editor_state.persistence.changed(
                        document,
                        snapshot.revision,
                        Instant::now(),
                        mirror,
                        auto_save,
                    );
                }
            }
        }
    }

    pub(crate) fn tick_editor_persistence(&mut self, context: &egui::Context) {
        if !self.workspace_busy() {
            self.flush_observations();
            self.flush_persistence(context);
        }
    }

    pub(crate) fn tick_editor_frame(
        &mut self,
        context: &egui::Context,
        snapshot: &taide_native_ui::snapshot::ShellSnapshot,
    ) {
        self.editor_state.editor_view_state.begin_frame(&self.store);
        self.editor_state
            .editor_markdown
            .reconcile(context, &snapshot.layouts, &self.store);
    }

    pub(crate) fn show_editor_requests(
        &mut self,
        context: &egui::Context,
        frame: &eframe::Frame,
        changed_documents: HashMap<DocumentId, ViewId>,
        load_untitled: Vec<TabId>,
        save_missing_drafts: Vec<TabId>,
        load_files: Vec<(String, TabId)>,
    ) {
        let now = Instant::now();
        for (document, view) in changed_documents {
            self.editor_state.last_edited_views.insert(document, view);
            if let Ok(snapshot) = self.store.documents().snapshot(document) {
                let mirror = self.draft_project(document).is_some();
                let auto_save = self.auto_save_delay(document);
                self.editor_state.persistence.changed(
                    document,
                    snapshot.revision,
                    now,
                    mirror,
                    auto_save,
                );
            }
        }
        for tab in load_untitled {
            if self.editor_state.untitled_loading.insert(tab.clone())
                && !self.submit(HostCommand::Editor(Command::OpenUntitled(tab.clone())))
            {
                self.editor_state.untitled_loading.remove(&tab);
                context.request_repaint();
            }
        }
        for tab in save_missing_drafts {
            self.save_missing_draft(&tab, frame);
        }
        for (path, tab) in load_files {
            if self.editor_state.loading.insert(path.clone()) {
                self.editor_state
                    .loading_file_tabs
                    .insert(path.clone(), tab);
                if !self.submit(HostCommand::Editor(Command::OpenDocument(path.clone()))) {
                    self.editor_state.loading.remove(&path);
                    self.editor_state.loading_file_tabs.remove(&path);
                    context.request_repaint();
                }
            }
        }
    }

    fn tick_editor_semantic_tokens(&mut self, context: &egui::Context) {
        let now = Instant::now();
        let enabled = self.closing.is_none()
            && !self.is_exit_ready
            && !self.services.state.is_shutting_down()
            && self
                .services
                .state
                .settings
                .read()
                .editor_semantic_highlighting;
        let (requests, wake) = self.editor_state.surface.semantic.tick(
            &self.store,
            enabled,
            self.editor_state.editor_syntax.semantic_styles(),
            |project, document| crate::editor_semantic_tokens::Providers {
                all: self
                    .editor_state
                    .lsp
                    .as_ref()
                    .map_or_else(HashSet::new, |lsp| {
                        lsp.semantic_token_providers(project, document)
                    }),
                ready: self
                    .editor_state
                    .lsp
                    .as_ref()
                    .map_or_else(HashSet::new, |lsp| {
                        lsp.ready_semantic_token_providers(project, document)
                    }),
            },
            now,
        );
        if let Some(wake) = wake {
            context.request_repaint_after(wake);
        }
        for request in requests {
            let rejected = request.clone();
            if self
                .editor_state
                .lsp
                .as_ref()
                .is_none_or(|lsp| lsp.semantic_tokens(request).is_err())
            {
                self.editor_state.surface.semantic.accept(
                    &self.store,
                    &rejected,
                    Err(taide_lsp::native::Failure::TransportClosed),
                    now,
                );
            }
        }
    }

    pub(crate) fn reconcile_editor_features(
        &mut self,
        context: &egui::Context,
        snapshot: &taide_native_ui::snapshot::ShellSnapshot,
        scopes: &[WindowScope],
    ) -> PendingEditorCommands {
        let document_edits = std::mem::take(&mut self.editor_state.document_edits);
        self.editor_state
            .editor_find
            .retain(|view, _| self.store.views().get(*view).is_some());
        self.editor_state.editor_problems.retain(&self.store);
        let projects = snapshot
            .projects
            .iter()
            .map(|project| project.id.clone())
            .collect();
        self.editor_state.editor_locations.reconcile(
            &self.store,
            &projects,
            |project, document, kind| {
                self.editor_state
                    .lsp
                    .as_ref()
                    .map_or_else(HashSet::new, |lsp| {
                        lsp.location_providers(project, document, kind)
                    })
            },
        );
        self.editor_state
            .editor_locations
            .retain_active(&snapshot.layouts, scopes);
        self.editor_state
            .editor_locations
            .detach_retired(&mut self.store);
        let inlay_hint_previews = self.editor_state.editor_locations.preview_views();
        self.editor_state.editor_selection_ranges.reconcile(
            &mut self.store,
            |request| {
                self.closing.is_none()
                    && (request.source == request.owner
                        || inlay_hint_previews.contains(&request.source))
                    && snapshot.layouts.iter().any(|(project, layout)| {
                        projects.contains(project)
                            && scopes
                                .iter()
                                .any(|scope| request.is_active(project, layout, scope))
                    })
            },
            |project, document| {
                self.editor_state
                    .lsp
                    .as_ref()
                    .map_or_else(HashSet::new, |lsp| {
                        lsp.selection_range_providers(project, document)
                    })
            },
        );
        let code_lens_enabled = self.services.state.settings.read().editor_code_lens_enabled;
        self.editor_state.editor_code_lenses.reconcile(
            &self.store,
            |request| {
                code_lens_enabled
                    && self.closing.is_none()
                    && (request.source == request.owner
                        || inlay_hint_previews.contains(&request.source))
                    && projects.contains(&request.project)
                    && snapshot
                        .layouts
                        .get(&request.project)
                        .is_some_and(|layout| {
                            scopes.iter().any(|scope| request.is_active(layout, scope))
                        })
            },
            |project, document| {
                self.editor_state
                    .lsp
                    .as_ref()
                    .map_or_else(HashSet::new, |lsp| {
                        lsp.code_lens_providers(project, document)
                    })
            },
        );
        self.tick_editor_semantic_tokens(context);
        self.editor_state.editor_inlay_hints.reconcile(
            &self.store,
            |request| {
                self.closing.is_none()
                    && (request.source == request.owner
                        || inlay_hint_previews.contains(&request.source))
                    && projects.contains(&request.project)
                    && snapshot
                        .layouts
                        .get(&request.project)
                        .is_some_and(|layout| {
                            scopes.iter().any(|scope| request.is_active(layout, scope))
                        })
            },
            |project, document| {
                self.editor_state
                    .lsp
                    .as_ref()
                    .map_or_else(HashSet::new, |lsp| {
                        lsp.inlay_hint_providers(project, document)
                    })
            },
        );
        self.editor_state.editor_highlights.reconcile(
            &self.store,
            |request| {
                self.closing.is_none()
                    && request.project.as_ref().is_none_or(|project| {
                        projects.contains(project)
                            && snapshot.layouts.get(project).is_some_and(|layout| {
                                scopes.iter().any(|scope| request.is_active(layout, scope))
                            })
                    })
            },
            |project, document| {
                self.editor_state
                    .lsp
                    .as_ref()
                    .map_or_else(HashSet::new, |lsp| {
                        lsp.highlight_providers(project, document)
                    })
            },
        );
        self.editor_state.editor_documentation.reconcile(
            &self.store,
            &projects,
            |request| {
                snapshot
                    .layouts
                    .get(&request.project)
                    .is_some_and(|layout| {
                        scopes.iter().any(|scope| request.is_active(layout, scope))
                    })
            },
            |project, document, kind| {
                crate::editor_documentation::providers(
                    self.editor_state.lsp.as_ref(),
                    project,
                    document,
                    kind,
                )
            },
        );
        if self
            .editor_state
            .editor_documentation
            .poll_builtin(&self.store)
        {
            context.request_repaint();
        }
        self.editor_state.editor_completion.reconcile(
            &self.store,
            &projects,
            |request| {
                snapshot
                    .layouts
                    .get(&request.project)
                    .is_some_and(|layout| {
                        scopes.iter().any(|scope| request.is_active(layout, scope))
                    })
            },
            |project, document| {
                self.editor_state
                    .lsp
                    .as_ref()
                    .map_or_else(HashSet::new, |lsp| {
                        lsp.completion_providers(project, document)
                    })
            },
        );
        if self.editor_state.editor_completion.poll_supply(&self.store)
            || self.editor_state.editor_completion.has_queued()
        {
            context.request_repaint();
        }
        self.editor_state
            .editor_completion
            .inline
            .reconcile_credentials(&self.services);
        self.editor_state.editor_completion.inline.reconcile(
            &self.store,
            &self.services.state.settings.read(),
            |origin| {
                projects.contains(&origin.project)
                    && snapshot.layouts.get(&origin.project).is_some_and(|layout| {
                        scopes.iter().any(|scope| {
                            crate::symbol_sidebar::window_tree(&origin.project, layout, scope)
                                .is_some_and(|(root, _)| {
                                    taide_native_ui::snapshot::active_tab(
                                        root,
                                        &origin.owner_key.pane,
                                    )
                                    .is_some_and(|tab| tab.id == origin.owner_key.tab)
                                })
                        })
                    })
            },
        );
        let cancelled_edits = self.editor_state.editor_completion.inline_edit.reconcile(
            &self.store,
            &self.services,
            |origin| {
                projects.contains(&origin.project)
                    && snapshot.layouts.get(&origin.project).is_some_and(|layout| {
                        scopes.iter().any(|scope| {
                            crate::symbol_sidebar::window_tree(&origin.project, layout, scope)
                                .is_some_and(|(root, _)| {
                                    taide_native_ui::snapshot::active_tab(
                                        root,
                                        &origin.owner_key.pane,
                                    )
                                    .is_some_and(|tab| tab.id == origin.owner_key.tab)
                                })
                        })
                    })
            },
        );
        if cancelled_edits > 0 {
            self.editor_state
                .editor_completion
                .edit_notices
                .push(crate::editor_completion::EditNotice::Cancelled);
        }
        for notice in std::mem::take(&mut self.editor_state.editor_completion.edit_notices) {
            match notice {
                crate::editor_completion::EditNotice::Cancelled => self.toasts.info(
                    presentation::message(&self.locale, "ai.inlineEditCancelled", &[]),
                    Instant::now(),
                ),
                crate::editor_completion::EditNotice::Empty => self.toasts.error(
                    presentation::message(&self.locale, "ai.inlineEditEmptyResponse", &[]),
                    Instant::now(),
                ),
                crate::editor_completion::EditNotice::Failed(error) => self.toasts.notify(
                    taide_native_ui::toast::Kind::Error,
                    presentation::message(&self.locale, "ai.inlineEditFailed", &[]),
                    taide_native_ui::toast::Options {
                        description: Some(crate::toast::describe_error(&self.locale, &error)),
                        ..Default::default()
                    },
                    Instant::now(),
                ),
            }
        }
        if let Err(error) = self.editor_state.editor_documentation.prepare_code(
            &mut self.store,
            &mut self.editor_state.editor_syntax,
            self.services.plugin.0.read().as_deref().unwrap_or_default(),
        ) {
            self.failure_log
                .warn(format!("native documentation code failed: {error:?}"));
        }
        self.editor_state
            .editor_documentation
            .prepare_images(&self.store, context, &self.services);
        if let Err(error) = self.editor_state.editor_completion.prepare_code(
            &mut self.store,
            &mut self.editor_state.editor_syntax,
            self.services.plugin.0.read().as_deref().unwrap_or_default(),
        ) {
            self.failure_log
                .warn(format!("native completion code failed: {error:?}"));
        }
        self.editor_state
            .editor_completion
            .prepare_images(&self.store, context, &self.services);
        let disposed = self.editor_state.peek_models.sweep(
            &mut self.store,
            &self.editor_state.editor_locations.preview_views(),
            Instant::now(),
        );
        for document in disposed {
            self.editor_state.draft_homes.forget_document(document);
        }
        if let Some(delay) = self.editor_state.peek_models.next_expiry(Instant::now()) {
            context.request_repaint_after(delay);
        }
        (
            document_edits,
            std::mem::take(&mut self.editor_state.fold_commands),
        )
    }

    /// Follows the go to line palette in the editor of `view`: the line it names is shown while it is
    /// open, and the editor goes back when it closes without going there.
    pub(crate) fn preview_editor_line(
        &mut self,
        view: Option<ViewId>,
        request: crate::line_preview::LineRequest,
    ) {
        use crate::line_preview::{LinePreview, LineRequest};
        let preview = &mut self.editor_state.surface.line_preview;
        let result = match request {
            LineRequest::Show(target) => {
                if preview.is_none() {
                    *preview = view.and_then(|view| LinePreview::begin(&self.store, view));
                }
                preview
                    .as_mut()
                    .map(|preview| preview.update(&mut self.store, target))
            }
            LineRequest::Accept => {
                *preview = None;
                None
            }
            LineRequest::Cancel => preview
                .take()
                .map(|preview| preview.cancel(&mut self.store)),
        };
        if let Some(Err(error)) = result {
            log::warn!(
                "native line preview failed: {:?}",
                editor_error(error).kind()
            );
        }
    }
}

fn read_only_notice(ui: &mut egui::Ui, text: &str, color: egui::Color32) {
    egui::Frame::NONE
        .fill(color.gamma_multiply(READ_ONLY_NOTICE_ALPHA))
        .inner_margin(READ_ONLY_NOTICE_PADDING)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add(
                taide_native_ui::line_text::Label::new(
                    egui::RichText::new(text)
                        .size(READ_ONLY_NOTICE_TEXT_SIZE)
                        .line_height(Some(READ_ONLY_NOTICE_LINE_HEIGHT))
                        .color(color),
                )
                .wrap(),
            );
        });
}

impl EditorSurfaces for AppSurfaces<'_> {
    fn problems_open(&self, slot: &ShellSlotId) -> bool {
        self.problems.is_open(slot)
    }
    fn problems_panel(&mut self, ui: &mut Ui, _: &ProjectId, slot: &ShellSlotId) {
        #[cfg(feature = "inspection")]
        arm_manual_paint_panic(ui.ctx(), MANUAL_PROJECT_AREA_PANIC);
        let painted = self.problems.paint_panel(
            ui,
            slot,
            self.diagnostics,
            self.locale,
            self.problems_appearance,
        );
        if painted.as_ref().is_ok_and(|output| {
            output.opens.iter().any(|open| {
                matches!(
                    open.key,
                    taide_native_editor::document::DocumentKey::Untitled(_)
                )
            })
        }) {
            ui.ctx().request_repaint();
        }
        self.editor_state.problems_paint = Some(ProblemsPaint {
            slot: slot.clone(),
            viewport: ui.ctx().viewport_id(),
            painted,
        });
        #[cfg(any(test, feature = "inspection"))]
        taide_native_ui::error_boundary::paint_point(ui.ctx());
    }
    fn finish_editor_area(&mut self, project: &ProjectId, _: Option<&ShellSlotId>) {
        let Some(ProblemsPaint {
            slot,
            viewport,
            painted,
        }) = self.editor_state.problems_paint.take()
        else {
            return;
        };
        let output = match painted {
            Ok(output) => output,
            Err(error) => {
                self.failure_log
                    .warn(format!("native problems panel failed: {:?}", error.kind()));
                return;
            }
        };
        for open in self.problems.apply_panel(&slot, output) {
            if matches!(
                open.key,
                taide_native_editor::document::DocumentKey::Untitled(_)
            ) {
                self.problem_opens.push(open);
                continue;
            }
            let taide_native_editor::document::DocumentKey::File(path) = open.key else {
                continue;
            };
            self.commands
                .push(HostCommand::Editor(Command::OpenProblem {
                    project: project.clone(),
                    path: path.to_string_lossy().into_owned(),
                    line: open.line,
                    column: open.column,
                    viewport,
                }));
        }
    }
    fn discard_editor_area(
        &mut self,
        context: &egui::Context,
        _: &ProjectId,
        slot: Option<&ShellSlotId>,
        root: &taide_model::layout::PaneNode,
    ) {
        self.editor_state.editor_area = None;
        self.editor_state.problems_paint = None;
        if let Some(slot) = slot {
            self.problems.remount(slot);
        }
        for leaf in taide_layout::service::collect_leaves(root) {
            let taide_model::layout::PaneNode::Leaf { id, tabs, active } = leaf else {
                continue;
            };
            self.close_pane_widgets(id);
            if let Some(tab) = tabs.iter().find(|tab| Some(&tab.id) == active.as_ref()) {
                self.remount_tab_content(context, id, tab);
            }
        }
    }
    fn tab_content(
        &mut self,
        ui: &mut Ui,
        project: &ProjectId,
        pane: &PaneId,
        tab: &Tab,
        intents: &mut Vec<ShellIntent>,
    ) {
        if matches!(tab.kind, TabKind::Settings) {
            self.show_settings_tab(ui, project, pane, tab, intents);
            return;
        }
        if let TabKind::AppFile { target } = tab.kind {
            self.show_app_file_tab(ui, project, pane, tab, target, intents);
            return;
        }
        if let TabKind::Terminal { session_id, .. } = &tab.kind {
            self.show_terminal_tab(ui, pane, tab, session_id, intents);
            return;
        }
        if matches!(tab.kind, TabKind::Untitled { .. }) {
            let failure = self.untitled_failed.get(&tab.id);
            if failure.is_none() {
                if let Some(document) = self.untitled.get(&tab.id) {
                    self.show_document(ui, pane, tab, document.id, None, intents);
                    return;
                }
                if !self.untitled_loading.contains(&tab.id) {
                    self.load_untitled.push(tab.id.clone());
                }
            }
            let rect = ui.available_rect_before_wrap();
            let locale = self.locale;
            self.area_stage().paint(ui, rect, |ui| {
                if let Some(error) = failure {
                    let color = ui.visuals().error_fg_color;
                    crate::file_loading::show_failed(
                        ui,
                        crate::toast::describe_error(locale, error),
                        color,
                    );
                }
            });
            return;
        }
        match &tab.kind {
            TabKind::SearchEditor { .. } => {
                self.show_search_editor_tab(ui, tab);
                return;
            }
            TabKind::Diff { .. } => {
                self.show_diff_tab(ui, project, pane, tab, intents);
                return;
            }
            TabKind::ClaudeDiff { .. } => {
                self.show_claude_diff_tab(ui, project, pane, tab, intents);
                return;
            }
            _ => {}
        }
        let TabKind::File { path } = &tab.kind else {
            self.show_unavailable_tab(ui, tab);
            return;
        };
        if let crate::open_with::Surface::Preview(kind) = self.open_with.surface(path) {
            self.show_preview_tab(ui, pane, tab, path, kind, intents);
            return;
        }
        let locale = self.locale;
        let rect = ui.available_rect_before_wrap();
        if let Some(draft) = self.missing_drafts.get(path) {
            let saved = self.area_stage().paint(ui, rect, |ui| {
                crate::file_loading::show_missing_draft(
                    ui,
                    locale,
                    ("native-missing-draft", &tab.id),
                    &draft.mirror.content,
                )
            });
            if saved == Some(true) {
                self.save_missing_drafts.push(tab.id.clone());
            }
            return;
        }
        if self.refused.contains(path) {
            let command = self.area_stage().paint(ui, rect, |ui| {
                crate::file_loading::show_refused(ui, locale, path).1
            });
            if let Some(command) = command.flatten() {
                self.commands.push(command);
            }
            return;
        }
        if let Some(error) = self.failed.get(path) {
            self.area_stage().paint(ui, rect, |ui| {
                let color = ui.visuals().error_fg_color;
                crate::file_loading::show_failed(
                    ui,
                    crate::toast::describe_error(locale, error),
                    color,
                );
            });
            return;
        }
        let document = self.files.get(path).map(|file| file.id);
        let is_dirty = document.is_some_and(|document| {
            self.store
                .documents()
                .snapshot(document)
                .is_ok_and(|snapshot| snapshot.dirty)
        });
        let is_draft_due = document
            .is_some_and(|document| self.draft_homes.is_due(document, project, || is_dirty));
        if (document.is_none() || is_draft_due) && !self.loading.contains(path) {
            self.load_files.push((path.clone(), tab.id.clone()));
        }
        let Some(document) = document.filter(|_| is_dirty || !is_draft_due) else {
            self.area_stage().paint(ui, rect, |_| ());
            return;
        };
        self.show_document(ui, pane, tab, document, Some(path), intents);
    }
    fn tab_icon(
        &mut self,
        ui: &Ui,
        rect: egui::Rect,
        tab: &Tab,
        agent_color: Option<egui::Color32>,
        title_color: egui::Color32,
    ) {
        let (glyph, color) = crate::problems_icons::tab(&tab.kind, agent_color.is_some());
        let color = agent_color.unwrap_or_else(|| {
            color.map_or(title_color, |color| {
                self.explorer_appearance.file_color(color)
            })
        });
        if let Err(error) = self.explorer_icons.paint(ui, rect, glyph, color, 0.0) {
            self.failure_log
                .warn(format!("native tab icon failed: {:?}", error.kind()));
        }
    }
    fn begin_editor_region(&mut self, _: &ProjectId, _: &PaneId, area: EditorArea) {
        self.editor_state.editor_area = Some(area);
    }
    fn finish_editor_region(&mut self, _: &ProjectId, pane: &PaneId) {
        self.editor_state.editor_area = None;
        if self.target == Some(pane) {
            self.tab_focus.finish(self.focused);
        }
    }
    fn discard_editor_region(&mut self, _: &ProjectId, pane: &PaneId) {
        self.editor_state.editor_area = None;
        self.close_pane_widgets(pane);
        if self.target == Some(pane) {
            *self.focused = None;
        }
    }
}

impl AppSurfaces<'_> {
    /// Whether the text editor or terminal `tab` shows in `pane` takes the keyboard now.
    pub(crate) fn takes_keyboard(&mut self, ui: &Ui, pane: &PaneId, tab: &TabId) -> bool {
        self.target == Some(pane)
            && self
                .tab_focus
                .mount(ui, (pane.clone(), tab.clone()), self.focused)
    }

    /// Closes the editor widget sessions of the pane's views (find, message, color picker,
    /// replaced value outline, completion, AI edit and inline suggestion, rename, code action
    /// menu, problem widget, peek, hover and signature), as a
    /// remounted Monaco instance starts without them, and starts the pane's text editor tab content
    /// over like a remounted `EditorPane`: its breadcrumb bar, Markdown split and widget egui state.
    fn close_pane_widgets(&mut self, pane: &PaneId) {
        *self
            .editor_state
            .document_mounts
            .entry(pane.clone())
            .or_default() += 1;
        self.editor_markdown.remount(pane);
        self.breadcrumbs.remount(pane);
        let views = self
            .store
            .documents()
            .versions()
            .flat_map(|version| self.store.views().for_document(version.id))
            .filter(|view| &view.key.pane == pane)
            .map(|view| view.id)
            .collect::<Vec<_>>();
        for view in views {
            self.editor_find.remove(&view);
            self.editor_state.message.remove(view);
            self.editor_state.colors.discard(view);
            self.editor_state.value_replacements.remove(&view);
            self.editor_completion.close(view);
            self.editor_completion.inline_edit.close(view);
            self.editor_completion.inline.close(view);
            self.editor_rename.state.close(view);
            self.editor_code_actions.state.dismiss(view);
            self.editor_code_actions.close_hover(view);
            self.editor_problems.close(view);
            self.editor_locations.close(view);
            for kind in [
                crate::editor_documentation::Kind::Hover,
                crate::editor_documentation::Kind::Signature,
            ] {
                self.editor_documentation.close(view, kind);
            }
        }
    }

    /// Starts over the view state a tab content host keeps for the tab `pane` shows, like its
    /// component's remount after the editor area boundary's retry; the session, document, search
    /// results and preview source stay. Settings views unmount by themselves once not drawn.
    fn remount_tab_content(&mut self, context: &egui::Context, pane: &PaneId, tab: &Tab) {
        match &tab.kind {
            TabKind::Terminal { .. } => self.terminal_views.remount_painted(context, pane, &tab.id),
            TabKind::SearchEditor { .. } => {
                if let Some(session) = self.explorer_inputs.search_editors.discard(&tab.id, false) {
                    self.explorer_inputs.search_streams.forget(&session);
                    self.commands.push(HostCommand::ExplorerSearch(
                        crate::domains::explorer_search::Command::CancelSearch(session),
                    ));
                }
            }
            TabKind::File { .. } => {
                self.hwp_previews.remount(&tab.id);
                self.pdf_previews.remount(&tab.id);
                self.presentation_previews.remount(&tab.id);
                self.spreadsheet_previews.remount(&tab.id);
            }
            _ => {}
        }
    }
}

/// How a tab content host runs its paint stage. The host applies the pass's input before it, the
/// paint only reads shared state and writes the view state the host keeps for it and what it
/// returns, and the host applies what it returns afterwards. [`None`] means the paint panicked or
/// the pane shows its fallback: the host drops the pass's output and remounts that view state.
pub(crate) trait PaintStage {
    fn paint<T>(
        &mut self,
        ui: &mut Ui,
        rect: egui::Rect,
        paint: impl FnOnce(&mut Ui) -> T,
    ) -> Option<T>;
}

/// Paints without a boundary.
pub(crate) struct Direct;

impl PaintStage for Direct {
    fn paint<T>(
        &mut self,
        ui: &mut Ui,
        _: egui::Rect,
        paint: impl FnOnce(&mut Ui) -> T,
    ) -> Option<T> {
        Some(paint(ui))
    }
}

/// Paints inside the editor area boundary of the pane whose tab content is shown.
pub(crate) struct AreaStage<'a> {
    area: Option<EditorArea>,
    locale: &'a taide_model::locale::ResolvedLocale,
}

impl PaintStage for AreaStage<'_> {
    fn paint<T>(
        &mut self,
        ui: &mut Ui,
        rect: egui::Rect,
        paint: impl FnOnce(&mut Ui) -> T,
    ) -> Option<T> {
        let Some(area) = self.area else {
            return Some(paint(ui));
        };
        let locale = self.locale;
        match taide_native_ui::error_boundary::show_instance(
            ui,
            rect,
            (
                taide_native_ui::error_boundary::Region::EditorArea,
                area.instance,
            ),
            area.colors,
            &|key| presentation::message(locale, key, &[]),
            |ui| {
                #[cfg(feature = "inspection")]
                arm_manual_paint_panic(
                    ui.ctx(),
                    taide_native_ui::error_boundary::Region::EditorArea.label_key(),
                );
                let value = paint(ui);
                #[cfg(any(test, feature = "inspection"))]
                taide_native_ui::error_boundary::paint_point(ui.ctx());
                value
            },
        ) {
            taide_native_ui::error_boundary::Outcome::Shown(value) => Some(value),
            taide_native_ui::error_boundary::Outcome::Caught
            | taide_native_ui::error_boundary::Outcome::Fallback => None,
        }
    }
}

/// An inspection build started with this variable set to a target below panics once in the
/// middle of the first paint of that target, so its fallback and retry can be seen on a real
/// window: `errorBoundary.editorArea` (the first tab content of any kind painted inside a pane's
/// editor area boundary), [`MANUAL_PROJECT_AREA_PANIC`], `errorBoundary.sidebarPanel`
/// (the explorer), `errorBoundary.statusBar` or `errorBoundary.app` (the open command palette,
/// which takes the whole window to its root fallback).
#[cfg(feature = "inspection")]
const MANUAL_PAINT_PANIC_VARIABLE: &str = "TAIDE_NATIVE_PAINT_PANIC";

/// The target of the whole project editor area (tab bars, panes and problems panel), armed by the
/// problems panel's paint.
#[cfg(feature = "inspection")]
pub(crate) const MANUAL_PROJECT_AREA_PANIC: &str = "errorBoundary.editorArea.project";

/// Arms the panic for the boundary painting now when the variable names `target`.
#[cfg(feature = "inspection")]
pub(crate) fn arm_manual_paint_panic(context: &egui::Context, target: &str) {
    static REQUESTED: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    static ARMED: std::sync::Once = std::sync::Once::new();
    if REQUESTED
        .get_or_init(|| std::env::var(MANUAL_PAINT_PANIC_VARIABLE).ok())
        .as_deref()
        == Some(target)
        && let Some((region, instance)) = taide_native_ui::error_boundary::active_boundary()
    {
        ARMED.call_once(|| {
            taide_native_ui::error_boundary::inject_paint_panic(context, region, instance)
        });
    }
}

impl<'a> AppSurfaces<'a> {
    pub(crate) fn area_stage(&self) -> AreaStage<'a> {
        AreaStage {
            area: self.editor_state.editor_area,
            locale: self.locale,
        }
    }
}

const DOCUMENT_MOUNT_SALT: &str = "native-document-mount";

/// The breadcrumb bar's part of a text editor tab's paint stage, for
/// [`taide_native_ui::error_boundary::inject_paint_panic_at`].
#[cfg(any(test, feature = "inspection"))]
pub(crate) const BREADCRUMBS_PAINT_POINT: &str = "breadcrumbs";
/// The read-only, conflict and unicode banners' part.
#[cfg(any(test, feature = "inspection"))]
pub(crate) const BANNERS_PAINT_POINT: &str = "banners";
/// The Markdown preview toggle and split's part.
#[cfg(any(test, feature = "inspection"))]
pub(crate) const MARKDOWN_TOOLBAR_PAINT_POINT: &str = "markdownToolbar";
/// The Markdown preview's part.
#[cfg(any(test, feature = "inspection"))]
pub(crate) const MARKDOWN_PREVIEW_PAINT_POINT: &str = "markdownPreview";
/// The Git footer, blame overlay, gutter lanes and hunk and conflict dialogs' part.
#[cfg(any(test, feature = "inspection"))]
pub(crate) const GIT_FOOTER_PAINT_POINT: &str = "gitFooter";
/// The find widget's part.
#[cfg(any(test, feature = "inspection"))]
pub(crate) const FIND_WIDGET_PAINT_POINT: &str = "findWidget";
/// The context menu's part.
#[cfg(any(test, feature = "inspection"))]
pub(crate) const CONTEXT_MENU_PAINT_POINT: &str = "contextMenu";
/// The document highlight, unicode, link and replaced value decorations' part.
#[cfg(any(test, feature = "inspection"))]
pub(crate) const DECORATIONS_PAINT_POINT: &str = "decorations";
/// The color picker's part.
#[cfg(any(test, feature = "inspection"))]
pub(crate) const COLOR_PICKER_PAINT_POINT: &str = "colorPicker";
/// The editor message's part.
#[cfg(any(test, feature = "inspection"))]
pub(crate) const EDITOR_MESSAGE_PAINT_POINT: &str = "editorMessage";
/// The link click and the unicode and link hover's part.
#[cfg(any(test, feature = "inspection"))]
pub(crate) const LINK_HOVER_PAINT_POINT: &str = "linkHover";

impl AppSurfaces<'_> {
    /// A text editor tab content (File, Untitled, AppFile) in its pane's editor area boundary.
    /// While the boundary shows its fallback, the fallback covers the whole tab content and no
    /// input, chrome or body runs. Otherwise the content draws under ids salted with the pane's
    /// mount count, so a retry after a caught panic mounts its widgets' egui state anew.
    pub(crate) fn show_document(
        &mut self,
        ui: &mut Ui,
        pane: &PaneId,
        tab: &Tab,
        document: DocumentId,
        path: Option<&str>,
        intents: &mut Vec<ShellIntent>,
    ) {
        if let Some(area) = self.editor_state.editor_area
            && taide_native_ui::error_boundary::is_fallback_shown(
                ui.ctx(),
                (
                    taide_native_ui::error_boundary::Region::EditorArea,
                    area.instance,
                ),
            )
        {
            let rect = ui.available_rect_before_wrap();
            self.area_stage().paint(ui, rect, |_| ());
            return;
        }
        let mount = self
            .editor_state
            .document_mounts
            .get(pane)
            .copied()
            .unwrap_or_default();
        let mut mounted =
            ui.new_child(egui::UiBuilder::new().id_salt((DOCUMENT_MOUNT_SALT, mount)));
        self.show_mounted_document(&mut mounted, pane, tab, document, path, intents);
        ui.advance_cursor_after_rect(mounted.min_rect());
    }

    /// Runs a text editor tab content's pass: input (view attach, document edits, the body's
    /// input stage) outside the boundary, the paint of the chrome parts and the body inside the
    /// pane's editor area boundary, and their outputs only once every part finished. A part that
    /// panics drops the pass's outputs; the shell then discards the pane's widget state.
    fn show_mounted_document(
        &mut self,
        ui: &mut Ui,
        pane: &PaneId,
        tab: &Tab,
        document: DocumentId,
        path: Option<&str>,
        intents: &mut Vec<ShellIntent>,
    ) {
        let item_spacing = ui.spacing().item_spacing;
        ui.spacing_mut().item_spacing.y = 0.0;
        let key = ViewKey {
            window: WINDOW_LABEL.into(),
            pane: pane.clone(),
            tab: tab.id.clone(),
        };
        let is_attached = self.store.views().find(&key).is_some();
        let result = self
            .store
            .attach_view(key, document)
            .map_err(editor_error)
            .and_then(|view| {
                self.editor_view_state.restore(self.store, view, tab.view_state.as_deref()).map_err(editor_error)?;
                let indent_configuration = crate::presentation_refresh::indent_configuration(
                    &self.services.state.settings.read(),
                );
                let indent = self.store.configure_indentation(document, indent_configuration)
                    .map_err(editor_error)?;
                let snapshot = self
                    .store
                    .documents()
                    .snapshot(document)
                    .map_err(editor_error)?;
                if !is_attached && snapshot.dirty && !tab.dirty {
                    self.commands.push(HostCommand::Editor(Command::SetDirty {
                        tab: tab.id.clone(),
                        dirty: true,
                    }));
                }
                let context = ui.ctx().clone();
                let boundary = self
                    .editor_state
                    .editor_area
                    .map(|area| (taide_native_ui::error_boundary::Region::EditorArea, area.instance))
                    .ok_or_else(|| editor_error(taide_native_editor::document::EditorError::NotFound))?;
                let Some(breadcrumbs) = taide_native_ui::error_boundary::catch_outside(&context, boundary, || {
                    #[cfg(feature = "inspection")]
                    arm_manual_paint_panic(&context, taide_native_ui::error_boundary::Region::EditorArea.label_key());
                    let painted = self.paint_breadcrumbs(ui, pane, tab, view, &snapshot);
                    #[cfg(any(test, feature = "inspection"))]
                    taide_native_ui::error_boundary::paint_point_at(&context, BREADCRUMBS_PAINT_POINT);
                    painted
                }) else {
                    return Ok(());
                };
                let breadcrumbs = breadcrumbs?;
                let mut focus = self.takes_keyboard(ui, pane, &tab.id);
                let body_tokens = self.editor_syntax.tokens(self.store, document);
                let unicode_highlights = self.editor_state.unicode_highlight.display(self.store, document, body_tokens,
                    &self.editor_highlight_colors, ui.ctx(), Instant::now());
                let detected_links = self.editor_state.links.display(self.store, view, body_tokens,
                    (self.editor.appearance.foreground, self.editor_highlight_colors.active_link),
                    crate::editor_links::Runtime { tasks: &self.services.tasks, context: ui.ctx() }, Instant::now());
                let Some((banner_action, unicode_choice)) = taide_native_ui::error_boundary::catch_outside(&context, boundary, || {
                    let mut banner_action = None;
                    if path.is_some() {
                        if snapshot.metadata.read_only {
                            let key = if snapshot.metadata.lossy {
                                "editor.readOnlyLossyEncoding"
                            } else {
                                "editor.readOnlyLargeFile"
                            };
                            read_only_notice(
                                ui,
                                &presentation::message(self.locale, key, &[]),
                                self.banner_appearance.warning,
                            );
                        }
                        let variant = if self.store.has_disk_conflict(document).unwrap_or(false) {
                            Some(BannerVariant::ChangedOnDisk)
                        } else {
                            self.restore_notices.get(&tab.id).copied()
                        };
                        if let Some(variant) = variant {
                            banner_action = taide_native_ui::conflict_banner::show(
                                ui,
                                self.locale,
                                self.banner_appearance,
                                variant,
                            )
                            .action;
                        }
                    }
                    let unicode_choice = self.editor_state.unicode_highlight.show_banner(ui, document, self.locale, self.banner_appearance.warning);
                    #[cfg(any(test, feature = "inspection"))]
                    taide_native_ui::error_boundary::paint_point_at(&context, BANNERS_PAINT_POINT);
                    (banner_action, unicode_choice)
                }) else {
                    return Ok(());
                };
                let resizer_thickness = self.services.state.settings.read().resizer_thickness as f32;
                let Some(editor_rect) = taide_native_ui::error_boundary::catch_outside(&context, boundary, || {
                    let tooltip = self.editor_markdown.toolbar(ui, pane, &snapshot.metadata.language_id,
                        &presentation::message(self.locale, "editor.toggleMarkdownPreview", &[]),
                        self.editor_markdown_colors);
                    self.tooltips.show_triggers(tooltip.as_slice(), self.tooltip_appearance);
                    let (editor_rect, _) = self.editor_markdown.regions(ui, pane,
                        &snapshot.metadata.language_id,
                        resizer_thickness,
                        (self.editor_markdown_colors.border, self.editor_problem_colors.focus));
                    #[cfg(any(test, feature = "inspection"))]
                    taide_native_ui::error_boundary::paint_point_at(&context, MARKDOWN_TOOLBAR_PAINT_POINT);
                    editor_rect
                }) else {
                    return Ok(());
                };
                let (editor_rect, blame_footer) = crate::git_blame::split_footer(editor_rect, matches!(tab.kind, TabKind::File { .. }) && path.is_some());
                let parent_ui = ui;
                let mut editor_ui = parent_ui.new_child(egui::UiBuilder::new().id(parent_ui.id()).max_rect(editor_rect));
                editor_ui.spacing_mut().item_spacing = item_spacing;
                editor_ui.set_clip_rect(editor_rect.intersect(parent_ui.clip_rect()));
                let ui = &mut editor_ui;
                let settings = self.services.state.settings.read();
                let mut editor_presentation =
                    crate::presentation_refresh::editor_presentation(&settings);
                editor_presentation.options.colors = Some(self.editor_display_colors);
                editor_presentation.options.bracket_colors = Some(self.editor_bracket_colors);
                editor_presentation.options.sticky_colors = Some(self.editor_sticky_colors);
                let editor_project = self.layouts.iter().find_map(|(project, layout)| {
                    taide_layout::service::all_roots(layout).any(|root| taide_layout::service::find_leaf(root, pane).is_some()).then_some(project)
                });
                let syntax_folds = editor_project.and_then(|project| self.editor_folding.model(project, &snapshot))
                    .or_else(|| self.editor_folding.builtin_model(&snapshot));
                editor_presentation.options.sticky_model = editor_project.and_then(|project| self.editor_symbols.sticky(project, &snapshot))
                    .or_else(|| self.editor_symbols.builtin_sticky(&snapshot));
                editor_presentation.options.minimap_colors = Some(self.editor_minimap_colors);
                editor_presentation.options.diagnostic_colors = Some(self.editor_diagnostic_colors);
                editor_presentation.options.overview_colors = Some(self.editor_overview_colors);
                editor_presentation.options.problem_colors = Some(self.editor_problem_colors);
                editor_presentation.options.location_colors = Some(self.editor_location_colors);
                editor_presentation.options.documentation_colors = Some(self.editor_documentation_colors);
                editor_presentation.options.completion_colors = Some(self.editor_completion_colors);
                editor_presentation.options.sash_hover = Some(self.editor_completion_colors.resize);
                editor_presentation.options.sticky_scroll = self.editor_sticky_scroll;
                editor_presentation.options.sticky_toggle_label = Some(presentation::message(self.locale, "settings.editorStickyScroll", &[]));
                drop(settings);
                if let Some(project) = editor_project {
                    self.editor_state.semantic.attach(document, project);
                }
                editor_presentation.options.semantic = self.editor_state.semantic.overlay(document);
                editor_presentation.options.color_decorations = self.editor_state.colors.decorations(self.store, view, &self.services.tasks, ui.ctx(), Instant::now());
                if editor_presentation.options.minimap {
                    let tokens = self.editor_syntax.tokens(self.store, document);
                    editor_presentation.options.section_headers = self.editor_state.section_headers
                        .headers(self.store, document, tokens, ui.ctx(), Instant::now());
                }
                editor_presentation.options.folding =
                    taide_native_ui::presentation::editor_folding(snapshot.metadata.tier);
                editor_presentation.options.bracket_pair_colorization &=
                    taide_native_ui::presentation::editor_folding(snapshot.metadata.tier);
                let mut editor = self.editor.with_indent(indent);
                if let Some(level) = self.editor_state.font_zoom.get(&ui.ctx().viewport_id()).filter(|level| **level != 0) {
                    let multiplier = 1.0 + f32::from(*level) * FONT_ZOOM_STEP;
                    editor.appearance.font.size *= multiplier;
                    editor.appearance.line_height *= multiplier;
                }
                if ui.is_enabled()
                    && let Some(path) = path
                    && let Some(position) =
                        self.reveals
                            .consume(&tab.id, path, ui.ctx().viewport_id(), Instant::now())
                {
                    if let Some(target) = self.editor_locations.take_navigation(&tab.id, path, ui.ctx().viewport_id(), Instant::now()) {
                        self.editor_locations.navigate(self.store, view, &target, Instant::now()).map_err(editor_error)?;
                    } else {
                    let tokens = self.editor_syntax.tokens(self.store, document);
                    editor
                        .reveal_tokenized(
                            ui,
                            self.store,
                            view,
                            taide_native_ui::editor_surface::RevealPosition {
                                line: position.line,
                                column: position.column,
                            },
                            &editor_presentation,
                            tokens,
                        )
                        .map_err(editor_error)?;
                    }
                    self.navigation.jumps.note(&tab.id);
                    focus = true;
                }
                if let Some(path) = path && let Some(project) = editor_project {
                    self.editor_locations.adopt_pending(self.store, view, project, path, ui.ctx().viewport_id(), Instant::now()).map_err(editor_error)?;
                }
                let mut next = 0;
                let mut problem_provider = crate::editor_problems::Provider {
                    state: &mut *self.editor_problems, diagnostics: self.diagnostics,
                    project: self.layouts.iter().find(|(_, layout)| taide_layout::service::all_roots(layout).any(|root| taide_layout::service::find_leaf(root, pane).is_some())).map(|(project, _)| project.clone()),
                    commands: &mut *self.commands, viewport: ui.ctx().viewport_id(), scope: self.scope,
                };
                if ui.is_enabled() {
                    for (_, edit) in self.document_edits.extract_if(.., |(owner, edit)| owner == &tab.id && matches!(edit, DocumentEdit::Problem(_))) {
                        if let DocumentEdit::Problem(command) = edit && let Err(error) = taide_native_ui::editor_problems::Provider::execute(&mut problem_provider, self.store, view, command) {
                            self.failure_log.warn(format!("native problem navigation failed: {error:?}"));
                        }
                    }
                }
                let mut edit_errors = Vec::new();
                let text_resources = crate::editor_command_text::resources()?;
                let compare = |left: &str, right: &str| text_resources.compare(left, right);
                let preview_document = self.editor_locations.prepare_preview(self.store, view).map_err(editor_error)?;
                let preview_tokens = preview_document.and_then(|document| self.editor_syntax.peek_tokens(self.store, document));
                let hover_tokens = self.editor_locations.hover_document(self.store, view).and_then(|document| self.editor_syntax.peek_tokens(self.store, document));
                let mut preview_presentation = editor_presentation.clone();
                if let Some((preview, project)) = preview_document.zip(editor_project) {
                    self.editor_state.semantic.attach(preview, project);
                }
                preview_presentation.options.semantic = preview_document.and_then(|preview| self.editor_state.semantic.overlay(preview));
                let navigation_highlight = self.editor_locations.highlight(self.store, view, Instant::now(), self.editor_location_colors.highlight.to_array());
                if let Some((_, delay)) = &navigation_highlight { ui.ctx().request_repaint_after(*delay); }
                let mut location_commands = Vec::new();
                let has_signature = self.editor_documentation.payload(self.store, view, taide_native_editor::documentation::Kind::Signature).is_some();
                let documentation_state = std::rc::Rc::new(std::cell::RefCell::new(&mut *self.editor_documentation));
                let highlight_consumer = crate::editor_highlights::Consumer {
                    state: std::rc::Rc::new(std::cell::RefCell::new(&mut *self.editor_highlights)),
                    lsp: self.lsp,
                    tasks: Some(&self.services.tasks),
                    context: ui.ctx().clone(),
                    colors: self.editor_highlight_colors,
                };
                if ui.is_enabled() {
                    let highlight_commands = self.document_edits.extract_if(.., |(owner, edit)| owner == &tab.id && matches!(edit, DocumentEdit::Highlight(_)))
                        .filter_map(|(_, edit)| if let DocumentEdit::Highlight(command) = edit { Some(command) } else { None }).collect::<Vec<_>>();
                    for command in highlight_commands {
                        let source = highlight_consumer.state.borrow().source_for_owner(self.store, ui.ctx().viewport_id(), view);
                        if let Err(error) = highlight_consumer.execute(self.store, editor_project, view, source, command) {
                            self.failure_log.warn(format!("native document highlight command failed: {error:?}"));
                        }
                    }
                }
                let completion_consumer = crate::editor_completion::Consumer {
                    state: std::rc::Rc::new(std::cell::RefCell::new(&mut *self.editor_completion)),
                    services: self.services,
                    files: self.settings_views.snippet_catalog().snapshot().unwrap_or_default(),
                    locale: Some(self.locale), edit_colors: Some(self.editor_ai_edit_colors),
                    context: ui.ctx().clone(),
                };
                let code_lens_consumer = crate::editor_code_lenses::Consumer {
                    state: std::rc::Rc::new(std::cell::RefCell::new(&mut *self.editor_code_lenses)),
                    lsp: self.lsp, context: ui.ctx().clone(), colors: self.editor_code_lens_colors,
                    enabled: self.services.state.settings.read().editor_code_lens_enabled,
                };
                let selection_range_consumer = crate::editor_selection_ranges::Consumer {
                    state: std::rc::Rc::new(std::cell::RefCell::new(&mut *self.editor_selection_ranges)),
                    lsp: self.lsp, context: ui.ctx().clone(),
                };
                let selection_range_preview = self.editor_locations.current(view).and_then(|session| session.preview);
                let selection_range_source = ui.memory(|memory| memory.focused()).and_then(|id| self.editor_keymap_targets.get(&(ui.ctx().viewport_id(), id))).and_then(|(source, _)| {
                    (*source == view || selection_range_preview == Some(*source)).then_some(*source)
                }).unwrap_or(view);
                if ui.is_enabled() {
                    for _ in self.document_edits.extract_if(.., |(owner, edit)| owner == &tab.id && *edit == DocumentEdit::CodeLens) {
                        let preview = self.editor_locations.current(view).and_then(|session| session.preview);
                        let source = ui.memory(|memory| memory.focused()).and_then(|id| self.editor_keymap_targets.get(&(ui.ctx().viewport_id(), id))).and_then(|(source, _)| {
                            (*source == view || preview == Some(*source)).then_some(*source)
                        }).unwrap_or(view);
                        code_lens_consumer.before(self.store, editor_project, view, source);
                        code_lens_consumer.state.borrow_mut().begin_picker(self.store, ui.ctx().viewport_id(), source);
                        ui.ctx().request_repaint();
                    }
                }
                let inlay_consumer = crate::editor_inlay_hints::Consumer {
                    state: std::rc::Rc::new(std::cell::RefCell::new(&mut *self.editor_inlay_hints)),
                    lsp: self.lsp, context: ui.ctx().clone(), colors: self.editor_inlay_hint_colors,
                };
                let code_action_consumer = crate::editor_code_actions_controller::Consumer(std::rc::Rc::new(std::cell::RefCell::new(&mut *self.editor_code_actions)));
                let preview_overrides = self.services.state.settings.read().keymap_overrides.clone();
                let mut documentation_host_commands = Vec::new();
                let mut documentation_provider = crate::editor_documentation::Provider {
                    state: documentation_state.clone(), project: editor_project.cloned(), owner: view,
                    owner_key: self.store.views().get(view).ok_or_else(|| editor_error(taide_native_editor::document::EditorError::NotFound))?.key.clone(),
                    lsp: self.lsp, viewport: ui.ctx().viewport_id(), commands: &mut documentation_host_commands,
                    appearance: &editor.appearance, language: snapshot.metadata.language_id.clone(),
                    builtin: Some((&self.services.tasks, ui.ctx().clone())),
                    code_actions: Some(code_action_consumer.clone()), overrides: preview_overrides.as_deref(),
                };
                let mut documentation_commands = if ui.is_enabled() {
                    self.document_edits.extract_if(.., |(owner, edit)| owner == &tab.id && matches!(edit, DocumentEdit::Documentation(_)))
                        .filter_map(|(_, edit)| if let DocumentEdit::Documentation(command) = edit { Some(command) } else { None }).collect::<Vec<_>>()
                } else { Vec::new() };
                if documentation_commands.contains(&taide_native_editor::documentation::Command::ShowHover)
                    && let Err(error) = self.editor_state.colors.show_hover_at_cursor(self.store, view)
                {
                    self.failure_log.warn(format!("native color hover failed: {error:?}"));
                }
                if self.editor_state.colors.is_visible(view) {
                    documentation_commands.push(taide_native_editor::documentation::Command::HideHover);
                }
                let completion_commands = if ui.is_enabled() {
                    self.document_edits.extract_if(.., |(owner, edit)| owner == &tab.id && matches!(edit, DocumentEdit::Completion(_)))
                        .filter_map(|(_, edit)| if let DocumentEdit::Completion(command) = edit { Some(command) } else { None }).collect::<Vec<_>>()
                } else { Vec::new() };
                let mut preview_focus_targets = Vec::new();
                let mut preview_shown_lines = Vec::new();
                let mut location_provider = crate::editor_locations::Provider {
                    state: &mut *self.editor_locations, models: self.peek_models, project: editor_project.cloned(), lsp: self.lsp,
                    symbols: Some(self.editor_symbols), folding: Some(self.editor_folding), diagnostics: Some(self.diagnostics),
                    layout: editor_project.and_then(|project| self.layouts.get(project)), scope: self.scope,
                    commands: &mut location_commands, viewport: ui.ctx().viewport_id(), editor: &editor,
                    indentation: indent_configuration,
                    presentation: &preview_presentation, tokens: preview_tokens, hover_tokens, shown_lines: &mut preview_shown_lines, changed: &mut *self.changed_documents,
                    overrides: preview_overrides.as_deref(), focus_targets: &mut preview_focus_targets,
                    find_history: None, find_appearance: None,
                    documentation: Some(documentation_state),
                    completion: Some(completion_consumer.clone()),
                    highlights: Some(highlight_consumer.clone()),
                    inlay_hints: Some(inlay_consumer.clone()),
                    code_lenses: Some(code_lens_consumer.clone()),
                    selection_ranges: Some(selection_range_consumer.clone()),
                    rename: Some(crate::editor_rename_controller::Consumer(std::rc::Rc::new(std::cell::RefCell::new(&mut *self.editor_rename)))),
                    code_actions: Some(code_action_consumer),
                    code_action_colors: Some(self.editor_code_action_colors),
                };
                let mut code_action_provider = crate::editor_code_actions_controller::Provider { consumer: location_provider.code_actions.as_ref().expect("code action consumer").clone(), lsp: self.lsp, context: ui.ctx().clone(), font: editor.appearance.font.clone(), tab_size: editor.indent_options(&snapshot).tab_size };
                let mut rename_provider = crate::editor_rename_controller::Provider {
                    consumer: location_provider.rename.as_ref().expect("rename consumer").clone(), lsp: self.lsp,
                };
                if ui.is_enabled() {
                    for (_, edit) in self.document_edits.extract_if(.., |(owner, edit)| owner == &tab.id && matches!(edit, DocumentEdit::Location(_))) {
                        if let DocumentEdit::Location(command) = edit && let Err(error) = taide_native_ui::editor_locations::Provider::execute(&mut location_provider, self.store, view, command) {
                            self.failure_log.warn(format!("native symbol location command failed: {error:?}"));
                        }
                    }
                }
                let syntax_lease =
                    crate::editor_syntax::SyntaxLease::new(&mut *self.editor_syntax, document);
                let language = crate::editor_syntax::language_rules(&snapshot.metadata.language_id)
                    .map(
                        |rules| taide_native_editor::language_configuration::Language {
                            rules,
                            syntax: &syntax_lease,
                        },
                    );
                let mut completion_host_commands = Vec::new();
                if ui.is_enabled() {
                    selection_range_consumer.before(self.store, editor_project, view, view,
                        taide_native_editor::line_commands::LineCommandContext {
                            indent: editor.indent_options(&snapshot), language, syntax: &syntax_lease,
                            compare: Some(&compare), transforms: Some(&text_resources.transforms),
                            word_rules: language.map(|language| language.rules).or_else(|| crate::editor_syntax::language_rules("plaintext")),
                        }).map_err(editor_error)?;
                }
                let mut completion_provider = crate::editor_completion::Provider {
                    consumer: completion_consumer.clone(), project: editor_project.cloned(), owner: view,
                    owner_key: self.store.views().get(view).ok_or_else(|| editor_error(taide_native_editor::document::EditorError::NotFound))?.key.clone(),
                    lsp: self.lsp, viewport: ui.ctx().viewport_id(), commands: &mut completion_host_commands,
                    editor: &editor, syntax: &syntax_lease, language: snapshot.metadata.language_id.clone(),
                    model_path: match &snapshot.key {
                        taide_native_editor::document::DocumentKey::File(path) => path.to_string_lossy().into_owned(),
                        taide_native_editor::document::DocumentKey::Untitled(tab) => tab.to_string(),
                        taide_native_editor::document::DocumentKey::AppFile(_) => path.unwrap_or(&tab.title).to_owned(),
                        taide_native_editor::document::DocumentKey::Virtual(_) => String::new(),
                    },
                };
                let mut menu_keyboard_open = false;
                if ui.is_enabled() {
                    for _ in self.document_edits.extract_if(.., |(owner, edit)| owner == &tab.id && *edit == DocumentEdit::ContextMenu) {
                        let preview = location_provider.state.current(view).and_then(|session| session.preview);
                        let request = crate::editor_context_menu::take_palette(ui.ctx(), view);
                        if request.as_ref().is_some_and(|request| {
                            !request.matches(self.store, request.source, view, ui.ctx().viewport_id())
                        }) {
                            continue;
                        }
                        let source = request.map(|request| request.source).or_else(|| {
                            ui.memory(|memory| memory.focused()).and_then(|id| {
                                self.editor_keymap_targets.get(&(ui.ctx().viewport_id(), id))
                                    .map(|(source, _)| *source).filter(|source| Some(*source) == preview)
                            })
                        }).unwrap_or(view);
                        if source == view {
                            menu_keyboard_open = true;
                        } else if Some(source) == preview
                            && let Some(body) = crate::editor_context_menu::body(ui.ctx(), source)
                        {
                            taide_native_ui::editor_context_menu::request_keyboard(ui.ctx(), body, usize::MAX);
                        }
                    }
                }
                let mut replaced_values = Vec::new();
                let navigation_commands = &mut self.navigation.commands;
                let edited = ui.is_enabled()
                    && crate::command_dispatch::apply_document_edits_with_cursor(
                        self.store,
                        view,
                        &tab.id,
                        taide_native_editor::line_commands::LineCommandContext {
                            indent: editor.indent_options(&snapshot),
                            language,
                            syntax: &syntax_lease,
                            compare: Some(&compare),
                            transforms: Some(&text_resources.transforms),
                            word_rules: language
                                .map(|language| language.rules)
                                .or_else(|| crate::editor_syntax::language_rules("plaintext")),
                        },
                        indent_configuration,
                        crate::command_dispatch::DocumentEditBuffers {
                            pending: self.document_edits,
                            errors: &mut edit_errors,
                            replaced_values: &mut replaced_values,
                        },
                        |store, command, context| {
                            navigation_commands.note(&tab.id);
                            if matches!(command, taide_native_editor::cursor_commands::CursorCommand::Expand | taide_native_editor::cursor_commands::CursorCommand::Shrink) {
                                selection_range_consumer.queue(store, editor_project, view, selection_range_source,
                                    command == taide_native_editor::cursor_commands::CursorCommand::Expand)?;
                                if selection_range_source == view {
                                    selection_range_consumer.before(store, editor_project, view, view, context)?;
                                }
                                return Ok(false);
                            }
                            taide_native_editor::cursor_commands::run_cursor_command(store, view, command, context)
                        },
                    );
                self.command_errors
                    .extend(edit_errors.into_iter().map(editor_error));
                if let Some(bytes) = replaced_values.pop()
                    && let Ok(replaced) = self.store.documents().snapshot(document)
                {
                    self.editor_state.value_replacements.insert(view, ValueReplacement {
                        bytes,
                        revision: replaced.revision,
                        until: Instant::now() + Duration::from_millis(taide_native_editor::inplace_replace::HIGHLIGHT_MILLISECONDS),
                    });
                }
                let find = self.editor_find.entry(view).or_default();
                let compiler = taide_native_syntax::MonacoFindPatternCompiler;
                let rules = language.map(|language| language.rules).or_else(|| crate::editor_syntax::language_rules("plaintext"));
                let mut find_edited = false;
                if ui.is_enabled() {
                    for (_, edit) in self.document_edits.extract_if(.., |(owner, edit)| owner == &tab.id && matches!(edit, DocumentEdit::Find(_))) {
                        if let DocumentEdit::Find(command) = edit {
                            match find.execute(command, self.store, view, &compiler, rules) {
                                Ok(changed) => find_edited |= changed,
                                Err(taide_native_ui::editor_find::FindError::Pattern(_)) => {}
                                Err(taide_native_ui::editor_find::FindError::Editor(error)) => self.failure_log.warn(format!("native find command failed: {error:?}")),
                            }
                        }
                    }
                }
                let before_find = self.store.documents().snapshot(document).map_err(editor_error)?.revision;
                let mut find_keymap_index = 0;
                let find_editor_focus = taide_native_ui::editor_find_widget::input(ui, taide_native_ui::editor_find_widget::FindSession { find, history: self.find_history }, self.store, view, taide_native_ui::editor_find_widget::FindMatching { compiler: &compiler, rules }, |ui, event, composing| {
                    let index = crate::keymap::event_index(ui.ctx(), event, &mut find_keymap_index);
                    match self.terminal_views.route_find_keymap(
                        crate::keymap::Route {
                            context: ui.ctx(), event, index,
                            scope: crate::keymap::Context { terminal: false, editor: true },
                            composing,
                            overrides: self.services.state.settings.read().keymap_overrides.as_deref(),
                        }, self.keymap_actions, self.target.is_some(),
                    ) {
                        Ok(handled) => handled,
                        Err(error) => { self.failure_log.warn(format!("native find keymap routing failed: {:?}", error.kind())); true },
                    }
                })
                    .map_err(|error| AppError::Internal(error.to_string()))?;
                find_edited |= before_find != self.store.documents().snapshot(document).map_err(editor_error)?.revision;
                let Some(find_output) = taide_native_ui::error_boundary::catch_outside(&context, boundary, || {
                    let painted = taide_native_ui::editor_find_widget::paint(ui, find, self.store, view, &compiler, taide_native_ui::editor_find_widget::FindLook {
                        appearance: self.find_appearance, editor: &editor, options: &editor_presentation.options, keymap_overrides: preview_overrides.as_deref(),
                    }, find_editor_focus);
                    #[cfg(any(test, feature = "inspection"))]
                    taide_native_ui::error_boundary::paint_point_at(&context, FIND_WIDGET_PAINT_POINT);
                    painted
                }) else {
                    if edited || find_edited || self.changed_documents.contains_key(&document) {
                        self.report_document_change(tab, document, view)?;
                    }
                    return Ok(());
                };
                let mut find_output = find_output.map_err(|error| AppError::Internal(error.to_string()))?;
                taide_native_ui::editor_find_widget::apply_typing(find, self.find_history, self.store, view, &find_output.typing)
                    .map_err(|error| AppError::Internal(error.to_string()))?;
                let find_clicks = std::mem::take(&mut find_output.clicks);
                let find_room = taide_native_ui::editor_find_widget::make_room(find, self.store, view, &find_output).map_err(editor_error)?;
                focus |= find_output.request_editor_focus;
                editor_presentation.options.bracket_widget_focus = find_output.focused;
                editor_presentation.options.overlay_widgets = find_output.rect.into_iter().chain(self.editor_state.message.painted(view).map(|painted| painted.node)).collect();
                let find_decorations = find.decorations(&self.store.views().get(view).ok_or_else(|| editor_error(taide_native_editor::document::EditorError::NotFound))?.selection, self.find_appearance);
                let scroll_decorations = find.scroll_decorations(self.editor_overview_colors);
                let document_highlights = highlight_consumer.display(self.store, view);
                let has_semantic_highlights = editor_project.zip(self.lsp).is_some_and(|(project, lsp)| {
                    self.store.documents().snapshot(document).is_ok_and(|latest| !lsp.highlight_providers(project, &latest).is_empty())
                });
                let selection_highlights = self.editor_state.selection_highlight.display(self.store, view,
                    crate::editor_selection_highlight::Find { search: &find.search, options: &find.options, visible: find.visible, focused: find_output.focused },
                    has_semantic_highlights, self.editor_highlight_colors);
                let git_layers = match (editor_project, path, blame_footer) {
                    (Some(project), Some(path), Some(_)) => self.git.editor_layers(project, pane, path, &self.store.documents().snapshot(document).map_err(editor_error)?),
                    _ => Vec::new(),
                };
                let snippet_layer = completion_consumer.state.borrow_mut().snippet_layer(self.store, view, ui.visuals().dark_mode);
                let line_preview = self.editor_state.line_preview.as_ref()
                    .and_then(|preview| preview.decoration(self.store, view, self.find_appearance.range.to_srgba_unmultiplied()));
                let find_layers = find_decorations.iter().chain(scroll_decorations.iter()).chain(line_preview.iter()).chain(navigation_highlight.as_ref().map(|(layer, _)| layer)).chain(document_highlights.as_ref().map(|display| &display.layer)).chain(selection_highlights.iter()).chain(git_layers.iter())
                    .chain(unicode_highlights.as_ref().map(|display| &display.layer))
                    .chain(snippet_layer.iter())
                    .chain(detected_links.as_ref().and_then(|display| display.layer.as_ref())).collect::<Vec<_>>();
                editor_presentation.options.diagnostics = self.diagnostics.display(self.store, &self.store.documents().snapshot(document).map_err(editor_error)?);
                let fold_commands = if ui.is_enabled() {
                    crate::command_dispatch::take_fold_commands(&tab.id, self.fold_commands)
                } else {
                    Vec::new()
                };
                let terminal_views = &mut *self.terminal_views;
                let keymap_actions = &mut *self.keymap_actions;
                let services = self.services;
                let failure_log = &mut *self.failure_log;
                let has_focused_shell = self.target.is_some();
                let find_visible = find.visible;
                let has_front_widget = has_signature || taide_native_ui::editor_problems::Provider::current(&mut problem_provider, self.store, view).is_some();
                let find_read_only = snapshot.metadata.read_only;
                let mut find_shortcuts = Vec::new();
                let mut paint_fold_control = |ui: &Ui, control: FoldControl| control.paint(ui);
                location_provider.find_history = Some(self.find_history);
                location_provider.find_appearance = Some(self.find_appearance);
                let inlay_hints = inlay_consumer.display(self.store, view);
                let code_lenses = code_lens_consumer.before(self.store, editor_project, view, view);
                self.editor_state.colors.hide_standalone_on_escape(ui, view);
                self.editor_state.message.close_on_escape(ui, view, crate::editor_context_menu::body(ui.ctx(), view));
                let area = self.editor_state.editor_area.ok_or_else(|| editor_error(taide_native_editor::document::EditorError::NotFound))?;
                let locale = self.locale;
                let boundary_text = |key: &str| presentation::message(locale, key, &[]);
                let document_revision = |store: &EditorStore| {
                    store.documents().versions().find(|version| version.id == document).map(|version| version.revision)
                };
                let revision_before_editor = document_revision(self.store);
                let shown = editor
                    .show_request_bounded(
                        ui,
                        self.store,
                        view,
                        EditorRequest {
                            request_focus: focus,
                            keymap: |ui: &Ui, event: &egui::Event, composing: bool| {
                                let index = crate::keymap::event_index(ui.ctx(), event, &mut next);
                                let before = keymap_actions.len();
                                let routed = terminal_views.route_editor_keymap(
                                    crate::keymap::Route {
                                        context: ui.ctx(),
                                        event,
                                        index,
                                        scope: crate::keymap::Context {
                                            terminal: false,
                                            editor: true,
                                        },
                                        composing,
                                        overrides: services
                                            .state
                                            .settings
                                            .read()
                                            .keymap_overrides
                                            .as_deref(),
                                    },
                                    keymap_actions,
                                    has_focused_shell,
                                    &completion_consumer,
                                    view,
                                );
                                if keymap_actions.get(before).is_some_and(|id| id == "monaco.editor.action.showContextMenu") {
                                    keymap_actions.remove(before);
                                    taide_native_ui::editor_context_menu::request_keyboard(ui.ctx(), ui.make_persistent_id(("native-code-editor", view)), index);
                                }
                                match routed {
                                    Ok(true) => true,
                                    Ok(false) => {
                                        if !composing && let Some(command) = taide_native_ui::editor_find_widget::editor_shortcut(event, ui.ctx().os().is_mac(), find_visible) && (!command.requires_write() || !find_read_only)
                                            && (command != taide_native_ui::editor_find::FindCommand::Close || !has_front_widget && !completion_consumer.defers(view, event)) {
                                            find_shortcuts.push(command);
                                            ui.ctx().request_repaint();
                                            return true;
                                        }
                                        false
                                    },
                                    Err(error) => {
                                        failure_log.warn(format!(
                                            "native editor keymap routing failed: {:?}",
                                            error.kind()
                                        ));
                                        true
                                    }
                                }
                            },
                            route: |response: &egui::Response| {
                                response.ctx.keyboard_input_route(response.id)
                            },
                            presentation: &editor_presentation,
                            tokens: tokens_supplier(|store| syntax_lease.frame_tokens(store)),
                            language,
                            decorations: &find_layers,
                            fold_commands: &fold_commands,
                            syntax_folds: syntax_folds.clone(),
                            documentation: Some(&mut documentation_provider),
                            documentation_commands: &documentation_commands,
                            completion: Some(&mut completion_provider),
                            completion_commands: &completion_commands,
                            fold_controls: Some(&mut paint_fold_control),
                            problems: Some(&mut problem_provider),
                            locations: Some(&mut location_provider),
                        },
                        taide_native_ui::editor_surface::EditorAdditions {
                            rename: Some((&mut rename_provider, self.find_appearance.into())),
                            code_actions: Some((&mut code_action_provider, self.editor_code_action_colors)),
                            inlay_hints,
                            code_lenses,
                            extras: &find_room,
                            ..taide_native_ui::editor_surface::EditorAdditions::new(|_, _, _, _, _| false)
                        },
                        taide_native_ui::editor_surface::EditorBoundary {
                            instance: area.instance,
                            colors: area.colors,
                            text: &boundary_text,
                        },
                    )
                    .map_err(editor_error)?;
                let Some(output) = shown else {
                    let is_edited = document_revision(self.store) != revision_before_editor;
                    if is_edited || edited || find_edited || self.changed_documents.contains_key(&document) {
                        self.report_document_change(tab, document, view)?;
                    }
                    return Ok(());
                };
                let latest = self.store.documents().snapshot(document).map_err(editor_error)?;
                let owner = self.store.views().get(view).ok_or_else(|| editor_error(taide_native_editor::document::EditorError::NotFound))?.key.clone();
                self.editor_markdown.prepare(&context, pane, editor_project, &latest, self.services);
                let markdown_preview = taide_native_ui::error_boundary::catch_outside(&context, boundary, || {
                    let preview = self.editor_markdown.paint(parent_ui, pane, &owner, editor_project,
                        crate::editor_markdown::PreviewStyle { appearance: &editor.appearance, colors: self.editor_markdown_colors, locale: self.locale });
                    #[cfg(any(test, feature = "inspection"))]
                    taide_native_ui::error_boundary::paint_point_at(&context, MARKDOWN_PREVIEW_PAINT_POINT);
                    preview
                });
                self.editor_markdown.raise_divider(parent_ui, pane);
                let git_frame = match (editor_project, path, blame_footer) {
                    (Some(project), Some(path), Some(footer)) => Some(super::git::EditorFrame {
                        project, pane, tab: &tab.id, path, view, footer: Some(footer), geometry: &output.geometry, response: &output.response,
                        has_folding: editor_presentation.options.folding, font: editor.appearance.font.clone(),
                    }),
                    _ => None,
                };
                let git_painted = match (&markdown_preview, &git_frame) {
                    (None, _) => None,
                    (Some(_), None) => Some(Ok(None)),
                    (Some(_), Some(frame)) => taide_native_ui::error_boundary::catch_outside(&context, boundary, || {
                        let painted = Self::paint_git_editor(parent_ui, frame, self.store, self.git, self.locale);
                        #[cfg(any(test, feature = "inspection"))]
                        taide_native_ui::error_boundary::paint_point_at(&context, GIT_FOOTER_PAINT_POINT);
                        painted
                    }),
                };
                let (Some(markdown_preview), Some(git_painted)) = (markdown_preview, git_painted) else {
                    let is_edited = document_revision(self.store) != revision_before_editor;
                    if is_edited || edited || find_edited || self.changed_documents.contains_key(&document) {
                        self.report_document_change(tab, document, view)?;
                    }
                    return Ok(());
                };
                let git_painted = git_painted?;
                if output.read_only_attempt
                    && let Err(error) = self.editor_state.message.open(self.store, view, taide_native_ui::editor_message::READ_ONLY_EDITOR.to_owned())
                {
                    self.failure_log.warn(format!("native read-only message failed: {error:?}"));
                }
                let code_action_message = code_action_provider.consumer.0.borrow_mut().state.take_message(self.store, view);
                if let Some(text) = code_action_message
                    && let Err(error) = self.editor_state.message.open(self.store, view, text)
                {
                    self.failure_log.warn(format!("native code action message failed: {error:?}"));
                }
                let menu_environment = crate::editor_context_menu::Environment {
                    project: editor_project, lsp: self.lsp, locale: Some(self.locale),
                    overrides: preview_overrides.as_deref(), scope: self.scope, embedded: false,
                };
                let menu_request = taide_native_ui::editor_context_menu::Request {
                    source: view, owner: view, response: &output.response, geometry: &output.geometry,
                    keyboard_open: menu_keyboard_open, excluded: &[],
                };
                crate::editor_context_menu::remember_body(ui.ctx(), &menu_request);
                let mut menu_groups = crate::editor_context_menu::groups(ui.ctx(), &menu_environment).map_err(editor_error)?;
                let menu_opening = taide_native_ui::editor_context_menu::open(ui, self.store, &menu_request, &mut menu_groups).map_err(editor_error)?;
                if let Err(error) = self.editor_state.colors.prepare(ui, self.store, view) {
                    self.failure_log.warn(format!("native color picker failed: {error:?}"));
                }
                let now = Instant::now();
                let revision = self.store.documents().snapshot(document).ok().map(|snapshot| snapshot.revision);
                self.editor_state.value_replacements.retain(|owner, replacement| {
                    *owner != view || (now < replacement.until && Some(replacement.revision) == revision)
                });
                let picker_tokens = taide_native_ui::ui_tokens::Tokens::resolve(ui.ctx());
                let picker_colors = taide_native_ui::editor_color_picker::Colors {
                    background: self.editor_documentation_colors.background, foreground: self.editor_documentation_colors.foreground,
                    border: self.editor_documentation_colors.border,
                    button_background: picker_tokens.primary, button_foreground: picker_tokens.primary_foreground,
                };
                let message_colors = taide_native_ui::editor_message::Colors::from(self.editor_code_action_colors);
                let link_owner = self.store.views().get(view).map(|state| state.key.clone());
                let mut requested_links = Vec::new();
                if ui.is_enabled() {
                    let requests = self.document_edits.extract_if(.., |(owner, edit)| owner == &tab.id && *edit == DocumentEdit::OpenLink).count();
                    if requests > 0 && let Some(display) = &detected_links {
                        requested_links.extend(display.at_selection_ends(self.store));
                    }
                    let clipboard_edits = self.document_edits.extract_if(.., |(owner, edit)| {
                        owner == &tab.id && matches!(edit, DocumentEdit::PasteAsText | DocumentEdit::CopyWithSyntaxHighlighting)
                    }).map(|(_, edit)| edit).collect::<Vec<_>>();
                    for edit in clipboard_edits {
                        use taide_native_ui::editor_context_menu::Action;
                        let action = if edit == DocumentEdit::PasteAsText { Action::Paste } else { Action::Copy };
                        let request = crate::editor_context_menu::Request::for_action(ui.ctx(), self.store, view, editor_project, self.scope, action)
                            .map_err(editor_error)?;
                        let rich_copy = if action == Action::Copy {
                            let is_windows = ui.ctx().os() == egui::os::OperatingSystem::Windows;
                            let text = taide_native_editor::editing::clipboard_text(self.store, view, is_windows).map_err(editor_error)?;
                            let current = self.store.documents().snapshot(document).map_err(editor_error)?;
                            let selection = self.store.views().get(view).map(|state| state.selection.clone())
                                .ok_or_else(|| editor_error(taide_native_editor::document::EditorError::NotFound))?;
                            let font_family = self.services.state.settings.read().editor_font_family.clone();
                            let html = crate::editor_rich_copy::html(&current, &selection, syntax_lease.cached_tokens(&current), &crate::editor_rich_copy::Style {
                                font_family: font_family.as_deref(), font_size: editor.appearance.font.size, line_height: editor.appearance.line_height,
                                foreground: editor.appearance.foreground, background: editor.appearance.background,
                                tab_size: editor.indent_options(&current).tab_size as usize, os: ui.ctx().os(),
                            });
                            text.zip(html)
                        } else {
                            None
                        };
                        self.commands.push(HostCommand::Editor(match rich_copy {
                            Some((text, html)) => Command::EditorRichCopy { request: Box::new(request), text, html },
                            None => Command::EditorContextMenu(request),
                        }));
                    }
                }
                let Some((menu, color_edit, clicked_link)) = taide_native_ui::error_boundary::catch_outside(&context, boundary, || {
                    let menu = crate::editor_context_menu::paint(ui, self.store, menu_request, menu_opening, &mut menu_groups, &menu_environment);
                    #[cfg(any(test, feature = "inspection"))]
                    taide_native_ui::error_boundary::paint_point_at(&context, CONTEXT_MENU_PAINT_POINT);
                    if let Some(display) = &document_highlights { display.paint(ui, &output.geometry); }
                    if let Some(display) = &unicode_highlights { display.paint(ui, &output.geometry); }
                    if let Some(display) = &detected_links { display.paint(ui, &output.geometry); }
                    if let Some(replacement) = self.editor_state.value_replacements.get(&view) {
                        if let Some(color) = self.editor_highlight_colors.value_replacement {
                            for rect in output.geometry.range_rects(replacement.bytes.clone()) {
                                ui.painter().rect_stroke(rect, 0.0, egui::Stroke::new(VALUE_REPLACEMENT_OUTLINE_WIDTH, color), egui::StrokeKind::Outside);
                            }
                        }
                        ui.ctx().request_repaint_after(replacement.until.saturating_duration_since(now));
                    }
                    #[cfg(any(test, feature = "inspection"))]
                    taide_native_ui::error_boundary::paint_point_at(&context, DECORATIONS_PAINT_POINT);
                    let color_edit = self.editor_state.colors.paint(ui, self.store, crate::editor_colors::PaintedEditor { view, geometry: &output.geometry, hovered: output.response.hovered() }, picker_colors, now);
                    #[cfg(any(test, feature = "inspection"))]
                    taide_native_ui::error_boundary::paint_point_at(&context, COLOR_PICKER_PAINT_POINT);
                    self.editor_state.message.show(ui, self.store, view, &output.geometry, output.response.has_focus(), message_colors);
                    #[cfg(any(test, feature = "inspection"))]
                    taide_native_ui::error_boundary::paint_point_at(&context, EDITOR_MESSAGE_PAINT_POINT);
                    let clickable_links = detected_links.as_ref().filter(|_| ui.is_enabled() && output.response.hovered());
                    let clicked_link = self.editor_state.links.input(ui, &output.geometry, clickable_links, view);
                    if let Some(byte) = output.response.hover_pos().and_then(|point| output.geometry.content_byte_at(point)) {
                        let unicode_hover = unicode_highlights.as_ref().and_then(|display| display.range_at(byte))
                            .and_then(|range| self.store.documents().snapshot(document).ok()?.rope.get_byte_slice(range)?.chars().next())
                            .and_then(|character| self.editor_state.unicode_highlight.hover(document, ui.ctx().viewport_id(), character));
                        let link_hover = detected_links.as_ref().and_then(|display| display.hover_text(ui.ctx(), byte));
                        let hovers = unicode_hover.into_iter().chain(link_hover).collect::<Vec<_>>();
                        if !hovers.is_empty() {
                            output.response.clone().on_hover_ui(|ui| { for text in hovers { ui.label(text); } });
                        }
                    }
                    #[cfg(any(test, feature = "inspection"))]
                    taide_native_ui::error_boundary::paint_point_at(&context, LINK_HOVER_PAINT_POINT);
                    (menu, color_edit, clicked_link)
                }) else {
                    let is_edited = document_revision(self.store) != revision_before_editor;
                    if is_edited || edited || find_edited || self.changed_documents.contains_key(&document) {
                        self.report_document_change(tab, document, view)?;
                    }
                    return Ok(());
                };
                let (menu, menu_command) = menu.map_err(editor_error)?;
                self.commands.extend(menu_command);
                if menu.opened {
                    *self.focused = Some((pane.clone(), tab.id.clone()));
                    intents.push(ShellIntent::Mutate(ShellMutation::FocusPane(pane.clone())));
                }
                self.commands.append(&mut location_commands);
                self.commands.append(&mut documentation_host_commands);
                self.commands.append(&mut completion_host_commands);
                if matches!(tab.kind, TabKind::File { .. } | TabKind::Untitled { .. }) && let Some(project) = editor_project {
                    self.commands.extend(output.formatting_inputs.into_iter().map(|input| HostCommand::Editor(Command::FormatEditorInput { project: project.clone(), source: view, owner: view, input })));
                }
                if let Err(error) = color_edit.and_then(|edit| match edit {
                    Some(edit) => self.editor_state.colors.apply(&context, self.store, edit),
                    None => Ok(()),
                }) {
                    self.failure_log.warn(format!("native color picker failed: {error:?}"));
                }
                if let Some(owner) = &link_owner {
                    for url in clicked_link.into_iter().chain(requested_links) {
                        match crate::editor_links::reveal_own(self.store, view, &url) {
                            Ok(true) => self.navigation.jumps.note(&tab.id),
                            Ok(false) => { crate::editor_links::open(ui, &url, editor_project, owner, ui.ctx().viewport_id(), self.commands); }
                            Err(error) => self.failure_log.warn(format!("native link reveal failed: {error:?}")),
                        }
                    }
                }
                if find_output.focused || ui.memory(|memory| output.focus_ids.iter().any(|id| memory.has_focus(*id))) {
                    *self.focused = Some((pane.clone(), tab.id.clone()));
                }
                let before_find_clicks = document_revision(self.store);
                let find = self.editor_find.entry(view).or_default();
                taide_native_ui::editor_find_widget::apply(find, self.find_history, self.store, view, &compiler, rules, find_clicks)
                    .map_err(|error| AppError::Internal(error.to_string()))?;
                for command in find_shortcuts {
                    if let Err(taide_native_ui::editor_find::FindError::Editor(error)) = find.execute(command, self.store, view, &compiler, rules) {
                        self.failure_log.warn(format!("native find command failed: {error:?}"));
                    }
                }
                find_edited |= document_revision(self.store) != before_find_clicks;
                find.observe_selection(self.store, view, &output.geometry).map_err(editor_error)?;
                inlay_consumer.observe(self.store, editor_project, view, view, output.rendered_lines.clone(), &output.geometry);
                self.editor_view_state.observe(self.store, view, &tab.kind, &output.geometry);
                code_lens_consumer.after(self.store, view, &output.code_lenses);
                selection_range_consumer.after(self.store, view);
                if let TabKind::File { path } = &tab.kind && let Some(project) = editor_project {
                    self.editor_ide_selection.observe(self.store, project, self.scope, view, path, Instant::now());
                }
                if output.response.has_focus() || ui.memory(|memory| output.focus_ids.iter().any(|id| {
                    memory.has_focus(*id) && !preview_focus_targets.iter().any(|(target, _)| target == id)
                })) {
                    highlight_consumer.observe(self.store, editor_project, view, view);
                    code_action_provider.consumer.observe(self.store, editor_project, view, view, self.lsp, Instant::now());
                    if let Some(delay) = code_action_provider.consumer.0.borrow().next_refresh(Instant::now()) { ui.ctx().request_repaint_after(delay); }
                }
                self.editor_syntax
                    .show_lines(document, output.rendered_lines.clone());
                for (document, lines) in preview_shown_lines { self.editor_syntax.show_lines(document, lines); }
                if output.toggle_sticky_scroll {
                    intents.push(ShellIntent::Editor(
                        taide_native_ui::intents::editor::Intent::ToggleEditorStickyScroll,
                    ));
                }
                self.keymap_documents.insert(tab.id.clone(), document);
                if output.response.enabled() {
                    for id in &output.focus_ids {
                        self.editor_keymap_targets.insert(
                            (ui.ctx().viewport_id(), *id),
                            (preview_focus_targets.iter().find(|(target, _)| target == id).map_or(view, |(_, preview)| *preview), ui.ctx().cumulative_frame_nr()),
                        );
                    }
                    self.editor_keymap_targets.insert(
                        (ui.ctx().viewport_id(), output.response.id),
                        (view, ui.ctx().cumulative_frame_nr()),
                    );
                }
                let ai_control_focused = ui.memory(|memory| memory.focused()).is_some_and(|id| taide_native_ui::editor_ai_edit::is_control(ui.ctx(), output.response.id, id));
                if !ai_control_focused && (output.response.has_focus() || ui.memory(|memory| output.focus_ids.iter().any(|id| memory.has_focus(*id)))) {
                    *self.keymap_editor_scope = Some(
                        self.store
                            .views()
                            .get(view)
                            .is_some_and(|view| view.composition.is_some()),
                    );
                }
                if find_output.focused || ai_control_focused {
                    self.explorer_output.is_editor_widget_focused = true;
                }
                if focus {
                    *self.focused = Some((pane.clone(), tab.id.clone()));
                }
                if output.response.clicked() {
                    intents.push(ShellIntent::Mutate(ShellMutation::FocusPane(pane.clone())));
                }
                let is_edited = document_revision(self.store) != revision_before_editor;
                if is_edited || edited || find_edited || self.changed_documents.contains_key(&document) {
                    self.report_document_change(tab, document, view)?;
                }
                for error in output.errors {
                    self.failure_log.warn(format!("native editor failed: {error:?}"));
                }
                self.apply_breadcrumbs(&context, pane, tab, &snapshot, breadcrumbs, intents);
                if let Some(action) = banner_action {
                    self.banner_actions.push((tab.id.clone(), action));
                }
                if let Some(choice) = unicode_choice {
                    self.editor_state.unicode_highlight.apply_banner(context.viewport_id(), document, choice);
                }
                self.commands.extend(markdown_preview.commands);
                for url in markdown_preview.urls {
                    context.open_url(egui::OpenUrl::new_tab(url));
                }
                if let (Some(frame), Some(painted)) = (&git_frame, git_painted) {
                    self.apply_git_editor(&context, frame, painted, intents)?;
                }
                Ok(())
            });
        if let Err(error) = result {
            self.failure_log
                .warn(format!("native editor view failed: {:?}", error.kind()));
        }
    }

    fn report_document_change(
        &mut self,
        tab: &Tab,
        document: DocumentId,
        view: ViewId,
    ) -> AppResult<()> {
        if matches!(tab.kind, TabKind::AppFile { .. }) {
            self.app_file_views.changed(document);
        }
        self.changed_documents.insert(document, view);
        let snapshot = self
            .store
            .documents()
            .snapshot(document)
            .map_err(editor_error)?;
        let tabs: Vec<_> = if let TabKind::AppFile { target } = tab.kind {
            crate::app_file_views::target_tabs(&self.services.state, target)
        } else {
            self.store
                .views()
                .for_document(document)
                .map(|view| view.key.tab.clone())
                .collect()
        };
        for tab in tabs {
            self.commands.push(HostCommand::Editor(Command::SetDirty {
                tab,
                dirty: snapshot.dirty,
            }));
        }
        Ok(())
    }
}

fn tokens_supplier<'tokens, Supplier>(supplier: Supplier) -> Supplier
where
    Supplier: FnOnce(&EditorStore) -> Option<EditorTokens<'tokens>>,
{
    supplier
}

#[cfg(all(test, unix))]
#[path = "../application-colors-tests.rs"]
mod colors_tests;
#[cfg(all(test, unix))]
#[path = "../application-default-scrollbar-tests.rs"]
mod default_scrollbar_tests;
#[cfg(all(test, unix))]
#[path = "../application-editor-auto-save-tests.rs"]
mod editor_auto_save_tests;
#[cfg(all(test, unix))]
#[path = "../application-editor-boundary-tests.rs"]
mod editor_boundary_tests;
#[cfg(all(test, unix))]
#[path = "../application-editor-chrome-tests.rs"]
mod editor_chrome_tests;
#[cfg(all(test, unix))]
#[path = "../application-editor-context-menu-release-tests.rs"]
mod editor_context_menu_release_tests;
#[cfg(all(test, unix))]
#[path = "../application-editor-cursor-tests.rs"]
mod editor_cursor_tests;
#[cfg(all(test, unix))]
#[path = "../application-editor-drag-drop-tests.rs"]
mod editor_drag_drop_tests;
#[cfg(all(test, unix))]
#[path = "../application-editor-keys-tests.rs"]
mod editor_keys_tests;
#[cfg(all(test, unix))]
#[path = "../application-editor-message-tests.rs"]
mod editor_message_tests;
#[cfg(all(test, unix))]
#[path = "../application-file-loading-layout-tests.rs"]
mod file_loading_layout_tests;
#[cfg(all(test, unix))]
#[path = "../application-find-tests.rs"]
mod find_tests;
#[cfg(all(test, unix))]
#[path = "../application-language-feature-tests.rs"]
mod language_feature_tests;
#[cfg(all(test, unix))]
#[path = "../application-minimap-tests.rs"]
mod minimap_tests;
#[cfg(all(test, unix))]
#[path = "../application-missing-draft-scrollbar-tests.rs"]
mod missing_draft_scrollbar_tests;
#[cfg(all(test, unix))]
#[path = "../application-open-and-go-tests.rs"]
mod open_and_go_tests;
#[cfg(all(test, unix))]
#[path = "../application-selection-highlight-tests.rs"]
mod selection_highlight_tests;
#[cfg(all(test, unix))]
#[path = "../application-semantic-tokens-tests.rs"]
mod semantic_tokens_tests;
#[cfg(all(test, unix))]
#[path = "../application-symbol-follow-tests.rs"]
mod symbol_follow_tests;
#[cfg(all(test, unix))]
#[path = "../application-tab-boundary-tests.rs"]
mod tab_boundary_tests;
#[cfg(all(test, target_os = "macos"))]
#[path = "../application-typescript-tests.rs"]
mod typescript_tests;
#[cfg(all(test, unix))]
#[path = "../application-unicode-links-tests.rs"]
mod unicode_links_tests;
