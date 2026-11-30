use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use taide_lsp::native::Failure;
use taide_lsp::native::protocol::lsp_types;
use taide_model::ids::ProjectId;
use taide_native_editor::document::{DocumentId, DocumentSnapshot, EditorError};
use taide_native_editor::formatting::{Command, selection_ranges};
use taide_native_editor::indent::IndentOptions;
use taide_native_editor::store::EditorStore;
use taide_native_editor::view::{SelectionSet, ViewId, ViewKey};
use tokio::sync::{oneshot, watch};
use uuid::Uuid;

use crate::editor_symbols::ProviderIdentity;

const BUILTIN_WORKER_NAME: &str = "native-builtin-formatting";
const MAX_BUILTIN_ACTIVE: usize = 1;

#[cfg(test)]
#[path = "editor-formatting-tests.rs"]
mod tests;

#[cfg(target_os = "macos")]
type TypeScript = crate::editor_typescript::Client;
#[cfg(not(target_os = "macos"))]
type TypeScript = std::convert::Infallible;

type NativeReceiver = oneshot::Receiver<Result<Vec<lsp_types::TextEdit>, EditorError>>;

pub(crate) fn is_native_eligible(snapshot: &DocumentSnapshot) -> bool {
    crate::editor_json_formatting::is_eligible(snapshot)
        || crate::editor_css::is_format_eligible(snapshot)
        || crate::editor_html::is_format_eligible(snapshot)
}

#[cfg(target_os = "macos")]
fn answers(typescript: Option<&TypeScript>, snapshot: &DocumentSnapshot) -> bool {
    typescript.is_some_and(|client| client.applies(snapshot))
}

#[cfg(not(target_os = "macos"))]
fn answers(_: Option<&TypeScript>, _: &DocumentSnapshot) -> bool {
    false
}

#[cfg(target_os = "macos")]
fn typescript_format(
    typescript: Option<&TypeScript>,
    snapshot: &DocumentSnapshot,
    kind: &Kind,
    options: &lsp_types::FormattingOptions,
    cancelled: impl Fn() -> bool + Send + 'static,
) -> Option<NativeReceiver> {
    typescript?.format(
        snapshot,
        kind.clone(),
        IndentOptions {
            tab_size: options.tab_size,
            insert_spaces: options.insert_spaces,
        },
        cancelled,
    )
}

#[cfg(not(target_os = "macos"))]
fn typescript_format(
    _: Option<&TypeScript>,
    _: &DocumentSnapshot,
    _: &Kind,
    _: &lsp_types::FormattingOptions,
    _: impl Fn() -> bool + Send + 'static,
) -> Option<NativeReceiver> {
    None
}

#[cfg(target_os = "macos")]
fn formats_on_type(
    typescript: Option<&TypeScript>,
    snapshot: &DocumentSnapshot,
    character: char,
) -> bool {
    answers(typescript, snapshot) && crate::editor_typescript::ON_TYPE_TRIGGERS.contains(&character)
}

#[cfg(not(target_os = "macos"))]
fn formats_on_type(_: Option<&TypeScript>, _: &DocumentSnapshot, _: char) -> bool {
    false
}

fn native_build(
    snapshot: &DocumentSnapshot,
    kind: &Kind,
    options: &lsp_types::FormattingOptions,
) -> Result<Vec<lsp_types::TextEdit>, EditorError> {
    if crate::editor_css::is_format_eligible(snapshot) {
        return crate::editor_css::format(snapshot, kind, options);
    }
    if crate::editor_html::is_format_eligible(snapshot) {
        return crate::editor_html::format(snapshot, kind, options);
    }
    crate::editor_json_formatting::build(snapshot, kind, options)
}

#[derive(Clone)]
pub(crate) enum Kind {
    Document,
    Ranges(Vec<lsp_types::Range>),
    OnType {
        position: lsp_types::Position,
        character: char,
    },
}

