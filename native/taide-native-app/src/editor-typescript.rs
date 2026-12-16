use std::collections::{HashMap, HashSet};
use std::ffi::CString;
use std::io::Read;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock, mpsc};
use std::time::{Duration, Instant};

use eframe::egui::Context;
use serde::Deserialize;
use taide_lsp::native::protocol::lsp_types::{
    CodeAction, CodeActionKind, CodeActionOrCommand, CompletionItem, CompletionItemKind,
    CompletionItemTag, CompletionResponse, CompletionTextEdit, Documentation, InlayHint,
    InlayHintKind, InlayHintLabel, InsertTextFormat, MarkupContent, MarkupKind,
    ParameterInformation, ParameterLabel, SignatureHelp, SignatureInformation, TextEdit, Uri,
    WorkspaceEdit,
};
use taide_model::file::{FileSizeTier, LARGE_FILE_BYTES};
use taide_native_editor::completion::Candidates;
use taide_native_editor::diagnostics::{Marker, Message, Severity};
use taide_native_editor::document::{
    DocumentId, DocumentKey, DocumentSnapshot, Edit, EditorError, VirtualSide,
};
use taide_native_editor::document_symbols::{DocumentSymbols, Symbol, SymbolKind};
use taide_native_editor::documentation::{Content, HoverPart};
use taide_native_editor::indent::IndentOptions;
use taide_native_editor::lsp::{LspRange, Position, byte_to_position, position_to_byte};
use taide_native_editor::store::EditorStore;
use taide_runtime::TaskSupervisor;
use tokio::sync::oneshot;

use crate::editor_rename::Outcome as Rename;
use crate::editor_symbols::ProviderIdentity;
use crate::javascript_core;

const WORKER_NAME: &str = "native-typescript-service";
const THREAD_STACK_BYTES: usize = 16 * 1024 * 1024;
const DEBOUNCE: Duration = Duration::from_millis(500);
const SERVICES: &[u8] = include_bytes!("../resources/typescript/typescriptServices.js.gz");
const LIBRARIES: &[u8] = include_bytes!("../resources/typescript/lib.js.gz");
const HOST: &str = include_str!("../resources/typescript/host.js");
const HOST_OBJECT: &str = "taideTypeScript";
const UNTITLED_URI_SCHEME: &str = "untitled:";
const INMEMORY_MODEL_URI_PREFIX: &str = "inmemory://model/";
const CONTAINER_SEPARATOR: &str = " > ";
const MESSAGE_NEW_LINE: &str = "\n";
const MESSAGE_INDENT: &str = "  ";
const CATEGORY_WARNING: u8 = 0;
const CATEGORY_ERROR: u8 = 1;
const CATEGORY_SUGGESTION: u8 = 2;
const DEPRECATED_MODIFIER: &str = "deprecated";
const WRITTEN_REFERENCE: &str = "writtenReference";
const PARAM_TAG: &str = "param";
const TAG_TEXT_DASH: &str = " \u{2014} ";
const TAG_SEPARATOR: &str = "\n\n";
const QUICK_INFO_TAG_SEPARATOR: &str = "  \n\n";
const QUICK_INFO_FENCE_START: &str = "```typescript\n";
const QUICK_INFO_FENCE_END: &str = "\n```\n";
const PARAMETER_HINT: &str = "Parameter";
const MODEL_DEFAULT_INDENT: IndentOptions = IndentOptions {
    tab_size: 4,
    insert_spaces: true,
};
/// The `data` key of a built-in TypeScript completion item holding the UTF-16 offset the
/// item was computed at, which `resolveCompletionItem` sends back with the label.
pub(crate) const RESOLVE_OFFSET: &str = "taideTypeScriptOffset";

/// The two built-in language services of monaco's TypeScript mode (`tsMode.js` `setupTypeScript`
/// and `setupJavaScript`), each with its own worker, compiler options and models.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Language {
    TypeScript,
    JavaScript,
}

impl Language {
    const ALL: [Self; 2] = [Self::TypeScript, Self::JavaScript];

    fn of(snapshot: &DocumentSnapshot) -> Option<Self> {
        match snapshot.metadata.language_id.as_str() {
            "typescript" => Some(Self::TypeScript),
            "javascript" => Some(Self::JavaScript),
            _ => None,
        }
    }

    fn id(self) -> &'static str {
        match self {
            Self::TypeScript => "typescript",
            Self::JavaScript => "javascript",
        }
    }

    fn is_claimed_by(self, language_id: &str) -> bool {
        match self {
            Self::TypeScript => matches!(language_id, "typescript" | "typescriptreact"),
            Self::JavaScript => matches!(language_id, "javascript" | "javascriptreact"),
        }
    }
}

struct Request<T> {
    language: Language,
    file: String,
    snapshot: DocumentSnapshot,
    cancelled: Arc<AtomicBool>,
    reply: oneshot::Sender<Result<T, EditorError>>,
}

type Query = Box<dyn FnOnce(Result<&mut Engine, EditorError>) -> bool + Send>;

enum Job {
    Diagnostics(Request<Vec<Marker>>),
    Symbols(Request<Arc<DocumentSymbols>>),
    Query(Query),
    Remove { language: Language, file: String },
    Reset(Language),
}

struct Work<T> {
    cancelled: Arc<AtomicBool>,
    receiver: Option<oneshot::Receiver<Result<T, EditorError>>>,
    complete: bool,
    ready_at: Instant,
}

impl<T> Work<T> {
    fn new(ready_at: Instant) -> Self {
        Self {
            cancelled: Arc::new(AtomicBool::new(false)),
            receiver: None,
            complete: false,
            ready_at,
        }
    }

    fn is_due(&self, now: Instant) -> bool {
        !self.complete && self.receiver.is_none() && self.ready_at <= now
    }

    fn poll(&mut self) -> Option<Result<T, EditorError>> {
        let result = match self.receiver.as_mut()?.try_recv() {
            Ok(result) => result,
            Err(oneshot::error::TryRecvError::Empty) => return None,
            Err(oneshot::error::TryRecvError::Closed) => Err(EditorError::StaleRevision),
        };
        self.receiver = None;
        self.complete = true;
        Some(result)
    }

    fn request(&mut self, entry: &EntryIdentity) -> Request<T> {
        let (reply, receiver) = oneshot::channel();
        self.receiver = Some(receiver);
        Request {
            language: entry.language,
            file: entry.file.clone(),
            snapshot: entry.snapshot.clone(),
            cancelled: self.cancelled.clone(),
            reply,
        }
    }

    fn refuse(&mut self) -> Result<T, EditorError> {
        self.receiver = None;
        self.complete = true;
        Err(EditorError::StaleRevision)
    }
}

impl<T> Drop for Work<T> {
    fn drop(&mut self) {
        self.cancelled.store(true, Ordering::Release);
    }
}

struct EntryIdentity {
    snapshot: DocumentSnapshot,
    language: Language,
    file: String,
}

struct Entry {
    identity: EntryIdentity,
    diagnostics: Option<Work<Vec<Marker>>>,
    symbols: Work<Arc<DocumentSymbols>>,
}

/// What one [`State::tick`] finished: syntax diagnostics for the Problems list and markers, and
/// the navigation tree as the document symbols of sticky scroll, outline and breadcrumbs.
#[derive(Default)]
pub(crate) struct Update {
    pub(crate) diagnostics: Vec<(DocumentSnapshot, Result<Vec<Marker>, EditorError>)>,
    pub(crate) symbols: Vec<(DocumentSnapshot, Result<Arc<DocumentSymbols>, EditorError>)>,
}

