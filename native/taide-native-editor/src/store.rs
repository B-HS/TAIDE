use std::collections::{HashMap, VecDeque};
use std::path::{Component, PathBuf};
use std::sync::Arc;

use ropey::Rope;
use taide_model::app::AppFileTarget;
use taide_model::file::{EditorConfigOptions, FileSizeTier, OpenedFile};
use taide_model::ids::TabId;

use crate::auto_whitespace::{AutoWhitespace, AutoWhitespaceTrims};
use crate::change_journal::{ChangeJournal, ChangesSince};
use crate::display_map::DisplayMap;
use crate::document::{
    DiskChoice, DiskSnapshot, DocumentId, DocumentKey, DocumentMetadata, DocumentSnapshot, Edit,
    EditorError, UndoGroup, apply_edits, byte_to_char, editable_text, file_text,
};
use crate::folding::{kept_folds, tracked_folds};
use crate::indent::{IndentConfiguration, IndentOptions};
use crate::view::{
    Composition, EditRun, GoalColumns, ScrollPosition, ScrollRestore, SelectionSet, ViewId,
    ViewKey, ViewState, WrapAffinities,
};

#[derive(Debug, Clone, Copy)]
pub struct EditorLimits {
    pub max_documents: usize,
    pub max_views: usize,
    pub max_undo_groups: usize,
    pub max_document_bytes: usize,
}

pub struct Transaction {
    pub revision: u64,
    pub edits: Vec<Edit>,
    pub group: UndoGroup,
    pub origin: Option<ViewId>,
    pub selection_after: Option<SelectionSet>,
}

#[derive(Clone)]
pub struct SaveSnapshot {
    document: DocumentId,
    key: DocumentKey,
    revision: u64,
    rope: Rope,
    has_byte_order_mark: bool,
}

impl SaveSnapshot {
    pub fn document(&self) -> DocumentId {
        self.document
    }
    pub fn key(&self) -> &DocumentKey {
        &self.key
    }
    pub fn revision(&self) -> u64 {
        self.revision
    }
    pub fn rope(&self) -> &Rope {
        &self.rope
    }
    /// What the save writes: the text after the byte order mark its file starts with.
    pub fn file_text(&self) -> String {
        file_text(&self.rope, self.has_byte_order_mark)
    }
}

struct HistoryEntry {
    before: Rope,
    after: Rope,
    before_selections: HashMap<ViewId, SelectionSet>,
    after_selections: HashMap<ViewId, SelectionSet>,
    group: UndoGroup,
    origin: Option<ViewId>,
}

struct DocumentIndentation {
    configuration: IndentConfiguration,
    editor_config: EditorConfigOptions,
    language_id: String,
    options: IndentOptions,
    explicit_indent_size: Option<u32>,
}

impl DocumentIndentation {
    fn describes(&self, metadata: &DocumentMetadata) -> bool {
        self.language_id == metadata.language_id
            && self.editor_config.indent_style == metadata.editor_config.indent_style
            && self.editor_config.indent_size == metadata.editor_config.indent_size
            && self.editor_config.tab_width == metadata.editor_config.tab_width
    }
}

struct Document {
    id: DocumentId,
    key: DocumentKey,
    rope: Rope,
    baseline: Rope,
    revision: u64,
    saved_revision: u64,
    metadata: DocumentMetadata,
    indentation: Option<DocumentIndentation>,
    undo: VecDeque<HistoryEntry>,
    redo: Vec<HistoryEntry>,
    can_merge: bool,
    requires_save: bool,
    syntax_tokens: Option<crate::syntax::SyntaxSnapshot>,
    bracket_model: Option<Arc<crate::bracket_model::BracketModel>>,
    observed_disk: Option<DiskSnapshot>,
    journal: ChangeJournal,
    auto_whitespace: Option<AutoWhitespace>,
}

fn tracked_view_folds(
    journal: &ChangeJournal,
    (revision_before, revision_after): (u64, u64),
    (before, after): (&Rope, &Rope),
    folds: &[std::ops::Range<usize>],
) -> Vec<std::ops::Range<usize>> {
    if folds.is_empty() {
        return Vec::new();
    }
    let ChangesSince::Tracked(mut changes) = journal.since(revision_before, revision_after) else {
        return Vec::new();
    };
    changes.next_back().map_or_else(Vec::new, |change| {
        tracked_folds(before, after, change, folds)
    })
}

fn validate_fold_range(rope: &Rope, fold: &std::ops::Range<usize>) -> Result<(), EditorError> {
    if fold.start > fold.end {
        return Err(EditorError::InvalidBoundary);
    }
    byte_to_char(rope, fold.start)?;
    byte_to_char(rope, fold.end)?;
    if fold.is_empty() {
        let line = rope.byte_to_line(fold.start);
        if line == 0
            || rope.line_to_byte(line) != fold.start
            || crate::editing::rope_line_content_range(rope, line).end != fold.start
        {
            return Err(EditorError::InvalidBoundary);
        }
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DocumentVersion<'a> {
    pub id: DocumentId,
    pub revision: u64,
    pub language_id: &'a str,
}

impl Document {
    fn snapshot(&self) -> DocumentSnapshot {
        DocumentSnapshot {
            id: self.id,
            key: self.key.clone(),
            revision: self.revision,
            rope: self.rope.clone(),
            metadata: self.metadata.clone(),
            indent_options: self
                .indentation
                .as_ref()
                .filter(|indentation| indentation.describes(&self.metadata))
                .map(|indentation| indentation.options),
            indent_size: self
                .indentation
                .as_ref()
                .filter(|indentation| indentation.describes(&self.metadata))
                .map(|indentation| {
                    indentation
                        .explicit_indent_size
                        .unwrap_or(indentation.options.tab_size)
                }),
            dirty: self.requires_save || self.rope != self.baseline,
        }
    }
}

#[derive(Default)]
pub struct DocumentStore {
    documents: HashMap<DocumentId, Document>,
    by_key: HashMap<DocumentKey, DocumentId>,
    next_id: u64,
    pending_disposals: Option<Vec<DocumentKey>>,
}

impl DocumentStore {
    fn record_disposal(&mut self, key: DocumentKey) {
        if let Some(pending) = &mut self.pending_disposals {
            pending.push(key);
        }
    }

    fn remove(&mut self, id: DocumentId) -> Option<Document> {
        let document = self.documents.remove(&id)?;
        self.record_disposal(document.key.clone());
        Some(document)
    }

    pub fn snapshot(&self, id: DocumentId) -> Result<DocumentSnapshot, EditorError> {
        Ok(self
            .documents
            .get(&id)
            .ok_or(EditorError::NotFound)?
            .snapshot())
    }

    pub fn find(&self, key: &DocumentKey) -> Option<DocumentId> {
        self.by_key.get(key).copied()
    }
    pub fn snapshots(&self) -> impl Iterator<Item = DocumentSnapshot> + '_ {
        self.documents.values().map(Document::snapshot)
    }
    pub fn versions(&self) -> impl Iterator<Item = DocumentVersion<'_>> + '_ {
        self.documents.values().map(|document| DocumentVersion {
            id: document.id,
            revision: document.revision,
            language_id: &document.metadata.language_id,
        })
    }
    pub fn len(&self) -> usize {
        self.documents.len()
    }
    pub fn is_empty(&self) -> bool {
        self.documents.is_empty()
    }
}

#[derive(Default)]
pub struct ViewStore {
    views: HashMap<ViewId, ViewState>,
    by_key: HashMap<ViewKey, ViewId>,
    next_id: u64,
}