#[derive(Clone)]
pub struct Request {
    pub(crate) project: ProjectId,
    pub(crate) snapshot: DocumentSnapshot,
    pub(crate) kind: Kind,
    pub(crate) options: lsp_types::FormattingOptions,
    pub(crate) cancelled: watch::Receiver<bool>,
    pub(crate) command: Command,
    pub(crate) automatic: bool,
    pub(crate) native: bool,
    source: ViewId,
    source_key: ViewKey,
    owner: ViewId,
    owner_key: ViewKey,
    owner_document: taide_native_editor::document::DocumentId,
    selection: SelectionSet,
    token: Uuid,
}

impl Request {
    pub(crate) fn enabled(&self, settings: &taide_model::settings::Settings) -> bool {
        if !self.automatic {
            return true;
        }
        match self.kind {
            Kind::OnType { .. } => settings.editor_format_on_type,
            Kind::Ranges(_) => settings.editor_format_on_paste,
            Kind::Document => false,
        }
    }

    pub(crate) fn is_cancelled(&self) -> bool {
        *self.cancelled.borrow() || self.cancelled.has_changed().is_err()
    }

    pub(crate) fn describes(&self, store: &EditorStore) -> bool {
        !self.is_cancelled()
            && store.views().get(self.owner).is_some_and(|owner| {
                owner.key == self.owner_key && owner.document == self.owner_document
            })
            && store.views().get(self.source).is_some_and(|source| {
                source.key == self.source_key
                    && source.document == self.snapshot.id
                    && source.composition.is_none()
                    && (!self.automatic || source.selection.selections.len() == 1)
                    && (!matches!(self.kind, Kind::OnType { .. })
                        || source.selection.selections[0].anchor
                            == source.selection.selections[0].head)
                    && source.selection == self.selection
                    && store
                        .documents()
                        .snapshot(source.document)
                        .is_ok_and(|current| {
                            current.key == self.snapshot.key
                                && current.revision == self.snapshot.revision
                                && current.metadata.language_id
                                    == self.snapshot.metadata.language_id
                                && current.metadata.tier == self.snapshot.metadata.tier
                                && !current.metadata.read_only
                                && current
                                    .model_indentation(IndentOptions {
                                        tab_size: self.options.tab_size,
                                        insert_spaces: self.options.insert_spaces,
                                    })
                                    .formatting_options()
                                    == (IndentOptions {
                                        tab_size: self.options.tab_size,
                                        insert_spaces: self.options.insert_spaces,
                                    })
                        })
            })
    }
}

pub struct Response {
    pub(crate) provider: ProviderIdentity,
    pub(crate) edits: Vec<lsp_types::TextEdit>,
}

struct Entry {
    request: Request,
    providers: HashSet<ProviderIdentity>,
    cancel: watch::Sender<bool>,
    native: Option<NativeReceiver>,
    complete: bool,
}

#[derive(Clone)]
pub(crate) struct NativeSave {
    pub snapshot: DocumentSnapshot,
    pub token: Uuid,
    options: lsp_types::FormattingOptions,
}

struct NativeSaveEntry {
    request: NativeSave,
    cancel: watch::Sender<bool>,
    cancelled: watch::Receiver<bool>,
    receiver: Option<NativeReceiver>,
}

impl Drop for NativeSaveEntry {
    fn drop(&mut self) {
        self.cancel.send_replace(true);
    }
}

impl Drop for Entry {
    fn drop(&mut self) {
        self.cancel.send_replace(true);
    }
}

#[derive(Default)]
pub(crate) struct State {
    entries: HashMap<ViewId, Entry>,
    saves: HashMap<DocumentId, NativeSaveEntry>,
    active_builtin: Arc<AtomicUsize>,
    context: eframe::egui::Context,
    /// The built-in TypeScript/JavaScript service, followed once per frame like the other
    /// providers of that service.
    pub(crate) typescript: Option<TypeScript>,
}

struct BuiltinSlot(Arc<AtomicUsize>, eframe::egui::Context);

impl Drop for BuiltinSlot {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
        self.1.request_repaint();
    }
}

impl State {
    /// Whether a built-in formatter answers this document: the JSON, CSS/SCSS or HTML formatter,
    /// or the TypeScript/JavaScript service while it answers the document.
    pub(crate) fn is_eligible(&self, snapshot: &DocumentSnapshot) -> bool {
        is_native_eligible(snapshot) || answers(self.typescript.as_ref(), snapshot)
    }