/// The built-in TypeScript and JavaScript service: monaco's TypeScript 5.9.3 language service run
/// by the system JavaScriptCore on one dedicated thread, started for the first eligible document
/// and stopped with [`State::clear`].
#[derive(Default)]
pub(crate) struct State {
    jobs: Option<mpsc::Sender<Job>>,
    failed: Arc<AtomicBool>,
    entries: HashMap<DocumentId, Entry>,
    suspended: HashSet<Language>,
}

impl State {
    /// A handle for the navigation providers once the service thread runs; it answers only the
    /// documents the service owns now (see [`Client::applies`]).
    pub(crate) fn client(&self) -> Option<Client> {
        if self.failed.load(Ordering::Acquire) {
            return None;
        }
        Some(Client {
            jobs: self.jobs.clone()?,
            suspended: self.suspended.clone(),
        })
    }

    pub(crate) fn clear(&mut self) {
        self.entries.clear();
        self.suspended.clear();
        self.jobs = None;
    }

    pub(crate) fn diagnostic_documents(&self) -> HashSet<DocumentId> {
        self.entries
            .iter()
            .filter(|(_, entry)| entry.diagnostics.is_some())
            .map(|(id, _)| *id)
            .collect()
    }

    pub(crate) fn symbol_documents(&self) -> HashSet<DocumentId> {
        self.entries.keys().copied().collect()
    }

    /// Follows the open TypeScript and JavaScript documents. `session_languages` are the language
    /// ids an attached language server session owns; like `suspendBuiltinTypeScriptMode`, a
    /// session owning `typescript`/`typescriptreact` (or the JavaScript pair) stops that service.
    pub(crate) fn tick(
        &mut self,
        store: &EditorStore,
        tasks: &TaskSupervisor,
        context: &Context,
        session_languages: &HashSet<String>,
        now: Instant,
    ) -> Update {
        let suspended = Language::ALL
            .into_iter()
            .filter(|language| {
                session_languages
                    .iter()
                    .any(|language_id| language.is_claimed_by(language_id))
            })
            .collect::<HashSet<_>>();
        for language in suspended.difference(&self.suspended) {
            self.send(Job::Reset(*language));
        }
        self.suspended = suspended;
        let snapshots = store
            .documents()
            .snapshots()
            .filter_map(|snapshot| {
                let language = Language::of(&snapshot)?;
                let file = file_name(&snapshot.key)?;
                (!self.suspended.contains(&language)
                    && snapshot.metadata.tier == FileSizeTier::Normal
                    && store.views().for_document(snapshot.id).next().is_some())
                .then_some((snapshot, language, file))
            })
            .collect::<Vec<_>>();
        let documents = snapshots
            .iter()
            .map(|(snapshot, _, _)| snapshot.id)
            .collect::<HashSet<_>>();
        let removed = self
            .entries
            .extract_if(|id, _| !documents.contains(id))
            .map(|(_, entry)| (entry.identity.language, entry.identity.file.clone()))
            .collect::<Vec<_>>();
        for (language, file) in removed {
            self.send(Job::Remove { language, file });
        }
        for (snapshot, language, file) in snapshots {
            let previous = self.entries.get(&snapshot.id).map(|entry| &entry.identity);
            if previous.is_some_and(|previous| {
                previous.snapshot.key == snapshot.key
                    && previous.snapshot.revision == snapshot.revision
                    && previous.snapshot.metadata.language_id == snapshot.metadata.language_id
            }) {
                continue;
            }
            let diagnostics_at = if previous.is_some_and(|previous| {
                previous.snapshot.key == snapshot.key && previous.language == language
            }) {
                now + DEBOUNCE
            } else {
                now
            };
            let stale = previous
                .filter(|previous| previous.language != language || previous.file != file)
                .map(|previous| (previous.language, previous.file.clone()));
            if let Some((language, file)) = stale {
                self.send(Job::Remove { language, file });
            }
            let has_diagnostics = !matches!(snapshot.key, DocumentKey::Virtual(_));
            self.entries.insert(
                snapshot.id,
                Entry {
                    identity: EntryIdentity {
                        snapshot,
                        language,
                        file,
                    },
                    diagnostics: has_diagnostics.then(|| Work::new(diagnostics_at)),
                    symbols: Work::new(now),
                },
            );
        }
        let mut update = Update::default();
        for entry in self.entries.values_mut() {
            if let Some(result) = entry.symbols.poll() {
                update
                    .symbols
                    .push((entry.identity.snapshot.clone(), result));
            }
            if let Some(work) = &mut entry.diagnostics
                && let Some(result) = work.poll()
            {
                update
                    .diagnostics
                    .push((entry.identity.snapshot.clone(), result));
            }
        }
        if self.failed.load(Ordering::Acquire) {
            self.entries.clear();
            return update;
        }
        for entry in self.entries.values() {
            if let Some(work) = &entry.diagnostics
                && !work.complete
                && work.receiver.is_none()
                && now < work.ready_at
            {
                context.request_repaint_after(work.ready_at.saturating_duration_since(now));
            }
        }
        let is_due = self.entries.values().any(|entry| {
            entry.symbols.is_due(now)
                || entry
                    .diagnostics
                    .as_ref()
                    .is_some_and(|work| work.is_due(now))
        });
        if !is_due {
            return update;
        }
        let jobs = self.jobs(tasks, context);
        let mut is_closed = false;
        for entry in self.entries.values_mut() {
            if entry.symbols.is_due(now) {
                let request = entry.symbols.request(&entry.identity);
                if !jobs
                    .as_ref()
                    .is_some_and(|jobs| jobs.send(Job::Symbols(request)).is_ok())
                {
                    is_closed = true;
                    update
                        .symbols
                        .push((entry.identity.snapshot.clone(), entry.symbols.refuse()));
                }
            }
            if let Some(work) = &mut entry.diagnostics
                && work.is_due(now)
            {
                let request = work.request(&entry.identity);
                if !jobs
                    .as_ref()
                    .is_some_and(|jobs| jobs.send(Job::Diagnostics(request)).is_ok())
                {
                    is_closed = true;
                    update
                        .diagnostics
                        .push((entry.identity.snapshot.clone(), work.refuse()));
                }
            }
        }
        if is_closed {
            self.jobs = None;
        }
        update
    }

    fn send(&self, job: Job) {
        if let Some(jobs) = &self.jobs {
            drop(jobs.send(job));
        }
    }

    fn jobs(&mut self, tasks: &TaskSupervisor, context: &Context) -> Option<mpsc::Sender<Job>> {
        if let Some(jobs) = &self.jobs {
            return Some(jobs.clone());
        }
        #[cfg(test)]
        tests::assert_engine_turn();
        let (sender, receiver) = mpsc::channel();
        let failed = self.failed.clone();
        let repaint = context.clone();
        tasks.spawn_blocking_transient_handle(WORKER_NAME, move || {
            let thread_failed = failed.clone();
            let thread = std::thread::Builder::new()
                .name(WORKER_NAME.into())
                .stack_size(THREAD_STACK_BYTES)
                .spawn(move || run(receiver, &thread_failed, &repaint));
            match thread {
                Ok(thread) => {
                    if thread.join().is_err() {
                        log::warn!("native TypeScript service thread panicked");
                    }
                }
                Err(error) => {
                    log::warn!("native TypeScript service thread did not start: {error}");
                    failed.store(true, Ordering::Release);
                }
            }
        })?;
        self.jobs = Some(sender.clone());
        Some(sender)
    }
}