impl ViewStore {
    pub fn get(&self, view: ViewId) -> Option<&ViewState> {
        self.views.get(&view)
    }
    pub fn find(&self, key: &ViewKey) -> Option<ViewId> {
        self.by_key.get(key).copied()
    }
    pub fn iter(&self) -> impl Iterator<Item = &ViewState> {
        self.views.values()
    }
    pub fn for_document(&self, document: DocumentId) -> impl Iterator<Item = &ViewState> {
        self.iter().filter(move |view| view.document == document)
    }
    pub fn len(&self) -> usize {
        self.views.len()
    }
    pub fn is_empty(&self) -> bool {
        self.views.is_empty()
    }

    fn keep_positions(&mut self, document: DocumentId, before: &Rope, after: &Rope) {
        for view in self
            .views
            .values_mut()
            .filter(|view| view.document == document)
        {
            view.selection = view.selection.kept_positions(before, after);
            view.composition = None;
            view.folds = kept_folds(before, after, &view.folds);
            view.manual_folds = kept_folds(before, after, &view.manual_folds);
        }
    }
}

pub struct EditorStore {
    documents: DocumentStore,
    views: ViewStore,
    limits: EditorLimits,
}

impl EditorStore {
    pub fn new(limits: EditorLimits) -> Result<Self, EditorError> {
        if limits.max_documents == 0
            || limits.max_views == 0
            || limits.max_undo_groups == 0
            || limits.max_document_bytes == 0
        {
            return Err(EditorError::Capacity);
        }
        Ok(Self {
            documents: DocumentStore::default(),
            views: ViewStore::default(),
            limits,
        })
    }

    pub(crate) fn document_byte_limit(&self) -> usize {
        self.limits.max_document_bytes
    }

    pub fn documents(&self) -> &DocumentStore {
        &self.documents
    }
    pub fn views(&self) -> &ViewStore {
        &self.views
    }

    pub fn configure_indentation(
        &mut self,
        document: DocumentId,
        configuration: IndentConfiguration,
    ) -> Result<IndentOptions, EditorError> {
        let owner = self
            .documents
            .documents
            .get_mut(&document)
            .ok_or(EditorError::NotFound)?;
        if let Some(indentation) = &owner.indentation
            && indentation.configuration == configuration
            && indentation.describes(&owner.metadata)
        {
            return Ok(indentation.options);
        }
        let defaults = if configuration.detect_indentation {
            crate::indent::guess(&owner.rope, configuration.defaults)
        } else {
            configuration.defaults
        };
        let current = owner
            .indentation
            .as_ref()
            .filter(|indentation| {
                indentation.configuration == configuration
                    && indentation.language_id == owner.metadata.language_id
            })
            .map_or(defaults, |indentation| indentation.options);
        let mut options = crate::indent::resolve(&owner.metadata.editor_config, current);
        options.tab_size = options.tab_size.max(1);
        let explicit_indent_size = owner.indentation.as_ref().and_then(|indentation| {
            if indentation.language_id != owner.metadata.language_id {
                return None;
            }
            if indentation.configuration == configuration {
                return indentation.explicit_indent_size;
            }
            configuration
                .detect_indentation
                .then_some(defaults.tab_size)
        });
        owner.indentation = Some(DocumentIndentation {
            configuration,
            editor_config: owner.metadata.editor_config,
            language_id: owner.metadata.language_id.clone(),
            options,
            explicit_indent_size,
        });
        Ok(options)
    }

    pub fn override_indentation(
        &mut self,
        document: DocumentId,
        configuration: IndentConfiguration,
        mut options: IndentOptions,
    ) -> Result<bool, EditorError> {
        self.configure_indentation(document, configuration)?;
        options.tab_size = options.tab_size.max(1);
        let indentation = self
            .documents
            .documents
            .get_mut(&document)
            .and_then(|owner| owner.indentation.as_mut())
            .ok_or(EditorError::NotFound)?;
        let changed = indentation.options != options;
        indentation.options = options;
        Ok(changed)
    }

    pub fn set_indentation(
        &mut self,
        document: DocumentId,
        configuration: IndentConfiguration,
        change: crate::indent::IndentationChange,
    ) -> Result<bool, EditorError> {
        self.configure_indentation(document, configuration)?;
        let indentation = self
            .documents
            .documents
            .get_mut(&document)
            .and_then(|owner| owner.indentation.as_mut())
            .ok_or(EditorError::NotFound)?;
        let before = (indentation.options, indentation.explicit_indent_size);
        match change {
            crate::indent::IndentationChange::DisplaySize(size) => {
                indentation.options.tab_size = size.max(1)
            }
            crate::indent::IndentationChange::UseSpaces(size)
            | crate::indent::IndentationChange::UseTabs(size) => {
                indentation.options.tab_size = size.max(1);
                indentation.explicit_indent_size = Some(size.max(1));
                indentation.options.insert_spaces =
                    matches!(change, crate::indent::IndentationChange::UseSpaces(_));
            }
        }
        Ok(before != (indentation.options, indentation.explicit_indent_size))
    }

    pub fn track_document_disposals(&mut self) {
        self.documents
            .pending_disposals
            .get_or_insert_with(Vec::new);
    }

    pub fn pending_document_disposals(&self) -> &[DocumentKey] {
        self.documents.pending_disposals.as_deref().unwrap_or(&[])
    }

    pub fn acknowledge_document_disposals(&mut self) {
        if let Some(pending) = &mut self.documents.pending_disposals {
            pending.clear();
        }
    }

    pub fn break_undo_group(&mut self, document: DocumentId) -> Result<(), EditorError> {
        self.documents
            .documents
            .get_mut(&document)
            .ok_or(EditorError::NotFound)?
            .can_merge = false;
        Ok(())
    }

    pub fn syntax(
        &self,
        document: DocumentId,
    ) -> Result<Option<&crate::syntax::SyntaxSnapshot>, EditorError> {
        let owner = self
            .documents
            .documents
            .get(&document)
            .ok_or(EditorError::NotFound)?;
        Ok(owner.syntax_tokens.as_ref().filter(|syntax| {
            syntax.revision == owner.revision && syntax.language_id == owner.metadata.language_id
        }))
    }

