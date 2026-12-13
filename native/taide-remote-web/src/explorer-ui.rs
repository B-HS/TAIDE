use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use serde::Deserialize;
use serde_json::{Value, json};
use taide_model::error::{AppError, AppResult};
use taide_model::ids::{ProjectId, ShellSlotId};
use taide_model::search::SearchFileMatches;
use taide_model::tree::{TreeEntryKind, TreeRowPage};
use taide_native_ui::delete_dialog::{Confirmation, Request as DeleteRequest};
use taide_native_ui::explorer::{
    Appearance, CreateRequest, Explorer, PasteRequest, RenameRequest, unique_name,
};
use taide_native_ui::icons::glyphs::Icons;
use taide_native_ui::navigation_icons::Icons as NavigationIcons;
use taide_native_ui::search_panel;
use taide_native_ui::search_stream::{self, Streams};
use taide_native_ui::shell::ExplorerMount;
use taide_native_ui::symbol_outline::Appearance as SymbolAppearance;
use taide_native_ui::symbol_sidebar::{Sidebar, View};

use crate::channels::{ChannelEvent, ChannelId, ChannelMessage, ChannelRegistry};
use crate::shell::Call;

const TREE_OFFSET: u32 = 0;
const SEARCH_RUN_REJECTED: &str = "search_run was rejected";
const SEARCH_RUN_BINARY: &str = "search_run returned a binary payload";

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
    },
    Collapse {
        key: MountKey,
    },
    Reveal {
        key: MountKey,
        path: String,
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
        project: ProjectId,
        replace: search_panel::Replace,
    },
    SearchEditor {
        project: ProjectId,
        query: taide_model::search::SearchQuery,
    },
    SearchOpen {
        project: ProjectId,
        path: String,
        title: String,
    },
    Open {
        project: ProjectId,
        path: String,
        title: String,
        preview: bool,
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
            Self::Refresh { key, dir } => Call {
                command: "tree_refresh",
                args: json!({"projectId": key.project(), "dir": dir}),
            },
            Self::Collapse { key } => Call {
                command: "tree_collapse_all",
                args: json!({"projectId": key.project()}),
            },
            Self::Reveal { key, path } => Call {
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
            Self::Paste { key: _, request } => {
                let desired = request.entry.path.rsplit('/').next().unwrap_or_default();
                let name = unique_name(
                    desired,
                    &request.sibling_names,
                    &request.conflict_suffix,
                    request.entry.kind,
                );
                let dir = request.target.strip_suffix('/').unwrap_or(&request.target);
                let to = if dir.is_empty() {
                    format!("/{name}")
                } else {
                    format!("{dir}/{name}")
                };
                Call {
                    command: "file_copy",
                    args: json!({"from": request.entry.path, "to": to}),
                }
            }
            Self::LayoutChange { project, change } => Call {
                command: "layout_apply_path_change",
                args: json!({"projectId": project, "change": change}),
            },
            Self::SearchCancel { session } => Call {
                command: "search_cancel",
                args: json!({"owner": session.owner, "sessionId": session.id}),
            },
            Self::SearchReplace { project, replace } => Call {
                command: "search_replace",
                args: json!({
                    "projectId": project,
                    "query": replace.query,
                    "replacement": replace.replacement,
                    "paths": replace.paths,
                }),
            },
            Self::SearchEditor { project, query } => Call {
                command: "layout_open_tab",
                args: json!({
                    "projectId": project,
                    "kind": {"kind": "searchEditor", "query": query},
                    "title": "Search",
                    "target": Value::Null,
                    "preview": false,
                }),
            },
            Self::SearchOpen {
                project,
                path,
                title,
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
        }
    }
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
    key: Option<MountKey>,
}

impl ExplorerFrame {
    pub fn empty() -> Self {
        Self {
            slot: None,
            streams: Arc::new(Streams::default()),
            requests: Vec::new(),
            key: None,
        }
    }

    pub fn push(&mut self, request: Request) {
        self.requests.push(request);
    }
}