/// What the `SignatureHelpAdapter` reports as `triggerReason` (`_toSignatureHelpTriggerReason`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SignatureTrigger {
    Invoked,
    CharacterTyped(char),
    Retrigger(Option<char>),
}

/// A resolved completion entry (`SuggestAdapter.resolveCompletionItem`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CompletionDetail {
    pub label: String,
    pub kind: CompletionItemKind,
    pub detail: String,
    pub documentation: String,
}

/// One `DocumentHighlightAdapter` span: `written` is `DocumentHighlightKind.Write`, otherwise
/// `Text`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Highlight {
    pub bytes: std::ops::Range<usize>,
    pub written: bool,
}

/// One `CodeActionAdaptor` quick fix of the requested document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CodeFix {
    pub title: String,
    pub edits: Vec<TextEdit>,
}

/// The quick fixes for a range and the ranges of the document's syntax markers, the markers
/// Monaco hands the provider and searches around for fixes near the cursor.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct CodeFixes {
    pub fixes: Vec<CodeFix>,
    pub markers: Vec<LspRange>,
}

struct Location {
    snapshot: DocumentSnapshot,
    range: LspRange,
}

struct Target {
    language: Language,
    file: String,
    snapshot: DocumentSnapshot,
}

/// The identity of the built-in TypeScript/JavaScript providers among the language server
/// providers of one feature, fixed for the process like Monaco's registrations.
pub(crate) fn provider() -> ProviderIdentity {
    static PROVIDER: OnceLock<ProviderIdentity> = OnceLock::new();
    *PROVIDER.get_or_init(|| ProviderIdentity {
        owner: crate::diagnostics::Owner::new(),
        generation: 0,
        capability_revision: 0,
    })
}

/// The completion trigger characters `SuggestAdapter` registers.
pub(crate) const COMPLETION_TRIGGERS: [&str; 1] = ["."];
/// The signature help trigger characters `SignatureHelpAdapter` registers.
pub(crate) const SIGNATURE_TRIGGERS: [&str; 2] = ["(", ","];
/// The characters `FormatOnTypeAdapter.autoFormatTriggerCharacters` lists.
pub(crate) const ON_TYPE_TRIGGERS: [char; 3] = [';', '}', '\n'];
/// The code action kind of every `CodeActionAdaptor` action.
pub(crate) const QUICK_FIX_KIND: &str = "quickfix";

/// A handle on the service thread for the navigation providers (completion, signature help,
/// hover, highlights, definitions and references).
#[derive(Clone)]
pub(crate) struct Client {
    jobs: mpsc::Sender<Job>,
    suspended: HashSet<Language>,
}

impl Client {
    /// Whether the built-in service answers this document: a `typescript` or `javascript` file
    /// or untitled document of the Normal tier whose language no attached session owns.
    pub(crate) fn applies(&self, snapshot: &DocumentSnapshot) -> bool {
        Language::of(snapshot).is_some_and(|language| !self.suspended.contains(&language))
            && snapshot.metadata.tier == FileSizeTier::Normal
            && matches!(
                snapshot.key,
                DocumentKey::File(_) | DocumentKey::Untitled(_)
            )
    }

