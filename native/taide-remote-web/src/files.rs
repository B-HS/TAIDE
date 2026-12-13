use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;

use egui::{Event, Ui};
use serde::Deserialize;
use serde_json::{Value, json};
use taide_model::error::AppError;
use taide_model::file::{FsChange, MirrorEntry, OpenedFile};
use taide_model::ids::{ProjectId, TabId};
use taide_model::locale::ResolvedLocale;
use taide_native_editor::document::{DiskChoice, DocumentId, DocumentKey, EditorError};
use taide_native_editor::editing::line_content_range;
use taide_native_editor::lsp::byte_to_position;
use taide_native_editor::save_cleanup::CleanupFlags;
use taide_native_editor::store::{EditorLimits, EditorStore, SaveSnapshot};
use taide_native_editor::view::{ScrollPosition, Selection, SelectionSet, ViewId, ViewKey};
use taide_native_ui::conflict_banner::{
    BannerAction, BannerAppearance, BannerOutput, BannerVariant,
};
use taide_native_ui::editor_surface::{
    EditorOutput, EditorPresentation, FoldControlPainter, NativeEditor, TokenizedProviders,
    TokenizedView,
};

use crate::dirty::DirtyState;
use crate::mirrors::MirrorState;
use crate::remote_editor::HighlightedDocument;
use crate::shell::{Call, Failure};
use crate::{InvokeError, ResponsePayload};

#[derive(Debug, Clone, PartialEq)]
pub enum FileFailure {
    Rpc(Failure),
    Editor(EditorError),
}

pub enum FileState<'a> {
    Loading,
    Ready(DocumentId),
    Failed(&'a FileFailure),
}

