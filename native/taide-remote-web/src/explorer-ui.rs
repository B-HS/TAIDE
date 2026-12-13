use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;
use std::time::Duration;

use serde::Deserialize;
use serde_json::{Value, json};
use taide_model::error::{AppError, AppResult};
use taide_model::file::{FsChange, FsChangeKind};
use taide_model::ids::{ProjectId, ShellSlotId, TabId};
use taide_model::layout::{OpenTabInSplitRequest, ProjectLayout, TabKind};
use taide_model::locale::ResolvedLocale;
use taide_model::search::{SearchFileMatches, SearchQuery, SearchReplaceResult};
use taide_model::settings::SettingsPatch;
use taide_model::tree::{TreeEntryKind, TreeRowPage};
use taide_native_editor::document::EditorError;
use taide_native_editor::store::EditorStore;
use taide_native_editor::view::ViewId;
use taide_native_ui::delete_dialog::{Confirmation, Request as DeleteRequest};
use taide_native_ui::explorer::{
    Appearance, ClipboardMode, CreateRequest, Explorer, PasteRequest, RenameRequest, parent_dir,
    unique_name,
};
use taide_native_ui::icons::glyphs::Icons;
use taide_native_ui::navigation_icons::Icons as NavigationIcons;
use taide_native_ui::search_panel;
use taide_native_ui::search_stream::{self, Streams};
use taide_native_ui::shell::ExplorerMount;
use taide_native_ui::symbol_outline::Appearance as SymbolAppearance;
use taide_native_ui::symbol_sidebar::{Sidebar, View};
use taide_native_ui::toast::Instant;

use crate::channels::{ChannelEvent, ChannelId, ChannelMessage, ChannelRegistry};
use crate::remote_surfaces::{rejected_error, remote_disconnected};
use crate::shell::Call;

const TREE_OFFSET: u32 = 0;
const SEARCH_RUN_REJECTED: &str = "search_run was rejected";
const SEARCH_RUN_BINARY: &str = "search_run returned a binary payload";
const SEARCH_REPLACE_MALFORMED: &str = "search_replace returned a malformed result";
const SEARCH_REVEAL_TTL: Duration = Duration::from_secs(5);
const SEARCH_HISTORY_LIMIT: usize = 20;
const PASTE_ATTEMPT_LIMIT: u32 = 8;
const DESTINATION_EXISTS_KEY: &str = "error.file.destinationExists";
const FS_CHANGED_EVENT: &str = "fs:changed";
const FS_RESCAN_EVENT: &str = "fs:rescan-required";
const PROJECT_CLOSED_EVENT: &str = "project:closed";

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MountKey {
    Main {
        project: ProjectId,
        slot: ShellSlotId,
    },
    Auxiliary {
        project: ProjectId,
        slot: u32,
    },
}

impl MountKey {
    pub fn new(project: &ProjectId, mount: ExplorerMount<'_>) -> Self {
        match mount {
            ExplorerMount::Slot(slot) => Self::Main {
                project: project.clone(),
                slot: slot.clone(),
            },
            ExplorerMount::Auxiliary(slot) => Self::Auxiliary {
                project: project.clone(),
                slot,
            },
        }
    }

    pub fn project(&self) -> &ProjectId {
        match self {
            Self::Main { project, .. } | Self::Auxiliary { project, .. } => project,
        }
    }
}

pub struct SlotState {
    pub explorer: Explorer,
    pub sidebar: Sidebar,
    pub mount: ShellSlotId,
    pub search: Option<search_panel::Panel>,
    pub search_request: Option<search_panel::Request>,
    pub search_nonce: u64,
    pub icons: Option<Icons>,
    pub nav_icons: Option<NavigationIcons>,
    pub page: Option<TreeRowPage>,
    pub appearance: Option<Appearance>,
    pub symbol_appearance: Option<SymbolAppearance>,
    /// The project's last `tree_rows` read failed (`explorer-container.tsx` `isTreeRowsError`).
    pub is_tree_failed: bool,
    /// The page predates a lost connection and is read again on the next pass.
    pub is_stale: bool,
    entry_failures: Vec<EntryFailure>,
    rerun: Option<search_panel::Run>,
}

enum EntryFailure {
    Create(CreateRequest, AppError),
    Rename(RenameRequest, AppError),
}

impl SlotState {
    fn new(project: &ProjectId) -> Self {
        Self {
            explorer: Explorer::default(),
            sidebar: Sidebar::new(project),
            mount: ShellSlotId::new(),
            search: None,
            search_request: None,
            search_nonce: 0,
            icons: Icons::new().ok(),
            nav_icons: NavigationIcons::new().ok(),
            page: None,
            appearance: None,
            symbol_appearance: None,
            is_tree_failed: false,
            is_stale: false,
            entry_failures: Vec::new(),
            rerun: None,
        }
    }

    /// Shows the Search view with `request` replacing the previous one; the new nonce makes the
    /// panel apply its scope, seed and replace flag (`explorer-panel.tsx` 131-140).
    pub fn request_search(&mut self, request: search_panel::Request) {
        self.sidebar.view = View::Search;
        self.search_request = Some(request);
        self.search_nonce = self.search_nonce.saturating_add(1);
    }

    /// Shows each rejected create or rename in its draft input (`use-explorer-entry-crud.ts`
    /// `setDraftError(describeIpcError(error))`).
    pub fn show_entry_failures(&mut self, locale: &ResolvedLocale) {
        for failure in std::mem::take(&mut self.entry_failures) {
            match failure {
                EntryFailure::Create(request, error) => self.explorer.create_finished(
                    &request,
                    Err(taide_native_ui::toast::describe_error(locale, &error)),
                ),
                EntryFailure::Rename(request, error) => self.explorer.rename_finished(
                    &request,
                    Err(taide_native_ui::toast::describe_error(locale, &error)),
                ),
            }
        }
    }
}