    fn submit<T: Send + 'static>(
        &self,
        snapshot: &DocumentSnapshot,
        cancelled: impl Fn() -> bool + Send + 'static,
        work: impl FnOnce(&mut Engine, &Target) -> Result<T, EditorError> + Send + 'static,
    ) -> Option<oneshot::Receiver<Result<T, EditorError>>> {
        if !self.applies(snapshot) {
            return None;
        }
        let target = Target {
            language: Language::of(snapshot)?,
            file: file_name(&snapshot.key)?,
            snapshot: snapshot.clone(),
        };
        let (reply, receiver) = oneshot::channel();
        let query: Query = Box::new(move |engine| {
            if cancelled() || reply.is_closed() {
                return false;
            }
            let result = engine.and_then(|engine| work(engine, &target));
            !cancelled() && reply.send(result).is_ok()
        });
        self.jobs.send(Job::Query(query)).ok()?;
        Some(receiver)
    }

    pub(crate) fn completions(
        &self,
        snapshot: &DocumentSnapshot,
        position: Position,
        word: LspRange,
        cancelled: impl Fn() -> bool + Send + 'static,
    ) -> Option<oneshot::Receiver<Result<Candidates, EditorError>>> {
        self.submit(snapshot, cancelled, move |engine, target| {
            let items = engine.completions(target, position, word)?;
            Ok(Candidates::new(
                &target.snapshot,
                position,
                word,
                items.map(CompletionResponse::Array),
            ))
        })
    }

    pub(crate) fn completion_details(
        &self,
        snapshot: &DocumentSnapshot,
        offset: usize,
        name: String,
        cancelled: impl Fn() -> bool + Send + 'static,
    ) -> Option<oneshot::Receiver<Result<Option<CompletionDetail>, EditorError>>> {
        self.submit(snapshot, cancelled, move |engine, target| {
            engine.completion_details(target, offset, &name)
        })
    }

    pub(crate) fn signature_help(
        &self,
        snapshot: &DocumentSnapshot,
        byte: usize,
        trigger: SignatureTrigger,
        cancelled: impl Fn() -> bool + Send + 'static,
    ) -> Option<oneshot::Receiver<Result<Option<SignatureHelp>, EditorError>>> {
        self.submit(snapshot, cancelled, move |engine, target| {
            engine.signature_help(target, byte, trigger)
        })
    }

    pub(crate) fn quick_info(
        &self,
        snapshot: &DocumentSnapshot,
        byte: usize,
        cancelled: impl Fn() -> bool + Send + 'static,
    ) -> Option<oneshot::Receiver<Result<Option<HoverPart>, EditorError>>> {
        self.submit(snapshot, cancelled, move |engine, target| {
            engine.quick_info(target, byte)
        })
    }

    pub(crate) fn highlights(
        &self,
        snapshot: &DocumentSnapshot,
        byte: usize,
        cancelled: impl Fn() -> bool + Send + 'static,
    ) -> Option<oneshot::Receiver<Result<Option<Vec<Highlight>>, EditorError>>> {
        self.submit(snapshot, cancelled, move |engine, target| {
            engine.highlights(target, byte)
        })
    }

    /// The definition (`DefinitionAdapter`) or reference (`ReferenceAdapter`) group of a request.
    /// Locations in documents that are not files, and in the bundled lib files Monaco would
    /// open as models of their own, are left out: native location targets are files.
    pub(crate) fn location_group(
        &self,
        snapshot: &DocumentSnapshot,
        byte: usize,
        references: bool,
        cancelled: impl Fn() -> bool + Send + 'static,
    ) -> Option<oneshot::Receiver<Result<crate::editor_locations::Group, EditorError>>> {
        self.submit(snapshot, cancelled, move |engine, target| {
            let targets = engine
                .locations(target, byte, references)?
                .into_iter()
                .filter_map(|location| {
                    let DocumentKey::File(path) = &location.snapshot.key else {
                        return None;
                    };
                    let uri = taide_lsp::service::workspace_folder_uri(path.to_str()?)
                        .parse()
                        .ok()?;
                    Some(
                        taide_native_editor::symbol_locations::Target::from_location(
                            taide_lsp::native::protocol::lsp_types::Location::new(
                                uri,
                                location.range,
                            ),
                        ),
                    )
                })
                .collect();
            Ok(crate::editor_locations::Group {
                provider: provider(),
                targets,
            })
        })
    }

    /// Formatting edits: `FormatAdapter` over each range (a whole document is its full range, as
    /// Monaco formats documents with a range provider) or `FormatOnTypeAdapter` after a trigger.
    pub(crate) fn format(
        &self,
        snapshot: &DocumentSnapshot,
        kind: crate::editor_formatting::Kind,
        options: IndentOptions,
        cancelled: impl Fn() -> bool + Send + 'static,
    ) -> Option<oneshot::Receiver<Result<Vec<TextEdit>, EditorError>>> {
        self.submit(snapshot, cancelled, move |engine, target| {
            engine.format(target, &kind, options)
        })
    }

    /// `RenameAdapter.provideRenameEdits` at a position.
    pub(crate) fn rename(
        &self,
        snapshot: &DocumentSnapshot,
        position: Position,
        name: String,
        cancelled: impl Fn() -> bool + Send + 'static,
    ) -> Option<oneshot::Receiver<Result<Rename, EditorError>>> {
        self.submit(snapshot, cancelled, move |engine, target| {
            engine.rename(target, position, &name)
        })
    }

    /// `CodeActionAdaptor.provideCodeActions` for a range as quick fix candidates. With a caret
    /// (an invoked quick fix) and no fix for the range, it asks again at the end of each syntax
    /// marker on the caret line, nearest first, like Monaco's search for fixes near the cursor.
    pub(crate) fn code_actions(
        &self,
        snapshot: &DocumentSnapshot,
        range: LspRange,
        caret: Option<Position>,
        cancelled: impl Fn() -> bool + Send + 'static,
    ) -> Option<oneshot::Receiver<Result<Vec<crate::editor_code_actions::Candidate>, EditorError>>>
    {
        let indentation = snapshot.model_indentation(MODEL_DEFAULT_INDENT);
        let options = IndentOptions {
            tab_size: indentation.tab_size,
            insert_spaces: indentation.insert_spaces,
        };
        self.submit(snapshot, cancelled, move |engine, target| {
            let found = engine.code_fixes(target, range, options)?;
            let mut fixes = found.fixes;
            if let Some(caret) = caret
                && fixes.is_empty()
            {
                let mut positions = found
                    .markers
                    .iter()
                    .filter(|marker| {
                        marker.start.line == caret.line || marker.end.line == caret.line
                    })
                    .map(|marker| marker.end)
                    .filter(|position| LspRange::new(*position, *position) != range)
                    .collect::<Vec<_>>();
                positions.sort_by_key(|position| {
                    (
                        position.line.abs_diff(caret.line),
                        position.character.abs_diff(caret.character),
                        position.line,
                        position.character,
                    )
                });
                positions.dedup();
                for position in positions {
                    let nearby =
                        engine.code_fixes(target, LspRange::new(position, position), options)?;
                    for fix in nearby.fixes {
                        if !fixes.iter().any(|known| known.title == fix.title) {
                            fixes.push(fix);
                        }
                    }
                }
            }
            let uri = target
                .file
                .parse::<Uri>()
                .map_err(|_| EditorError::Refused)?;
            Ok(fixes
                .into_iter()
                .map(|fix| crate::editor_code_actions::Candidate {
                    provider: provider(),
                    raw: CodeActionOrCommand::CodeAction(CodeAction {
                        title: fix.title,
                        kind: Some(CodeActionKind::new(QUICK_FIX_KIND)),
                        edit: Some(WorkspaceEdit {
                            changes: Some(HashMap::from([(uri.clone(), fix.edits)])),
                            ..Default::default()
                        }),
                        ..Default::default()
                    }),
                })
                .collect())
        })
    }

    /// `InlayHintsAdapter.provideInlayHints` for a range.
    pub(crate) fn inlay_hints(
        &self,
        snapshot: &DocumentSnapshot,
        range: LspRange,
        cancelled: impl Fn() -> bool + Send + 'static,
    ) -> Option<oneshot::Receiver<Result<Vec<InlayHint>, EditorError>>> {
        self.submit(snapshot, cancelled, move |engine, target| {
            engine.inlay_hints(target, range)
        })
    }
}

/// The UTF-16 offset `model.getOffsetAt` gives for a byte of the document.
pub(crate) fn utf16_offset(snapshot: &DocumentSnapshot, byte: usize) -> usize {
    let rope = &snapshot.rope;
    rope.char_to_utf16_cu(rope.byte_to_char(byte.min(rope.len_bytes())))
}

fn file_name(key: &DocumentKey) -> Option<String> {
    match key {
        DocumentKey::File(path) => url::Url::from_file_path(path).ok().map(String::from),
        DocumentKey::Untitled(tab) => Some(format!("{UNTITLED_URI_SCHEME}{tab}")),
        DocumentKey::Virtual(key) => {
            let side = match key.side {
                VirtualSide::Original => "original",
                VirtualSide::Modified => "modified",
            };
            Some(format!("{INMEMORY_MODEL_URI_PREFIX}{}/{side}", key.owner))
        }
        DocumentKey::AppFile(_) => None,
    }
}

fn run(jobs: mpsc::Receiver<Job>, failed: &AtomicBool, repaint: &Context) {
    let mut engine = None;
    while let Ok(job) = jobs.recv() {
        match job {
            Job::Diagnostics(request) => {
                answer(&mut engine, failed, repaint, request, Engine::diagnostics)
            }
            Job::Symbols(request) => answer(&mut engine, failed, repaint, request, Engine::symbols),
            Job::Query(query) => {
                if query(started(&mut engine, failed)) {
                    repaint.request_repaint();
                }
            }
            Job::Remove { language, file } => {
                if let Some(engine) = &mut engine {
                    engine.remove(language, &file);
                }
            }
            Job::Reset(language) => {
                if let Some(engine) = &mut engine {
                    engine.reset(language);
                }
            }
        }
    }
}

fn answer<T>(
    engine: &mut Option<Engine>,
    failed: &AtomicBool,
    repaint: &Context,
    request: Request<T>,
    work: fn(&mut Engine, &Request<T>) -> Result<T, EditorError>,
) {
    if request.cancelled.load(Ordering::Acquire) || request.reply.is_closed() {
        return;
    }
    let result = started(engine, failed).and_then(|engine| work(engine, &request));
    if !request.cancelled.load(Ordering::Acquire) && request.reply.send(result).is_ok() {
        repaint.request_repaint();
    }
}

fn started<'a>(
    engine: &'a mut Option<Engine>,
    failed: &AtomicBool,
) -> Result<&'a mut Engine, EditorError> {
    if failed.load(Ordering::Acquire) {
        return Err(EditorError::Refused);
    }
    if engine.is_none() {
        match Engine::start() {
            Ok(started) => *engine = Some(started),
            Err(message) => {
                log::warn!("native TypeScript service did not start: {message}");
                failed.store(true, Ordering::Release);
                return Err(EditorError::Refused);
            }
        }
    }
    engine.as_mut().ok_or(EditorError::Refused)
}

fn decompress(bytes: &[u8]) -> Result<CString, String> {
    let mut script = Vec::new();
    flate2::read::GzDecoder::new(bytes)
        .read_to_end(&mut script)
        .map_err(|error| error.to_string())?;
    CString::new(script).map_err(|error| error.to_string())
}