enum Pending {
    Page(MountKey),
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
    },
    Search {
        session: search_stream::Session,
        generation: u64,
    },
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
        let mut slot = self.slots.remove(&key).unwrap_or_else(|| SlotState {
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
        });
        slot.appearance = appearance;
        slot.symbol_appearance = symbol_appearance;
        let mut frame = ExplorerFrame {
            slot: Some(slot),
            streams: Arc::clone(&self.streams),
            requests: Vec::new(),
            key: Some(key.clone()),
        };
        let has_page = frame.slot.as_ref().is_some_and(|slot| slot.page.is_some());
        if !has_page && self.requested_rows.insert(key.clone()) {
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
        match request {
            Request::Rows { key } | Request::Reveal { key, .. } => {
                self.pending.insert(seq, Pending::Page(key));
            }
            Request::Create { key, request } => {
                self.pending.insert(seq, Pending::Create { key, request });
            }
            Request::Rename { key, request } => {
                self.pending.insert(seq, Pending::Rename { key, request });
            }
            Request::Paste { key, request } => {
                self.pending.insert(seq, Pending::Paste { key, request });
            }
            Request::Delete { .. }
            | Request::LayoutChange { .. }
            | Request::SearchRun { .. }
            | Request::SearchCancel { .. }
            | Request::SearchReplace { .. }
            | Request::SearchEditor { .. }
            | Request::SearchOpen { .. }
            | Request::Open { .. }
            | Request::Toggle { .. }
            | Request::Refresh { .. }
            | Request::Collapse { .. } => {}
        }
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
        if let Request::Rows { key } = request {
            self.requested_rows.remove(key);
        }
    }

    pub fn response(&mut self, seq: u32, result: &Result<crate::ResponsePayload, Value>) -> bool {
        let Some(pending) = self.pending.remove(&seq) else {
            return false;
        };
        let succeeded = matches!(result, Ok(crate::ResponsePayload::Json(_)));
        match pending {
            Pending::Page(key) => {
                self.requested_rows.remove(&key);
                if let Ok(crate::ResponsePayload::Json(value)) = result
                    && let Ok(page) = serde_json::from_value::<TreeRowPage>(value.clone())
                    && let Some(slot) = self.slots.get_mut(&key)
                {
                    slot.page = Some(page);
                }
            }
            Pending::Delete { project, path } if succeeded => {
                self.follow_ups.push(Request::LayoutChange {
                    project,
                    change: json!({"kind": "deleted", "path": path}),
                });
            }
            Pending::Create { key, request } if succeeded => {
                self.follow_ups.push(Request::Refresh {
                    key: key.clone(),
                    dir: request.parent.clone(),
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
            Pending::Rename { key, request } if succeeded => {
                self.follow_ups.push(Request::LayoutChange {
                    project: key.project().clone(),
                    change: json!({"kind": "renamed", "from": request.from, "to": request.to}),
                });
                self.follow_ups.push(Request::Refresh {
                    key,
                    dir: taide_native_ui::explorer::parent_dir(&request.from).into(),
                });
            }
            Pending::Paste { key, request } if succeeded => {
                self.follow_ups.push(Request::Refresh {
                    key,
                    dir: request.target,
                });
            }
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
            Pending::Delete { .. }
            | Pending::Create { .. }
            | Pending::Rename { .. }
            | Pending::Paste { .. } => {}
        }
        true
    }

    pub fn take_follow_ups(&mut self) -> Vec<Request> {
        std::mem::take(&mut self.follow_ups)
    }

    pub fn invalidate_project(&mut self, project: &ProjectId) -> Vec<(MountKey, Call)> {
        let keys: Vec<_> = self
            .slots
            .keys()
            .filter(|key| key.project() == project)
            .cloned()
            .collect();
        for key in &keys {
            if let Some(slot) = self.slots.get_mut(key) {
                slot.page = None;
            }
            self.requested_rows.insert(key.clone());
        }
        self.pending.retain(|_, pending| match pending {
            Pending::Page(key) => !keys.contains(key),
            Pending::Delete { .. }
            | Pending::Create { .. }
            | Pending::Rename { .. }
            | Pending::Paste { .. }
            | Pending::Search { .. } => true,
        });
        keys.into_iter()
            .map(|key| (key.clone(), rows_call(&key)))
            .collect()
    }

    pub fn event(&mut self, name: &str, payload: &str) -> Vec<(MountKey, Call)> {
        if name != "fs:changed" && name != "fs:rescan-required" {
            return Vec::new();
        }
        let Ok(event) = serde_json::from_str::<FsEvent>(payload) else {
            return Vec::new();
        };
        self.invalidate_project(&event.project_id)
    }

    pub fn disconnected(&mut self) {
        self.requested_rows.clear();
        self.search_channels.clear();
        for pending in std::mem::take(&mut self.pending).into_values() {
            if let Pending::Search {
                session,
                generation,
            } = pending
            {
                let error = crate::remote_surfaces::remote_disconnected();
                self.finish_search(&session, generation, Err(error));
            }
        }
        self.confirmation = None;
        self.follow_ups.clear();
    }

    pub fn page(&self, key: &MountKey) -> Option<&TreeRowPage> {
        self.slots.get(key)?.page.as_ref()
    }

    pub fn set_page(&mut self, key: MountKey, page: TreeRowPage) {
        let project = key.project().clone();
        let slot = self.slots.entry(key).or_insert_with(|| SlotState {
            explorer: Explorer::default(),
            sidebar: Sidebar::new(&project),
            mount: ShellSlotId::new(),
            search: None,
            search_request: None,
            search_nonce: 0,
            icons: None,
            nav_icons: None,
            page: None,
            appearance: None,
            symbol_appearance: None,
        });
        slot.page = Some(page);
    }

    pub fn set_view(&mut self, project: &ProjectId, mount: ExplorerMount<'_>, view: View) {
        let key = MountKey::new(project, mount);
        let slot = self.slots.entry(key).or_insert_with(|| SlotState {
            explorer: Explorer::default(),
            sidebar: Sidebar::new(project),
            mount: ShellSlotId::new(),
            search: None,
            search_request: None,
            search_nonce: 0,
            icons: None,
            nav_icons: None,
            page: None,
            appearance: None,
            symbol_appearance: None,
        });
        slot.sidebar.view = view;
    }

    pub fn open_search(&mut self, project: &ProjectId, mount: ExplorerMount<'_>, _replace: bool) {
        let key = MountKey::new(project, mount);
        let slot = self.slots.entry(key).or_insert_with(|| SlotState {
            explorer: Explorer::default(),
            sidebar: Sidebar::new(project),
            mount: ShellSlotId::new(),
            search: None,
            search_request: None,
            search_nonce: 0,
            icons: None,
            nav_icons: None,
            page: None,
            appearance: None,
            symbol_appearance: None,
        });
        slot.sidebar.view = View::Search;
        slot.search_nonce = slot.search_nonce.saturating_add(1);
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FsEvent {
    project_id: ProjectId,
}

pub fn reveal(
    actions: &mut dyn crate::remote_surfaces::RemoteActions,
    key: MountKey,
    path: String,
) {
    let request = Request::Reveal {
        key: key.clone(),
        path,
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
    replace: bool,
) {
    if let Some(ui) = actions.explorer_ui() {
        ui.open_search(project, mount, replace);
    }
}

pub fn reveal_call(project: &ProjectId, path: &str) -> Call {
    Call {
        command: "tree_reveal",
        args: json!({"projectId": project, "path": path}),
    }
}