/// What a `tree_refresh` answer finishes besides replacing the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Settle {
    /// A toolbar refresh: a failure changes nothing.
    Quiet,
    /// A watcher refresh: a failure reads the rows again (`syncTreeRowsForChangedDirs`).
    Rows,
    /// The last folder of a watcher refresh of several folders: the rows are read again once it
    /// answers (`syncTreeRowsForChangedDirs`).
    ReadRows,
    Created(CreateRequest),
    Renamed(RenameRequest),
    Pasted {
        path: String,
        clear_cut: bool,
    },
    /// The answer sends the refresh of `dir`, finished by `settle`, so folders are read one after
    /// another and the last page shown is the newest (`explorer-container.tsx`
    /// `refreshVisibleTree`).
    Next {
        dir: String,
        settle: Box<Settle>,
    },
}

/// The refresh that reads `dirs` in order, each folder once the previous one answered, with
/// `last` finishing the final answer; `None` when there is no folder.
pub fn refresh_in_turn(key: MountKey, dirs: Vec<String>, last: Settle) -> Option<Request> {
    let mut dirs = dirs.into_iter().rev();
    let mut dir = dirs.next()?;
    let mut settle = last;
    for previous in dirs {
        settle = Settle::Next {
            dir,
            settle: Box::new(settle),
        };
        dir = previous;
    }
    Some(Request::Refresh { key, dir, settle })
}

pub enum Request {
    Rows {
        key: MountKey,
    },
    Toggle {
        key: MountKey,
        path: String,
    },
    Refresh {
        key: MountKey,
        dir: String,
        settle: Settle,
    },
    Collapse {
        key: MountKey,
    },
    Reveal {
        key: MountKey,
        path: String,
        rename: bool,
    },
    Delete {
        key: MountKey,
        request: DeleteRequest,
    },
    Create {
        key: MountKey,
        request: CreateRequest,
    },
    Rename {
        key: MountKey,
        request: RenameRequest,
    },
    Paste {
        key: MountKey,
        request: PasteRequest,
        attempt: u32,
    },
    LayoutChange {
        project: ProjectId,
        change: Value,
    },
    SearchRun {
        project: ProjectId,
        run: search_panel::Run,
    },
    SearchCancel {
        session: taide_native_ui::search_stream::Session,
    },
    SearchReplace {
        key: MountKey,
        replace: search_panel::Replace,
    },
    SearchEditor {
        project: ProjectId,
        query: SearchQuery,
        title: String,
    },
    SearchOpen {
        project: ProjectId,
        open: search_panel::Open,
        title: String,
    },
    RecordSearches {
        recent: Vec<String>,
    },
    Open {
        project: ProjectId,
        path: String,
        title: String,
        preview: bool,
    },
    OpenWith {
        project: ProjectId,
        path: String,
        title: String,
        preview: bool,
    },
    OpenTab {
        project: ProjectId,
        kind: TabKind,
        title: String,
        preview: bool,
    },
    OpenTabInSplit(OpenTabInSplitRequest),
    OpenInBrowser {
        path: String,
    },
}

impl Request {
    pub fn call(&self) -> Call {
        match self {
            Self::Rows { key } => rows_call(key),
            Self::Toggle { key, path } => Call {
                command: "tree_toggle",
                args: json!({"projectId": key.project(), "path": path}),
            },
            Self::Refresh { key, dir, .. } => Call {
                command: "tree_refresh",
                args: json!({"projectId": key.project(), "dir": dir}),
            },
            Self::Collapse { key } => Call {
                command: "tree_collapse_all",
                args: json!({"projectId": key.project()}),
            },
            Self::Reveal { key, path, .. } => Call {
                command: "tree_reveal",
                args: json!({"projectId": key.project(), "path": path}),
            },
            Self::Delete { key: _, request } => Call {
                command: "file_delete",
                args: json!({"path": request.path}),
            },
            Self::Create { key: _, request } => Call {
                command: "file_create",
                args: json!({
                    "path": request.path,
                    "isDir": request.kind == TreeEntryKind::Directory,
                }),
            },
            Self::Rename { key: _, request } => Call {
                command: "file_rename",
                args: json!({"from": request.from, "to": request.to}),
            },
            Self::Paste { request, .. } => Call {
                command: match request.entry.mode {
                    ClipboardMode::Copy => "file_copy",
                    ClipboardMode::Cut => "file_rename",
                },
                args: json!({"from": request.entry.path, "to": paste_destination(request)}),
            },
            Self::LayoutChange { project, change } => Call {
                command: "layout_apply_path_change",
                args: json!({"projectId": project, "change": change}),
            },
            Self::SearchCancel { session } => Call {
                command: "search_cancel",
                args: json!({"owner": session.owner, "sessionId": session.id}),
            },
            Self::SearchReplace { key, replace } => Call {
                command: "search_replace",
                args: json!({
                    "projectId": key.project(),
                    "query": replace.query,
                    "replacement": replace.replacement,
                    "paths": replace.paths,
                }),
            },
            Self::SearchEditor {
                project,
                query,
                title,
            } => Call {
                command: "layout_open_tab",
                args: json!({
                    "projectId": project,
                    "kind": {"kind": "searchEditor", "query": query},
                    "title": title,
                    "target": Value::Null,
                    "preview": false,
                }),
            },
            Self::SearchOpen {
                project,
                open,
                title,
            } => Call {
                command: "layout_open_tab",
                args: json!({
                    "projectId": project,
                    "kind": {"kind": "file", "path": open.path},
                    "title": title,
                    "target": Value::Null,
                    "preview": true,
                }),
            },
            Self::RecordSearches { recent } => Call {
                command: "settings_update",
                args: json!({
                    "patch": SettingsPatch {
                        recent_searches: Some(recent.clone()),
                        ..SettingsPatch::default()
                    },
                }),
            },
            Self::SearchRun { .. } => Call {
                command: "search_run",
                args: Value::Null,
            },
            Self::Open {
                project,
                path,
                title,
                preview,
            } => Call {
                command: "layout_open_tab",
                args: json!({
                    "projectId": project,
                    "kind": {"kind": "file", "path": path},
                    "title": title,
                    "target": Value::Null,
                    "preview": preview,
                }),
            },
            Self::OpenWith {
                project,
                path,
                title,
                ..
            } => Call {
                command: "layout_open_tab",
                args: json!({
                    "projectId": project,
                    "kind": {"kind": "file", "path": path},
                    "title": title,
                    "target": Value::Null,
                    "preview": false,
                }),
            },
            Self::OpenTab {
                project,
                kind,
                title,
                preview,
            } => Call {
                command: "layout_open_tab",
                args: json!({
                    "projectId": project,
                    "kind": kind,
                    "title": title,
                    "target": Value::Null,
                    "preview": preview,
                }),
            },
            Self::OpenTabInSplit(request) => Call {
                command: "layout_open_tab_in_split",
                args: json!({"request": request}),
            },
            Self::OpenInBrowser { path } => Call {
                command: "system_open_in_browser",
                args: json!({"path": path}),
            },
        }
    }
}