fn json(text: &str) -> Result<String, String> {
    serde_json::to_string(text).map_err(|error| error.to_string())
}

struct Engine {
    context: javascript_core::Context,
    synced: HashMap<(Language, String), DocumentSnapshot>,
    version: u64,
}

impl Engine {
    fn start() -> Result<Self, String> {
        let context = javascript_core::Context::new()
            .ok_or_else(|| String::from("JavaScriptCore did not create a context"))?;
        for script in [
            decompress(SERVICES)?,
            decompress(LIBRARIES)?,
            CString::new(HOST).map_err(|error| error.to_string())?,
        ] {
            context.evaluate(&script)?;
        }
        Ok(Self {
            context,
            synced: HashMap::new(),
            version: 0,
        })
    }

    fn call(&self, function: &str, arguments: &[String]) -> Result<String, String> {
        let script = CString::new(format!("{HOST_OBJECT}.{function}({})", arguments.join(",")))
            .map_err(|error| error.to_string())?;
        self.context.evaluate(&script)
    }

    fn remove(&mut self, language: Language, file: &str) {
        self.synced.remove(&(language, file.to_owned()));
        let result = json(language.id())
            .and_then(|language| Ok([language, json(file)?]))
            .and_then(|arguments| self.call("remove", &arguments));
        if let Err(message) = result {
            log::warn!("native TypeScript service did not remove a document: {message}");
        }
    }

    fn reset(&mut self, language: Language) {
        self.synced.retain(|(synced, _), _| *synced != language);
        let result = json(language.id()).and_then(|language| self.call("reset", &[language]));
        if let Err(message) = result {
            log::warn!("native TypeScript service did not reset: {message}");
        }
    }

    fn synced_call(
        &mut self,
        function: &str,
        target: &Target,
        extra: &[String],
    ) -> Result<String, String> {
        let key = (target.language, target.file.clone());
        let language = json(target.language.id())?;
        let file = json(&target.file)?;
        if self.synced.get(&key).is_none_or(|synced| {
            synced.id != target.snapshot.id || synced.revision != target.snapshot.revision
        }) {
            self.synced.remove(&key);
            self.version += 1;
            self.call(
                "update",
                &[
                    language.clone(),
                    file.clone(),
                    self.version.to_string(),
                    json(&target.snapshot.rope.to_string())?,
                ],
            )?;
            self.synced.insert(key, target.snapshot.clone());
        }
        let arguments = [language, file]
            .into_iter()
            .chain(extra.iter().cloned())
            .collect::<Vec<_>>();
        self.call(function, &arguments)
    }

    fn query_with<T: serde::de::DeserializeOwned>(
        &mut self,
        function: &str,
        target: &Target,
        extra: &[String],
    ) -> Result<T, EditorError> {
        let text = self
            .synced_call(function, target, extra)
            .map_err(|message| {
                log::warn!("native TypeScript service {function} failed: {message}");
                EditorError::Refused
            })?;
        serde_json::from_str(&text).map_err(|error| {
            log::warn!("native TypeScript service {function} answered unexpectedly: {error}");
            EditorError::Refused
        })
    }

    fn query<T>(&mut self, function: &str, request: &Request<T>) -> Result<String, EditorError> {
        let target = Target {
            language: request.language,
            file: request.file.clone(),
            snapshot: request.snapshot.clone(),
        };
        self.synced_call(function, &target, &[]).map_err(|message| {
            log::warn!("native TypeScript service {function} failed: {message}");
            EditorError::Refused
        })
    }

    fn completions(
        &mut self,
        target: &Target,
        position: Position,
        word: LspRange,
    ) -> Result<Option<Vec<CompletionItem>>, EditorError> {
        let snapshot = &target.snapshot;
        let offset = utf16_offset(snapshot, position_to_byte(snapshot, position)?);
        let Some(info) = self.query_with::<Option<CompletionInfo>>(
            "completions",
            target,
            &[offset.to_string()],
        )?
        else {
            return Ok(None);
        };
        info.entries
            .into_iter()
            .map(|entry| {
                let range = match &entry.replacement_span {
                    Some(span) => span_range(snapshot, span)?,
                    None => word,
                };
                let deprecated = entry
                    .kind_modifiers
                    .as_deref()
                    .is_some_and(|modifiers| modifiers.contains(DEPRECATED_MODIFIER));
                Ok(CompletionItem {
                    label: entry.name.clone(),
                    kind: Some(completion_kind(&entry.kind)),
                    tags: deprecated.then(|| vec![CompletionItemTag::DEPRECATED]),
                    sort_text: Some(entry.sort_text),
                    insert_text_format: Some(InsertTextFormat::PLAIN_TEXT),
                    text_edit: Some(CompletionTextEdit::Edit(TextEdit {
                        range,
                        new_text: entry.name,
                    })),
                    data: Some(serde_json::json!({ RESOLVE_OFFSET: offset })),
                    ..Default::default()
                })
            })
            .collect::<Result<Vec<_>, EditorError>>()
            .map(Some)
    }

    fn completion_details(
        &mut self,
        target: &Target,
        offset: usize,
        name: &str,
    ) -> Result<Option<CompletionDetail>, EditorError> {
        let details = self.query_with::<Option<RawCompletionDetails>>(
            "completionDetails",
            target,
            &[
                offset.to_string(),
                json(name).map_err(|_| EditorError::Refused)?,
            ],
        )?;
        Ok(details.map(|details| {
            let mut documentation = display_parts(details.documentation.as_deref());
            for tag in details.tags.iter().flatten() {
                documentation.push_str(TAG_SEPARATOR);
                documentation.push_str(&tag_to_string(tag));
            }
            CompletionDetail {
                label: details.name,
                kind: completion_kind(&details.kind),
                detail: display_parts(details.display_parts.as_deref()),
                documentation,
            }
        }))
    }

    fn signature_help(
        &mut self,
        target: &Target,
        byte: usize,
        trigger: SignatureTrigger,
    ) -> Result<Option<SignatureHelp>, EditorError> {
        let offset = utf16_offset(&target.snapshot, byte);
        let reason = match trigger {
            SignatureTrigger::Invoked => serde_json::json!({ "kind": "invoked" }),
            SignatureTrigger::CharacterTyped(character) => serde_json::json!({
                "kind": "characterTyped",
                "triggerCharacter": character.to_string(),
            }),
            SignatureTrigger::Retrigger(None) => serde_json::json!({ "kind": "retrigger" }),
            SignatureTrigger::Retrigger(Some(character)) => serde_json::json!({
                "kind": "retrigger",
                "triggerCharacter": character.to_string(),
            }),
        };
        let Some(info) = self.query_with::<Option<SignatureHelpItems>>(
            "signatureHelp",
            target,
            &[offset.to_string(), reason.to_string()],
        )?
        else {
            return Ok(None);
        };
        let signatures = info
            .items
            .into_iter()
            .map(|item| {
                let separator = display_parts(Some(&item.separator_display_parts));
                let mut label = display_parts(Some(&item.prefix_display_parts));
                let count = item.parameters.len();
                let parameters = item
                    .parameters
                    .into_iter()
                    .enumerate()
                    .map(|(index, parameter)| {
                        let parameter_label = display_parts(Some(&parameter.display_parts));
                        label.push_str(&parameter_label);
                        if index + 1 < count {
                            label.push_str(&separator);
                        }
                        ParameterInformation {
                            label: ParameterLabel::Simple(parameter_label),
                            documentation: Some(markdown(display_parts(
                                parameter.documentation.as_deref(),
                            ))),
                        }
                    })
                    .collect();
                label.push_str(&display_parts(Some(&item.suffix_display_parts)));
                SignatureInformation {
                    label,
                    documentation: Some(markdown(display_parts(item.documentation.as_deref()))),
                    parameters: Some(parameters),
                    active_parameter: None,
                }
            })
            .collect();
        Ok(Some(SignatureHelp {
            signatures,
            active_signature: Some(info.selected_item_index),
            active_parameter: Some(info.argument_index),
        }))
    }