    pub(crate) fn begin_native_save(
        &mut self,
        snapshot: DocumentSnapshot,
        options: lsp_types::FormattingOptions,
    ) -> Uuid {
        let token = Uuid::new_v4();
        let (cancel, cancelled) = watch::channel(false);
        self.saves.insert(
            snapshot.id,
            NativeSaveEntry {
                request: NativeSave {
                    snapshot,
                    options,
                    token,
                },
                cancel,
                cancelled,
                receiver: None,
            },
        );
        self.context.request_repaint();
        token
    }

    pub(crate) fn clear_native_saves(&mut self) {
        self.saves.clear();
    }

    pub(crate) fn tick_native_saves(
        &mut self,
        store: &EditorStore,
        tasks: &taide_runtime::TaskSupervisor,
    ) -> Vec<(NativeSave, Result<Vec<lsp_types::TextEdit>, EditorError>)> {
        let mut results = Vec::new();
        let mut complete = Vec::new();
        for (document, entry) in &mut self.saves {
            let requested = &entry.request.snapshot;
            let valid = store.documents().snapshot(*document).is_ok_and(|current| {
                current.key == requested.key
                    && current.revision == requested.revision
                    && current.metadata.language_id == requested.metadata.language_id
                    && (is_native_eligible(&current) || answers(self.typescript.as_ref(), &current))
                    && current
                        .model_indentation(IndentOptions {
                            tab_size: entry.request.options.tab_size,
                            insert_spaces: entry.request.options.insert_spaces,
                        })
                        .formatting_options()
                        == (IndentOptions {
                            tab_size: entry.request.options.tab_size,
                            insert_spaces: entry.request.options.insert_spaces,
                        })
            });
            if !valid {
                results.push((entry.request.clone(), Err(EditorError::StaleRevision)));
                complete.push(*document);
                continue;
            }
            if let Some(receiver) = &mut entry.receiver {
                let result = match receiver.try_recv() {
                    Ok(result) => result,
                    Err(oneshot::error::TryRecvError::Empty) => continue,
                    Err(oneshot::error::TryRecvError::Closed) => Err(EditorError::StaleRevision),
                };
                results.push((entry.request.clone(), result));
                complete.push(*document);
                continue;
            }
            if answers(self.typescript.as_ref(), &entry.request.snapshot) {
                let cancelled = entry.cancelled.clone();
                entry.receiver = typescript_format(
                    self.typescript.as_ref(),
                    &entry.request.snapshot,
                    &Kind::Document,
                    &entry.request.options,
                    move || *cancelled.borrow() || cancelled.has_changed().is_err(),
                );
                if entry.receiver.is_none() {
                    results.push((entry.request.clone(), Err(EditorError::StaleRevision)));
                    complete.push(*document);
                }
                continue;
            }
            if self.active_builtin.load(Ordering::Acquire) >= MAX_BUILTIN_ACTIVE {
                continue;
            }
            self.active_builtin.fetch_add(1, Ordering::AcqRel);
            let slot = BuiltinSlot(self.active_builtin.clone(), self.context.clone());
            let request = entry.request.clone();
            let cancelled = entry.cancelled.clone();
            let (sender, receiver) = oneshot::channel();
            if tasks
                .spawn_blocking_transient_handle(BUILTIN_WORKER_NAME, move || {
                    let _slot = slot;
                    if *cancelled.borrow() || cancelled.has_changed().is_err() {
                        return;
                    }
                    let result = native_build(&request.snapshot, &Kind::Document, &request.options);
                    if !*cancelled.borrow() && cancelled.has_changed().is_ok() {
                        drop(sender.send(result));
                    }
                })
                .is_some()
            {
                entry.receiver = Some(receiver);
            } else {
                results.push((entry.request.clone(), Err(EditorError::StaleRevision)));
                complete.push(*document);
            }
        }
        for document in complete {
            self.saves.remove(&document);
        }
        results
    }

    pub(crate) fn new(context: eframe::egui::Context) -> Self {
        Self {
            context,
            ..Default::default()
        }
    }