fn paste_name(request: &PasteRequest) -> String {
    let desired = request.entry.path.rsplit('/').next().unwrap_or_default();
    unique_name(
        desired,
        &request.sibling_names,
        &request.conflict_suffix,
        request.entry.kind,
    )
}

fn paste_destination(request: &PasteRequest) -> String {
    let name = paste_name(request);
    let dir = request.target.strip_suffix('/').unwrap_or(&request.target);
    if dir.is_empty() {
        format!("/{name}")
    } else {
        format!("{dir}/{name}")
    }
}

fn is_destination_exists(error: &AppError) -> bool {
    matches!(error, AppError::Localized(value) if value.key == DESTINATION_EXISTS_KEY)
}

/// The project root and every expanded folder of `page`: what a full refresh reads again
/// (`explorer-container.tsx` `refreshVisibleTree`, `ipc-sync-provider.tsx` `rescanTreeRefreshDirs`).
pub fn visible_dirs(root: &str, page: &TreeRowPage) -> Vec<String> {
    std::iter::once(root.to_owned())
        .chain(
            page.rows
                .iter()
                .filter(|row| row.kind == TreeEntryKind::Directory && row.expanded)
                .map(|row| row.path.clone()),
        )
        .collect()
}

pub fn rows_call(key: &MountKey) -> Call {
    Call {
        command: "tree_rows",
        args: json!({
            "projectId": key.project(),
            "offset": TREE_OFFSET,
            "limit": Value::Null,
        }),
    }
}

pub struct ExplorerFrame {
    pub slot: Option<SlotState>,
    pub streams: Arc<Streams>,
    pub requests: Vec<Request>,
    /// The recent searches a write still in flight saved, which the history shows over the
    /// settled settings value (`search-history.ts` `enqueueRecentSearch`).
    pub recent_searches: Option<Vec<String>>,
    key: Option<MountKey>,
}

impl ExplorerFrame {
    pub fn empty() -> Self {
        Self {
            slot: None,
            streams: Arc::new(Streams::default()),
            requests: Vec::new(),
            recent_searches: None,
            key: None,
        }
    }

    pub fn push(&mut self, request: Request) {
        self.requests.push(request);
    }
}

enum Pending {
    Rows(MountKey),
    Toggle {
        key: MountKey,
        path: String,
    },
    Collapse(MountKey),
    Reveal {
        key: MountKey,
        path: String,
        rename: bool,
    },
    Refresh {
        key: MountKey,
        settle: Settle,
    },
    Delete {
        project: ProjectId,
        path: String,
    },
    Create {
        key: MountKey,
        request: CreateRequest,
    },
    Rename {
        key: MountKey,
        request: RenameRequest,
    },
    Paste {
        key: MountKey,
        request: PasteRequest,
        attempt: u32,
    },
    Search {
        session: search_stream::Session,
        generation: u64,
    },
    SearchReplace {
        key: MountKey,
        query: SearchQuery,
    },
    SearchOpen(SearchReveal),
    RecentSearches,
}

/// The match a search result open moves its tab's caret to (`reveal-registry.ts` `RevealTarget`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchReveal {
    pub path: String,
    pub line: u32,
    pub column: u32,
}

struct QueuedReveal {
    reveal: SearchReveal,
    deadline: Instant,
}

#[derive(Default)]
struct RecentSearches {
    pending: Option<Vec<String>>,
    in_flight: u32,
}

impl RecentSearches {
    fn enqueue(&mut self, settled: &[String], term: &str) -> Option<Vec<String>> {
        let next = add_recent_search(self.pending.as_deref().unwrap_or(settled), term)?;
        self.pending = Some(next.clone());
        self.in_flight += 1;
        Some(next)
    }

    fn settle(&mut self) {
        self.in_flight = self.in_flight.saturating_sub(1);
        if self.in_flight == 0 {
            self.pending = None;
        }
    }
}