    fn quick_info(
        &mut self,
        target: &Target,
        byte: usize,
    ) -> Result<Option<HoverPart>, EditorError> {
        let offset = utf16_offset(&target.snapshot, byte);
        let Some(info) =
            self.query_with::<Option<QuickInfo>>("quickInfo", target, &[offset.to_string()])?
        else {
            return Ok(None);
        };
        let tags = info
            .tags
            .iter()
            .flatten()
            .map(tag_to_string)
            .collect::<Vec<_>>()
            .join(QUICK_INFO_TAG_SEPARATOR);
        let mut documentation = display_parts(info.documentation.as_deref());
        if !tags.is_empty() {
            documentation.push_str(TAG_SEPARATOR);
            documentation.push_str(&tags);
        }
        let contents = [
            format!(
                "{QUICK_INFO_FENCE_START}{}{QUICK_INFO_FENCE_END}",
                display_parts(info.display_parts.as_deref())
            ),
            documentation,
        ]
        .into_iter()
        .map(Content::Markdown)
        .filter(|content| !content.is_empty())
        .collect::<Vec<_>>();
        if contents.is_empty() {
            return Ok(None);
        }
        Ok(Some(HoverPart {
            range: span_range(&target.snapshot, &info.text_span)?,
            contents,
        }))
    }

    fn highlights(
        &mut self,
        target: &Target,
        byte: usize,
    ) -> Result<Option<Vec<Highlight>>, EditorError> {
        let offset = utf16_offset(&target.snapshot, byte);
        let Some(entries) = self.query_with::<Option<Vec<DocumentHighlights>>>(
            "documentHighlights",
            target,
            &[offset.to_string()],
        )?
        else {
            return Ok(None);
        };
        Ok(Some(
            entries
                .into_iter()
                .flat_map(|entry| entry.highlight_spans)
                .map(|span| Highlight {
                    bytes: byte_at(&target.snapshot, span.text_span.start)
                        ..byte_at(
                            &target.snapshot,
                            span.text_span.start.saturating_add(span.text_span.length),
                        ),
                    written: span.kind == WRITTEN_REFERENCE,
                })
                .collect(),
        ))
    }

    fn locations(
        &mut self,
        target: &Target,
        byte: usize,
        references: bool,
    ) -> Result<Vec<Location>, EditorError> {
        let offset = utf16_offset(&target.snapshot, byte);
        let function = if references {
            "references"
        } else {
            "definition"
        };
        let entries =
            self.query_with::<Option<Vec<DocumentSpan>>>(function, target, &[offset.to_string()])?;
        entries
            .into_iter()
            .flatten()
            .filter_map(|entry| {
                let snapshot = self
                    .synced
                    .get(&(target.language, entry.file_name.clone()))?;
                Some(
                    span_range(snapshot, &entry.text_span).map(|range| Location {
                        snapshot: snapshot.clone(),
                        range,
                    }),
                )
            })
            .collect()
    }

    fn format_range(
        &mut self,
        target: &Target,
        bytes: std::ops::Range<usize>,
        options: IndentOptions,
    ) -> Result<Vec<Edit>, EditorError> {
        let snapshot = &target.snapshot;
        let changes = self.query_with::<Vec<TextChange>>(
            "formatRange",
            target,
            &[
                utf16_offset(snapshot, bytes.start).to_string(),
                utf16_offset(snapshot, bytes.end).to_string(),
                options.tab_size.to_string(),
                options.insert_spaces.to_string(),
            ],
        )?;
        Ok(changes
            .into_iter()
            .map(|change| Edit {
                bytes: byte_at(snapshot, change.span.start)
                    ..byte_at(
                        snapshot,
                        change.span.start.saturating_add(change.span.length),
                    ),
                text: change.new_text,
            })
            .collect())
    }

    fn format(
        &mut self,
        target: &Target,
        kind: &crate::editor_formatting::Kind,
        options: IndentOptions,
    ) -> Result<Vec<TextEdit>, EditorError> {
        let snapshot = &target.snapshot;
        if let crate::editor_formatting::Kind::OnType {
            position,
            character,
        } = kind
        {
            let changes = self.query_with::<Vec<TextChange>>(
                "formatOnType",
                target,
                &[
                    utf16_offset(snapshot, position_to_byte(snapshot, *position)?).to_string(),
                    json(&character.to_string()).map_err(|_| EditorError::Refused)?,
                    options.tab_size.to_string(),
                    options.insert_spaces.to_string(),
                ],
            )?;
            return text_edits(snapshot, changes);
        }
        let length = snapshot.rope.len_bytes();
        crate::editor_css::format_ranges(snapshot, kind, LARGE_FILE_BYTES as usize, |_, range| {
            self.format_range(target, range.unwrap_or(0..length), options)
        })
    }

    fn rename(
        &mut self,
        target: &Target,
        position: Position,
        name: &str,
    ) -> Result<Rename, EditorError> {
        let offset = utf16_offset(
            &target.snapshot,
            position_to_byte(&target.snapshot, position)?,
        )
        .to_string();
        let info =
            self.query_with::<RenameInfo>("renameInfo", target, std::slice::from_ref(&offset))?;
        if !info.can_rename {
            return Ok(Rename::Rejected(
                info.localized_error_message.unwrap_or_default(),
            ));
        }
        if info.file_to_rename.is_some() {
            log::warn!("native TypeScript service does not rename files");
            return Err(EditorError::Refused);
        }
        let locations =
            self.query_with::<Option<Vec<DocumentSpan>>>("renameLocations", target, &[offset])?;
        let mut groups = Vec::<(DocumentSnapshot, Vec<TextEdit>)>::new();
        for location in locations.into_iter().flatten() {
            let Some(snapshot) = self
                .synced
                .get(&(target.language, location.file_name.clone()))
            else {
                log::warn!("native TypeScript service renamed in an unknown file");
                return Err(EditorError::Refused);
            };
            let edit = TextEdit::new(span_range(snapshot, &location.text_span)?, name.to_owned());
            match groups
                .iter_mut()
                .find(|(grouped, _)| grouped.id == snapshot.id)
            {
                Some((_, edits)) => edits.push(edit),
                None => groups.push((snapshot.clone(), vec![edit])),
            }
        }
        Ok(Rename::Edits(groups))
    }