#[derive(Debug, Clone, PartialEq)]
pub enum FileEvent {
    Restored {
        path: String,
        document: DocumentId,
    },
    ChoiceRequested(ChoiceRequest),
    ChoiceFinished {
        request: ChoiceRequest,
        result: Result<bool, FileFailure>,
    },
    Loaded {
        path: String,
        document: DocumentId,
    },
    Edited {
        document: DocumentId,
        view: ViewId,
    },
    SaveFinished {
        path: String,
        document: DocumentId,
        result: Result<bool, FileFailure>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChoiceRequest {
    path: String,
    view: ViewId,
    document: DocumentId,
    revision: u64,
    choice: DiskChoice,
}

impl ChoiceRequest {
    pub fn call(&self) -> Call {
        FileViews::read_call(&self.path)
    }
    pub fn document(&self) -> DocumentId {
        self.document
    }
    pub fn choice(&self) -> DiskChoice {
        self.choice
    }
}

pub struct FileSurface<'a> {
    pub editor: &'a NativeEditor,
    pub presentation: &'a EditorPresentation,
    pub tokens: Option<&'a mut HighlightedDocument>,
    pub completion: Option<&'a mut dyn taide_native_ui::editor_completion::Provider>,
    pub locations: Option<&'a mut dyn taide_native_ui::editor_locations::Provider>,
    pub location_keymap:
        Option<&'a mut dyn FnMut(&Ui, &mut EditorStore, ViewId, &Event, bool) -> bool>,
    pub fold_controls: Option<&'a mut FoldControlPainter<'a>>,
    pub save_cleanup: Option<CleanupFlags>,
    pub locale: &'a ResolvedLocale,
    pub banner: &'a BannerAppearance,
}

pub struct FileSurfaceOutput {
    pub editor: Option<EditorOutput>,
    pub banner: Option<BannerOutput>,
    pub save: Option<Result<SaveRequest, EditorError>>,
}

pub struct SaveRequest {
    path: String,
    snapshot: SaveSnapshot,
}

impl SaveRequest {
    pub fn call(&self) -> Call {
        Call {
            command: "file_save",
            args: json!({"path": self.path, "content": self.snapshot.rope().to_string()}),
        }
    }
}

#[derive(Default)]
struct Entry {
    document: Option<DocumentId>,
    failure: Option<FileFailure>,
    restore_revision: Option<u64>,
    restore_finished: bool,
}

struct UntitledEntry {
    project: ProjectId,
    document: DocumentId,
}

#[derive(Deserialize)]
struct FsEvent {
    change: FsChange,
}

const MAX_RESTORED_CURSORS: usize = 10_000;
const MALFORMED_SAVE_RESPONSE: &str = "remote file_save response is malformed";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PersistedPosition {
    line_number: Option<u64>,
    column: Option<u64>,
}

impl PersistedPosition {
    fn byte(&self, document: &taide_native_editor::document::DocumentSnapshot) -> usize {
        let last_line = document.rope.len_lines().saturating_sub(1);
        let line = usize::try_from(self.line_number.unwrap_or(1).saturating_sub(1))
            .unwrap_or(last_line)
            .min(last_line);
        let range = line_content_range(document, line);
        let text = document.rope.byte_slice(range.clone());
        let requested = usize::try_from(self.column.unwrap_or(1).saturating_sub(1))
            .unwrap_or(usize::MAX)
            .min(text.len_utf16_cu());
        range.start + text.char_to_byte(text.utf16_cu_to_char(requested))
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PersistedCursor {
    selection_start: Option<PersistedPosition>,
    position: Option<PersistedPosition>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PersistedScroll {
    scroll_left: Option<f32>,
    first_position: Option<PersistedPosition>,
    first_position_delta_top: Option<f32>,
    scroll_top_without_view_zones: Option<f32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PersistedViewState {
    cursor_state: Vec<PersistedCursor>,
    view_state: PersistedScroll,
}

const CONTRIBUTIONS_STATE: &str = "contributionsState";

fn parse_persisted_view_state(saved: &str) -> Option<(PersistedViewState, ViewStateFields)> {
    let fields = serde_json::from_str::<Value>(saved)
        .ok()?
        .as_object()?
        .clone();
    let parsed = serde_json::from_value(Value::Object(fields.clone())).ok()?;
    Some((parsed, fields))
}

type ViewStateFields = serde_json::Map<String, Value>;

fn merge_view_state(mut saved: ViewStateFields, mut captured: ViewStateFields) -> ViewStateFields {
    if let Some(Value::Object(incoming)) = captured.remove(CONTRIBUTIONS_STATE) {
        let mut contributions = saved
            .get(CONTRIBUTIONS_STATE)
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        for (id, value) in incoming {
            let mut previous = contributions
                .get(&id)
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default();
            if let Value::Object(value) = value {
                previous.extend(value);
                contributions.insert(id, Value::Object(previous));
            }
        }
        captured.insert(CONTRIBUTIONS_STATE.into(), Value::Object(contributions));
    }
    saved.extend(captured);
    saved
}

pub struct FileViews {
    store: EditorStore,
    bindings: HashMap<ViewKey, String>,
    untitled: BTreeMap<TabId, UntitledEntry>,
    layout_keys: HashSet<ViewKey>,
    entries: BTreeMap<String, Entry>,
    dirty: BTreeSet<String>,
    reads: BTreeMap<u32, String>,
    saves: BTreeMap<u32, SaveRequest>,
    choices: BTreeMap<u32, ChoiceRequest>,
    waiting_choice: Option<ChoiceRequest>,
    notices: HashMap<ViewKey, BannerVariant>,
    view_state_bases: HashMap<ViewId, ViewStateFields>,
    events: Vec<FileEvent>,
}

impl FileViews {
    pub fn new(limits: EditorLimits) -> Result<Self, EditorError> {
        Ok(Self {
            store: EditorStore::new(limits)?,
            bindings: HashMap::new(),
            untitled: BTreeMap::new(),
            layout_keys: HashSet::new(),
            entries: BTreeMap::new(),
            dirty: BTreeSet::new(),
            reads: BTreeMap::new(),
            saves: BTreeMap::new(),
            choices: BTreeMap::new(),
            waiting_choice: None,
            notices: HashMap::new(),
            view_state_bases: HashMap::new(),
            events: Vec::new(),
        })
    }

    pub fn store(&self) -> &EditorStore {
        &self.store
    }

    pub fn store_mut(&mut self) -> &mut EditorStore {
        &mut self.store
    }

    pub fn bind_untitled(
        &mut self,
        project: ProjectId,
        key: ViewKey,
        tab: TabId,
        draft: Option<&str>,
    ) -> Result<ViewId, EditorError> {
        if let Some(entry) = self.untitled.get(&tab) {
            return self.store.attach_view(key, entry.document);
        }
        let document = self.store.restore_untitled(tab.clone(), draft)?;
        let view = self.store.attach_view(key, document)?;
        self.untitled
            .insert(tab, UntitledEntry { project, document });
        Ok(view)
    }

    pub fn open_untitled(
        &mut self,
        mirrors: &mut MirrorState,
        dirty: &mut DirtyState,
        project: &ProjectId,
        key: ViewKey,
    ) -> Result<Option<ViewId>, EditorError> {
        let tab = key.tab.clone();
        if self.untitled.contains_key(&tab) {
            return self
                .bind_untitled(project.clone(), key, tab, None)
                .map(Some);
        }
        if !mirrors.untitled_ready(project) {
            mirrors.request_untitled(project.clone());
            return Ok(None);
        }
        let draft = mirrors.untitled_mirrors(project).and_then(|entries| {
            entries
                .iter()
                .find(|entry| entry.tab_id == tab)
                .map(|entry| entry.content.clone())
        });
        let view = self.bind_untitled(project.clone(), key, tab.clone(), draft.as_deref())?;
        if draft.is_some() {
            dirty.observe(tab, true);
        }
        Ok(Some(view))
    }

    pub fn untitled_document(&self, tab: &TabId) -> Option<DocumentId> {
        self.untitled.get(tab).map(|entry| entry.document)
    }

    pub fn untitled_content(&self, tab: &TabId) -> Option<String> {
        let document = self.untitled.get(tab)?.document;
        self.store
            .documents()
            .snapshot(document)
            .ok()
            .map(|snapshot| snapshot.rope.to_string())
    }

    pub fn untitled_project(&self, tab: &TabId) -> Option<&ProjectId> {
        self.untitled.get(tab).map(|entry| &entry.project)
    }

    pub fn untitled_projects(&self) -> BTreeSet<ProjectId> {
        self.untitled
            .values()
            .map(|entry| entry.project.clone())
            .collect()
    }

    pub fn unbind_untitled(&mut self, key: &ViewKey) -> Result<(), EditorError> {
        self.detach_untitled(key, EditorStore::release_document)
    }

    pub fn discard_closed_untitled(&mut self, key: &ViewKey) -> Result<(), EditorError> {
        self.detach_untitled(key, discard_document)
    }

    fn detach_untitled(
        &mut self,
        key: &ViewKey,
        release: fn(&mut EditorStore, DocumentId) -> Result<(), EditorError>,
    ) -> Result<(), EditorError> {
        self.notices.remove(key);
        self.layout_keys.remove(key);
        if let Some(view) = self.store.views().find(key) {
            self.store.detach_view(view)?;
            self.view_state_bases.remove(&view);
        }
        let Some(entry) = self.untitled.get(&key.tab) else {
            return Ok(());
        };
        let document = entry.document;
        if self.store.views().for_document(document).next().is_none() {
            release(&mut self.store, document)?;
            self.untitled.remove(&key.tab);
        }
        Ok(())
    }

    pub fn view_state_json(&self, view: ViewId) -> Option<String> {
        let state = self.store.views().get(view)?;
        let document = self.store.documents().snapshot(state.document).ok()?;
        let primary = state.selection.primary;
        let mut cursors = Vec::with_capacity(state.selection.selections.len());
        for selection in std::iter::once(state.selection.selections.get(primary)?).chain(
            state
                .selection
                .selections
                .iter()
                .enumerate()
                .filter(|(index, _)| *index != primary)
                .map(|(_, selection)| selection),
        ) {
            let anchor = byte_to_position(&document, selection.anchor).ok()?;
            let head = byte_to_position(&document, selection.head).ok()?;
            cursors.push(json!({
                "inSelectionMode": selection.anchor != selection.head,
                "selectionStart": {
                    "lineNumber": u64::from(anchor.line) + 1,
                    "column": u64::from(anchor.character) + 1,
                },
                "position": {
                    "lineNumber": u64::from(head.line) + 1,
                    "column": u64::from(head.character) + 1,
                },
            }));
        }
        let Value::Object(captured) = json!({
            "cursorState": cursors,
            "viewState": {
                "scrollLeft": state.scroll.x,
                "scrollTopWithoutViewZones": state.scroll.y,
            },
            CONTRIBUTIONS_STATE: taide_native_ui::view_state_folding::capture(&document, state),
        }) else {
            return None;
        };
        let saved = self
            .view_state_bases
            .get(&view)
            .cloned()
            .unwrap_or_default();
        serde_json::to_string(&merge_view_state(saved, captured)).ok()
    }

    pub fn restore_view_state(
        &mut self,
        view: ViewId,
        saved: Option<&str>,
    ) -> Result<(), EditorError> {
        let current = self
            .store
            .views()
            .get(view)
            .ok_or(EditorError::NotFound)?
            .clone();
        let document = self.store.documents().snapshot(current.document)?;
        let Some((parsed, fields)) = saved.and_then(parse_persisted_view_state) else {
            return Ok(());
        };
        let mut selections = parsed
            .cursor_state
            .iter()
            .filter_map(|cursor| {
                let head = cursor.position.as_ref()?.byte(&document);
                let anchor = cursor
                    .selection_start
                    .as_ref()
                    .map_or(head, |start| start.byte(&document));
                Some(Selection { anchor, head })
            })
            .collect::<Vec<_>>();
        selections.truncate(MAX_RESTORED_CURSORS);
        let selection = if selections.is_empty() {
            current.selection
        } else {
            SelectionSet {
                primary: 0,
                selections,
            }
        };
        let scroll = ScrollPosition {
            x: parsed.view_state.scroll_left.unwrap_or(0.0).max(0.0),
            y: parsed
                .view_state
                .scroll_top_without_view_zones
                .unwrap_or(0.0)
                .max(0.0),
        };
        let contributions = fields.get(CONTRIBUTIONS_STATE).and_then(Value::as_object);
        let folds = match taide_native_ui::view_state_folding::restore(&document, contributions) {
            Some((folds, manual)) => {
                self.store.set_manual_folds(view, manual)?;
                folds
            }
            None => current.folds,
        };
        self.store.set_view_state(view, selection, scroll, folds)?;
        let anchor = parsed
            .view_state
            .first_position
            .as_ref()
            .map(|position| position.byte(&document));
        let delta_top = parsed
            .view_state
            .first_position_delta_top
            .filter(|delta| delta.is_finite())
            .unwrap_or(0.0);
        self.store.request_scroll_restore(view, anchor, delta_top)?;
        self.view_state_bases.insert(view, fields);
        Ok(())
    }

    pub fn bind(&mut self, key: ViewKey, path: &str) -> Result<Option<ViewId>, EditorError> {
        if path.is_empty() || path.contains('\0') {
            return Err(EditorError::InvalidIdentity);
        }
        if self.bindings.get(&key).is_some_and(|old| old != path) {
            self.unbind(&key)?;
        }
        self.bindings.insert(key.clone(), path.into());
        if !self.entries.contains_key(path) {
            self.entries.insert(path.into(), Entry::default());
            self.dirty.insert(path.into());
        }
        match self.entries.get(path).and_then(|entry| entry.document) {
            Some(document) => self.store.attach_view(key, document).map(Some),
            None => Ok(None),
        }
    }

    pub fn unbind(&mut self, key: &ViewKey) -> Result<(), EditorError> {
        self.notices.remove(key);
        self.layout_keys.remove(key);
        if let Some(view) = self.store.views().find(key) {
            self.store.detach_view(view)?;
            self.view_state_bases.remove(&view);
        }
        let Some(path) = self.bindings.remove(key) else {
            return Ok(());
        };
        if self.bindings.values().any(|bound| bound == &path) {
            return Ok(());
        }
        self.dirty.remove(&path);
        self.reads.retain(|_, reading| reading != &path);
        self.release_unused();
        Ok(())
    }

    pub fn discard_closed(&mut self, key: &ViewKey) -> Result<(), EditorError> {
        let path = self.bindings.get(key).cloned();
        self.unbind(key)?;
        let Some(path) = path else {
            return Ok(());
        };
        let Some(document) = self.entries.get(&path).and_then(|entry| entry.document) else {
            return Ok(());
        };
        if self.bindings.values().any(|bound| bound == &path)
            || self.has_pending_operation(document)
            || self.store.views().for_document(document).next().is_some()
        {
            return Ok(());
        }
        discard_document(&mut self.store, document)?;
        self.entries.remove(&path);
        Ok(())
    }

    pub fn state(&self, path: &str) -> FileState<'_> {
        let Some(entry) = self.entries.get(path) else {
            return FileState::Loading;
        };
        if let Some(failure) = &entry.failure {
            return FileState::Failed(failure);
        }
        match entry.document {
            Some(document) => FileState::Ready(document),
            None => FileState::Loading,
        }
    }

    pub fn view(&self, key: &ViewKey) -> Option<ViewId> {
        self.store.views().find(key)
    }

    pub fn view_for_path(&self, path: &str) -> Option<(ViewKey, ViewId)> {
        self.bindings
            .iter()
            .find(|(_, bound)| bound.as_str() == path)
            .and_then(|(key, _)| self.view(key).map(|view| (key.clone(), view)))
    }

    pub fn bound_tabs(&self) -> BTreeSet<TabId> {
        self.bindings
            .keys()
            .map(|key| key.tab.clone())
            .chain(self.untitled.keys().cloned())
            .collect()
    }

    fn untitled_keys(&self) -> Vec<ViewKey> {
        self.untitled
            .values()
            .flat_map(|entry| self.store.views().for_document(entry.document))
            .map(|view| view.key.clone())
            .collect()
    }

    pub fn mark_layout_tab(&mut self, key: ViewKey) {
        self.layout_keys.insert(key);
    }

    pub fn stale_keys(&self, is_live: impl Fn(&TabId) -> bool) -> Vec<ViewKey> {
        self.bindings
            .keys()
            .cloned()
            .chain(self.untitled_keys())
            .filter(|key| self.layout_keys.contains(key) && !is_live(&key.tab))
            .collect()
    }

    pub fn adopt_moved_view(&mut self, key: &ViewKey) -> Result<bool, EditorError> {
        let Some(view) = self.store.views().find(key) else {
            return Ok(false);
        };
        let document = self
            .store
            .views()
            .get(view)
            .ok_or(EditorError::NotFound)?
            .document;
        let moved_from = self
            .bindings
            .keys()
            .cloned()
            .chain(self.untitled_keys())
            .filter(|other| other != key && other.window == key.window && other.tab == key.tab)
            .collect::<Vec<_>>();
        let Some(previous) = moved_from
            .iter()
            .filter_map(|other| self.store.views().find(other))
            .filter_map(|other| self.store.views().get(other))
            .find(|other| other.document == document)
            .cloned()
        else {
            return Ok(false);
        };
        self.store
            .set_view_state(view, previous.selection, previous.scroll, previous.folds)?;
        self.store.set_manual_folds(view, previous.manual_folds)?;
        if let Some(base) = self.view_state_bases.remove(&previous.id) {
            self.view_state_bases.insert(view, base);
        }
        for other in moved_from {
            if self.bindings.contains_key(&other) {
                self.unbind(&other)?;
            } else {
                self.unbind_untitled(&other)?;
            }
        }
        Ok(true)
    }

    pub fn bound_path(&self, key: &ViewKey) -> Option<&str> {
        self.bindings.get(key).map(String::as_str)
    }

    pub fn restore_mirror(
        &mut self,
        path: &str,
        mirror: Option<&MirrorEntry>,
    ) -> Result<bool, EditorError> {
        let Some(entry) = self.entries.get_mut(path) else {
            return Ok(false);
        };
        let Some(document) = entry.document else {
            return Ok(false);
        };
        if entry.restore_finished {
            return Ok(false);
        }
        if self
            .saves
            .values()
            .any(|saving| saving.snapshot.document() == document)
            || self
                .choices
                .values()
                .chain(self.waiting_choice.iter())
                .any(|choice| choice.document == document)
        {
            return Ok(false);
        }
        if mirror.is_some_and(|mirror| mirror.path != path) {
            return Err(EditorError::InvalidIdentity);
        }
        entry.restore_finished = true;
        let (Some(revision), Some(mirror)) = (entry.restore_revision, mirror) else {
            return Ok(false);
        };
        let restored =
            self.store
                .restore_file_draft_if_unchanged(document, revision, &mirror.content)?;
        if !restored {
            return Ok(false);
        }
        let notice = match mirror.conflict {
            true => BannerVariant::MirrorRestoredConflict,
            false => BannerVariant::MirrorRestored,
        };
        for (key, _) in self
            .bindings
            .iter()
            .filter(|(_, bound)| bound.as_str() == path)
        {
            self.notices.insert(key.clone(), notice);
        }
        self.events.push(FileEvent::Restored {
            path: path.into(),
            document,
        });
        Ok(true)
    }

    pub fn retry_mirror_restore(&mut self, path: &str) {
        if let Some(entry) = self.entries.get_mut(path) {
            entry.restore_finished = false;
        }
    }

    pub fn refresh(&mut self) {
        self.dirty.extend(self.bindings.values().cloned());
    }

    pub fn retry(&mut self, path: &str) {
        if self.bindings.values().any(|bound| bound == path) {
            self.dirty.insert(path.into());
        }
    }

    pub fn next_reads(&self) -> Vec<String> {
        self.dirty
            .iter()
            .filter(|path| {
                !self.reads.values().any(|pending| pending == *path)
                    && !self
                        .choices
                        .values()
                        .chain(self.waiting_choice.iter())
                        .any(|choice| {
                            self.entries
                                .get(*path)
                                .is_some_and(|entry| entry.document == Some(choice.document))
                        })
                    && !self.saves.values().any(|saving| {
                        self.entries
                            .get(*path)
                            .is_some_and(|entry| entry.document == Some(saving.snapshot.document()))
                    })
            })
            .cloned()
            .collect()
    }

    pub fn read_call(path: &str) -> Call {
        Call {
            command: "file_open",
            args: json!({"path": path}),
        }
    }

    pub fn read_sent(&mut self, path: String, seq: u32) {
        self.dirty.remove(&path);
        if let Some(entry) = self.entries.get_mut(&path) {
            entry.failure = None;
        }
        self.reads.insert(seq, path);
    }

    pub fn read_failed(&mut self, path: String, error: InvokeError) {
        self.dirty.remove(&path);
        if let Some(entry) = self.entries.get_mut(&path) {
            entry.failure = Some(FileFailure::Rpc(Failure::Invocation(error)));
        }
    }

    pub fn prepare_save(&mut self, view: ViewId) -> Result<Option<SaveRequest>, EditorError> {
        if self.has_pending_choice() {
            return Ok(None);
        }
        let owner = self.store.views().get(view).ok_or(EditorError::NotFound)?;
        if self
            .saves
            .values()
            .any(|saving| saving.snapshot.document() == owner.document)
        {
            return Ok(None);
        }
        let path = self
            .bindings
            .get(&owner.key)
            .ok_or(EditorError::InvalidIdentity)?
            .clone();
        let document = owner.document;
        Ok(Some(SaveRequest {
            path,
            snapshot: self.store.save_snapshot(document)?,
        }))
    }

    pub fn save_sent(&mut self, request: SaveRequest, seq: u32) {
        self.saves.insert(seq, request);
    }

    pub fn prepare_save_after_format(
        &mut self,
        view: ViewId,
        flags: CleanupFlags,
        auto_save: bool,
    ) -> Result<Option<SaveRequest>, EditorError> {
        let Some(request) = self.prepare_save(view)? else {
            return Ok(None);
        };
        let document = request.snapshot.document();
        let Some(prepared) = taide_native_editor::save_preparation::prepare(
            &mut self.store,
            request.snapshot,
            Some(view),
            flags,
            auto_save,
        )?
        else {
            return Ok(None);
        };
        if prepared.changed {
            self.events.push(FileEvent::Edited { document, view });
        }
        Ok(Some(SaveRequest {
            path: request.path,
            snapshot: prepared.snapshot,
        }))
    }

    pub fn save_failed(&mut self, request: SaveRequest, error: InvokeError) {
        self.events.push(FileEvent::SaveFinished {
            document: request.snapshot.document(),
            path: request.path,
            result: Err(FileFailure::Rpc(Failure::Invocation(error))),
        });
    }

    pub fn event(&mut self, name: &str, payload: &str) {
        match name {
            "fs:changed" => {
                if let Ok(event) = serde_json::from_str::<FsEvent>(payload) {
                    for path in event.change.paths {
                        self.retry(&path);
                    }
                }
            }
            "fs:rescan-required" => self.refresh(),
            _ => {}
        }
    }

    pub fn restore_notice(
        &mut self,
        key: ViewKey,
        notice: BannerVariant,
    ) -> Result<(), EditorError> {
        if !self.bindings.contains_key(&key) {
            return Err(EditorError::InvalidIdentity);
        }
        self.notices.insert(key, notice);
        Ok(())
    }

    pub fn prepare_choice(
        &self,
        view: ViewId,
        choice: DiskChoice,
    ) -> Result<Option<ChoiceRequest>, EditorError> {
        let owner = self.store.views().get(view).ok_or(EditorError::NotFound)?;
        if self.has_pending_choice()
            || self
                .saves
                .values()
                .any(|save| save.snapshot.document() == owner.document)
        {
            return Ok(None);
        }
        let snapshot = self.store.documents().snapshot(owner.document)?;
        Ok(Some(ChoiceRequest {
            path: self
                .bindings
                .get(&owner.key)
                .ok_or(EditorError::InvalidIdentity)?
                .clone(),
            view,
            document: owner.document,
            revision: snapshot.revision,
            choice,
        }))
    }

    pub fn validate_choice(&self, request: &ChoiceRequest) -> Result<bool, EditorError> {
        let owner = self
            .store
            .views()
            .get(request.view)
            .ok_or(EditorError::NotFound)?;
        if owner.document != request.document
            || self.bindings.get(&owner.key) != Some(&request.path)
        {
            return Err(EditorError::InvalidIdentity);
        }
        if self.store.documents().snapshot(request.document)?.revision != request.revision {
            return Err(EditorError::StaleRevision);
        }
        Ok(self.choices.is_empty()
            && self
                .waiting_choice
                .as_ref()
                .is_none_or(|waiting| waiting == request)
            && !self
                .saves
                .values()
                .any(|save| save.snapshot.document() == request.document))
    }

    pub fn choice_sent(&mut self, request: ChoiceRequest, seq: u32) {
        self.waiting_choice = None;
        let paths = self
            .entries
            .iter()
            .filter(|(_, entry)| entry.document == Some(request.document))
            .map(|(path, _)| path.clone())
            .collect::<BTreeSet<_>>();
        self.reads.retain(|_, path| !paths.contains(path));
        self.dirty.retain(|path| !paths.contains(path));
        self.choices.insert(seq, request);
    }

    pub fn choice_failed(&mut self, request: ChoiceRequest, failure: FileFailure) {
        if self.waiting_choice.as_ref() == Some(&request) {
            self.waiting_choice = None;
        }
        self.events.push(FileEvent::ChoiceFinished {
            request,
            result: Err(failure),
        });
    }

    pub fn response(&mut self, seq: u32, result: &Result<ResponsePayload, Value>) -> bool {
        if let Some(request) = self.choices.remove(&seq) {
            let applied = self
                .validate_choice(&request)
                .map_err(FileFailure::Editor)
                .and_then(|available| {
                    if !available || self.dirty.contains(&request.path) {
                        return Err(FileFailure::Editor(EditorError::StaleRevision));
                    }
                    let file = serde_json::from_value::<OpenedFile>(json_payload(result)?)
                        .map_err(|_| FileFailure::Rpc(Failure::MalformedResponse))?;
                    let canonical = file.path.clone();
                    self.store
                        .choose_disk(
                            request.document,
                            request.revision,
                            Path::new(&canonical),
                            file,
                            request.choice,
                        )
                        .map_err(FileFailure::Editor)
                });
            if applied.is_ok() {
                self.clear_notices(request.document);
            }
            self.events.push(FileEvent::ChoiceFinished {
                request,
                result: applied,
            });
            self.release_unused();
            return true;
        }
        if let Some(request) = self.saves.remove(&seq) {
            let document = request.snapshot.document();
            let applied = json_payload(result)
                .and_then(|value| {
                    serde_json::from_value::<()>(value)
                        .map_err(|_| FileFailure::Rpc(Failure::MalformedResponse))
                })
                .and_then(|()| {
                    self.store
                        .mark_saved(request.snapshot, None)
                        .map(|clean| !clean)
                        .map_err(FileFailure::Editor)
                });
            if applied.is_ok() {
                self.clear_notices(document);
                for entry in self
                    .entries
                    .values_mut()
                    .filter(|entry| entry.document == Some(document))
                {
                    entry.restore_finished = true;
                }
                self.dirty.extend(
                    self.entries
                        .iter()
                        .filter(|(path, entry)| {
                            entry.document == Some(document)
                                && self.bindings.values().any(|bound| bound == *path)
                        })
                        .map(|(path, _)| path.clone()),
                );
            }
            self.events.push(FileEvent::SaveFinished {
                path: request.path,
                document,
                result: applied,
            });
            self.release_unused();
            return true;
        }
        let Some(path) = self.reads.remove(&seq) else {
            return false;
        };
        if self.dirty.contains(&path) || !self.bindings.values().any(|bound| bound == &path) {
            return true;
        }
        let applied = json_payload(result)
            .and_then(|value| {
                serde_json::from_value::<OpenedFile>(value)
                    .map_err(|_| FileFailure::Rpc(Failure::MalformedResponse))
            })
            .and_then(|file| self.apply_file(&path, file).map_err(FileFailure::Editor));
        if let Some(entry) = self.entries.get_mut(&path) {
            entry.failure = applied.err();
        }
        true
    }

    pub fn disconnected(&mut self) {
        self.reads.clear();
        self.dirty.clear();
        for (_, request) in std::mem::take(&mut self.saves) {
            self.save_failed(request, InvokeError::Closed);
        }
        for (_, request) in std::mem::take(&mut self.choices) {
            self.choice_failed(
                request,
                FileFailure::Rpc(Failure::Invocation(InvokeError::Closed)),
            );
        }
        if let Some(request) = self.waiting_choice.take() {
            self.choice_failed(
                request,
                FileFailure::Rpc(Failure::Invocation(InvokeError::Closed)),
            );
        }
        self.release_unused();
    }

    pub fn take_events(&mut self) -> Vec<FileEvent> {
        std::mem::take(&mut self.events)
    }

    pub fn has_pending_operations(&self) -> bool {
        !self.saves.is_empty() || self.has_pending_choice()
    }

    pub fn show<'a>(
        &mut self,
        ui: &mut Ui,
        surface: FileSurface<'a>,
        key: &ViewKey,
        request_focus: bool,
    ) -> Result<Option<EditorOutput>, FileFailure> {
        let path = self
            .bindings
            .get(key)
            .ok_or(FileFailure::Editor(EditorError::InvalidIdentity))?;
        match self.state(path) {
            FileState::Failed(error) => return Err(error.clone()),
            FileState::Loading => return Ok(None),
            FileState::Ready(_) => {}
        }
        let view = self
            .store
            .views()
            .find(key)
            .ok_or(FileFailure::Editor(EditorError::NotFound))?;
        let FileSurface {
            editor,
            presentation,
            tokens,
            completion,
            locations,
            location_keymap,
            fold_controls,
            ..
        } = surface;
        let output = editor
            .show_tokenized_with_save_and_completion(
                ui,
                &mut self.store,
                view,
                TokenizedView {
                    request_focus,
                    presentation,
                },
                move |store| {
                    let tokens = tokens?;
                    tokens.follow(store);
                    let tokens: &'a HighlightedDocument = tokens;
                    Some(tokens.frame())
                },
                TokenizedProviders {
                    completion,
                    locations,
                    keymap: location_keymap,
                    fold_controls,
                },
            )
            .map_err(FileFailure::Editor)?;
        if output.changed {
            let document = self
                .store
                .views()
                .get(view)
                .ok_or(FileFailure::Editor(EditorError::NotFound))?
                .document;
            self.events.push(FileEvent::Edited { document, view });
        }
        Ok(Some(output))
    }

    pub fn show_surface(
        &mut self,
        ui: &mut Ui,
        key: &ViewKey,
        surface: FileSurface<'_>,
        request_focus: bool,
    ) -> Result<FileSurfaceOutput, FileFailure> {
        ui.add_enabled_ui(!self.has_pending_choice(), |ui| {
            let path = self
                .bindings
                .get(key)
                .ok_or(FileFailure::Editor(EditorError::InvalidIdentity))?;
            match self.state(path) {
                FileState::Loading | FileState::Failed(_) => {
                    let failure = match self.state(path) {
                        FileState::Failed(error) => Some(error.clone()),
                        _ => None,
                    };
                    let rect = ui.available_rect_before_wrap();
                    ui.painter()
                        .rect_filled(rect, 0.0, surface.editor.appearance.background);
                    if let Some(error) = failure {
                        ui.allocate_ui_with_layout(
                            rect.size(),
                            egui::Layout::centered_and_justified(egui::Direction::TopDown),
                            |ui| {
                                ui.colored_label(
                                    surface.banner.error,
                                    taide_native_ui::presentation::message(
                                        surface.locale,
                                        "editor.openFailed",
                                        &[],
                                    ),
                                );
                            },
                        );
                        return Err(error);
                    }
                    ui.allocate_rect(rect, egui::Sense::hover());
                    return Ok(FileSurfaceOutput {
                        editor: None,
                        banner: None,
                        save: None,
                    });
                }
                FileState::Ready(_) => {}
            }
            let view = self
                .store
                .views()
                .find(key)
                .ok_or(FileFailure::Editor(EditorError::NotFound))?;
            let document = self
                .store
                .views()
                .get(view)
                .ok_or(FileFailure::Editor(EditorError::NotFound))?
                .document;
            let conflict = self
                .store
                .has_disk_conflict(document)
                .map_err(FileFailure::Editor)?;
            let variant = if conflict {
                Some(BannerVariant::ChangedOnDisk)
            } else {
                self.notices.get(key).copied()
            };
            let banner = variant.map(|variant| {
                taide_native_ui::conflict_banner::show(ui, surface.locale, surface.banner, variant)
            });
            if let Some(action) = banner.as_ref().and_then(|banner| banner.action) {
                match action {
                    BannerAction::Dismiss => {
                        self.notices.remove(key);
                    }
                    BannerAction::KeepMine | BannerAction::ViewDisk => {
                        let choice = if action == BannerAction::KeepMine {
                            DiskChoice::KeepMine
                        } else {
                            DiskChoice::ViewDisk
                        };
                        if let Some(request) = self
                            .prepare_choice(view, choice)
                            .map_err(FileFailure::Editor)?
                        {
                            self.events.push(FileEvent::ChoiceRequested(request));
                        }
                    }
                }
            }
            let snapshot = self
                .store
                .documents()
                .snapshot(document)
                .map_err(FileFailure::Editor)?;
            if snapshot.metadata.read_only {
                let message = if snapshot.metadata.lossy {
                    "editor.readOnlyLossyEncoding"
                } else {
                    "editor.readOnlyLargeFile"
                };
                ui.colored_label(
                    surface.banner.warning,
                    taide_native_ui::presentation::message(surface.locale, message, &[]),
                );
            }
            let save_cleanup = surface.save_cleanup;
            let editor = self.show(ui, surface, key, request_focus)?;
            let save = save_cleanup
                .filter(|_| editor.as_ref().is_some_and(|output| output.save_requested))
                .and_then(|flags| {
                    self.prepare_save_after_format(view, flags, false)
                        .transpose()
                });
            Ok(FileSurfaceOutput {
                editor,
                banner,
                save,
            })
        })
        .inner
    }

    fn clear_notices(&mut self, document: DocumentId) {
        self.notices.retain(|key, _| {
            self.store
                .views()
                .find(key)
                .and_then(|view| self.store.views().get(view))
                .is_none_or(|view| view.document != document)
        });
    }

    pub fn queue_choice(&mut self, request: ChoiceRequest) -> Result<bool, EditorError> {
        if self.has_pending_choice() || !self.validate_choice(&request)? {
            return Ok(false);
        }
        self.waiting_choice = Some(request);
        Ok(true)
    }

    pub fn waiting_choice(&self) -> Option<&ChoiceRequest> {
        self.waiting_choice.as_ref()
    }

    fn has_pending_choice(&self) -> bool {
        self.waiting_choice.is_some() || !self.choices.is_empty()
    }

    fn apply_file(&mut self, path: &str, file: OpenedFile) -> Result<(), EditorError> {
        let fresh = self
            .entries
            .get(path)
            .is_some_and(|entry| entry.document.is_none())
            && self
                .store
                .documents()
                .find(&DocumentKey::File(file.path.clone().into()))
                .is_none();
        let document = match self.entries.get(path).and_then(|entry| entry.document) {
            Some(document) => {
                let canonical = file.path.clone();
                self.store
                    .observe_file(document, Path::new(&canonical), file)?;
                document
            }
            None => self.store.open_remote_file(file, None)?,
        };
        if let Some(entry) = self.entries.get_mut(path) {
            entry.document = Some(document);
            if fresh {
                entry.restore_revision = Some(self.store.documents().snapshot(document)?.revision);
            }
        }
        for (key, _) in self
            .bindings
            .iter()
            .filter(|(_, bound)| bound.as_str() == path)
        {
            self.store.attach_view(key.clone(), document)?;
        }
        self.events.push(FileEvent::Loaded {
            path: path.into(),
            document,
        });
        Ok(())
    }

    fn has_pending_operation(&self, document: DocumentId) -> bool {
        self.saves
            .values()
            .any(|saving| saving.snapshot.document() == document)
            || self
                .choices
                .values()
                .chain(self.waiting_choice.iter())
                .any(|choice| choice.document == document)
    }

    fn release_unused(&mut self) {
        let unbound = self
            .entries
            .iter()
            .filter(|(path, entry)| {
                !self.bindings.values().any(|bound| bound == *path)
                    && entry
                        .document
                        .is_none_or(|document| !self.has_pending_operation(document))
            })
            .map(|(path, entry)| (path.clone(), entry.document))
            .collect::<Vec<_>>();
        for (path, document) in unbound {
            if let Some(document) = document
                && self.store.views().for_document(document).next().is_none()
                && self
                    .store
                    .release_document(document)
                    .is_err_and(|error| error != EditorError::NotFound)
            {
                continue;
            }
            self.entries.remove(&path);
        }
    }
}

fn discard_document(store: &mut EditorStore, document: DocumentId) -> Result<(), EditorError> {
    let revision = store.documents().snapshot(document)?.revision;
    store.discard_document(document, revision)
}

fn json_payload(result: &Result<ResponsePayload, Value>) -> Result<Value, FileFailure> {
    match result {
        Ok(ResponsePayload::Json(value)) => Ok(value.clone()),
        Ok(ResponsePayload::Binary(_)) => Err(FileFailure::Rpc(Failure::MalformedResponse)),
        Err(error) => Err(FileFailure::Rpc(Failure::Remote(error.clone()))),
    }
}

pub fn save_failure_error(failure: &FileFailure) -> AppError {
    match failure {
        FileFailure::Rpc(Failure::Remote(value)) => serde_json::from_value(value.clone())
            .unwrap_or_else(|_| AppError::Internal(MALFORMED_SAVE_RESPONSE.into())),
        FileFailure::Rpc(Failure::Invocation(error)) => {
            crate::settings_catalog::invocation_error(error.clone())
        }
        FileFailure::Rpc(Failure::MalformedResponse) => {
            AppError::Internal(MALFORMED_SAVE_RESPONSE.into())
        }
        FileFailure::Editor(error) => AppError::Internal(format!("{error:?}")),
    }
}

pub fn prune_mirrors_call(project: &ProjectId, keep_paths: Vec<String>) -> Call {
    Call {
        command: "file_prune_mirrors",
        args: json!({"projectId": project, "keepPaths": keep_paths}),
    }
}

pub fn prune_untitled_mirrors_call(project: &ProjectId, keep_tabs: Vec<TabId>) -> Call {
    Call {
        command: "file_prune_untitled_mirrors",
        args: json!({"projectId": project, "keepTabIds": keep_tabs}),
    }
}

pub fn convert_untitled_call(tab: &TabId, path: &str) -> Call {
    Call {
        command: "layout_convert_untitled",
        args: json!({"tabId": tab, "path": path}),
    }
}

pub fn clear_untitled_mirror_call(project: &ProjectId, tab: &TabId) -> Call {
    Call {
        command: "file_clear_untitled_mirror",
        args: json!({"projectId": project, "tabId": tab}),
    }
}