fn add_recent_search(history: &[String], term: &str) -> Option<Vec<String>> {
    let trimmed = term.trim();
    if trimmed.is_empty() || history.first().is_some_and(|first| first == trimmed) {
        return None;
    }
    Some(
        std::iter::once(trimmed.to_owned())
            .chain(history.iter().filter(|entry| *entry != trimmed).cloned())
            .take(SEARCH_HISTORY_LIMIT)
            .collect(),
    )
}

#[derive(Default)]
pub struct ExplorerUi {
    slots: HashMap<MountKey, SlotState>,
    requested_rows: BTreeSet<MountKey>,
    pending: BTreeMap<u32, Pending>,
    confirmation: Option<Confirmation>,
    follow_ups: Vec<Request>,
    streams: Arc<Streams>,
    search_channels: BTreeMap<ChannelId, (search_stream::Session, u64)>,
    search_failures: Vec<AppError>,
    replaced: Vec<SearchReplaceResult>,
    search_reveals: HashMap<TabId, QueuedReveal>,
    recent_searches: RecentSearches,
    settings_failures: Vec<AppError>,
}

impl ExplorerUi {
    pub fn begin(
        &mut self,
        project: &ProjectId,
        mount: ExplorerMount<'_>,
        appearance: Option<Appearance>,
        symbol_appearance: Option<SymbolAppearance>,
    ) -> ExplorerFrame {
        let key = MountKey::new(project, mount);
        let mut slot = self
            .slots
            .remove(&key)
            .unwrap_or_else(|| SlotState::new(project));
        slot.appearance = appearance;
        slot.symbol_appearance = symbol_appearance;
        let needs_rows = slot.is_stale || (slot.page.is_none() && !slot.is_tree_failed);
        let rerun = slot.rerun.take();
        let mut frame = ExplorerFrame {
            slot: Some(slot),
            streams: Arc::clone(&self.streams),
            requests: Vec::new(),
            recent_searches: self.recent_searches.pending.clone(),
            key: Some(key.clone()),
        };
        if let Some(run) = rerun {
            frame.requests.push(Request::SearchRun {
                project: project.clone(),
                run,
            });
        }
        if needs_rows && self.requested_rows.insert(key.clone()) {
            frame.requests.push(Request::Rows { key });
        }
        frame
    }

    pub fn finish(&mut self, mut frame: ExplorerFrame) -> Vec<Request> {
        if let (Some(key), Some(mut slot)) = (frame.key.take(), frame.slot.take()) {
            if slot.sidebar.view != View::Search
                && let Some(session) = slot.search.take().and_then(|panel| panel.running_session())
            {
                self.streams.forget(&session);
                frame.requests.push(Request::SearchCancel { session });
            }
            self.slots.insert(key, slot);
        }
        std::mem::take(&mut frame.requests)
    }

    /// Drops the frame's slot and returns the backend search it leaves running, if any.
    pub fn discard(&mut self, frame: ExplorerFrame) -> Option<search_stream::Session> {
        if let Some(key) = &frame.key {
            let _ = self.slots.remove(key);
        }
        let session = frame
            .slot
            .as_ref()
            .and_then(|slot| slot.search.as_ref())
            .and_then(search_panel::Panel::running_session)?;
        self.streams.forget(&session);
        Some(session)
    }

    pub fn sent(&mut self, seq: u32, request: Request) {
        let pending = match request {
            Request::Rows { key } => {
                self.requested_rows.insert(key.clone());
                Pending::Rows(key)
            }
            Request::Toggle { key, path } => Pending::Toggle { key, path },
            Request::Collapse { key } => Pending::Collapse(key),
            Request::Reveal { key, path, rename } => Pending::Reveal { key, path, rename },
            Request::Refresh { key, settle, .. } => Pending::Refresh { key, settle },
            Request::Create { key, request } => Pending::Create { key, request },
            Request::Rename { key, request } => Pending::Rename { key, request },
            Request::Paste {
                key,
                request,
                attempt,
            } => Pending::Paste {
                key,
                request,
                attempt,
            },
            Request::SearchReplace { key, replace } => Pending::SearchReplace {
                key,
                query: replace.query,
            },
            Request::SearchOpen { open, .. } => Pending::SearchOpen(SearchReveal {
                path: open.path,
                line: open.line,
                column: open.column,
            }),
            Request::RecordSearches { .. } => Pending::RecentSearches,
            Request::Delete { .. }
            | Request::LayoutChange { .. }
            | Request::SearchRun { .. }
            | Request::SearchCancel { .. }
            | Request::SearchEditor { .. }
            | Request::Open { .. }
            | Request::OpenWith { .. }
            | Request::OpenTab { .. }
            | Request::OpenTabInSplit(_)
            | Request::OpenInBrowser { .. } => return,
        };
        self.pending.insert(seq, pending);
    }

    /// Records a sent `search_run` whose matches stream on the shell channel `channel`.
    pub fn search_sent(
        &mut self,
        seq: u32,
        channel: ChannelId,
        session: search_stream::Session,
        generation: u64,
    ) {
        self.search_channels
            .insert(channel, (session.clone(), generation));
        self.pending.insert(
            seq,
            Pending::Search {
                session,
                generation,
            },
        );
    }

    /// Settles a search run that could not be sent.
    pub fn search_failed(
        &mut self,
        session: &search_stream::Session,
        generation: u64,
        error: AppError,
    ) {
        self.finish_search(session, generation, Err(error));
    }