    fn code_fixes(
        &mut self,
        target: &Target,
        range: LspRange,
        options: IndentOptions,
    ) -> Result<CodeFixes, EditorError> {
        let snapshot = &target.snapshot;
        let diagnostics =
            self.query_with::<Vec<RawDiagnostic>>("syntacticDiagnostics", target, &[])?;
        let markers = markers(snapshot, diagnostics)
            .into_iter()
            .map(|marker| {
                Ok((
                    LspRange::new(
                        byte_to_position(snapshot, marker.bytes.start)?,
                        byte_to_position(snapshot, marker.bytes.end)?,
                    ),
                    marker.message.code.clone(),
                ))
            })
            .collect::<Result<Vec<_>, EditorError>>()?;
        let codes = markers
            .iter()
            .filter(|(marker, _)| marker.start <= range.end && range.start <= marker.end)
            .filter_map(|(_, code)| code.as_deref()?.parse::<i64>().ok())
            .collect::<Vec<_>>();
        let fixes = self.query_with::<Vec<CodeFixAction>>(
            "codeFixes",
            target,
            &[
                utf16_offset(snapshot, position_to_byte(snapshot, range.start)?).to_string(),
                utf16_offset(snapshot, position_to_byte(snapshot, range.end)?).to_string(),
                serde_json::to_string(&codes).map_err(|_| EditorError::Refused)?,
                options.tab_size.to_string(),
                options.insert_spaces.to_string(),
            ],
        )?;
        let fixes = fixes
            .into_iter()
            .filter(|fix| {
                fix.changes
                    .iter()
                    .all(|change| !change.is_new_file && change.file_name == target.file)
            })
            .map(|fix| {
                Ok(CodeFix {
                    title: fix.description,
                    edits: text_edits(
                        snapshot,
                        fix.changes
                            .into_iter()
                            .flat_map(|change| change.text_changes)
                            .collect(),
                    )?,
                })
            })
            .collect::<Result<Vec<_>, EditorError>>()?;
        Ok(CodeFixes {
            fixes,
            markers: markers.into_iter().map(|(marker, _)| marker).collect(),
        })
    }

    fn inlay_hints(
        &mut self,
        target: &Target,
        range: LspRange,
    ) -> Result<Vec<InlayHint>, EditorError> {
        let snapshot = &target.snapshot;
        let hints = self.query_with::<Vec<RawInlayHint>>(
            "inlayHints",
            target,
            &[
                utf16_offset(snapshot, position_to_byte(snapshot, range.start)?).to_string(),
                utf16_offset(snapshot, position_to_byte(snapshot, range.end)?).to_string(),
            ],
        )?;
        hints
            .into_iter()
            .map(|hint| {
                Ok(InlayHint {
                    position: byte_to_position(snapshot, byte_at(snapshot, hint.position))?,
                    label: InlayHintLabel::String(hint.text),
                    kind: Some(if hint.kind == PARAMETER_HINT {
                        InlayHintKind::PARAMETER
                    } else {
                        InlayHintKind::TYPE
                    }),
                    text_edits: None,
                    tooltip: None,
                    padding_left: None,
                    padding_right: None,
                    data: None,
                })
            })
            .collect()
    }

    fn diagnostics(&mut self, request: &Request<Vec<Marker>>) -> Result<Vec<Marker>, EditorError> {
        let text = self.query("syntacticDiagnostics", request)?;
        let diagnostics =
            serde_json::from_str::<Vec<RawDiagnostic>>(&text).map_err(|_| EditorError::Refused)?;
        Ok(markers(&request.snapshot, diagnostics))
    }

    fn symbols(
        &mut self,
        request: &Request<Arc<DocumentSymbols>>,
    ) -> Result<Arc<DocumentSymbols>, EditorError> {
        let text = self.query("navigationTree", request)?;
        let tree = serde_json::from_str::<Option<NavigationTree>>(&text)
            .map_err(|_| EditorError::Refused)?;
        symbols(&request.snapshot, tree).map(Arc::new)
    }
}