    pub(crate) fn tick_native(
        &mut self,
        tasks: &taide_runtime::TaskSupervisor,
    ) -> Vec<(Request, Result<Vec<lsp_types::TextEdit>, EditorError>)> {
        let mut results = Vec::new();
        for entry in self
            .entries
            .values_mut()
            .filter(|entry| entry.request.native && !entry.complete)
        {
            if let Some(receiver) = &mut entry.native {
                let result = match receiver.try_recv() {
                    Ok(result) => result,
                    Err(oneshot::error::TryRecvError::Empty) => continue,
                    Err(oneshot::error::TryRecvError::Closed) => Err(EditorError::StaleRevision),
                };
                entry.complete = true;
                results.push((entry.request.clone(), result));
                continue;
            }
            if answers(self.typescript.as_ref(), &entry.request.snapshot) {
                let watched = entry.request.clone();
                entry.native = typescript_format(
                    self.typescript.as_ref(),
                    &entry.request.snapshot,
                    &entry.request.kind,
                    &entry.request.options,
                    move || watched.is_cancelled(),
                );
                if entry.native.is_none() {
                    entry.complete = true;
                    results.push((entry.request.clone(), Err(EditorError::StaleRevision)));
                }
                continue;
            }
            if self.active_builtin.load(Ordering::Acquire) >= MAX_BUILTIN_ACTIVE {
                continue;
            }
            self.active_builtin.fetch_add(1, Ordering::AcqRel);
            let slot = BuiltinSlot(self.active_builtin.clone(), self.context.clone());
            let request = entry.request.clone();
            let (sender, receiver) = oneshot::channel();
            if tasks
                .spawn_blocking_transient_handle(BUILTIN_WORKER_NAME, move || {
                    let _slot = slot;
                    if request.is_cancelled() {
                        return;
                    }
                    let result = native_build(&request.snapshot, &request.kind, &request.options);
                    if !request.is_cancelled() {
                        drop(sender.send(result));
                    }
                })
                .is_some()
            {
                entry.native = Some(receiver);
            } else {
                entry.complete = true;
                results.push((entry.request.clone(), Err(EditorError::StaleRevision)));
            }
        }
        results
    }

    pub(crate) fn accept_native(
        &mut self,
        store: &mut EditorStore,
        request: &Request,
        providers: HashSet<ProviderIdentity>,
        result: Result<Vec<lsp_types::TextEdit>, EditorError>,
    ) -> Result<bool, EditorError> {
        let valid = self.entries.get(&request.source).is_some_and(|entry| {
            entry.request.token == request.token
                && entry.request.native
                && entry.providers.is_empty()
                && request.native
                && providers.is_empty()
                && request.describes(store)
        });
        if !valid {
            self.reject(request);
            return Ok(false);
        }
        self.entries.remove(&request.source);
        taide_native_editor::formatting::apply_edits(
            store,
            &request.snapshot,
            Some(request.source),
            result?,
        )
    }

    pub(crate) fn clear(&mut self) {
        self.entries.clear();
    }

    pub(crate) fn begin(
        &mut self,
        store: &EditorStore,
        project: ProjectId,
        source: ViewId,
        owner: ViewId,
        command: Command,
        fallback: IndentOptions,
        providers: HashSet<ProviderIdentity>,
    ) -> Result<Option<Request>, EditorError> {
        self.begin_with_input(
            store, project, source, owner, command, None, fallback, providers,
        )
    }

    pub(crate) fn begin_automatic(
        &mut self,
        store: &EditorStore,
        project: ProjectId,
        source: ViewId,
        owner: ViewId,
        input: &taide_native_ui::editor_formatting_input::Input,
        fallback: IndentOptions,
        providers: HashSet<ProviderIdentity>,
    ) -> Result<Option<Request>, EditorError> {
        self.begin_with_input(
            store,
            project,
            source,
            owner,
            Command::Selection,
            Some(input),
            fallback,
            providers,
        )
    }