    /// Moves streamed search batches from the shell channels into the result streams.
    pub fn flush_search_channels(&mut self, channels: &mut impl ChannelRegistry) {
        let ids: Vec<ChannelId> = self.search_channels.keys().copied().collect();
        for id in ids {
            for event in channels.drain_channel(id) {
                match event {
                    ChannelEvent::Message {
                        message: ChannelMessage::Json(message),
                        ..
                    } => {
                        if let Some((session, generation)) = self.search_channels.get(&id)
                            && let Ok(batch) = serde_json::from_value::<SearchFileMatches>(message)
                        {
                            self.streams.push(session, *generation, batch);
                        }
                    }
                    ChannelEvent::End { .. } => {
                        self.search_channels.remove(&id);
                    }
                    ChannelEvent::Message {
                        message: ChannelMessage::Binary(_),
                        ..
                    } => {}
                }
            }
        }
    }

    pub fn take_search_failures(&mut self) -> Vec<AppError> {
        std::mem::take(&mut self.search_failures)
    }

    /// The `settings_update` that records an explicit run's `term` in the recent searches, if the
    /// history changes (`search-history.ts` `useAddRecentSearch`).
    pub fn record_search(&mut self, settled: &[String], term: &str) -> Option<Request> {
        self.recent_searches
            .enqueue(settled, term)
            .map(|recent| Request::RecordSearches { recent })
    }

    /// Finished Replace All results whose summary and skipped-file warning are still to be shown.
    pub fn take_replaced(&mut self) -> Vec<SearchReplaceResult> {
        std::mem::take(&mut self.replaced)
    }

    /// Failed recent-search writes, reported like every settings save (`toastSettingsSaveFailure`).
    pub fn take_settings_failures(&mut self) -> Vec<AppError> {
        std::mem::take(&mut self.settings_failures)
    }

    /// The match a search result open left for `tab` while it shows `path`, if still fresh
    /// (`reveal-registry.ts` `consumePendingReveal`).
    pub fn take_search_reveal(&mut self, tab: &TabId, path: &str) -> Option<SearchReveal> {
        let queued = self.search_reveals.get(tab)?;
        if queued.deadline <= Instant::now() {
            self.search_reveals.remove(tab);
            return None;
        }
        if queued.reveal.path != path {
            return None;
        }
        self.search_reveals.remove(tab).map(|queued| queued.reveal)
    }

    fn queue_search_reveal(&mut self, layout: &ProjectLayout, reveal: SearchReveal) {
        let opened = std::iter::once(&layout.root)
            .chain(layout.auxiliary_windows.iter().map(|window| &window.root))
            .find_map(|root| taide_native_ui::snapshot::active_tab(root, &layout.focused_pane))
            .filter(|tab| matches!(&tab.kind, TabKind::File { path } if *path == reveal.path));
        if let Some(tab) = opened {
            self.search_reveals.insert(
                tab.id.clone(),
                QueuedReveal {
                    reveal,
                    deadline: Instant::now() + SEARCH_REVEAL_TTL,
                },
            );
        }
    }

    fn replace_finished(
        &mut self,
        key: &MountKey,
        query: SearchQuery,
        replaced: Option<SearchReplaceResult>,
    ) {
        let streams = Arc::clone(&self.streams);
        let Some(slot) = self.slots.get_mut(key) else {
            return;
        };
        let Some(panel) = slot.search.as_mut().filter(|panel| panel.is_replacing()) else {
            return;
        };
        let Some(replaced) = replaced else {
            panel.replace_finished(&streams, None);
            return;
        };
        slot.rerun = panel.replace_finished(&streams, Some(query));
        self.replaced.push(replaced);
    }

    fn finish_search(
        &mut self,
        session: &search_stream::Session,
        generation: u64,
        result: AppResult<u32>,
    ) {
        let streams = &self.streams;
        let failure = self
            .slots
            .values_mut()
            .filter_map(|slot| slot.search.as_mut())
            .find(|panel| panel.running_session().as_ref() == Some(session))
            .and_then(|panel| panel.finish(streams, generation, result));
        if let Some(error) = failure {
            self.search_failures.push(error);
        }
    }

    pub fn sent_delete(&mut self, seq: u32, request: DeleteRequest) {
        self.pending.insert(
            seq,
            Pending::Delete {
                project: request.project,
                path: request.path,
            },
        );
    }

    pub fn request_delete(&mut self, request: DeleteRequest) {
        self.confirmation = Some(Confirmation::new(request));
    }

    pub fn show_delete(
        &mut self,
        context: &egui::Context,
        locale: &taide_model::locale::ResolvedLocale,
    ) -> Option<DeleteRequest> {
        let mut confirmation = self.confirmation.take()?;
        let output = confirmation.show(context, locale);
        match output.choice {
            Some(true) => Some(confirmation.request.clone()),
            Some(false) => None,
            None => {
                self.confirmation = Some(confirmation);
                None
            }
        }
    }

    /// Forgets a request that could not be sent; the caller reports the failure.
    pub fn failed(&mut self, request: &Request) {
        match request {
            Request::Rows { key } => {
                self.requested_rows.remove(key);
                if let Some(slot) = self.slots.get_mut(key) {
                    slot.is_stale = false;
                }
            }
            Request::Toggle { key, path } => self.toggle_finished(key.project(), path, None),
            Request::Refresh { key, settle, .. } => self.settle(key, settle.clone()),
            Request::Create { key, request } => self.entry_failed(
                key,
                EntryFailure::Create(request.clone(), remote_disconnected()),
            ),
            Request::Rename { key, request } => self.entry_failed(
                key,
                EntryFailure::Rename(request.clone(), remote_disconnected()),
            ),
            Request::SearchReplace { key, replace } => {
                self.replace_finished(key, replace.query.clone(), None);
            }
            Request::RecordSearches { .. } => {
                self.recent_searches.settle();
                self.settings_failures.push(remote_disconnected());
            }
            _ => {}
        }
    }