    pub fn changes_since(
        &self,
        document: DocumentId,
        revision: u64,
    ) -> Result<ChangesSince<'_>, EditorError> {
        let owner = self
            .documents
            .documents
            .get(&document)
            .ok_or(EditorError::NotFound)?;
        Ok(owner.journal.since(revision, owner.revision))
    }

    pub fn bracket_model(
        &mut self,
        document: DocumentId,
        rules: Option<&dyn crate::language_configuration::LanguageRules>,
        tab_size: u32,
        tokens: Option<crate::bracket_model::BracketTokenData<'_>>,
    ) -> Result<Arc<crate::bracket_model::BracketModel>, EditorError> {
        let owner = self
            .documents
            .documents
            .get_mut(&document)
            .ok_or(EditorError::NotFound)?;
        let snapshot = owner.snapshot();
        let model = owner
            .bracket_model
            .get_or_insert_with(|| Arc::new(crate::bracket_model::BracketModel::default()));
        if model.is_current(&snapshot, rules, tab_size, tokens) {
            return Ok(model.clone());
        }
        let model = Arc::make_mut(model);
        let changes = owner.journal.since(model.revision(), snapshot.revision);
        model.refresh(&snapshot, rules, tab_size, tokens, changes);
        Ok(owner.bracket_model.as_ref().unwrap().clone())
    }

    pub fn install_syntax(
        &mut self,
        document: DocumentId,
        syntax: crate::syntax::SyntaxSnapshot,
    ) -> Result<(), EditorError> {
        let snapshot = self.documents.snapshot(document)?;
        if syntax.revision != snapshot.revision {
            return Err(EditorError::StaleRevision);
        }
        if syntax.language_id != snapshot.metadata.language_id {
            return Err(EditorError::InvalidIdentity);
        }
        let limit = self
            .limits
            .max_document_bytes
            .checked_add(snapshot.rope.len_lines())
            .ok_or(EditorError::Capacity)?;
        let mut count = 0usize;
        let mut previous_line = None;
        for line in &syntax.lines {
            if line.line >= snapshot.rope.len_lines()
                || previous_line.is_some_and(|previous| previous >= line.line)
            {
                return Err(EditorError::InvalidBoundary);
            }
            previous_line = Some(line.line);
            let range = crate::editing::line_content_range(&snapshot, line.line);
            let mut previous_byte = None;
            for token in &line.tokens {
                count = count.checked_add(1).ok_or(EditorError::Capacity)?;
                if count > limit {
                    return Err(EditorError::Capacity);
                }
                if token.start_byte > range.len()
                    || previous_byte.is_some_and(|previous| previous >= token.start_byte)
                    || previous_byte.is_none() && token.start_byte != 0
                {
                    return Err(EditorError::InvalidBoundary);
                }
                byte_to_char(&snapshot.rope, range.start + token.start_byte)?;
                previous_byte = Some(token.start_byte);
            }
        }
        self.documents
            .documents
            .get_mut(&document)
            .ok_or(EditorError::NotFound)?
            .syntax_tokens = Some(syntax);
        Ok(())
    }

    pub fn open_file(
        &mut self,
        canonical_path: PathBuf,
        file: OpenedFile,
    ) -> Result<DocumentId, EditorError> {
        self.open_file_with_draft(canonical_path, file, None)
    }

    pub fn open_file_with_draft(
        &mut self,
        canonical_path: PathBuf,
        file: OpenedFile,
        draft: Option<&str>,
    ) -> Result<DocumentId, EditorError> {
        if !canonical_path.is_absolute()
            || canonical_path
                .components()
                .any(|part| matches!(part, Component::ParentDir))
        {
            return Err(EditorError::InvalidIdentity);
        }
        self.admit_file_document(DocumentKey::File(canonical_path), file, draft)
    }

    pub fn open_remote_file(
        &mut self,
        file: OpenedFile,
        draft: Option<&str>,
    ) -> Result<DocumentId, EditorError> {
        if file.path.is_empty() || file.path.contains('\0') {
            return Err(EditorError::InvalidIdentity);
        }
        let key = DocumentKey::File(PathBuf::from(&file.path));
        self.admit_file_document(key, file, draft)
    }

    pub fn restore_file_draft_if_unchanged(
        &mut self,
        document: DocumentId,
        expected_revision: u64,
        draft: &str,
    ) -> Result<bool, EditorError> {
        let owner = self
            .documents
            .documents
            .get(&document)
            .ok_or(EditorError::NotFound)?;
        if !matches!(owner.key, DocumentKey::File(_)) {
            return Err(EditorError::InvalidIdentity);
        }
        if owner.revision != expected_revision
            || owner.requires_save
            || owner.rope != owner.baseline
        {
            return Ok(false);
        }
        if draft.len() > self.limits.max_document_bytes {
            return Err(EditorError::Capacity);
        }
        let revision = owner
            .revision
            .checked_add(1)
            .ok_or(EditorError::RevisionOverflow)?;
        let before = owner.rope.clone();
        let rope = Rope::from_str(editable_text(draft));
        self.views.keep_positions(document, &before, &rope);
        let owner = self
            .documents
            .documents
            .get_mut(&document)
            .ok_or(EditorError::NotFound)?;
        owner.rope = rope;
        owner.revision = revision;
        owner.requires_save = true;
        owner.syntax_tokens = None;
        owner.can_merge = false;
        owner.undo.clear();
        owner.redo.clear();
        Ok(true)
    }

    fn admit_file_document(
        &mut self,
        key: DocumentKey,
        file: OpenedFile,
        draft: Option<&str>,
    ) -> Result<DocumentId, EditorError> {
        let metadata = DocumentMetadata::from_opened(&file);
        let existed = self.documents.by_key.contains_key(&key);
        if !existed && draft.is_some_and(|draft| draft.len() > self.limits.max_document_bytes) {
            return Err(EditorError::Capacity);
        }
        let document = self.admit(key, &file.content, metadata)?;
        if !existed && let Some(draft) = draft {
            let owner = self
                .documents
                .documents
                .get_mut(&document)
                .ok_or(EditorError::NotFound)?;
            owner.rope = Rope::from_str(editable_text(draft));
            owner.requires_save = true;
        }
        Ok(document)
    }

    pub fn open_untitled(
        &mut self,
        tab: TabId,
        content: &str,
        language_id: String,
    ) -> Result<DocumentId, EditorError> {
        let metadata = DocumentMetadata {
            language_id,
            tier: FileSizeTier::Normal,
            read_only: false,
            lossy: false,
            editor_config: EditorConfigOptions::default(),
            disk_modified_ms: None,
            line_ending: crate::document::LineEnding::Lf,
            has_byte_order_mark: false,
        };
        self.admit(DocumentKey::Untitled(tab), content, metadata)
    }

    /// Opens a surface-owned document whose first text is its clean baseline.
    pub fn open_virtual(
        &mut self,
        key: crate::document::VirtualKey,
        content: &str,
        language_id: String,
        read_only: bool,
    ) -> Result<DocumentId, EditorError> {
        self.admit(
            DocumentKey::Virtual(key),
            content,
            DocumentMetadata {
                language_id,
                tier: FileSizeTier::Normal,
                read_only,
                lossy: false,
                editor_config: EditorConfigOptions::default(),
                disk_modified_ms: None,
                line_ending: crate::document::LineEnding::from_content(content),
                has_byte_order_mark: false,
            },
        )
    }

    /// Replaces a virtual document's text and language as its new clean baseline, clearing undo;
    /// returns `false` when nothing changed.
    pub fn replace_virtual(
        &mut self,
        document: DocumentId,
        content: &str,
        language_id: &str,
    ) -> Result<bool, EditorError> {
        let owner = self
            .documents
            .documents
            .get(&document)
            .ok_or(EditorError::NotFound)?;
        if !matches!(owner.key, DocumentKey::Virtual(_)) {
            return Err(EditorError::InvalidIdentity);
        }
        if owner.rope == content && owner.metadata.language_id == language_id {
            return Ok(false);
        }
        if content.len() > self.limits.max_document_bytes {
            return Err(EditorError::Capacity);
        }
        let revision = owner
            .revision
            .checked_add(1)
            .ok_or(EditorError::RevisionOverflow)?;
        let rope = Rope::from_str(content);
        for view in self
            .views
            .views
            .values_mut()
            .filter(|view| view.document == document)
        {
            view.selection = view.selection.clamped(&rope);
            view.composition = None;
            view.folds.clear();
            view.manual_folds.clear();
        }
        let owner = self
            .documents
            .documents
            .get_mut(&document)
            .ok_or(EditorError::NotFound)?;
        owner.rope = rope.clone();
        owner.baseline = rope;
        owner.metadata.language_id = language_id.to_owned();
        owner.metadata.line_ending = crate::document::LineEnding::from_content(content);
        owner.revision = revision;
        owner.syntax_tokens = None;
        owner.bracket_model = None;
        owner.saved_revision = revision;
        owner.undo.clear();
        owner.redo.clear();
        owner.can_merge = false;
        owner.requires_save = false;
        Ok(true)
    }

    pub fn open_app_file(
        &mut self,
        target: AppFileTarget,
        content: &str,
    ) -> Result<DocumentId, EditorError> {
        self.admit(
            DocumentKey::AppFile(target),
            content,
            DocumentMetadata {
                language_id: "json".into(),
                tier: FileSizeTier::Normal,
                read_only: false,
                lossy: false,
                editor_config: EditorConfigOptions::default(),
                disk_modified_ms: None,
                line_ending: crate::document::LineEnding::from_content(content),
                has_byte_order_mark: false,
            },
        )
    }

    pub fn refresh_app_file(
        &mut self,
        document: DocumentId,
        target: AppFileTarget,
        content: &str,
    ) -> Result<bool, EditorError> {
        let current = self.documents.snapshot(document)?;
        if current.key != DocumentKey::AppFile(target) {
            return Err(EditorError::InvalidIdentity);
        }
        if current.dirty {
            return Ok(false);
        }
        let snapshot = self.save_snapshot(document)?;
        self.mark_app_file_saved(snapshot, target, content)
    }

    pub fn mark_app_file_saved(
        &mut self,
        snapshot: SaveSnapshot,
        target: AppFileTarget,
        canonical_content: &str,
    ) -> Result<bool, EditorError> {
        let owner = self
            .documents
            .documents
            .get(&snapshot.document)
            .ok_or(EditorError::NotFound)?;
        if snapshot.key != DocumentKey::AppFile(target) || owner.key != snapshot.key {
            return Err(EditorError::InvalidIdentity);
        }
        if snapshot.revision < owner.saved_revision || snapshot.revision > owner.revision {
            return Err(EditorError::StaleSave);
        }
        if canonical_content.len() > self.limits.max_document_bytes {
            return Err(EditorError::Capacity);
        }
        let is_unchanged = owner.rope == snapshot.rope;
        let canonical = Rope::from_str(editable_text(canonical_content));
        let replace = is_unchanged && owner.rope != canonical;
        let revision = if replace {
            owner
                .revision
                .checked_add(1)
                .ok_or(EditorError::RevisionOverflow)?
        } else {
            owner.revision
        };
        if replace {
            self.views
                .keep_positions(snapshot.document, &snapshot.rope, &canonical);
        }
        let owner = self
            .documents
            .documents
            .get_mut(&snapshot.document)
            .ok_or(EditorError::NotFound)?;
        owner.baseline = canonical.clone();
        owner.saved_revision = snapshot.revision;
        owner.requires_save = !is_unchanged;
        owner.can_merge = false;
        if replace {
            owner.rope = canonical;
            owner.revision = revision;
            owner.saved_revision = revision;
            owner.metadata.line_ending =
                crate::document::LineEnding::from_content(canonical_content);
            owner.syntax_tokens = None;
            owner.undo.clear();
            owner.redo.clear();
        }
        Ok(is_unchanged)
    }

    pub fn restore_untitled(
        &mut self,
        tab: TabId,
        draft: Option<&str>,
    ) -> Result<DocumentId, EditorError> {
        let existed = self
            .documents
            .find(&DocumentKey::Untitled(tab.clone()))
            .is_some();
        if !existed && draft.is_some_and(|draft| draft.len() > self.limits.max_document_bytes) {
            return Err(EditorError::Capacity);
        }
        let document = self.open_untitled(tab, "", "plaintext".into())?;
        if !existed && let Some(draft) = draft {
            let owner = self
                .documents
                .documents
                .get_mut(&document)
                .ok_or(EditorError::NotFound)?;
            owner.rope = Rope::from_str(editable_text(draft));
            owner.requires_save = true;
        }
        Ok(document)
    }

    pub fn convert_untitled_save(
        &mut self,
        snapshot: SaveSnapshot,
        canonical_path: PathBuf,
        file: OpenedFile,
        file_tab: TabId,
    ) -> Result<Option<DocumentId>, EditorError> {
        let DocumentKey::Untitled(source_tab) = &snapshot.key else {
            return Err(EditorError::InvalidIdentity);
        };
        if !canonical_path.is_absolute()
            || canonical_path
                .components()
                .any(|part| matches!(part, Component::ParentDir))
        {
            return Err(EditorError::InvalidIdentity);
        }
        let source = self
            .documents
            .documents
            .get(&snapshot.document)
            .ok_or(EditorError::NotFound)?;
        if source.key != snapshot.key {
            return Err(EditorError::InvalidIdentity);
        }
        if snapshot.revision < source.saved_revision || snapshot.revision > source.revision {
            return Err(EditorError::StaleSave);
        }
        if snapshot.file_text() != file.content {
            return Err(EditorError::StaleSave);
        }
        if file.tier == FileSizeTier::Refused {
            return Err(EditorError::Refused);
        }
        if file.content.len() > self.limits.max_document_bytes {
            return Err(EditorError::Capacity);
        }
        let key = DocumentKey::File(canonical_path);
        let previous = self.documents.find(&key);
        if let Some(previous) = previous {
            let target = self
                .documents
                .documents
                .get(&previous)
                .ok_or(EditorError::NotFound)?;
            if target.requires_save || target.rope != target.baseline {
                return Err(EditorError::UnsavedChanges);
            }
        }
        let mut views = self.views.views.clone();
        let mut by_key = self.views.by_key.clone();
        let mut removed = Vec::new();
        for view in views
            .values_mut()
            .filter(|view| view.document == snapshot.document || Some(view.document) == previous)
        {
            if &view.key.tab == source_tab && view.document == snapshot.document {
                by_key.remove(&view.key);
                view.key.tab = file_tab.clone();
                if by_key.get(&view.key).is_some_and(|other| *other != view.id) {
                    removed.push(view.id);
                    continue;
                }
                by_key.insert(view.key.clone(), view.id);
            }
            view.document = snapshot.document;
            view.selection = view.selection.clamped(&source.rope);
            view.composition = None;
            view.folds.clear();
            view.manual_folds.clear();
        }
        for view in removed {
            views.remove(&view);
        }
        if let Some(previous) = previous {
            self.documents.remove(previous);
        }
        self.documents.record_disposal(snapshot.key.clone());
        self.documents.by_key.remove(&snapshot.key);
        self.documents.by_key.insert(key.clone(), snapshot.document);
        let source = self
            .documents
            .documents
            .get_mut(&snapshot.document)
            .ok_or(EditorError::NotFound)?;
        source.key = key;
        source.baseline = snapshot.rope;
        source.saved_revision = snapshot.revision;
        source.metadata = DocumentMetadata::from_opened(&file);
        source.observed_disk = Some(DiskSnapshot {
            rope: source.baseline.clone(),
            metadata: source.metadata.clone(),
        });
        source.can_merge = false;
        source.requires_save = false;
        self.views.views = views;
        self.views.by_key = by_key;
        Ok(previous)
    }

    pub fn retarget_file(
        &mut self,
        requested: &DocumentSnapshot,
        canonical_path: PathBuf,
        mut metadata: DocumentMetadata,
    ) -> Result<Option<DocumentId>, EditorError> {
        if !matches!(&requested.key, DocumentKey::File(_))
            || !canonical_path.is_absolute()
            || canonical_path
                .components()
                .any(|part| matches!(part, Component::ParentDir))
        {
            return Err(EditorError::InvalidIdentity);
        }
        let source = self
            .documents
            .documents
            .get(&requested.id)
            .ok_or(EditorError::NotFound)?;
        if source.key != requested.key {
            return Err(EditorError::InvalidIdentity);
        }
        if source.revision != requested.revision {
            return Err(EditorError::StaleRevision);
        }
        let revision = source
            .revision
            .checked_add(1)
            .ok_or(EditorError::RevisionOverflow)?;
        let key = DocumentKey::File(canonical_path);
        let displaced = self.documents.find(&key).filter(|id| *id != requested.id);
        metadata.line_ending = source.metadata.line_ending;
        let rope = source.rope.clone();
        if let Some(displaced) = displaced {
            self.documents.remove(displaced);
        }
        if key != requested.key {
            self.documents.record_disposal(requested.key.clone());
        }
        self.documents.by_key.remove(&requested.key);
        self.documents.by_key.insert(key.clone(), requested.id);
        let source = self
            .documents
            .documents
            .get_mut(&requested.id)
            .ok_or(EditorError::NotFound)?;
        source.key = key;
        source.revision = revision;
        source.saved_revision = revision;
        source.metadata = metadata;
        if let Some(disk) = &mut source.observed_disk {
            disk.metadata = source.metadata.clone();
        }
        source.syntax_tokens = None;
        source.undo.clear();
        source.redo.clear();
        source.can_merge = false;
        for view in self
            .views
            .views
            .values_mut()
            .filter(|view| view.document == requested.id || Some(view.document) == displaced)
        {
            if Some(view.document) == displaced {
                view.folds.clear();
                view.manual_folds.clear();
            }
            view.document = requested.id;
            view.selection = view.selection.clamped(&rope);
            view.composition = None;
        }
        Ok(displaced)
    }

    pub fn refresh_clean_file(
        &mut self,
        document: DocumentId,
        canonical_path: &std::path::Path,
        file: OpenedFile,
    ) -> Result<(), EditorError> {
        let owner = self
            .documents
            .documents
            .get(&document)
            .ok_or(EditorError::NotFound)?;
        if owner.key != DocumentKey::File(canonical_path.to_owned()) {
            return Err(EditorError::InvalidIdentity);
        }
        if owner.requires_save || owner.rope != owner.baseline {
            return Err(EditorError::UnsavedChanges);
        }
        if file.tier == FileSizeTier::Refused {
            return Err(EditorError::Refused);
        }
        if file.content.len() > self.limits.max_document_bytes {
            return Err(EditorError::Capacity);
        }
        let revision = owner
            .revision
            .checked_add(1)
            .ok_or(EditorError::RevisionOverflow)?;
        let metadata = DocumentMetadata::from_opened(&file);
        let before = owner.rope.clone();
        let rope = Rope::from_str(editable_text(&file.content));
        self.views.keep_positions(document, &before, &rope);
        let owner = self
            .documents
            .documents
            .get_mut(&document)
            .ok_or(EditorError::NotFound)?;
        owner.rope = rope.clone();
        owner.baseline = rope;
        owner.metadata = metadata;
        owner.observed_disk = Some(DiskSnapshot {
            rope: owner.baseline.clone(),
            metadata: owner.metadata.clone(),
        });
        owner.revision = revision;
        owner.syntax_tokens = None;
        owner.saved_revision = revision;
        owner.undo.clear();
        owner.redo.clear();
        owner.can_merge = false;
        owner.requires_save = false;
        Ok(())
    }

    pub fn has_disk_conflict(&self, document: DocumentId) -> Result<bool, EditorError> {
        let owner = self
            .documents
            .documents
            .get(&document)
            .ok_or(EditorError::NotFound)?;
        Ok(owner.snapshot().dirty
            && owner
                .observed_disk
                .as_ref()
                .is_some_and(|disk| disk.rope != owner.baseline))
    }

    pub fn observe_file(
        &mut self,
        document: DocumentId,
        canonical: &std::path::Path,
        file: OpenedFile,
    ) -> Result<bool, EditorError> {
        let owner = self
            .documents
            .documents
            .get(&document)
            .ok_or(EditorError::NotFound)?;
        if owner.key != DocumentKey::File(canonical.to_owned()) {
            return Err(EditorError::InvalidIdentity);
        }
        if file.tier == FileSizeTier::Refused {
            return Err(EditorError::Refused);
        }
        if file.content.len() > self.limits.max_document_bytes {
            return Err(EditorError::Capacity);
        }
        if !owner.snapshot().dirty {
            if owner.rope.chars().eq(editable_text(&file.content).chars()) {
                let owner = self
                    .documents
                    .documents
                    .get_mut(&document)
                    .ok_or(EditorError::NotFound)?;
                let line_ending = owner.metadata.line_ending;
                owner.metadata = DocumentMetadata::from_opened(&file);
                owner.metadata.line_ending = line_ending;
                owner.observed_disk = Some(DiskSnapshot {
                    rope: owner.rope.clone(),
                    metadata: owner.metadata.clone(),
                });
                return Ok(false);
            }
            self.refresh_clean_file(document, canonical, file)?;
            return Ok(false);
        }
        let disk = DiskSnapshot {
            rope: Rope::from_str(editable_text(&file.content)),
            metadata: DocumentMetadata::from_opened(&file),
        };
        let owner = self
            .documents
            .documents
            .get_mut(&document)
            .ok_or(EditorError::NotFound)?;
        let line_ending = owner.metadata.line_ending;
        owner.metadata = disk.metadata.clone();
        owner.metadata.line_ending = line_ending;
        owner.observed_disk = Some(disk);
        self.has_disk_conflict(document)
    }

    pub fn choose_disk(
        &mut self,
        document: DocumentId,
        expected_revision: u64,
        canonical: &std::path::Path,
        file: OpenedFile,
        choice: DiskChoice,
    ) -> Result<bool, EditorError> {
        let owner = self
            .documents
            .documents
            .get(&document)
            .ok_or(EditorError::NotFound)?;
        if owner.key != DocumentKey::File(canonical.to_owned()) {
            return Err(EditorError::InvalidIdentity);
        }
        if owner.revision != expected_revision {
            return Err(EditorError::StaleRevision);
        }
        if file.tier == FileSizeTier::Refused {
            return Err(EditorError::Refused);
        }
        if file.content.len() > self.limits.max_document_bytes {
            return Err(EditorError::Capacity);
        }
        let dirty = owner.snapshot().dirty;
        let before = owner.rope.clone();
        let revision = match choice {
            DiskChoice::ViewDisk => owner
                .revision
                .checked_add(1)
                .ok_or(EditorError::RevisionOverflow)?,
            DiskChoice::KeepMine => owner.revision,
        };
        let disk = DiskSnapshot {
            rope: Rope::from_str(editable_text(&file.content)),
            metadata: DocumentMetadata::from_opened(&file),
        };
        if choice == DiskChoice::ViewDisk {
            self.views.keep_positions(document, &before, &disk.rope);
        }
        let owner = self
            .documents
            .documents
            .get_mut(&document)
            .ok_or(EditorError::NotFound)?;
        owner.baseline = disk.rope.clone();
        let line_ending = owner.metadata.line_ending;
        owner.metadata = disk.metadata.clone();
        owner.observed_disk = Some(disk.clone());
        owner.can_merge = false;
        if choice == DiskChoice::ViewDisk {
            owner.rope = disk.rope;
            owner.revision = revision;
            owner.syntax_tokens = None;
            owner.saved_revision = revision;
            owner.requires_save = false;
            owner.undo.clear();
            owner.redo.clear();
        } else {
            owner.metadata.line_ending = line_ending;
            owner.requires_save = dirty;
        }
        Ok(owner.snapshot().dirty)
    }

    fn admit(
        &mut self,
        key: DocumentKey,
        content: &str,
        metadata: DocumentMetadata,
    ) -> Result<DocumentId, EditorError> {
        if metadata.tier == FileSizeTier::Refused {
            return Err(EditorError::Refused);
        }
        if let Some(id) = self.documents.by_key.get(&key) {
            return Ok(*id);
        }
        if self.documents.len() >= self.limits.max_documents
            || content.len() > self.limits.max_document_bytes
        {
            return Err(EditorError::Capacity);
        }
        let next_id = self
            .documents
            .next_id
            .checked_add(1)
            .ok_or(EditorError::RevisionOverflow)?;
        let id = DocumentId(next_id);
        let rope = Rope::from_str(match &key {
            DocumentKey::Virtual(_) => content,
            DocumentKey::File(_) | DocumentKey::AppFile(_) | DocumentKey::Untitled(_) => {
                editable_text(content)
            }
        });
        let baseline = match &key {
            DocumentKey::File(_) | DocumentKey::AppFile(_) | DocumentKey::Virtual(_) => {
                rope.clone()
            }
            DocumentKey::Untitled(_) => Rope::new(),
        };
        let observed_disk = matches!(&key, DocumentKey::File(_)).then(|| DiskSnapshot {
            rope: rope.clone(),
            metadata: metadata.clone(),
        });
        self.documents.documents.insert(
            id,
            Document {
                id,
                key: key.clone(),
                baseline,
                rope,
                revision: 0,
                saved_revision: 0,
                metadata,
                indentation: None,
                undo: VecDeque::new(),
                redo: Vec::new(),
                can_merge: false,
                requires_save: false,
                syntax_tokens: None,
                bracket_model: None,
                observed_disk,
                journal: ChangeJournal::default(),
                auto_whitespace: None,
            },
        );
        self.documents.by_key.insert(key, id);
        self.documents.next_id = next_id;
        Ok(id)
    }

    pub fn attach_view(
        &mut self,
        key: ViewKey,
        document: DocumentId,
    ) -> Result<ViewId, EditorError> {
        if let Some(view) = self.views.by_key.get(&key) {
            if self.views.views[view].document != document {
                return Err(EditorError::InvalidIdentity);
            }
            return Ok(*view);
        }
        let owner = self
            .documents
            .documents
            .get_mut(&document)
            .ok_or(EditorError::NotFound)?;
        if self.views.len() >= self.limits.max_views {
            return Err(EditorError::Capacity);
        }
        let next_id = self
            .views
            .next_id
            .checked_add(1)
            .ok_or(EditorError::RevisionOverflow)?;
        let id = ViewId(next_id);
        self.views.views.insert(
            id,
            ViewState {
                id,
                key: key.clone(),
                document,
                selection: SelectionSet::default(),
                scroll: ScrollPosition::default(),
                folds: Vec::new(),
                manual_folds: Vec::new(),
                composition: None,
                edit_run: None,
                goal_columns: None,
                wrap_affinities: None,
                display: None,
                cursor_memory: Default::default(),
                selection_reveal: None,
                formatting_scroll: None,
                scroll_restore: None,
            },
        );
        self.views.by_key.insert(key, id);
        self.views.next_id = next_id;
        owner.can_merge = false;
        Ok(id)
    }

    pub fn set_view_state(
        &mut self,
        view: ViewId,
        selection: SelectionSet,
        scroll: ScrollPosition,
        folds: Vec<std::ops::Range<usize>>,
    ) -> Result<(), EditorError> {
        let current = self.views.views.get(&view).ok_or(EditorError::NotFound)?;
        let document = self
            .documents
            .documents
            .get(&current.document)
            .ok_or(EditorError::NotFound)?;
        selection.validate(&document.rope)?;
        let selection = selection.normalized();
        let revision = document.revision;
        if !scroll.x.is_finite() || !scroll.y.is_finite() || scroll.x < 0.0 || scroll.y < 0.0 {
            return Err(EditorError::InvalidBoundary);
        }
        for fold in &folds {
            validate_fold_range(&document.rope, fold)?;
        }
        let current = self
            .views
            .views
            .get_mut(&view)
            .ok_or(EditorError::NotFound)?;
        if current.selection != selection {
            current
                .cursor_memory
                .selection_changed(revision, &current.selection, &current.scroll);
            current.goal_columns = None;
            current.wrap_affinities = None;
        }
        current.selection = selection;
        current.scroll = scroll;
        current.folds = folds;
        Ok(())
    }

    pub fn request_scroll_restore(
        &mut self,
        view: ViewId,
        byte: Option<usize>,
        delta_top: f32,
    ) -> Result<(), EditorError> {
        let current = self.views.views.get(&view).ok_or(EditorError::NotFound)?;
        let document = self
            .documents
            .documents
            .get(&current.document)
            .ok_or(EditorError::NotFound)?;
        if let Some(byte) = byte {
            byte_to_char(&document.rope, byte)?;
        }
        if !delta_top.is_finite() {
            return Err(EditorError::InvalidBoundary);
        }
        let anchor = ScrollRestore {
            revision: document.revision,
            byte,
            delta_top,
        };
        self.views
            .views
            .get_mut(&view)
            .ok_or(EditorError::NotFound)?
            .scroll_restore = Some(anchor);
        Ok(())
    }

    pub fn take_scroll_restore(
        &mut self,
        view: ViewId,
    ) -> Result<Option<ScrollRestore>, EditorError> {
        Ok(self
            .views
            .views
            .get_mut(&view)
            .ok_or(EditorError::NotFound)?
            .scroll_restore
            .take())
    }

    pub fn set_manual_folds(
        &mut self,
        view: ViewId,
        folds: Vec<std::ops::Range<usize>>,
    ) -> Result<(), EditorError> {
        let current = self.views.get(view).ok_or(EditorError::NotFound)?;
        let document = self.documents.snapshot(current.document)?;
        for fold in &folds {
            validate_fold_range(&document.rope, fold)?;
        }
        self.views
            .views
            .get_mut(&view)
            .ok_or(EditorError::NotFound)?
            .manual_folds = folds;
        Ok(())
    }

    pub(crate) fn cursor_memory_mut(
        &mut self,
        view: ViewId,
    ) -> Result<&mut crate::cursor_commands::CursorMemory, EditorError> {
        self.views
            .views
            .get_mut(&view)
            .map(|view| &mut view.cursor_memory)
            .ok_or(EditorError::NotFound)
    }

    pub fn selection_anchor(&self, view: ViewId) -> Option<usize> {
        let view = self.views.get(view)?;
        let document = self.documents.documents.get(&view.document)?;
        let anchor = view.cursor_memory.anchor.as_ref()?;
        let tracked =
            anchor.tracking(document.journal.since(anchor.revision(), document.revision))?;
        tracked.items().first().map(|item| item.bytes.start)
    }

    pub fn request_selection_reveal(
        &mut self,
        view: ViewId,
        bytes: std::ops::Range<usize>,
        center_if_outside: bool,
    ) -> Result<(), EditorError> {
        let current = self.views.get(view).ok_or(EditorError::NotFound)?;
        let document = self
            .documents
            .documents
            .get(&current.document)
            .ok_or(EditorError::NotFound)?;
        if bytes.start > bytes.end {
            return Err(EditorError::InvalidBoundary);
        }
        byte_to_char(&document.rope, bytes.start)?;
        byte_to_char(&document.rope, bytes.end)?;
        let current = self
            .views
            .views
            .get_mut(&view)
            .ok_or(EditorError::NotFound)?;
        current.scroll_restore = None;
        current.selection_reveal = Some(crate::view::SelectionReveal {
            bytes,
            center_if_outside,
            near_top_if_outside: false,
            is_centered: false,
        });
        Ok(())
    }

    /// Shows `bytes` in the middle of `view` wherever they are now.
    pub fn request_centered_reveal(
        &mut self,
        view: ViewId,
        bytes: std::ops::Range<usize>,
    ) -> Result<(), EditorError> {
        self.request_selection_reveal(view, bytes, true)?;
        if let Some(reveal) = self
            .views
            .views
            .get_mut(&view)
            .and_then(|view| view.selection_reveal.as_mut())
        {
            reveal.is_centered = true;
        }
        Ok(())
    }

    pub fn request_selection_reveal_near_top(
        &mut self,
        view: ViewId,
        bytes: std::ops::Range<usize>,
    ) -> Result<(), EditorError> {
        self.request_selection_reveal(view, bytes, false)?;
        if let Some(reveal) = self
            .views
            .views
            .get_mut(&view)
            .and_then(|view| view.selection_reveal.as_mut())
        {
            reveal.near_top_if_outside = true;
        }
        Ok(())
    }

    pub fn take_selection_reveal(
        &mut self,
        view: ViewId,
    ) -> Result<Option<crate::view::SelectionReveal>, EditorError> {
        Ok(self
            .views
            .views
            .get_mut(&view)
            .ok_or(EditorError::NotFound)?
            .selection_reveal
            .take())
    }

    pub(crate) fn request_formatting_scroll(
        &mut self,
        previous: &DocumentSnapshot,
        source: ViewState,
    ) -> Result<(), EditorError> {
        let current = self
            .views
            .views
            .get_mut(&source.id)
            .ok_or(EditorError::NotFound)?;
        let document = self
            .documents
            .documents
            .get(&current.document)
            .ok_or(EditorError::NotFound)?;
        current.formatting_scroll = Some(crate::view::FormattingScroll {
            document: current.document,
            key: current.key.clone(),
            revision: document.revision,
            head: current.selection.selections[current.selection.primary].head,
            previous_revision: previous.revision,
            previous_head: source.selection.selections[source.selection.primary].head,
            previous_scroll: source.scroll,
        });
        Ok(())
    }

    pub fn take_formatting_scroll(
        &mut self,
        view: ViewId,
    ) -> Result<Option<crate::view::FormattingScroll>, EditorError> {
        let current = self
            .views
            .views
            .get_mut(&view)
            .ok_or(EditorError::NotFound)?;
        let document = self
            .documents
            .documents
            .get(&current.document)
            .ok_or(EditorError::NotFound)?;
        Ok(current.formatting_scroll.take().filter(|request| {
            request.document == current.document
                && request.key == current.key
                && request.revision == document.revision
                && request.head == current.selection.selections[current.selection.primary].head
                && request.previous_scroll == current.scroll
        }))
    }

    pub fn set_edit_run(&mut self, view: ViewId, run: Option<EditRun>) -> Result<(), EditorError> {
        self.views
            .views
            .get_mut(&view)
            .ok_or(EditorError::NotFound)?
            .edit_run = run;
        Ok(())
    }

    pub fn set_goal_columns(
        &mut self,
        view: ViewId,
        goal: Option<GoalColumns>,
    ) -> Result<(), EditorError> {
        let current = self
            .views
            .views
            .get_mut(&view)
            .ok_or(EditorError::NotFound)?;
        if goal.as_ref().is_some_and(|goal| {
            goal.leftover_visible_columns.len() != current.selection.selections.len()
        }) {
            return Err(EditorError::InvalidBoundary);
        }
        current.goal_columns = goal;
        Ok(())
    }

    pub fn set_wrap_affinities(
        &mut self,
        view: ViewId,
        affinities: Option<WrapAffinities>,
    ) -> Result<(), EditorError> {
        let current = self
            .views
            .views
            .get_mut(&view)
            .ok_or(EditorError::NotFound)?;
        if affinities.as_ref().is_some_and(|affinities| {
            affinities.heads_at_row_end.len() != current.selection.selections.len()
        }) {
            return Err(EditorError::InvalidBoundary);
        }
        current.wrap_affinities = affinities;
        Ok(())
    }

    pub fn take_display(&mut self, view: ViewId) -> Result<Option<Arc<DisplayMap>>, EditorError> {
        Ok(self
            .views
            .views
            .get_mut(&view)
            .ok_or(EditorError::NotFound)?
            .display
            .take())
    }

    pub fn set_display(
        &mut self,
        view: ViewId,
        display: Option<Arc<DisplayMap>>,
    ) -> Result<(), EditorError> {
        self.views
            .views
            .get_mut(&view)
            .ok_or(EditorError::NotFound)?
            .display = display;
        Ok(())
    }

    pub fn set_composition(
        &mut self,
        view: ViewId,
        composition: Option<Composition>,
    ) -> Result<(), EditorError> {
        let current = self.views.views.get(&view).ok_or(EditorError::NotFound)?;
        let document = self
            .documents
            .documents
            .get(&current.document)
            .ok_or(EditorError::NotFound)?;
        if let Some(composition) = &composition {
            if document.metadata.read_only {
                return Err(EditorError::ReadOnly);
            }
            if composition.revision != document.revision {
                return Err(EditorError::StaleRevision);
            }
            if composition.replace.start > composition.replace.end {
                return Err(EditorError::InvalidBoundary);
            }
            byte_to_char(&document.rope, composition.replace.start)?;
            byte_to_char(&document.rope, composition.replace.end)?;
        }
        self.views
            .views
            .get_mut(&view)
            .ok_or(EditorError::NotFound)?
            .composition = composition;
        Ok(())
    }

    pub fn apply(
        &mut self,
        document: DocumentId,
        transaction: Transaction,
    ) -> Result<u64, EditorError> {
        self.apply_transaction(document, transaction, true, false)
    }

    pub fn apply_separate(
        &mut self,
        document: DocumentId,
        transaction: Transaction,
    ) -> Result<u64, EditorError> {
        self.apply_transaction(document, transaction, false, false)
    }

    pub(crate) fn apply_formatting(
        &mut self,
        document: DocumentId,
        transaction: Transaction,
    ) -> Result<u64, EditorError> {
        self.apply_transaction(document, transaction, true, true)
    }

    /// Applies `transaction` and remembers the lines left with only the indentation that its
    /// insertions at `inserted` carry, for the next edit to empty.
    pub(crate) fn apply_indenting(
        &mut self,
        document: DocumentId,
        transaction: Transaction,
        inserted: &[usize],
    ) -> Result<u64, EditorError> {
        if inserted.is_empty() {
            return self.apply(document, transaction);
        }
        let before = self
            .documents
            .documents
            .get(&document)
            .ok_or(EditorError::NotFound)?
            .rope
            .clone();
        let edits = transaction.edits.clone();
        let revision = self.apply(document, transaction)?;
        let owner = self
            .documents
            .documents
            .get_mut(&document)
            .ok_or(EditorError::NotFound)?;
        owner.auto_whitespace =
            AutoWhitespace::recorded((&before, &owner.rope), revision, &edits, inserted);
        Ok(revision)
    }

    /// Adds to `transaction` the removal of indentation the editor inserted by itself and left
    /// unused, as applying it would. Callers that keep offsets into the edited document use this
    /// first and shift them by the result.
    pub fn trim_auto_whitespace(
        &self,
        document: DocumentId,
        transaction: &mut Transaction,
    ) -> Result<AutoWhitespaceTrims, EditorError> {
        let owner = self
            .documents
            .documents
            .get(&document)
            .ok_or(EditorError::NotFound)?;
        let selections = transaction
            .origin
            .and_then(|origin| self.views.get(origin))
            .map(|view| &view.selection);
        Ok(owner
            .auto_whitespace
            .as_ref()
            .map(|whitespace| whitespace.trim(&owner.rope, selections, transaction))
            .unwrap_or_default())
    }

    fn apply_transaction(
        &mut self,
        document: DocumentId,
        mut transaction: Transaction,
        allow_merge: bool,
        preserve_full_replace: bool,
    ) -> Result<u64, EditorError> {
        let owner = self
            .documents
            .documents
            .get(&document)
            .ok_or(EditorError::NotFound)?;
        if owner.revision != transaction.revision {
            return Err(EditorError::StaleRevision);
        }
        if owner.metadata.read_only {
            return Err(EditorError::ReadOnly);
        }
        if let Some(origin) = transaction.origin {
            if self
                .views
                .get(origin)
                .is_none_or(|view| view.document != document)
            {
                return Err(EditorError::InvalidIdentity);
            }
        } else if transaction.selection_after.is_some() {
            return Err(EditorError::InvalidIdentity);
        }
        self.trim_auto_whitespace(document, &mut transaction)?;
        let (after, edits) = apply_edits(
            &owner.rope,
            &transaction.edits,
            self.limits.max_document_bytes,
        )?;
        if let Some(selection) = &transaction.selection_after {
            selection.validate(&after)?;
        }
        if edits.is_empty() {
            return Ok(owner.revision);
        }
        let next_revision = owner
            .revision
            .checked_add(1)
            .ok_or(EditorError::RevisionOverflow)?;
        let before_selections: HashMap<_, _> = self
            .views
            .for_document(document)
            .map(|view| (view.id, view.selection.clone()))
            .collect();
        let mut after_selections: HashMap<_, _> = before_selections
            .iter()
            .map(|(view, selection)| {
                let selection = if preserve_full_replace
                    && edits.len() == 1
                    && edits[0].bytes == (0..owner.rope.len_bytes())
                {
                    selection.mapped_full_replace(&owner.rope, &after)
                } else {
                    selection.mapped(&edits)
                };
                (*view, selection.normalized())
            })
            .collect();
        if let (Some(origin), Some(selection)) = (transaction.origin, transaction.selection_after) {
            after_selections.insert(origin, selection.normalized());
        }
        let owner = self
            .documents
            .documents
            .get_mut(&document)
            .ok_or(EditorError::NotFound)?;
        let entry = HistoryEntry {
            before: owner.rope.clone(),
            after: after.clone(),
            before_selections,
            after_selections: after_selections.clone(),
            group: transaction.group,
            origin: transaction.origin,
        };
        if allow_merge
            && owner.can_merge
            && owner
                .undo
                .back()
                .is_some_and(|last| last.group == entry.group && last.origin == entry.origin)
        {
            let last = owner.undo.back_mut().ok_or(EditorError::NotFound)?;
            last.after = entry.after;
            last.after_selections = entry.after_selections;
        } else {
            owner.undo.push_back(entry);
            if owner.undo.len() > self.limits.max_undo_groups {
                owner.undo.pop_front();
            }
        }
        let revisions = (owner.revision, next_revision);
        owner
            .journal
            .record_edits(revisions, &owner.rope, &after, &edits);
        let before = std::mem::replace(&mut owner.rope, after);
        owner.revision = next_revision;
        owner.requires_save = true;
        owner.syntax_tokens = None;
        owner.auto_whitespace = None;
        owner.redo.clear();
        owner.can_merge = allow_merge;
        for view in self
            .views
            .views
            .values_mut()
            .filter(|view| view.document == document)
        {
            view.selection = after_selections
                .remove(&view.id)
                .ok_or(EditorError::NotFound)?;
            view.composition = None;
            view.folds = tracked_view_folds(
                &owner.journal,
                revisions,
                (&before, &owner.rope),
                &view.folds,
            );
            view.manual_folds = tracked_view_folds(
                &owner.journal,
                revisions,
                (&before, &owner.rope),
                &view.manual_folds,
            );
            view.cursor_memory
                .content_changed(next_revision, owner.journal.since(revisions.0, revisions.1));
        }
        Ok(next_revision)
    }

    pub fn undo(&mut self, document: DocumentId) -> Result<bool, EditorError> {
        self.restore_history(document, false)
    }
    pub fn redo(&mut self, document: DocumentId) -> Result<bool, EditorError> {
        self.restore_history(document, true)
    }

    fn restore_history(&mut self, document: DocumentId, redo: bool) -> Result<bool, EditorError> {
        let owner = self
            .documents
            .documents
            .get_mut(&document)
            .ok_or(EditorError::NotFound)?;
        if owner.metadata.read_only {
            return Err(EditorError::ReadOnly);
        }
        if (redo && owner.redo.is_empty()) || (!redo && owner.undo.is_empty()) {
            return Ok(false);
        }
        let revision = owner
            .revision
            .checked_add(1)
            .ok_or(EditorError::RevisionOverflow)?;
        let entry = if redo {
            owner.redo.pop()
        } else {
            owner.undo.pop_back()
        }
        .ok_or(EditorError::NotFound)?;
        let (text, selections) = if redo {
            (&entry.after, &entry.after_selections)
        } else {
            (&entry.before, &entry.before_selections)
        };
        let revisions = (owner.revision, revision);
        owner
            .journal
            .record_replacement(revisions, &owner.rope, text);
        for view in self
            .views
            .views
            .values_mut()
            .filter(|view| view.document == document)
        {
            view.selection = selections
                .get(&view.id)
                .cloned()
                .unwrap_or_else(|| view.selection.clamped(text));
            view.composition = None;
            view.folds =
                tracked_view_folds(&owner.journal, revisions, (&owner.rope, text), &view.folds);
            view.manual_folds = tracked_view_folds(
                &owner.journal,
                revisions,
                (&owner.rope, text),
                &view.manual_folds,
            );
            view.cursor_memory
                .content_changed(revision, owner.journal.since(revisions.0, revisions.1));
        }
        owner.rope = text.clone();
        owner.revision = revision;
        owner.requires_save = true;
        owner.syntax_tokens = None;
        owner.can_merge = false;
        if redo {
            owner.undo.push_back(entry);
        } else {
            owner.redo.push(entry);
        }
        Ok(true)
    }

    pub fn save_snapshot(&mut self, document: DocumentId) -> Result<SaveSnapshot, EditorError> {
        let owner = self
            .documents
            .documents
            .get_mut(&document)
            .ok_or(EditorError::NotFound)?;
        if owner.metadata.read_only {
            return Err(EditorError::ReadOnly);
        }
        owner.can_merge = false;
        Ok(SaveSnapshot {
            document,
            key: owner.key.clone(),
            revision: owner.revision,
            rope: owner.rope.clone(),
            has_byte_order_mark: owner.metadata.has_byte_order_mark,
        })
    }

    pub fn mark_saved(
        &mut self,
        snapshot: SaveSnapshot,
        disk_modified_ms: Option<f64>,
    ) -> Result<bool, EditorError> {
        let owner = self
            .documents
            .documents
            .get_mut(&snapshot.document)
            .ok_or(EditorError::NotFound)?;
        if owner.key != snapshot.key || matches!(owner.key, DocumentKey::AppFile(_)) {
            return Err(EditorError::InvalidIdentity);
        }
        if snapshot.revision < owner.saved_revision || snapshot.revision > owner.revision {
            return Err(EditorError::StaleSave);
        }
        owner.baseline = snapshot.rope;
        owner.saved_revision = snapshot.revision;
        owner.metadata.disk_modified_ms = disk_modified_ms;
        owner.observed_disk = Some(DiskSnapshot {
            rope: owner.baseline.clone(),
            metadata: owner.metadata.clone(),
        });
        owner.can_merge = false;
        owner.requires_save = false;
        Ok(owner.rope == owner.baseline)
    }

    pub fn detach_view(&mut self, view: ViewId) -> Result<ViewState, EditorError> {
        let removed = self
            .views
            .views
            .remove(&view)
            .ok_or(EditorError::NotFound)?;
        self.views.by_key.remove(&removed.key);
        if let Some(owner) = self.documents.documents.get_mut(&removed.document) {
            owner.can_merge = false;
        }
        Ok(removed)
    }

    pub fn release_document(&mut self, document: DocumentId) -> Result<(), EditorError> {
        let owner = self
            .documents
            .documents
            .get(&document)
            .ok_or(EditorError::NotFound)?;
        if self.views.for_document(document).next().is_some() {
            return Err(EditorError::AttachedViews);
        }
        if owner.requires_save || owner.rope != owner.baseline {
            return Err(EditorError::UnsavedChanges);
        }
        let owner = self
            .documents
            .remove(document)
            .ok_or(EditorError::NotFound)?;
        self.documents.by_key.remove(&owner.key);
        Ok(())
    }

    pub fn discard_document(
        &mut self,
        document: DocumentId,
        revision: u64,
    ) -> Result<(), EditorError> {
        let owner = self
            .documents
            .documents
            .get(&document)
            .ok_or(EditorError::NotFound)?;
        if owner.revision != revision {
            return Err(EditorError::StaleRevision);
        }
        if self.views.for_document(document).next().is_some() {
            return Err(EditorError::AttachedViews);
        }
        let owner = self
            .documents
            .remove(document)
            .ok_or(EditorError::NotFound)?;
        self.documents.by_key.remove(&owner.key);
        Ok(())
    }
}