    fn begin_with_input(
        &mut self,
        store: &EditorStore,
        project: ProjectId,
        source: ViewId,
        owner: ViewId,
        command: Command,
        input: Option<&taide_native_ui::editor_formatting_input::Input>,
        fallback: IndentOptions,
        providers: HashSet<ProviderIdentity>,
    ) -> Result<Option<Request>, EditorError> {
        let source = store.views().get(source).ok_or(EditorError::NotFound)?;
        let owner = store.views().get(owner).ok_or(EditorError::NotFound)?;
        let snapshot = store.documents().snapshot(source.document)?;
        if snapshot.metadata.read_only {
            return Err(EditorError::ReadOnly);
        }
        let native = providers.is_empty() && self.is_eligible(&snapshot);
        if source.composition.is_some() || providers.is_empty() && !native {
            return Ok(None);
        }
        let options = snapshot.model_indentation(fallback).formatting_options();
        let kind = match input {
            Some(input) => {
                if input.document != snapshot.id
                    || input.revision != snapshot.revision
                    || source.selection.selections.len() != 1
                {
                    return Ok(None);
                }
                match &input.kind {
                    taide_native_ui::editor_formatting_input::Kind::Type {
                        character,
                        position,
                    } => {
                        let selection = source.selection.selections[0];
                        if selection.anchor != selection.head
                            || taide_native_editor::lsp::byte_to_position(
                                &snapshot,
                                selection.head,
                            )? != *position
                        {
                            return Ok(None);
                        }
                        Kind::OnType {
                            position: *position,
                            character: *character,
                        }
                    }
                    taide_native_ui::editor_formatting_input::Kind::Paste { range } => {
                        taide_native_editor::lsp::range_to_bytes(&snapshot, *range)?;
                        Kind::Ranges(vec![*range])
                    }
                }
            }
            None => match command {
                Command::Document => Kind::Document,
                Command::Selection => Kind::Ranges(selection_ranges(&snapshot, &source.selection)?),
            },
        };
        if native
            && let Kind::OnType { character, .. } = &kind
            && !formats_on_type(self.typescript.as_ref(), &snapshot, *character)
        {
            return Ok(None);
        }
        let (cancel, cancelled) = watch::channel(false);
        let request = Request {
            project,
            snapshot,
            kind,
            options: lsp_types::FormattingOptions {
                tab_size: options.tab_size,
                insert_spaces: options.insert_spaces,
                ..Default::default()
            },
            cancelled,
            command,
            automatic: input.is_some(),
            native,
            source: source.id,
            source_key: source.key.clone(),
            owner: owner.id,
            owner_key: owner.key.clone(),
            owner_document: owner.document,
            selection: source.selection.clone(),
            token: Uuid::new_v4(),
        };
        self.entries.insert(
            source.id,
            Entry {
                request: request.clone(),
                providers,
                cancel,
                native: None,
                complete: false,
            },
        );
        if native {
            self.context.request_repaint();
        }
        Ok(Some(request))
    }

    pub(crate) fn reconcile(
        &mut self,
        store: &EditorStore,
        providers: impl Fn(&Request) -> HashSet<ProviderIdentity>,
    ) {
        self.entries.retain(|_, entry| {
            entry.request.describes(store) && entry.providers == providers(&entry.request)
        });
    }

    pub(crate) fn accept(
        &mut self,
        store: &mut EditorStore,
        request: &Request,
        providers: HashSet<ProviderIdentity>,
        response: Result<Response, Failure>,
    ) -> Result<bool, EditorError> {
        let valid = self.entries.get(&request.source).is_some_and(|entry| {
            entry.request.token == request.token
                && request.describes(store)
                && entry.providers == providers
        });
        if !valid {
            return Ok(false);
        }
        let response = match response {
            Ok(response) if providers.contains(&response.provider) => response,
            _ => {
                self.entries.remove(&request.source);
                return Ok(false);
            }
        };
        self.entries.remove(&request.source);
        taide_native_editor::formatting::apply_edits(
            store,
            &request.snapshot,
            Some(request.source),
            response.edits,
        )
    }

    pub(crate) fn reject(&mut self, request: &Request) {
        if self
            .entries
            .get(&request.source)
            .is_some_and(|entry| entry.request.token == request.token)
        {
            self.entries.remove(&request.source);
        }
    }

    #[cfg(test)]
    pub(crate) fn is_requested(&self, view: ViewId) -> bool {
        self.entries.contains_key(&view) || self.active_builtin.load(Ordering::Acquire) != 0
    }
}