    /// Whether the rejection answering `seq` is a taken paste destination that the next unique
    /// name retries, which the original swallows (`paste-plan.ts` `pasteWithUniqueEntryName`).
    pub fn retries(&self, seq: u32, result: &Result<crate::ResponsePayload, Value>) -> bool {
        let (Some(Pending::Paste { attempt, .. }), Err(value)) = (self.pending.get(&seq), result)
        else {
            return false;
        };
        attempt + 1 < PASTE_ATTEMPT_LIMIT && is_destination_exists(&rejected_error(value))
    }

    pub fn response(&mut self, seq: u32, result: &Result<crate::ResponsePayload, Value>) -> bool {
        let Some(pending) = self.pending.remove(&seq) else {
            return false;
        };
        let succeeded = matches!(result, Ok(crate::ResponsePayload::Json(_)));
        let page = match result {
            Ok(crate::ResponsePayload::Json(value)) => {
                serde_json::from_value::<TreeRowPage>(value.clone()).ok()
            }
            _ => None,
        };
        match pending {
            Pending::Rows(key) => {
                self.requested_rows.remove(&key);
                match page {
                    Some(page) => self.accept_page(key.project(), page),
                    None => self.fail_tree(key.project()),
                }
            }
            Pending::Toggle { key, path } => {
                self.toggle_finished(key.project(), &path, page.as_ref());
                if let Some(page) = page {
                    self.accept_page(key.project(), page);
                }
            }
            Pending::Collapse(key) => {
                if let Some(page) = page {
                    self.accept_page(key.project(), page);
                }
            }
            Pending::Reveal { key, path, rename } => {
                if let Some(page) = page {
                    let project = key.project().clone();
                    let slot = self
                        .slots
                        .entry(key)
                        .or_insert_with(|| SlotState::new(&project));
                    slot.explorer.select_path(&page.rows, &path);
                    if rename && let Some(row) = page.rows.iter().find(|row| row.path == path) {
                        slot.explorer.start_rename(row);
                    }
                    self.accept_page(&project, page);
                }
            }
            Pending::Refresh { key, settle } => {
                if let Settle::Pasted { path, .. } = &settle {
                    self.follow_ups.push(Request::Reveal {
                        key: key.clone(),
                        path: path.clone(),
                        rename: false,
                    });
                }
                match (page, settle) {
                    (page, Settle::Next { dir, settle }) => {
                        if let Some(page) = page {
                            self.accept_page(key.project(), page);
                        }
                        self.follow_ups.push(Request::Refresh {
                            key,
                            dir,
                            settle: *settle,
                        });
                    }
                    (page, Settle::ReadRows) => {
                        if let Some(page) = page {
                            self.accept_page(key.project(), page);
                        }
                        self.follow_ups.push(Request::Rows { key });
                    }
                    (Some(page), settle) => {
                        self.accept_page(key.project(), page);
                        self.settle(&key, settle);
                    }
                    (None, Settle::Rows) => self.follow_ups.push(Request::Rows { key }),
                    (None, settle) => self.settle(&key, settle),
                }
            }
            Pending::Delete { project, path } if succeeded => {
                self.follow_ups.push(Request::LayoutChange {
                    project,
                    change: json!({"kind": "deleted", "path": path}),
                });
            }
            Pending::Create { key, request } => match result {
                Ok(_) => {
                    self.follow_ups.push(Request::Refresh {
                        key: key.clone(),
                        dir: request.parent.clone(),
                        settle: Settle::Created(request.clone()),
                    });
                    if request.kind == TreeEntryKind::File {
                        let title = request
                            .path
                            .rsplit('/')
                            .next()
                            .unwrap_or(request.path.as_str())
                            .to_owned();
                        self.follow_ups.push(Request::Open {
                            project: key.project().clone(),
                            path: request.path,
                            title,
                            preview: false,
                        });
                    }
                }
                Err(value) => {
                    self.entry_failed(&key, EntryFailure::Create(request, rejected_error(value)))
                }
            },
            Pending::Rename { key, request } => match result {
                Ok(_) => {
                    self.follow_ups.push(Request::LayoutChange {
                        project: key.project().clone(),
                        change: json!({"kind": "renamed", "from": request.from, "to": request.to}),
                    });
                    self.follow_ups.push(Request::Refresh {
                        key,
                        dir: parent_dir(&request.from).into(),
                        settle: Settle::Renamed(request),
                    });
                }
                Err(value) => {
                    self.entry_failed(&key, EntryFailure::Rename(request, rejected_error(value)))
                }
            },
            Pending::Paste {
                key,
                request,
                attempt,
            } => self.paste_finished(key, request, attempt, result),
            Pending::Search {
                session,
                generation,
            } => {
                let result = match result {
                    Ok(crate::ResponsePayload::Json(value)) => {
                        serde_json::from_value::<u32>(value.clone())
                            .map_err(|error| AppError::Internal(format!("search_run: {error}")))
                    }
                    Ok(crate::ResponsePayload::Binary(_)) => {
                        Err(AppError::Internal(SEARCH_RUN_BINARY.into()))
                    }
                    Err(value) => Err(serde_json::from_value::<AppError>(value.clone())
                        .unwrap_or_else(|_| AppError::Internal(SEARCH_RUN_REJECTED.into()))),
                };
                self.finish_search(&session, generation, result);
            }
            Pending::SearchReplace { key, query } => {
                let replaced = match result {
                    Ok(crate::ResponsePayload::Json(value)) => {
                        serde_json::from_value::<SearchReplaceResult>(value.clone()).ok()
                    }
                    _ => None,
                };
                if result.is_ok() && replaced.is_none() {
                    self.search_failures
                        .push(AppError::Internal(SEARCH_REPLACE_MALFORMED.into()));
                }
                self.replace_finished(&key, query, replaced);
            }
            Pending::SearchOpen(reveal) => {
                if let Ok(crate::ResponsePayload::Json(value)) = result
                    && let Ok(layout) = serde_json::from_value::<ProjectLayout>(value.clone())
                {
                    self.queue_search_reveal(&layout, reveal);
                }
            }
            Pending::RecentSearches => {
                self.recent_searches.settle();
                if let Err(value) = result {
                    self.settings_failures.push(rejected_error(value));
                }
            }
            Pending::Delete { .. } => {}
        }
        true
    }