#[derive(Deserialize)]
struct RawDiagnostic {
    start: Option<usize>,
    length: Option<usize>,
    category: u8,
    code: i64,
    #[serde(rename = "messageText")]
    message_text: MessageText,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum MessageText {
    Text(String),
    Chain(MessageChain),
}

#[derive(Deserialize)]
struct MessageChain {
    #[serde(rename = "messageText")]
    message_text: String,
    #[serde(default)]
    next: Vec<MessageChain>,
}

#[derive(Deserialize)]
struct NavigationTree {
    text: String,
    kind: String,
    spans: Vec<TextSpan>,
    #[serde(rename = "childItems", default)]
    child_items: Vec<NavigationTree>,
}

#[derive(Deserialize)]
struct TextSpan {
    start: usize,
    length: usize,
}

#[derive(Deserialize)]
struct CompletionInfo {
    entries: Vec<CompletionEntry>,
}

#[derive(Deserialize)]
struct CompletionEntry {
    name: String,
    kind: String,
    #[serde(rename = "kindModifiers")]
    kind_modifiers: Option<String>,
    #[serde(rename = "sortText")]
    sort_text: String,
    #[serde(rename = "replacementSpan")]
    replacement_span: Option<TextSpan>,
}

#[derive(Deserialize)]
struct DisplayPart {
    text: String,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum TagText {
    Parts(Vec<DisplayPart>),
    Text(String),
}

#[derive(Deserialize)]
struct JsDocTag {
    name: String,
    text: Option<TagText>,
}

#[derive(Deserialize)]
struct RawCompletionDetails {
    name: String,
    kind: String,
    #[serde(rename = "displayParts")]
    display_parts: Option<Vec<DisplayPart>>,
    documentation: Option<Vec<DisplayPart>>,
    tags: Option<Vec<JsDocTag>>,
}

#[derive(Deserialize)]
struct SignatureHelpItems {
    items: Vec<SignatureHelpItem>,
    #[serde(rename = "selectedItemIndex")]
    selected_item_index: u32,
    #[serde(rename = "argumentIndex")]
    argument_index: u32,
}

#[derive(Deserialize)]
struct SignatureHelpItem {
    #[serde(rename = "prefixDisplayParts")]
    prefix_display_parts: Vec<DisplayPart>,
    #[serde(rename = "suffixDisplayParts")]
    suffix_display_parts: Vec<DisplayPart>,
    #[serde(rename = "separatorDisplayParts")]
    separator_display_parts: Vec<DisplayPart>,
    parameters: Vec<SignatureHelpParameter>,
    documentation: Option<Vec<DisplayPart>>,
}

#[derive(Deserialize)]
struct SignatureHelpParameter {
    #[serde(rename = "displayParts")]
    display_parts: Vec<DisplayPart>,
    documentation: Option<Vec<DisplayPart>>,
}

#[derive(Deserialize)]
struct QuickInfo {
    #[serde(rename = "textSpan")]
    text_span: TextSpan,
    #[serde(rename = "displayParts")]
    display_parts: Option<Vec<DisplayPart>>,
    documentation: Option<Vec<DisplayPart>>,
    tags: Option<Vec<JsDocTag>>,
}

#[derive(Deserialize)]
struct DocumentHighlights {
    #[serde(rename = "highlightSpans")]
    highlight_spans: Vec<HighlightSpan>,
}

#[derive(Deserialize)]
struct HighlightSpan {
    #[serde(rename = "textSpan")]
    text_span: TextSpan,
    kind: String,
}

#[derive(Deserialize)]
struct DocumentSpan {
    #[serde(rename = "fileName")]
    file_name: String,
    #[serde(rename = "textSpan")]
    text_span: TextSpan,
}

#[derive(Deserialize)]
struct TextChange {
    span: TextSpan,
    #[serde(rename = "newText")]
    new_text: String,
}

#[derive(Deserialize)]
struct RenameInfo {
    #[serde(rename = "canRename")]
    can_rename: bool,
    #[serde(rename = "localizedErrorMessage")]
    localized_error_message: Option<String>,
    #[serde(rename = "fileToRename")]
    file_to_rename: Option<String>,
}

#[derive(Deserialize)]
struct FileTextChanges {
    #[serde(rename = "fileName")]
    file_name: String,
    #[serde(rename = "textChanges")]
    text_changes: Vec<TextChange>,
    #[serde(rename = "isNewFile", default)]
    is_new_file: bool,
}

#[derive(Deserialize)]
struct CodeFixAction {
    description: String,
    changes: Vec<FileTextChanges>,
}

#[derive(Deserialize)]
struct RawInlayHint {
    text: String,
    position: usize,
    kind: String,
}

fn text_edits(
    snapshot: &DocumentSnapshot,
    changes: Vec<TextChange>,
) -> Result<Vec<TextEdit>, EditorError> {
    changes
        .into_iter()
        .map(|change| {
            Ok(TextEdit::new(
                span_range(snapshot, &change.span)?,
                change.new_text,
            ))
        })
        .collect()
}

fn span_range(snapshot: &DocumentSnapshot, span: &TextSpan) -> Result<LspRange, EditorError> {
    Ok(LspRange::new(
        byte_to_position(snapshot, byte_at(snapshot, span.start))?,
        byte_to_position(
            snapshot,
            byte_at(snapshot, span.start.saturating_add(span.length)),
        )?,
    ))
}

fn display_parts(parts: Option<&[DisplayPart]>) -> String {
    parts
        .into_iter()
        .flatten()
        .map(|part| part.text.as_str())
        .collect()
}

fn tag_to_string(tag: &JsDocTag) -> String {
    let mut label = format!("*@{}*", tag.name);
    match &tag.text {
        Some(TagText::Parts(parts)) if tag.name == PARAM_TAG && !parts.is_empty() => {
            label.push_str(&format!("`{}`", parts[0].text));
            if parts.len() > 1 {
                label.push_str(TAG_TEXT_DASH);
                label.push_str(&join_parts(&parts[1..]));
            }
        }
        Some(TagText::Parts(parts)) => {
            label.push_str(TAG_TEXT_DASH);
            label.push_str(&join_parts(parts));
        }
        Some(TagText::Text(text)) if !text.is_empty() => {
            label.push_str(TAG_TEXT_DASH);
            label.push_str(text);
        }
        Some(TagText::Text(_)) | None => {}
    }
    label
}

fn join_parts(parts: &[DisplayPart]) -> String {
    parts
        .iter()
        .map(|part| part.text.as_str())
        .collect::<Vec<_>>()
        .join(" ")
}

fn markdown(value: String) -> Documentation {
    Documentation::MarkupContent(MarkupContent {
        kind: MarkupKind::Markdown,
        value,
    })
}

fn completion_kind(kind: &str) -> CompletionItemKind {
    match kind {
        "primitive type" | "keyword" => CompletionItemKind::KEYWORD,
        "var" | "local var" => CompletionItemKind::VARIABLE,
        "property" | "getter" | "setter" => CompletionItemKind::FIELD,
        "function" | "method" | "construct" | "call" | "index" => CompletionItemKind::FUNCTION,
        "enum" => CompletionItemKind::ENUM,
        "module" => CompletionItemKind::MODULE,
        "class" => CompletionItemKind::CLASS,
        "interface" => CompletionItemKind::INTERFACE,
        "warning" => CompletionItemKind::FILE,
        _ => CompletionItemKind::PROPERTY,
    }
}

fn byte_at(snapshot: &DocumentSnapshot, offset: usize) -> usize {
    let rope = &snapshot.rope;
    rope.char_to_byte(rope.utf16_cu_to_char(offset.min(rope.len_utf16_cu())))
}

fn flatten(message: &MessageText) -> String {
    let chain = match message {
        MessageText::Text(text) => return text.clone(),
        MessageText::Chain(chain) => chain,
    };
    let mut result = String::new();
    let mut pending = vec![(chain, 0usize)];
    while let Some((node, indent)) = pending.pop() {
        if indent > 0 {
            result.push_str(MESSAGE_NEW_LINE);
            result.push_str(&MESSAGE_INDENT.repeat(indent));
        }
        result.push_str(&node.message_text);
        pending.extend(node.next.iter().rev().map(|child| (child, indent + 1)));
    }
    result
}

fn severity(category: u8) -> Severity {
    match category {
        CATEGORY_ERROR => Severity::Error,
        CATEGORY_WARNING => Severity::Warning,
        CATEGORY_SUGGESTION => Severity::Hint,
        _ => Severity::Information,
    }
}

fn markers(snapshot: &DocumentSnapshot, diagnostics: Vec<RawDiagnostic>) -> Vec<Marker> {
    diagnostics
        .into_iter()
        .map(|diagnostic| {
            let start = diagnostic.start.unwrap_or_default();
            let length = diagnostic.length.filter(|length| *length > 0).unwrap_or(1);
            Marker {
                bytes: byte_at(snapshot, start)..byte_at(snapshot, start.saturating_add(length)),
                message: Arc::new(Message {
                    severity: severity(diagnostic.category),
                    text: flatten(&diagnostic.message_text),
                    source: None,
                    code: Some(diagnostic.code.to_string()),
                }),
            }
        })
        .collect()
}

fn symbol_kind(kind: &str) -> SymbolKind {
    match kind {
        "module" => SymbolKind::MODULE,
        "class" => SymbolKind::CLASS,
        "enum" => SymbolKind::ENUM,
        "interface" => SymbolKind::INTERFACE,
        "method" => SymbolKind::METHOD,
        "property" | "getter" | "setter" => SymbolKind::PROPERTY,
        "function" | "local function" => SymbolKind::FUNCTION,
        _ => SymbolKind::VARIABLE,
    }
}

fn symbols(
    snapshot: &DocumentSnapshot,
    root: Option<NavigationTree>,
) -> Result<DocumentSymbols, EditorError> {
    let mut symbols = Vec::<Symbol>::new();
    let mut pending = root
        .map(|root| root.child_items)
        .unwrap_or_default()
        .into_iter()
        .rev()
        .map(|item| (item, None))
        .collect::<Vec<_>>();
    while let Some((item, parent)) = pending.pop() {
        let span = item.spans.first().ok_or(EditorError::InvalidBoundary)?;
        let bytes = byte_at(snapshot, span.start)
            ..byte_at(snapshot, span.start.saturating_add(span.length));
        let container_label = parent.map_or_else(String::new, |index: usize| {
            let ancestor = &symbols[index];
            if ancestor.container_label.is_empty() {
                ancestor.name.clone()
            } else {
                format!(
                    "{}{CONTAINER_SEPARATOR}{}",
                    ancestor.container_label, ancestor.name
                )
            }
        });
        let index = symbols.len();
        symbols.push(Symbol {
            name: item.text,
            detail: String::new(),
            kind: symbol_kind(&item.kind),
            tags: Vec::new(),
            parent,
            container_label,
            selection: bytes.clone(),
            bytes,
        });
        pending.extend(
            item.child_items
                .into_iter()
                .rev()
                .map(|child| (child, Some(index))),
        );
    }
    DocumentSymbols::from_symbols(snapshot, symbols)
}

#[cfg(test)]
#[path = "editor-typescript-tests.rs"]
pub(crate) mod tests;