    fn paste_finished(
        &mut self,
        key: MountKey,
        mut request: PasteRequest,
        attempt: u32,
        result: &Result<crate::ResponsePayload, Value>,
    ) {
        let Err(value) = result else {
            let path = paste_destination(&request);
            let clear_cut = request.entry.mode == ClipboardMode::Cut;
            let mut dirs = Vec::new();
            if clear_cut {
                self.follow_ups.push(Request::LayoutChange {
                    project: key.project().clone(),
                    change: json!({"kind": "renamed", "from": request.entry.path, "to": path}),
                });
                dirs.push(parent_dir(&request.entry.path).to_owned());
            }
            dirs.push(request.target);
            self.follow_ups.extend(refresh_in_turn(
                key,
                dirs,
                Settle::Pasted { path, clear_cut },
            ));
            return;
        };
        if attempt + 1 < PASTE_ATTEMPT_LIMIT && is_destination_exists(&rejected_error(value)) {
            request.sibling_names.insert(paste_name(&request));
            self.follow_ups.push(Request::Paste {
                key,
                request,
                attempt: attempt + 1,
            });
        }
    }

    fn accept_page(&mut self, project: &ProjectId, page: TreeRowPage) {
        for (_, slot) in self
            .slots
            .iter_mut()
            .filter(|(key, _)| key.project() == project)
        {
            slot.page = Some(page.clone());
            slot.is_tree_failed = false;
            slot.is_stale = false;
        }
    }

    fn fail_tree(&mut self, project: &ProjectId) {
        for (_, slot) in self
            .slots
            .iter_mut()
            .filter(|(key, _)| key.project() == project)
        {
            slot.is_tree_failed = true;
            slot.is_stale = false;
        }
    }

    fn toggle_finished(&mut self, project: &ProjectId, path: &str, page: Option<&TreeRowPage>) {
        for (_, slot) in self
            .slots
            .iter_mut()
            .filter(|(key, _)| key.project() == project)
        {
            slot.explorer.toggle_finished(path, page);
        }
    }

    fn settle(&mut self, key: &MountKey, settle: Settle) {
        if let Settle::Next { settle, .. } = settle {
            return self.settle(key, *settle);
        }
        let Some(slot) = self.slots.get_mut(key) else {
            return;
        };
        match settle {
            Settle::Quiet | Settle::Rows | Settle::ReadRows | Settle::Next { .. } => {}
            Settle::Created(request) => slot.explorer.create_finished(&request, Ok(())),
            Settle::Renamed(request) => slot.explorer.rename_finished(&request, Ok(())),
            Settle::Pasted { path, clear_cut } => {
                slot.explorer.paste_finished(clear_cut, Some(path));
            }
        }
    }

    fn entry_failed(&mut self, key: &MountKey, failure: EntryFailure) {
        if let Some(slot) = self.slots.get_mut(key) {
            slot.entry_failures.push(failure);
        }
    }

    pub fn take_follow_ups(&mut self) -> Vec<Request> {
        std::mem::take(&mut self.follow_ups)
    }

    /// The tree reads an `fs:changed` or `fs:rescan-required` event starts, keeping every shown
    /// page until its answer replaces it (`ipc-sync-provider.tsx` `syncTreeRowsForChangedDirs`),
    /// and the search cancels a `project:closed` event leaves behind.
    pub fn event(&mut self, name: &str, payload: &str) -> Vec<Request> {
        if name == PROJECT_CLOSED_EVENT {
            return serde_json::from_str::<ProjectClosed>(payload)
                .map(|closed| self.forget_project(&closed.project_id))
                .unwrap_or_default();
        }
        if name != FS_CHANGED_EVENT && name != FS_RESCAN_EVENT {
            return Vec::new();
        }
        let Ok(event) = serde_json::from_str::<FsEvent>(payload) else {
            return Vec::new();
        };
        let Some((key, slot)) = self
            .slots
            .iter()
            .find(|(key, _)| key.project() == &event.project_id)
        else {
            return Vec::new();
        };
        let dirs = match event.change {
            Some(change) if name == FS_CHANGED_EVENT => {
                if change.from_app && change.kind == FsChangeKind::Modified {
                    return Vec::new();
                }
                let mut dirs: Vec<String> = Vec::new();
                for path in &change.paths {
                    let dir = parent_dir(path);
                    if !dirs.iter().any(|known| known == dir) {
                        dirs.push(dir.to_owned());
                    }
                }
                dirs
            }
            _ => match (slot.explorer.root.as_deref(), slot.page.as_ref()) {
                (Some(root), Some(page)) if name == FS_RESCAN_EVENT => visible_dirs(root, page),
                _ => return vec![Request::Rows { key: key.clone() }],
            },
        };
        let last = if dirs.len() == 1 {
            Settle::Rows
        } else {
            Settle::ReadRows
        };
        refresh_in_turn(key.clone(), dirs, last)
            .into_iter()
            .collect()
    }

    /// Drops the closed project's slots so a reopen reads a fresh tree, and returns the cancel of
    /// each search they leave running (`ipc-sync-provider.tsx` `projectClosed`,
    /// `use-search-run.ts` unmount cancel).
    fn forget_project(&mut self, project: &ProjectId) -> Vec<Request> {
        self.requested_rows.retain(|key| key.project() != project);
        let closed: Vec<MountKey> = self
            .slots
            .keys()
            .filter(|key| key.project() == project)
            .cloned()
            .collect();
        let mut cancels = Vec::new();
        for key in closed {
            if let Some(session) = self
                .slots
                .remove(&key)
                .and_then(|slot| slot.search)
                .and_then(|panel| panel.running_session())
            {
                self.streams.forget(&session);
                cancels.push(Request::SearchCancel { session });
            }
        }
        cancels
    }

    /// Settles what the closed connection rejected and marks every page to be read again on its
    /// next pass (`use-remote-connection-revision.ts` refetch after a reconnect).
    pub fn disconnected(&mut self) {
        self.requested_rows.clear();
        self.search_channels.clear();
        for pending in std::mem::take(&mut self.pending).into_values() {
            match pending {
                Pending::Search {
                    session,
                    generation,
                } => self.finish_search(&session, generation, Err(remote_disconnected())),
                Pending::Toggle { key, path } => self.toggle_finished(key.project(), &path, None),
                Pending::Refresh { key, settle } => self.settle(&key, settle),
                Pending::Create { key, request } => {
                    self.entry_failed(&key, EntryFailure::Create(request, remote_disconnected()))
                }
                Pending::Rename { key, request } => {
                    self.entry_failed(&key, EntryFailure::Rename(request, remote_disconnected()))
                }
                Pending::SearchReplace { key, query } => self.replace_finished(&key, query, None),
                Pending::RecentSearches => {
                    self.recent_searches.settle();
                    self.settings_failures.push(remote_disconnected());
                }
                Pending::Rows(_)
                | Pending::Collapse(_)
                | Pending::Reveal { .. }
                | Pending::Delete { .. }
                | Pending::Paste { .. }
                | Pending::SearchOpen(_) => {}
            }
        }
        for slot in self.slots.values_mut() {
            slot.is_stale = true;
        }
        self.confirmation = None;
        self.follow_ups.clear();
    }

    pub fn page(&self, key: &MountKey) -> Option<&TreeRowPage> {
        self.slots.get(key)?.page.as_ref()
    }

    pub fn slot(&self, key: &MountKey) -> Option<&SlotState> {
        self.slots.get(key)
    }

    pub fn set_page(&mut self, key: MountKey, page: TreeRowPage) {
        let project = key.project().clone();
        let slot = self
            .slots
            .entry(key)
            .or_insert_with(|| SlotState::new(&project));
        slot.page = Some(page);
    }

    pub fn set_view(&mut self, project: &ProjectId, mount: ExplorerMount<'_>, view: View) {
        let key = MountKey::new(project, mount);
        let slot = self
            .slots
            .entry(key)
            .or_insert_with(|| SlotState::new(project));
        slot.sidebar.view = view;
    }

    pub fn open_search(
        &mut self,
        project: &ProjectId,
        mount: ExplorerMount<'_>,
        request: search_panel::Request,
    ) {
        let key = MountKey::new(project, mount);
        self.slots
            .entry(key)
            .or_insert_with(|| SlotState::new(project))
            .request_search(request);
    }
}

/// Moves `view`'s caret to the match and asks its next frame to scroll it into the center
/// (`reveal-registry.ts` `applyReveal`).
pub fn reveal_search_match(
    store: &mut EditorStore,
    view: ViewId,
    reveal: &SearchReveal,
) -> Result<(), EditorError> {
    let byte = taide_native_editor::editing::reveal_position(
        store,
        view,
        f64::from(reveal.line),
        f64::from(reveal.column),
    )?;
    store.request_selection_reveal(view, byte..byte, true)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FsEvent {
    project_id: ProjectId,
    #[serde(default)]
    change: Option<FsChange>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProjectClosed {
    project_id: ProjectId,
}

pub fn reveal(
    actions: &mut dyn crate::remote_surfaces::RemoteActions,
    key: MountKey,
    path: String,
    rename: bool,
) {
    let request = Request::Reveal {
        key: key.clone(),
        path,
        rename,
    };
    let call = request.call();
    if let Ok(seq) = actions.invoke(call.command, call.args)
        && let Some(ui) = actions.explorer_ui()
    {
        ui.sent(seq, request);
    }
}

pub fn ensure_rows(actions: &mut dyn crate::remote_surfaces::RemoteActions, key: MountKey) {
    let call = rows_call(&key);
    let Ok(seq) = actions.invoke(call.command, call.args) else {
        return;
    };
    if let Some(ui) = actions.explorer_ui() {
        ui.sent(seq, Request::Rows { key });
    }
}

pub fn set_view(
    actions: &mut dyn crate::remote_surfaces::RemoteActions,
    project: &ProjectId,
    mount: ExplorerMount<'_>,
    view: View,
) {
    if let Some(ui) = actions.explorer_ui() {
        ui.set_view(project, mount, view);
    }
}

pub fn open_search(
    actions: &mut dyn crate::remote_surfaces::RemoteActions,
    project: &ProjectId,
    mount: ExplorerMount<'_>,
    request: search_panel::Request,
) {
    if let Some(ui) = actions.explorer_ui() {
        ui.open_search(project, mount, request);
    }
}

pub fn reveal_call(project: &ProjectId, path: &str) -> Call {
    Call {
        command: "tree_reveal",
        args: json!({"projectId": project, "path": path}),
    }
}
