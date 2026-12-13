use std::collections::{BTreeSet, HashMap};

use egui::{Context, Sense, Ui};
use serde::Deserialize;
use serde_json::{Value, json};
use taide_model::{
    agent::DetectedAgent,
    error::{AppError, AppResult},
    ide::{IdeDiagnostic, IdeDiffOutcome, IdeSelectionInput, IdeStatus},
    ids::{PaneId, ProjectId},
    layout::{PaneNode, ProjectLayout, Tab, TabKind},
    locale::ResolvedLocale,
    task::Task,
    terminal::PtyAttachResult,
};
use taide_native_terminal_emulator::{Limits, Size, TerminalCore};
use taide_native_ui::intents::terminal_agent::Intent;
use taide_native_ui::snapshot::ShellSnapshot;
use taide_native_ui::terminal_surface::{
    Appearance, InputState, StatusKind, color32, encode_events, show_grid, terminal_size,
};
use taide_native_ui::{ui_button, ui_tokens::Tokens};

use crate::channels::{ChannelEvent, ChannelId, ChannelMessage, ChannelSubscription};
use crate::files::{FileEvent, FileViews};
use crate::remote_surfaces::{RemoteActions, Strings, rejected_error, remote_disconnected};
use crate::{InvokeError, ResponsePayload};

pub const DEFAULT_HISTORY: usize = 1_000;

pub trait Ports {
    fn invoke(&mut self, command: &str, args: Value) -> Result<u32, InvokeError>;
    fn open_channel(&mut self) -> Option<ChannelSubscription>;
    fn drain_channel(&mut self, id: ChannelId) -> Vec<ChannelEvent>;
    fn close_channel(&mut self, id: ChannelId);
    fn locale(&self) -> Option<&ResolvedLocale>;
    fn auto_open_diff(&self) -> Option<bool>;
}

#[cfg(target_arch = "wasm32")]
impl Ports for crate::browser_workbench::BrowserWorkbench {
    fn invoke(&mut self, command: &str, args: Value) -> Result<u32, InvokeError> {
        crate::browser_workbench::BrowserWorkbench::invoke(self, command, args)
    }

    fn open_channel(&mut self) -> Option<ChannelSubscription> {
        self.shell_mut().open_channel()
    }

    fn drain_channel(&mut self, id: ChannelId) -> Vec<ChannelEvent> {
        self.shell_mut().drain_channel(id)
    }

    fn close_channel(&mut self, id: ChannelId) {
        let _ = self.shell_mut().close_channel(id);
    }

    fn locale(&self) -> Option<&ResolvedLocale> {
        self.presentation().locale()
    }

    fn auto_open_diff(&self) -> Option<bool> {
        self.shell()
            .state()
            .settings()
            .map(|settings| settings.ide_auto_open_diff)
    }
}

pub struct ShowRequest<'a> {
    pub project: &'a ProjectId,
    pub pane: &'a PaneId,
    pub tab: &'a Tab,
    pub history: usize,
    pub default_cwd: Option<&'a str>,
}

pub struct OpenRequest<'a> {
    pub tab: &'a str,
    pub project: &'a ProjectId,
    pub pane: &'a PaneId,
    pub cwd: Option<&'a str>,
    pub session_id: &'a str,
    pub columns: u16,
    pub rows: u16,
    pub history: usize,
}

#[derive(Default)]
pub struct State {
    sessions: HashMap<String, Session>,
    pending: HashMap<u32, Pending>,
    agents: HashMap<ProjectId, Vec<DetectedAgent>>,
    tasks: HashMap<ProjectId, Vec<Task>>,
    ide_status: Option<IdeStatus>,
    ide_saves: Vec<SaveRequest>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AgentStateEvent {
    project_id: ProjectId,
    agents: Vec<DetectedAgent>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct IdeStatusEvent {
    status: IdeStatus,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TerminalExitedEvent {
    session_id: String,
    code: Option<i32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DiffRequest {
    request_id: String,
    project_id: ProjectId,
    new_path: String,
    tab_name: String,
}

/// An `ide:save-requested` event the browser answers like the original `ideSaveRequested`.
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveRequest {
    pub request_id: String,
    pub project_id: ProjectId,
    pub path: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum IdeDocument {
    Missing,
    ReadOnly,
    Writable,
}

fn has_dirty_file_tab(layout: &ProjectLayout, path: &str) -> bool {
    std::iter::once(&layout.root)
        .chain(layout.auxiliary_windows.iter().map(|window| &window.root))
        .find_map(|root| file_tab(root, path))
        .is_some_and(|tab| tab.dirty)
}

fn file_tab<'a>(node: &'a PaneNode, path: &str) -> Option<&'a Tab> {
    match node {
        PaneNode::Leaf { tabs, .. } => tabs
            .iter()
            .find(|tab| matches!(&tab.kind, TabKind::File { path: open } if open == path)),
        PaneNode::Split { children, .. } => children.iter().find_map(|child| file_tab(child, path)),
    }
}

const PENDING_INPUT_UNITS: usize = 4096;
const TERMINAL_FOCUS_LOCK: egui::EventFilter = egui::EventFilter {
    tab: true,
    horizontal_arrows: true,
    vertical_arrows: true,
    escape: true,
};
const NON_CHARACTER_KEYS: [egui::Key; 15] = [
    egui::Key::Backspace,
    egui::Key::Tab,
    egui::Key::Enter,
    egui::Key::Escape,
    egui::Key::Space,
    egui::Key::PageUp,
    egui::Key::PageDown,
    egui::Key::End,
    egui::Key::Home,
    egui::Key::ArrowLeft,
    egui::Key::ArrowUp,
    egui::Key::ArrowRight,
    egui::Key::ArrowDown,
    egui::Key::Insert,
    egui::Key::Delete,
];
const STATUS_HEIGHT: f32 = 64.0;
const STATUS_TEXT_SIZE: f32 = 14.0;
const STATUS_GAP: f32 = 8.0;
const RESTART_KEY: &str = "terminal.restart";
const PROCESS_EXITED_KEY: &str = "terminal.processExited";
const CHANNEL_EXHAUSTED: &str = "terminal channel capacity is exhausted";
const SPAWN_ID_INVALID: &str = "pty_spawn returned a non-string session id";
const SPAWN_BINARY: &str = "pty_spawn returned a binary payload";
const ATTACH_BINARY: &str = "pty_attach returned a binary payload";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AttachState {
    NotAttempted,
    Pending,
    Attached,
    Failed,
    Ended,
}

#[derive(Debug)]
enum Status {
    Failed(AppError),
    Exited(Option<i32>),
}

struct Session {
    session_id: String,
    persisted: String,
    core: TerminalCore,
    history: usize,
    channel: Option<ChannelId>,
    subscription: Option<u32>,
    size: Size,
    attach: AttachState,
    status: Option<Status>,
    input: InputState,
    pending_input: String,
}

impl Session {
    fn new(session_id: &str, size: Size, history: usize) -> AppResult<Self> {
        let history = history.max(1);
        Ok(Self {
            session_id: session_id.to_owned(),
            persisted: session_id.to_owned(),
            core: TerminalCore::new(size, history, Limits::default())?,
            history,
            channel: None,
            subscription: None,
            size,
            attach: AttachState::NotAttempted,
            status: None,
            input: InputState::default(),
            pending_input: String::new(),
        })
    }

    fn reset_core(&mut self) {
        self.input.clear();
        match TerminalCore::new(self.size, self.history, Limits::default()) {
            Ok(core) => self.core = core,
            Err(_) => self.retire(),
        }
    }

    fn retire(&mut self) {
        self.status.get_or_insert(Status::Exited(None));
    }

    fn feed(&mut self, bytes: &[u8]) {
        for chunk in bytes.chunks(self.core.feed_limit()) {
            if self.core.advance(chunk).is_err() {
                self.retire();
                return;
            }
        }
    }

    fn flush_sync_if_due(&mut self, now: impl Fn() -> std::time::Instant) {
        let is_due = self
            .core
            .sync_deadline()
            .is_some_and(|deadline| deadline <= now());
        if is_due && self.core.flush_sync().is_err() {
            self.retire();
        }
    }
}

enum Pending {
    Spawn {
        tab: String,
        closed: bool,
        channel: ChannelId,
        size: Size,
    },
    Attach {
        tab: String,
        session_id: String,
        closed: bool,
    },
    Agents {
        project: ProjectId,
    },
    Tasks {
        project: ProjectId,
    },
    IdeStatus,
}

impl State {
    pub fn show(
        &mut self,
        ui: &mut Ui,
        ports: &mut impl Ports,
        appearance: &Appearance,
        request: ShowRequest<'_>,
    ) -> bool {
        let TabKind::Terminal { session_id, cwd } = &request.tab.kind else {
            return false;
        };
        let key = request.tab.id.to_string();
        let cwd = cwd.as_deref().or(request.default_cwd);
        let cell = appearance.cell_size(ui);
        let available = ui.available_rect_before_wrap();
        let (columns, rows) = terminal_size(available, cell);
        self.ensure(
            ports,
            OpenRequest {
                tab: &key,
                project: request.project,
                pane: request.pane,
                cwd,
                session_id,
                columns,
                rows,
                history: request.history,
            },
        );
        let Some(session) = self.sessions.get_mut(&key) else {
            return false;
        };
        let size = Size { columns, rows };
        let is_resized = session.size != size;
        if is_resized {
            let _ = session.core.resize(size);
            session.size = size;
        }
        if let Some(status) = &session.status {
            let (message, kind) = status_message(ports.locale(), status);
            let restart = catalog_text(ports.locale(), RESTART_KEY);
            let (rect, _) = ui.allocate_exact_size(available.size(), Sense::hover());
            if show_status(ui, rect, appearance, &message, &restart, kind) {
                self.restart(ports, &key, request.project, cwd);
            }
            return true;
        }
        if is_resized && !session.session_id.is_empty() {
            send_resize(ports, &session.session_id, size);
        }
        let (rect, response) = ui.allocate_exact_size(available.size(), Sense::click());
        if response.clicked() {
            response.request_focus();
        }
        let focused = response.has_focus();
        let writes = if focused {
            ui.memory_mut(|memory| memory.set_focus_lock_filter(response.id, TERMINAL_FOCUS_LOCK));
            let is_windows = ui.ctx().os() == egui::os::OperatingSystem::Windows;
            let events: Vec<egui::Event> = ui.input(|input| {
                input
                    .events
                    .iter()
                    .filter(|event| !(is_windows && is_third_level_shift(event)))
                    .cloned()
                    .collect()
            });
            encode_events(&session.core, &mut session.input, &events)
        } else {
            session.input.clear();
            Vec::new()
        };
        if show_grid(
            ui,
            rect,
            &session.core,
            appearance,
            focused,
            session.input.preedit(),
        )
        .is_err()
        {
            session.retire();
        }
        for bytes in writes {
            self.write(ports, &key, &bytes);
        }
        ui.ctx().request_repaint();
        true
    }

    pub fn ensure(&mut self, ports: &mut impl Ports, request: OpenRequest<'_>) {
        let OpenRequest {
            tab,
            project,
            pane: _,
            cwd,
            session_id,
            columns,
            rows,
            history,
        } = request;
        if !self.sessions.contains_key(tab) {
            let size = Size { columns, rows };
            let Ok(session) = Session::new(session_id, size, history) else {
                return;
            };
            self.sessions.insert(tab.to_owned(), session);
            if session_id.is_empty() {
                self.spawn(ports, tab, project, cwd);
            } else {
                self.ready(ports, tab);
            }
            return;
        }
        self.follow_persisted(ports, tab, session_id);
        let needs_attach = self.sessions.get(tab).is_some_and(|session| {
            session.attach == AttachState::NotAttempted
                && session.channel.is_none()
                && session.status.is_none()
                && !session.session_id.is_empty()
        });
        if needs_attach {
            self.ready(ports, tab);
        }
    }

    fn follow_persisted(&mut self, ports: &mut impl Ports, tab: &str, session_id: &str) {
        let Some(session) = self.sessions.get_mut(tab) else {
            return;
        };
        if session.persisted == session_id {
            return;
        }
        session.persisted = session_id.to_owned();
        if session_id.is_empty() || session.session_id == session_id {
            return;
        }
        let prior = std::mem::replace(&mut session.session_id, session_id.to_owned());
        if let Some(subscription) = session.subscription.take() {
            let _ = ports.invoke(
                "pty_detach",
                json!({"sessionId": prior, "subscriptionId": subscription}),
            );
        }
        if let Some(channel) = session.channel.take() {
            ports.close_channel(channel);
        }
        session.attach = AttachState::NotAttempted;
        session.status = None;
        session.pending_input.clear();
        session.reset_core();
        self.abandon_pending(tab);
    }

    fn abandon_pending(&mut self, tab: &str) {
        for pending in self.pending.values_mut() {
            if let Pending::Spawn {
                tab: pending_tab,
                closed,
                ..
            }
            | Pending::Attach {
                tab: pending_tab,
                closed,
                ..
            } = pending
                && pending_tab == tab
            {
                *closed = true;
            }
        }
    }

    fn restart(
        &mut self,
        ports: &mut impl Ports,
        tab: &str,
        project: &ProjectId,
        cwd: Option<&str>,
    ) {
        self.abandon_pending(tab);
        let Some(session) = self.sessions.get_mut(tab) else {
            return;
        };
        let prior = std::mem::take(&mut session.session_id);
        if let Some(subscription) = session.subscription.take() {
            let _ = ports.invoke(
                "pty_detach",
                json!({"sessionId": prior, "subscriptionId": subscription}),
            );
        }
        if let Some(channel) = session.channel.take() {
            ports.close_channel(channel);
        }
        session.attach = AttachState::NotAttempted;
        session.status = None;
        session.pending_input.clear();
        session.reset_core();
        if session.status.is_some() {
            return;
        }
        self.spawn(ports, tab, project, cwd);
    }

    fn spawn(&mut self, ports: &mut impl Ports, tab: &str, project: &ProjectId, cwd: Option<&str>) {
        let Some(size) = self.sessions.get(tab).map(|session| session.size) else {
            return;
        };
        let Some(channel) = ports.open_channel() else {
            self.fail(tab, AppError::Internal(CHANNEL_EXHAUSTED.into()));
            return;
        };
        let args = json!({
            "opts": {
                "projectId": project,
                "cwd": cwd.unwrap_or_default(),
                "shell": Value::Null,
                "cols": size.columns,
                "rows": size.rows,
                "scrollbackBytes": Value::Null,
            },
            "onData": channel.argument(),
        });
        match ports.invoke("pty_spawn", args) {
            Ok(seq) => {
                if let Some(session) = self.sessions.get_mut(tab) {
                    session.attach = AttachState::Pending;
                }
                self.pending.insert(
                    seq,
                    Pending::Spawn {
                        tab: tab.into(),
                        closed: false,
                        channel: channel.id(),
                        size,
                    },
                );
            }
            Err(error) => {
                ports.close_channel(channel.id());
                self.fail(tab, invoke_error("pty_spawn", &error));
            }
        }
    }

    fn ready(&mut self, ports: &mut impl Ports, tab: &str) {
        let Some(session) = self.sessions.get(tab) else {
            return;
        };
        if session.session_id.is_empty() {
            return;
        }
        send_resize(ports, &session.session_id, session.size);
        self.attach(ports, tab);
    }

    fn attach(&mut self, ports: &mut impl Ports, tab: &str) {
        let Some(session_id) = self
            .sessions
            .get(tab)
            .map(|session| session.session_id.clone())
        else {
            return;
        };
        if session_id.is_empty() {
            return;
        }
        let Some(channel) = ports.open_channel() else {
            self.fail(tab, AppError::Internal(CHANNEL_EXHAUSTED.into()));
            return;
        };
        if let Some(session) = self.sessions.get_mut(tab) {
            session.attach = AttachState::Pending;
        }
        let args = json!({"sessionId": session_id, "onData": channel.argument()});
        match ports.invoke("pty_attach", args) {
            Ok(seq) => {
                if let Some(session) = self.sessions.get_mut(tab) {
                    session.channel = Some(channel.id());
                }
                self.pending.insert(
                    seq,
                    Pending::Attach {
                        tab: tab.into(),
                        session_id,
                        closed: false,
                    },
                );
            }
            Err(error) => {
                ports.close_channel(channel.id());
                self.fail(tab, invoke_error("pty_attach", &error));
            }
        }
    }

    pub fn response(
        &mut self,
        seq: u32,
        result: &Result<ResponsePayload, Value>,
        ports: &mut impl Ports,
    ) -> bool {
        let Some(pending) = self.pending.remove(&seq) else {
            return false;
        };
        match pending {
            Pending::Spawn {
                tab,
                closed,
                channel,
                size,
            } => {
                ports.close_channel(channel);
                if closed {
                    if let Ok(ResponsePayload::Json(value)) = result
                        && let Some(session_id) = value.as_str()
                    {
                        let _ = ports.invoke("pty_kill", json!({"sessionId": session_id}));
                    }
                    return true;
                }
                match result {
                    Ok(ResponsePayload::Json(value)) => {
                        let Some(session_id) = value.as_str() else {
                            self.fail(&tab, AppError::Internal(SPAWN_ID_INVALID.into()));
                            return true;
                        };
                        let latest = self.sessions.get_mut(&tab).map(|session| {
                            session.session_id = session_id.to_owned();
                            session.size
                        });
                        let _ = ports.invoke(
                            "layout_set_terminal_session",
                            json!({"tabId": tab, "sessionId": session_id}),
                        );
                        if let Some(latest) = latest
                            && latest != size
                        {
                            send_resize(ports, session_id, latest);
                        }
                        self.attach(ports, &tab);
                        let pending = self
                            .sessions
                            .get_mut(&tab)
                            .map(|session| std::mem::take(&mut session.pending_input))
                            .unwrap_or_default();
                        if !pending.is_empty() {
                            self.write(ports, &tab, pending.as_bytes());
                        }
                    }
                    Ok(ResponsePayload::Binary(_)) => {
                        self.fail(&tab, AppError::Internal(SPAWN_BINARY.into()));
                    }
                    Err(value) => self.fail(&tab, rejected_error(value)),
                }
            }
            Pending::Attach {
                session_id,
                closed: true,
                ..
            } => {
                if let Ok(ResponsePayload::Json(value)) = result
                    && let Ok(attached) = serde_json::from_value::<PtyAttachResult>(value.clone())
                {
                    let _ = ports.invoke(
                        "pty_detach",
                        json!({"sessionId": session_id, "subscriptionId": attached.subscription_id}),
                    );
                }
            }
            Pending::Attach { tab, .. } => match result {
                Ok(ResponsePayload::Json(value)) => {
                    match serde_json::from_value::<PtyAttachResult>(value.clone()) {
                        Ok(attached) => {
                            if let Some(session) = self.sessions.get_mut(&tab) {
                                session.subscription = Some(attached.subscription_id);
                                session.attach = AttachState::Attached;
                            }
                        }
                        Err(error) => {
                            self.fail_attach(ports, &tab, AppError::Internal(error.to_string()));
                        }
                    }
                }
                Ok(ResponsePayload::Binary(_)) => {
                    self.fail_attach(ports, &tab, AppError::Internal(ATTACH_BINARY.into()));
                }
                Err(value) => self.fail_attach(ports, &tab, rejected_error(value)),
            },
            Pending::Agents { project } => {
                if let Ok(ResponsePayload::Json(value)) = result
                    && let Ok(agents) = serde_json::from_value::<Vec<DetectedAgent>>(value.clone())
                {
                    self.agents.insert(project, agents);
                }
            }
            Pending::Tasks { project } => {
                if let Ok(ResponsePayload::Json(value)) = result
                    && let Ok(tasks) = serde_json::from_value::<Vec<Task>>(value.clone())
                {
                    self.tasks.insert(project, tasks);
                }
            }
            Pending::IdeStatus => {
                if let Ok(ResponsePayload::Json(value)) = result
                    && let Ok(status) = serde_json::from_value::<IdeStatus>(value.clone())
                {
                    self.ide_status = Some(status);
                }
            }
        }
        true
    }

    fn save_requested(
        &mut self,
        ports: &mut impl Ports,
        request: SaveRequest,
        is_tab_dirty: bool,
        document: IdeDocument,
    ) -> Option<SaveRequest> {
        let saved = match (is_tab_dirty, document) {
            (false, _) => true,
            (true, IdeDocument::Writable) => return Some(request),
            (true, IdeDocument::Missing | IdeDocument::ReadOnly) => false,
        };
        self.resolve_save(ports, &request.request_id, saved);
        None
    }

    /// Answers an `ide:save-requested` event like the original `ideSaveRequested`
    /// (`ide-sync-provider.tsx` 70-129): no file tab or a clean one answers `true`, a dirty tab
    /// without a writable browser buffer answers `false`, and a dirty writable buffer is saved
    /// with `file_save` first and answered by [`State::save_finished`].
    pub fn answer_save(
        &mut self,
        ports: &mut impl Ports,
        files: &mut FileViews,
        layout: Option<&ProjectLayout>,
        request: SaveRequest,
    ) {
        let is_tab_dirty = layout.is_some_and(|layout| has_dirty_file_tab(layout, &request.path));
        let view = files.view_for_path(&request.path).map(|(_, view)| view);
        let document = view
            .and_then(|view| files.store().views().get(view))
            .and_then(|owner| files.store().documents().snapshot(owner.document).ok())
            .map_or(IdeDocument::Missing, |snapshot| {
                match snapshot.metadata.read_only {
                    true => IdeDocument::ReadOnly,
                    false => IdeDocument::Writable,
                }
            });
        let Some(request) = self.save_requested(ports, request, is_tab_dirty, document) else {
            return;
        };
        let sent = view
            .and_then(|view| files.prepare_save(view).ok().flatten())
            .and_then(|save| {
                let call = save.call();
                let seq = ports.invoke(call.command, call.args).ok()?;
                files.save_sent(save, seq);
                Some(())
            });
        match sent {
            Some(()) => self.ide_saves.push(request),
            None => self.resolve_save(ports, &request.request_id, false),
        }
    }

    /// Answers the save requests that waited on the `file_save` reply this event reports, and
    /// returns whether any request was waiting on it.
    pub fn save_finished(&mut self, ports: &mut impl Ports, event: &FileEvent) -> bool {
        let FileEvent::SaveFinished { path, result, .. } = event else {
            return false;
        };
        let (settled, waiting) = std::mem::take(&mut self.ide_saves)
            .into_iter()
            .partition::<Vec<_>, _>(|request| request.path == *path);
        self.ide_saves = waiting;
        let has_settled = !settled.is_empty();
        for request in settled {
            self.resolve_save(ports, &request.request_id, result.is_ok());
        }
        has_settled
    }

    pub fn event(
        &mut self,
        ports: &mut impl Ports,
        name: &str,
        payload: &str,
    ) -> Option<SaveRequest> {
        let Ok(value) = serde_json::from_str::<Value>(payload) else {
            return None;
        };
        match name {
            "agent:state-changed" => {
                if let Ok(event) = serde_json::from_value::<AgentStateEvent>(value) {
                    self.agents.insert(event.project_id, event.agents);
                }
            }
            "ide:status-changed" => {
                if let Ok(event) = serde_json::from_value::<IdeStatusEvent>(value) {
                    self.ide_status = Some(event.status);
                }
            }
            "ide:diff-requested" => {
                if let Ok(request) = serde_json::from_value::<DiffRequest>(value) {
                    self.diff_requested(ports, request);
                }
            }
            "ide:save-requested" => {
                return serde_json::from_value::<SaveRequest>(value).ok();
            }
            "terminal:exited" => {
                if let Ok(exited) = serde_json::from_value::<TerminalExitedEvent>(value) {
                    for session in self.sessions.values_mut() {
                        if session.session_id == exited.session_id {
                            session.status.get_or_insert(Status::Exited(exited.code));
                        }
                    }
                }
            }
            _ => {}
        }
        None
    }

    fn diff_requested(&mut self, ports: &mut impl Ports, request: DiffRequest) {
        match ports.auto_open_diff() {
            Some(true) => {
                let _ = ports.invoke(
                    "layout_open_tab",
                    json!({
                        "projectId": request.project_id,
                        "kind": TabKind::ClaudeDiff {
                            request_id: request.request_id,
                            path: request.new_path,
                        },
                        "title": request.tab_name,
                        "target": Value::Null,
                        "preview": false,
                    }),
                );
            }
            Some(false) => {
                self.resolve_diff(ports, &request.request_id, IdeDiffOutcome::Rejected, None);
            }
            None => {}
        }
    }

    pub fn agents(&self, project: &ProjectId) -> Vec<DetectedAgent> {
        self.agents.get(project).cloned().unwrap_or_default()
    }

    pub fn tasks(&self, project: &ProjectId) -> Vec<Task> {
        self.tasks.get(project).cloned().unwrap_or_default()
    }

    pub fn ide_status(&self) -> Option<IdeStatus> {
        self.ide_status
    }

    pub fn refresh_agents(&mut self, ports: &mut impl Ports, project: &ProjectId) {
        if let Ok(seq) = ports.invoke("agent_list", json!({"projectId": project})) {
            self.pending.insert(
                seq,
                Pending::Agents {
                    project: project.clone(),
                },
            );
        }
    }

    pub fn detect_tasks(&mut self, ports: &mut impl Ports, project: &ProjectId) {
        if let Ok(seq) = ports.invoke("detect_tasks", json!({"projectId": project})) {
            self.pending.insert(
                seq,
                Pending::Tasks {
                    project: project.clone(),
                },
            );
        }
    }

    pub fn install_hooks(&mut self, ports: &mut impl Ports, project: &ProjectId, agent: &str) {
        let _ = ports.invoke(
            "agent_hooks_install",
            json!({"projectId": project, "agentName": agent}),
        );
    }

    pub fn uninstall_hooks(&mut self, ports: &mut impl Ports, project: &ProjectId, agent: &str) {
        let _ = ports.invoke(
            "agent_hooks_uninstall",
            json!({"projectId": project, "agentName": agent}),
        );
    }

    pub fn ide_get_status(&mut self, ports: &mut impl Ports) {
        if let Ok(seq) = ports.invoke("ide_get_status", Value::Null) {
            self.pending.insert(seq, Pending::IdeStatus);
        }
    }

    pub fn set_selection(&mut self, ports: &mut impl Ports, input: IdeSelectionInput) {
        let _ = ports.invoke("ide_set_selection", json!({"input": input}));
    }

    pub fn clear_selection(&mut self, ports: &mut impl Ports, owner: &str) {
        let _ = ports.invoke("ide_clear_selection", json!({"owner": owner}));
    }

    pub fn publish_diagnostics(
        &mut self,
        ports: &mut impl Ports,
        project: &ProjectId,
        items: &[IdeDiagnostic],
    ) {
        let _ = ports.invoke(
            "ide_publish_diagnostics",
            json!({"projectId": project, "items": items}),
        );
    }

    pub fn resolve_diff(
        &mut self,
        ports: &mut impl Ports,
        request_id: &str,
        outcome: IdeDiffOutcome,
        content: Option<&str>,
    ) {
        let _ = ports.invoke(
            "ide_resolve_diff",
            json!({"requestId": request_id, "outcome": outcome, "content": content}),
        );
    }

    pub fn resolve_save(&mut self, ports: &mut impl Ports, request_id: &str, saved: bool) {
        let _ = ports.invoke(
            "ide_resolve_save",
            json!({"requestId": request_id, "saved": saved}),
        );
    }

    pub fn notify_at_mention(
        &mut self,
        ports: &mut impl Ports,
        path: &str,
        line_start: u32,
        line_end: u32,
    ) {
        let _ = ports.invoke(
            "ide_notify_at_mention",
            json!({"path": path, "lineStart": line_start, "lineEnd": line_end}),
        );
    }

    pub fn poll(&mut self, ports: &mut impl Ports) {
        self.poll_with_clock(ports, std::time::Instant::now);
    }

    fn poll_with_clock(&mut self, ports: &mut impl Ports, now: impl Fn() -> std::time::Instant) {
        for session in self.sessions.values_mut() {
            let events = session
                .channel
                .map(|channel| ports.drain_channel(channel))
                .unwrap_or_default();
            for event in events {
                match event {
                    ChannelEvent::Message {
                        message: ChannelMessage::Binary(bytes),
                        ..
                    } => session.feed(&bytes),
                    ChannelEvent::End { .. } => {
                        session.channel = None;
                        session.subscription = None;
                        session.attach = AttachState::Ended;
                    }
                    ChannelEvent::Message {
                        message: ChannelMessage::Json(_),
                        ..
                    } => {}
                }
            }
            session.flush_sync_if_due(&now);
        }
    }

    pub fn write(&mut self, ports: &mut impl Ports, tab: &str, bytes: &[u8]) {
        let Some(session) = self.sessions.get_mut(tab) else {
            return;
        };
        if bytes.is_empty() {
            return;
        }
        let Ok(data) = std::str::from_utf8(bytes) else {
            return;
        };
        if session.session_id.is_empty() {
            if session.attach == AttachState::Pending {
                append_pending_input(&mut session.pending_input, data);
            }
            return;
        }
        let _ = ports.invoke(
            "pty_write",
            json!({"sessionId": session.session_id, "data": data}),
        );
    }

    pub fn disconnected(&mut self) {
        let spawning: Vec<String> = self
            .pending
            .values()
            .filter_map(|pending| match pending {
                Pending::Spawn {
                    tab, closed: false, ..
                } => Some(tab.clone()),
                _ => None,
            })
            .collect();
        self.pending.clear();
        self.ide_saves.clear();
        for session in self.sessions.values_mut() {
            session.channel = None;
            session.subscription = None;
            if matches!(session.attach, AttachState::Pending | AttachState::Attached) {
                session.attach = AttachState::NotAttempted;
            }
        }
        for tab in spawning {
            self.fail(&tab, remote_disconnected());
        }
    }

    pub fn reconnect(&mut self, ports: &mut impl Ports) {
        let mut tabs = Vec::new();
        for (tab, session) in &mut self.sessions {
            if session.session_id.is_empty() || session.status.is_some() {
                continue;
            }
            session.reset_core();
            if session.channel.is_none() && session.status.is_none() {
                session.attach = AttachState::NotAttempted;
                tabs.push(tab.clone());
            }
        }
        for tab in tabs {
            self.ready(ports, &tab);
        }
    }

    pub fn retain(&mut self, live: &BTreeSet<String>, ports: &mut impl Ports) {
        let stale: Vec<String> = self
            .sessions
            .keys()
            .filter(|tab| !live.contains(*tab))
            .cloned()
            .collect();
        for tab in stale {
            self.close(ports, &tab);
        }
    }

    pub fn close(&mut self, ports: &mut impl Ports, tab: &str) {
        self.abandon_pending(tab);
        let Some(session) = self.sessions.remove(tab) else {
            return;
        };
        if let Some(subscription) = session.subscription {
            let _ = ports.invoke(
                "pty_detach",
                json!({"sessionId": session.session_id, "subscriptionId": subscription}),
            );
        }
        if !session.session_id.is_empty() {
            let _ = ports.invoke("pty_kill", json!({"sessionId": session.session_id}));
        }
        if let Some(channel) = session.channel {
            ports.close_channel(channel);
        }
    }

    fn fail(&mut self, tab: &str, error: AppError) {
        if let Some(session) = self.sessions.get_mut(tab) {
            session.attach = AttachState::Failed;
            session.pending_input.clear();
            session.status.get_or_insert(Status::Failed(error));
        }
    }

    fn fail_attach(&mut self, ports: &mut impl Ports, tab: &str, error: AppError) {
        let channel = self.sessions.get_mut(tab).and_then(|session| {
            session.subscription = None;
            session.channel.take()
        });
        if let Some(channel) = channel {
            ports.close_channel(channel);
        }
        self.fail(tab, error);
    }

    #[cfg(test)]
    fn screen_text(&self, tab: &str) -> String {
        use taide_native_terminal_emulator::{Column, GridDimensions, Line, Point};
        let Some(session) = self.sessions.get(tab) else {
            return String::new();
        };
        let Ok(grid) = session.core.grid() else {
            return String::new();
        };
        let mut text = String::new();
        for row in 0..grid.screen_lines() {
            for column in 0..grid.columns() {
                text.push(grid[Point::new(Line(row as i32), Column(column))].c);
            }
            text.push('\n');
        }
        text
    }

    #[cfg(test)]
    fn session(&self, tab: &str) -> Option<&Session> {
        self.sessions.get(tab)
    }
}

fn append_pending_input(pending: &mut String, data: &str) {
    pending.push_str(data);
    let mut excess = pending
        .encode_utf16()
        .count()
        .saturating_sub(PENDING_INPUT_UNITS);
    let mut cut = 0;
    for character in pending.chars() {
        if excess == 0 {
            break;
        }
        excess = excess.saturating_sub(character.len_utf16());
        cut += character.len_utf8();
    }
    pending.drain(..cut);
}

fn is_third_level_shift(event: &egui::Event) -> bool {
    matches!(
        event,
        egui::Event::Key { key, modifiers, .. }
            if modifiers.ctrl
                && modifiers.alt
                && !modifiers.mac_cmd
                && !NON_CHARACTER_KEYS.contains(key)
    )
}

fn send_resize(ports: &mut impl Ports, session_id: &str, size: Size) {
    let _ = ports.invoke(
        "pty_resize",
        json!({"sessionId": session_id, "cols": size.columns, "rows": size.rows}),
    );
}

fn invoke_error(command: &str, error: &InvokeError) -> AppError {
    AppError::Internal(format!("{command}: {error:?}"))
}

fn catalog_text(locale: Option<&ResolvedLocale>, key: &str) -> String {
    locale.map_or_else(
        || key.to_owned(),
        |locale| taide_native_ui::presentation::message(locale, key, &[]),
    )
}

fn status_message(locale: Option<&ResolvedLocale>, status: &Status) -> (String, StatusKind) {
    match status {
        Status::Failed(error) => {
            let message = locale.map_or_else(
                || error.to_string(),
                |locale| taide_native_ui::toast::describe_error(locale, error),
            );
            (message, StatusKind::Failed)
        }
        Status::Exited(code) => {
            let mut message = catalog_text(locale, PROCESS_EXITED_KEY);
            if let Some(code) = code {
                message.push_str(&format!(" ({code})"));
            }
            (message, StatusKind::Exited)
        }
    }
}

fn show_status(
    ui: &mut Ui,
    rect: egui::Rect,
    appearance: &Appearance,
    message: &str,
    restart: &str,
    kind: StatusKind,
) -> bool {
    let text = match kind {
        StatusKind::Failed => appearance.status.failed,
        StatusKind::Exited => appearance.status.exited,
    };
    ui.painter()
        .rect_filled(rect, 0.0, color32(appearance.background));
    ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
        ui.visuals_mut().override_text_color = None;
        ui.spacing_mut().item_spacing.y = STATUS_GAP;
        ui.vertical_centered(|ui| {
            ui.add_space((rect.height() - STATUS_HEIGHT).max(0.0) / 2.0);
            ui.label(
                egui::RichText::new(message)
                    .size(STATUS_TEXT_SIZE)
                    .color(text),
            );
            let spec =
                ui_button::Spec::new(restart, ui_button::Variant::Outline, ui_button::Size::Sm)
                    .color(Some(text));
            ui_button::show(ui, spec, &Tokens::resolve(ui.ctx())).clicked()
        })
        .inner
    })
    .inner
}

pub fn apply_intent(
    _state: &mut State,
    actions: &mut dyn RemoteActions,
    strings: &Strings,
    _snapshot: &ShellSnapshot,
    _context: &Context,
    intent: Intent,
) {
    match intent {
        Intent::NewTerminal { project, pane } => {
            let _ = actions.invoke(
                "layout_open_tab",
                json!({
                    "projectId": project,
                    "kind": {"kind": "terminal", "sessionId": "", "cwd": Value::Null},
                    "title": strings.text("terminal.title"),
                    "target": pane,
                    "preview": false,
                }),
            );
        }
        Intent::AgentHooks {
            project,
            agent,
            action,
        } => {
            let command = match action {
                taide_native_ui::intents::terminal_agent::HookAction::Install => {
                    "agent_hooks_install"
                }
                taide_native_ui::intents::terminal_agent::HookAction::Uninstall => {
                    "agent_hooks_uninstall"
                }
            };
            let _ = actions.invoke(command, json!({"projectId": project, "agentName": agent}));
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use taide_model::app_event::AppEvent;
    use taide_model::ids::{PaneId, ProjectId};
    use taide_remote_wire::REMOTE_CHANNEL_PREFIX;
    use taide_remote_wire::client::{Client, Delivery};
    use taide_remote_wire::protocol::{channel_binary_frame, channel_end_frame};

    use super::*;
    use crate::channels::Channels;

    fn opened_client() -> Client {
        let mut client = Client::new();
        let connection = client.connection();
        client.opened(connection).expect("client opens");
        client
    }

    fn server_binary(frame: &[u8]) -> Delivery {
        let mut client = opened_client();
        let connection = client.connection();
        client.binary(connection, frame).expect("channel frame")
    }

    fn server_text(frame: &str) -> Delivery {
        let mut client = opened_client();
        let connection = client.connection();
        client.text(connection, frame).expect("channel frame")
    }

    fn server_channel_id(argument: &Value) -> u32 {
        argument
            .as_str()
            .and_then(|raw| raw.strip_prefix(REMOTE_CHANNEL_PREFIX))
            .and_then(|id| id.parse().ok())
            .expect("server parses the channel argument")
    }

    #[derive(Default)]
    struct FakePorts {
        calls: Vec<(String, Value)>,
        channels: Channels,
        next_index: HashMap<u32, u32>,
        locale: Option<ResolvedLocale>,
        auto_open_diff: Option<bool>,
    }

    impl FakePorts {
        fn call(&self, name: &str) -> Option<&Value> {
            self.calls
                .iter()
                .find(|(command, _)| command == name)
                .map(|(_, args)| args)
        }

        fn seq(&self, name: &str) -> u32 {
            let position = self
                .calls
                .iter()
                .position(|(command, _)| command == name)
                .expect("command sent");
            u32::try_from(position + 1).expect("seq fits u32")
        }

        fn push(&mut self, channel: u32, bytes: &[u8]) {
            let index = self.next_index.entry(channel).or_insert(0);
            let delivery = server_binary(&channel_binary_frame(channel, *index, bytes));
            *index += 1;
            let _ = self.channels.dispatch(delivery);
        }

        fn end(&mut self, channel: u32) {
            let index = *self.next_index.entry(channel).or_insert(0);
            let _ = self
                .channels
                .dispatch(server_text(&channel_end_frame(channel, index)));
        }

        fn count(&self, name: &str) -> usize {
            self.calls
                .iter()
                .filter(|(command, _)| command == name)
                .count()
        }
    }

    impl Ports for FakePorts {
        fn invoke(&mut self, command: &str, args: Value) -> Result<u32, InvokeError> {
            self.calls.push((command.to_owned(), args));
            Ok(self.calls.len() as u32)
        }

        fn open_channel(&mut self) -> Option<ChannelSubscription> {
            self.channels.open()
        }

        fn drain_channel(&mut self, id: ChannelId) -> Vec<ChannelEvent> {
            self.channels.drain(id)
        }

        fn close_channel(&mut self, id: ChannelId) {
            self.channels.close(id);
        }

        fn locale(&self) -> Option<&ResolvedLocale> {
            self.locale.as_ref()
        }

        fn auto_open_diff(&self) -> Option<bool> {
            self.auto_open_diff
        }
    }

    fn open<'a>(
        tab: &'a str,
        project: &'a ProjectId,
        pane: &'a PaneId,
        cwd: Option<&'a str>,
        session_id: &'a str,
    ) -> OpenRequest<'a> {
        OpenRequest {
            tab,
            project,
            pane,
            cwd,
            session_id,
            columns: 80,
            rows: 24,
            history: DEFAULT_HISTORY,
        }
    }

    const SCREEN: egui::Vec2 = egui::vec2(800.0, 600.0);
    const SMALL_SCREEN: egui::Vec2 = egui::vec2(500.0, 320.0);
    const REPLAY_PREAMBLE: &[u8] = b"\x1b[0m";
    const REPLAY_FEEDS: usize = 3;
    const EXIT_CODE: i32 = 3;
    const TERMINAL_POINT: egui::Pos2 = egui::pos2(400.0, 300.0);
    const ANSI_COLORS: usize = 16;
    const FONT_SIZE: f32 = 12.0;
    const PENDING_UNITS: usize = 4096;

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase", deny_unknown_fields)]
    struct ServerPtyWrite {
        session_id: String,
        data: String,
    }

    fn written(ports: &FakePorts) -> Vec<ServerPtyWrite> {
        server_args(ports, "pty_write")
    }

    #[derive(Debug, Deserialize, PartialEq, Eq)]
    #[serde(rename_all = "camelCase", deny_unknown_fields)]
    struct ServerPtyResize {
        session_id: String,
        cols: u16,
        rows: u16,
    }

    #[derive(Debug, Deserialize, PartialEq, Eq)]
    #[serde(rename_all = "camelCase", deny_unknown_fields)]
    struct ServerPtyDetach {
        session_id: String,
        subscription_id: u32,
    }

    #[derive(Debug, Deserialize, PartialEq, Eq)]
    #[serde(rename_all = "camelCase", deny_unknown_fields)]
    struct ServerPtyAttach {
        session_id: String,
        on_data: String,
    }

    fn server_args<T: serde::de::DeserializeOwned>(ports: &FakePorts, name: &str) -> Vec<T> {
        ports
            .calls
            .iter()
            .filter(|(command, _)| command == name)
            .map(|(_, args)| serde_json::from_value(args.clone()).expect("server DTO args"))
            .collect()
    }

    fn attached(subscription_id: u32) -> Result<ResponsePayload, Value> {
        Ok(ResponsePayload::Json(
            serde_json::to_value(PtyAttachResult {
                subscription_id,
                replay_bytes: 0,
            })
            .unwrap(),
        ))
    }

    fn spawned(session_id: &str) -> Result<ResponsePayload, Value> {
        Ok(ResponsePayload::Json(
            serde_json::to_value(session_id).unwrap(),
        ))
    }

    fn server_error(error: AppError) -> Result<ResponsePayload, Value> {
        Err(serde_json::to_value(error).unwrap())
    }

    fn english() -> ResolvedLocale {
        ResolvedLocale {
            id: "en".into(),
            name: "English".into(),
            messages: serde_json::from_str(include_str!(
                "../../../../crates/taide-locale/resources/locales/en.json"
            ))
            .expect("english catalog"),
            warnings: Vec::new(),
        }
    }

    fn painted_texts(shapes: &[egui::epaint::ClippedShape]) -> Vec<(String, egui::Rect)> {
        fn collect(shape: &egui::Shape, texts: &mut Vec<(String, egui::Rect)>) {
            match shape {
                egui::Shape::Text(text) => texts.push((
                    text.galley.text().to_owned(),
                    egui::Rect::from_min_size(text.pos, text.galley.size()),
                )),
                egui::Shape::Vec(shapes) => {
                    for shape in shapes {
                        collect(shape, texts);
                    }
                }
                _ => {}
            }
        }
        let mut texts = Vec::new();
        for clipped in shapes {
            collect(&clipped.shape, &mut texts);
        }
        texts
    }

    fn grid_size(state: &State, tab: &str) -> (u16, u16) {
        use taide_native_terminal_emulator::GridDimensions;
        let grid = state.session(tab).unwrap().core.grid().unwrap();
        (
            u16::try_from(grid.columns()).unwrap(),
            u16::try_from(grid.screen_lines()).unwrap(),
        )
    }

    fn appearance() -> Appearance {
        let gray = |value| taide_native_terminal_emulator::Rgb {
            r: value,
            g: value,
            b: value,
        };
        Appearance {
            font: egui::FontId::monospace(FONT_SIZE),
            ansi: [gray(200); ANSI_COLORS],
            foreground: gray(220),
            background: gray(10),
            cursor: gray(255),
            selection: egui::Color32::BLUE,
            command_colors: taide_native_terminal_emulator::CommandColors {
                success: None,
                failure: None,
            },
            status: taide_native_ui::terminal_surface::StatusColors {
                failed: egui::Color32::RED,
                exited: egui::Color32::GRAY,
            },
        }
    }

    fn browser_key(key: egui::Key) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: Some(key),
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }
    }

    struct Harness {
        context: Context,
        state: State,
        ports: FakePorts,
        project: ProjectId,
        pane: PaneId,
        tab: Tab,
        screen: egui::Vec2,
    }

    impl Harness {
        fn new(session_id: &str) -> Self {
            Self {
                context: Context::default(),
                state: State::default(),
                ports: FakePorts {
                    locale: Some(english()),
                    ..FakePorts::default()
                },
                screen: SCREEN,
                project: ProjectId::new(),
                pane: PaneId::new(),
                tab: Tab {
                    id: taide_model::ids::TabId("tab-1".into()),
                    kind: TabKind::Terminal {
                        session_id: session_id.into(),
                        cwd: None,
                    },
                    title: String::new(),
                    pinned: false,
                    preview: false,
                    dirty: false,
                    view_state: None,
                },
            }
        }

        fn frame(&mut self, events: Vec<egui::Event>) -> egui::FullOutput {
            let appearance = appearance();
            let Self {
                context,
                state,
                ports,
                project,
                pane,
                tab,
                screen,
            } = self;
            let mut output = context.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, *screen)),
                    focused: true,
                    events,
                    ..Default::default()
                },
                |ui| {
                    let _ = ui.add(egui::Button::new(""));
                    state.show(
                        ui,
                        ports,
                        &appearance,
                        ShowRequest {
                            project,
                            pane,
                            tab,
                            history: DEFAULT_HISTORY,
                            default_cwd: None,
                        },
                    );
                },
            );
            output.textures_delta.clear();
            output
        }

        fn focus_terminal(&mut self) {
            let pointer = |pressed| egui::Event::PointerButton {
                pos: TERMINAL_POINT,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            self.frame(Vec::new());
            self.frame(vec![
                egui::Event::PointerMoved(TERMINAL_POINT),
                pointer(true),
            ]);
            self.frame(vec![pointer(false)]);
            self.frame(Vec::new());
            assert!(self.focused());
        }

        fn focused(&self) -> bool {
            self.context.memory(|memory| memory.focused().is_some())
        }

        fn click(&mut self, position: egui::Pos2) {
            let pointer = |pressed| egui::Event::PointerButton {
                pos: position,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            self.frame(vec![egui::Event::PointerMoved(position), pointer(true)]);
            self.frame(vec![pointer(false)]);
        }

        fn painted(&mut self) -> Vec<(String, egui::Rect)> {
            painted_texts(&self.frame(Vec::new()).shapes)
        }

        fn restart_button(&mut self) -> Option<egui::Pos2> {
            let restart = english().messages["terminal.restart"].clone();
            self.painted()
                .into_iter()
                .find(|(text, _)| *text == restart)
                .map(|(_, rect)| rect.center())
        }
    }

    #[test]
    fn 포커스된_원격_터미널은_escape_방향키_tab을_pty로_보내고_포커스를_잃지_않는다() {
        let mut harness = Harness::new("term-7");
        harness.focus_terminal();
        for event in [
            browser_key(egui::Key::Escape),
            browser_key(egui::Key::ArrowUp),
            browser_key(egui::Key::Tab),
            egui::Event::Text("a".into()),
        ] {
            harness.frame(vec![event]);
            assert!(harness.focused());
        }
        let writes = written(&harness.ports);
        assert!(writes.iter().all(|write| write.session_id == "term-7"));
        let data: Vec<&str> = writes.iter().map(|write| write.data.as_str()).collect();
        assert_eq!(data, ["\x1b", "\x1b[A", "\t", "a"]);
    }

    #[test]
    fn 원격_터미널은_브라우저_ctrl_c와_ime_확정을_pty로_보내고_포커스_중에만_ime_위치를_요청한다() {
        let mut harness = Harness::new("term-7");
        assert!(harness.frame(Vec::new()).platform_output.ime.is_none());
        harness.focus_terminal();
        let browser_ctrl = egui::Modifiers {
            ctrl: true,
            command: true,
            ..egui::Modifiers::NONE
        };
        harness.frame(vec![
            egui::Event::Key {
                key: egui::Key::C,
                physical_key: Some(egui::Key::C),
                pressed: true,
                repeat: false,
                modifiers: browser_ctrl,
            },
            egui::Event::Copy,
        ]);
        harness.frame(vec![
            egui::Event::Key {
                key: egui::Key::V,
                physical_key: Some(egui::Key::V),
                pressed: true,
                repeat: false,
                modifiers: browser_ctrl,
            },
            egui::Event::Paste("clip".into()),
        ]);
        let preedit = |text: &str| {
            egui::Event::Ime(egui::ImeEvent::Preedit {
                text: text.into(),
                active_range_chars: None,
            })
        };
        let composing = harness.frame(vec![preedit("ㅎ"), preedit("한")]);
        assert!(composing.platform_output.ime.is_some());
        harness.frame(vec![egui::Event::Ime(egui::ImeEvent::Commit("한".into()))]);
        let writes = written(&harness.ports);
        let data: Vec<&str> = writes.iter().map(|write| write.data.as_str()).collect();
        assert_eq!(data, ["\x03", "\x16", "한"]);
    }

    #[test]
    fn spawn_응답_전에_친_입력은_모았다가_spawn_응답_뒤_pty_write로_보낸다() {
        let mut harness = Harness::new("");
        harness.focus_terminal();
        harness.frame(vec![
            egui::Event::Text("ls".into()),
            browser_key(egui::Key::Enter),
        ]);
        assert!(written(&harness.ports).is_empty());
        let spawn = harness.ports.seq("pty_spawn");
        let spawned = serde_json::to_value("term-9").unwrap();
        assert!(harness.state.response(
            spawn,
            &Ok(ResponsePayload::Json(spawned)),
            &mut harness.ports
        ));
        let writes = written(&harness.ports);
        assert_eq!(writes.len(), 1);
        assert_eq!(writes[0].session_id, "term-9");
        assert_eq!(writes[0].data, "ls\r");
        assert!(harness.ports.seq("layout_set_terminal_session") < harness.ports.seq("pty_write"));
        harness.frame(vec![egui::Event::Text("x".into())]);
        let writes = written(&harness.ports);
        assert_eq!(writes.len(), 2);
        assert_eq!(writes[1].data, "x");
    }

    #[test]
    fn spawn_대기_입력은_원본처럼_utf16_4096단위의_뒤쪽만_남기고_spawn_실패면_버린다() {
        let mut ports = FakePorts::default();
        let project = ProjectId::new();
        let pane = PaneId::new();
        let mut state = State::default();
        state.ensure(&mut ports, open("tab-1", &project, &pane, None, ""));
        state.write(&mut ports, "tab-1", "a".repeat(PENDING_UNITS).as_bytes());
        state.write(&mut ports, "tab-1", "한b".as_bytes());
        let spawned = serde_json::to_value("term-1").unwrap();
        state.response(
            ports.seq("pty_spawn"),
            &Ok(ResponsePayload::Json(spawned)),
            &mut ports,
        );
        let writes = written(&ports);
        assert_eq!(writes.len(), 1);
        assert_eq!(
            writes[0].data,
            format!("{}한b", "a".repeat(PENDING_UNITS - 2))
        );

        let mut ports = FakePorts::default();
        let mut state = State::default();
        state.ensure(&mut ports, open("tab-2", &project, &pane, None, ""));
        state.write(&mut ports, "tab-2", "😀".as_bytes());
        state.write(
            &mut ports,
            "tab-2",
            "a".repeat(PENDING_UNITS - 1).as_bytes(),
        );
        let spawned = serde_json::to_value("term-2").unwrap();
        state.response(
            ports.seq("pty_spawn"),
            &Ok(ResponsePayload::Json(spawned)),
            &mut ports,
        );
        assert_eq!(written(&ports)[0].data, "a".repeat(PENDING_UNITS - 1));

        let mut ports = FakePorts::default();
        let mut state = State::default();
        state.ensure(&mut ports, open("tab-3", &project, &pane, None, ""));
        state.write(&mut ports, "tab-3", b"ls");
        let failure = serde_json::to_value(taide_model::error::AppError::Internal(
            "spawn failed".into(),
        ))
        .unwrap();
        state.response(ports.seq("pty_spawn"), &Err(failure), &mut ports);
        state.write(&mut ports, "tab-3", b"pwd");
        assert!(written(&ports).is_empty());
        let session = state.session("tab-3").unwrap();
        assert_eq!(session.attach, AttachState::Failed);
        assert!(session.pending_input.is_empty());
    }

    fn positions(ports: &FakePorts, name: &str) -> Vec<u32> {
        ports
            .calls
            .iter()
            .enumerate()
            .filter(|(_, (command, _))| command == name)
            .map(|(index, _)| u32::try_from(index + 1).unwrap())
            .collect()
    }

    fn attach_channel(ports: &FakePorts, nth: usize) -> u32 {
        let attaches: Vec<ServerPtyAttach> = server_args(ports, "pty_attach");
        server_channel_id(&json!(attaches[nth].on_data))
    }

    #[test]
    fn attach_replay와_대량_출력은_feed_한도로_나눠_넣어_마지막_줄까지_그린다() {
        let mut harness = Harness::new("term-7");
        harness.frame(Vec::new());
        let channel = attach_channel(&harness.ports, 0);
        let feed_limit = Limits::default().feed_bytes;
        let mut replay = Vec::new();
        let mut line = 0;
        while replay.len() <= feed_limit * REPLAY_FEEDS {
            replay.extend_from_slice(format!("history {line}\r\n").as_bytes());
            line += 1;
        }
        replay.extend_from_slice(b"replay-end\r\n");
        harness.ports.push(channel, REPLAY_PREAMBLE);
        harness.ports.push(channel, &replay);
        let attach = harness.ports.seq("pty_attach");
        harness
            .state
            .response(attach, &attached(1), &mut harness.ports);
        harness.state.poll(&mut harness.ports);
        assert!(harness.state.screen_text("tab-1").contains("replay-end"));
        let live = format!("{}\r\nlive-end", "x".repeat(feed_limit + 1));
        harness.ports.push(channel, live.as_bytes());
        harness.state.poll(&mut harness.ports);
        assert!(harness.state.screen_text("tab-1").contains("live-end"));
        assert!(harness.restart_button().is_none());
    }

    #[test]
    fn 저장된_세션에_붙을_때와_재연결할_때_원본처럼_현재_크기로_pty_resize를_먼저_보낸다() {
        let mut harness = Harness::new("term-7");
        harness.frame(Vec::new());
        let (cols, rows) = grid_size(&harness.state, "tab-1");
        let expected = ServerPtyResize {
            session_id: "term-7".into(),
            cols,
            rows,
        };
        let resizes: Vec<ServerPtyResize> = server_args(&harness.ports, "pty_resize");
        assert_eq!(resizes, [expected]);
        assert!(harness.ports.seq("pty_resize") < harness.ports.seq("pty_attach"));
        let attach = harness.ports.seq("pty_attach");
        harness
            .state
            .response(attach, &attached(3), &mut harness.ports);
        harness.state.disconnected();
        harness.state.reconnect(&mut harness.ports);
        let resizes: Vec<ServerPtyResize> = server_args(&harness.ports, "pty_resize");
        assert_eq!(resizes.len(), 2);
        assert_eq!(resizes[1].session_id, "term-7");
        assert_eq!((resizes[1].cols, resizes[1].rows), (cols, rows));
        assert!(
            positions(&harness.ports, "pty_resize")[1] < positions(&harness.ports, "pty_attach")[1]
        );
    }

    #[test]
    fn spawn_대기_중_크기가_바뀌면_spawn_응답_뒤_바뀐_크기로_pty_resize를_보낸다() {
        let mut harness = Harness::new("");
        harness.frame(Vec::new());
        let opts: taide_model::terminal::PtySpawnOptions =
            serde_json::from_value(harness.ports.call("pty_spawn").unwrap()["opts"].clone())
                .expect("server spawn options");
        harness.screen = SMALL_SCREEN;
        harness.frame(Vec::new());
        assert!(server_args::<ServerPtyResize>(&harness.ports, "pty_resize").is_empty());
        let spawn = harness.ports.seq("pty_spawn");
        harness
            .state
            .response(spawn, &spawned("term-9"), &mut harness.ports);
        let (cols, rows) = grid_size(&harness.state, "tab-1");
        assert_ne!((cols, rows), (opts.cols, opts.rows));
        let resizes: Vec<ServerPtyResize> = server_args(&harness.ports, "pty_resize");
        assert_eq!(
            resizes,
            [ServerPtyResize {
                session_id: "term-9".into(),
                cols,
                rows,
            }]
        );
        assert!(harness.ports.seq("layout_set_terminal_session") < harness.ports.seq("pty_resize"));
    }

    #[test]
    fn 재연결은_코어를_새로_만들어_replay가_기존_출력에_겹치지_않는다() {
        let mut harness = Harness::new("term-7");
        harness.frame(Vec::new());
        let first = attach_channel(&harness.ports, 0);
        let attach = harness.ports.seq("pty_attach");
        harness
            .state
            .response(attach, &attached(3), &mut harness.ports);
        harness.ports.push(first, REPLAY_PREAMBLE);
        harness.ports.push(first, b"hello\r\n");
        harness.state.poll(&mut harness.ports);
        assert_eq!(
            harness.state.screen_text("tab-1").matches("hello").count(),
            1
        );
        harness.state.disconnected();
        harness.state.reconnect(&mut harness.ports);
        let second = attach_channel(&harness.ports, 1);
        harness.ports.push(second, REPLAY_PREAMBLE);
        harness.ports.push(second, b"hello\r\n");
        let attach = positions(&harness.ports, "pty_attach")[1];
        harness
            .state
            .response(attach, &attached(4), &mut harness.ports);
        harness.state.poll(&mut harness.ports);
        assert_eq!(
            harness.state.screen_text("tab-1").matches("hello").count(),
            1
        );
    }

    #[test]
    fn attach가_실패하면_원본처럼_오류_문구와_재시작_버튼을_그리고_재시작은_새_셸을_spawn한다() {
        let mut harness = Harness::new("term-7");
        harness.frame(Vec::new());
        let message = "terminal session not found: term-7";
        let attach = harness.ports.seq("pty_attach");
        harness.state.response(
            attach,
            &server_error(AppError::NotFound(message.into())),
            &mut harness.ports,
        );
        assert!(harness.painted().iter().any(|(text, _)| text == message));
        let restart = harness.restart_button().expect("restart button");
        assert_eq!(harness.ports.count("pty_spawn"), 0);
        harness.click(restart);
        assert_eq!(harness.ports.count("pty_spawn"), 1);
        let spawn = harness.ports.seq("pty_spawn");
        harness
            .state
            .response(spawn, &spawned("term-8"), &mut harness.ports);
        let attaches: Vec<ServerPtyAttach> = server_args(&harness.ports, "pty_attach");
        assert_eq!(attaches.last().unwrap().session_id, "term-8");
        assert!(harness.restart_button().is_none());
        assert!(!harness.painted().iter().any(|(text, _)| text == message));
    }

    #[test]
    fn pty_spawn이_실패하면_원본처럼_실패_화면을_그리고_재시작으로_다시_spawn한다() {
        let mut harness = Harness::new("");
        harness.frame(Vec::new());
        let message = "shell override is not executable";
        let spawn = harness.ports.seq("pty_spawn");
        harness.state.response(
            spawn,
            &server_error(AppError::InvalidArgument(message.into())),
            &mut harness.ports,
        );
        assert!(harness.painted().iter().any(|(text, _)| text == message));
        let restart = harness.restart_button().expect("restart button");
        harness.click(restart);
        assert_eq!(harness.ports.count("pty_spawn"), 2);
        assert!(!harness.painted().iter().any(|(text, _)| text == message));
    }

    #[test]
    fn terminal_exited_이벤트는_원본처럼_종료_코드와_재시작을_그리고_재시작은_새_셸을_spawn한다() {
        let mut harness = Harness::new("term-7");
        harness.frame(Vec::new());
        let attach = harness.ports.seq("pty_attach");
        harness
            .state
            .response(attach, &attached(2), &mut harness.ports);
        let exited =
            |session_id: &str| json!({"sessionId": session_id, "code": EXIT_CODE}).to_string();
        assert!(
            harness
                .state
                .event(&mut harness.ports, "terminal:exited", &exited("term-other"))
                .is_none()
        );
        assert!(harness.restart_button().is_none());
        assert!(
            harness
                .state
                .event(&mut harness.ports, "terminal:exited", &exited("term-7"))
                .is_none()
        );
        let message = format!(
            "{} ({EXIT_CODE})",
            english().messages["terminal.processExited"]
        );
        assert!(harness.painted().iter().any(|(text, _)| *text == message));
        let restart = harness.restart_button().expect("restart button");
        harness.click(restart);
        assert_eq!(
            server_args::<ServerPtyDetach>(&harness.ports, "pty_detach"),
            [ServerPtyDetach {
                session_id: "term-7".into(),
                subscription_id: 2,
            }]
        );
        assert_eq!(harness.ports.count("pty_spawn"), 1);
        assert!(!harness.painted().iter().any(|(text, _)| *text == message));
    }

    fn exited_payload(session_id: &str) -> String {
        json!({"sessionId": session_id, "code": EXIT_CODE}).to_string()
    }

    #[test]
    fn 종료_이벤트_뒤에_attach가_늦게_실패해도_원본처럼_종료_화면을_유지한다() {
        let mut harness = Harness::new("term-7");
        harness.frame(Vec::new());
        let attach = harness.ports.seq("pty_attach");
        harness.state.event(
            &mut harness.ports,
            "terminal:exited",
            &exited_payload("term-7"),
        );
        let not_found = "terminal session not found: term-7";
        harness.state.response(
            attach,
            &server_error(AppError::NotFound(not_found.into())),
            &mut harness.ports,
        );
        let exited = format!(
            "{} ({EXIT_CODE})",
            english().messages["terminal.processExited"]
        );
        let painted = harness.painted();
        assert!(painted.iter().any(|(text, _)| *text == exited));
        assert!(!painted.iter().any(|(text, _)| text == not_found));
    }

    #[test]
    fn 재시작_전에_보낸_attach의_늦은_응답은_재시작한_새_셸의_상태를_덮지_않는다() {
        let mut harness = Harness::new("term-7");
        harness.frame(Vec::new());
        let stale_attach = harness.ports.seq("pty_attach");
        harness.state.event(
            &mut harness.ports,
            "terminal:exited",
            &exited_payload("term-7"),
        );
        let restart = harness.restart_button().expect("restart button");
        harness.click(restart);
        assert_eq!(harness.ports.count("pty_spawn"), 1);
        harness.state.response(
            stale_attach,
            &server_error(AppError::NotFound(
                "terminal session not found: term-7".into(),
            )),
            &mut harness.ports,
        );
        assert!(harness.restart_button().is_none());
        let spawn = harness.ports.seq("pty_spawn");
        harness
            .state
            .response(spawn, &spawned("term-8"), &mut harness.ports);
        let attach = positions(&harness.ports, "pty_attach")[1];
        harness
            .state
            .response(attach, &attached(9), &mut harness.ports);
        let session = harness.state.session("tab-1").unwrap();
        assert_eq!(
            (session.session_id.as_str(), session.subscription),
            ("term-8", Some(9))
        );
        assert!(session.status.is_none());
    }

    #[test]
    fn 재시작으로_버린_attach가_늦게_성공하면_원본처럼_그_구독만_detach하고_새_셸에_쓰지_않는다() {
        let mut harness = Harness::new("term-7");
        harness.frame(Vec::new());
        let stale_attach = harness.ports.seq("pty_attach");
        harness.state.event(
            &mut harness.ports,
            "terminal:exited",
            &exited_payload("term-7"),
        );
        let restart = harness.restart_button().expect("restart button");
        harness.click(restart);
        assert!(server_args::<ServerPtyDetach>(&harness.ports, "pty_detach").is_empty());
        harness
            .state
            .response(stale_attach, &attached(4), &mut harness.ports);
        assert_eq!(
            server_args::<ServerPtyDetach>(&harness.ports, "pty_detach"),
            [ServerPtyDetach {
                session_id: "term-7".into(),
                subscription_id: 4,
            }]
        );
        let session = harness.state.session("tab-1").unwrap();
        assert_eq!(session.subscription, None);
        assert_eq!(session.attach, AttachState::Pending);
    }

    fn ctrl_alt_key(key: egui::Key) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: Some(key),
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers {
                alt: true,
                ctrl: true,
                command: true,
                ..egui::Modifiers::NONE
            },
        }
    }

    #[test]
    fn windows_브라우저의_ctrl_alt_글자_키는_원본_xterm처럼_altgr_입력으로_보고_글자만_보낸다() {
        let typed = |os| {
            let mut harness = Harness::new("term-7");
            harness.context.set_os(os);
            harness.focus_terminal();
            harness.frame(vec![
                ctrl_alt_key(egui::Key::Q),
                egui::Event::Text("@".into()),
            ]);
            harness.frame(vec![ctrl_alt_key(egui::Key::ArrowLeft)]);
            written(&harness.ports)
                .into_iter()
                .map(|write| write.data)
                .collect::<Vec<_>>()
        };
        let windows = typed(egui::os::OperatingSystem::Windows);
        let mac = typed(egui::os::OperatingSystem::Mac);
        assert_eq!(mac[..2], ["\x1b\x11", "@"]);
        assert_eq!(windows.len(), 2);
        assert_eq!(windows[0], "@");
        assert_eq!(windows[1], mac[2]);
    }

    #[test]
    fn 빈_ime_확정과_빈_text는_pty_write를_보내지_않는다() {
        let mut harness = Harness::new("term-7");
        harness.focus_terminal();
        harness.frame(vec![egui::Event::Ime(egui::ImeEvent::Preedit {
            text: "ㅎ".into(),
            active_range_chars: None,
        })]);
        harness.frame(vec![egui::Event::Ime(
            egui::ImeEvent::Commit(String::new()),
        )]);
        harness.frame(vec![egui::Event::Text(String::new())]);
        assert_eq!(harness.ports.count("pty_write"), 0);
        harness.frame(vec![egui::Event::Text("a".into())]);
        let data: Vec<String> = written(&harness.ports)
            .into_iter()
            .map(|write| write.data)
            .collect();
        assert_eq!(data, ["a"]);
    }

    #[test]
    fn spawn_응답_전에_연결이_끊기면_원본처럼_연결_끊김_실패와_재시작을_보이고_재시작은_다시_spawn한다()
     {
        let mut harness = Harness::new("");
        harness.frame(Vec::new());
        assert_eq!(harness.ports.count("pty_spawn"), 1);
        harness.state.disconnected();
        harness.state.reconnect(&mut harness.ports);
        let disconnected = english().messages["error.remote.disconnected"].clone();
        assert!(
            harness
                .painted()
                .iter()
                .any(|(text, _)| *text == disconnected)
        );
        assert_eq!(harness.ports.count("pty_spawn"), 1);
        let restart = harness.restart_button().expect("restart button");
        harness.click(restart);
        assert_eq!(harness.ports.count("pty_spawn"), 2);
        let spawn = positions(&harness.ports, "pty_spawn")[1];
        harness
            .state
            .response(spawn, &spawned("term-3"), &mut harness.ports);
        assert_eq!(
            server_args::<ServerPtyAttach>(&harness.ports, "pty_attach")[0].session_id,
            "term-3"
        );
    }

    #[test]
    fn 탭의_session_id가_바뀌면_옛_구독을_detach하고_새_코어로_새_id에_attach한다() {
        let mut harness = Harness::new("term-1");
        harness.frame(Vec::new());
        let first = attach_channel(&harness.ports, 0);
        let attach = harness.ports.seq("pty_attach");
        harness
            .state
            .response(attach, &attached(3), &mut harness.ports);
        harness.ports.push(first, b"old-shell\r\n");
        harness.state.poll(&mut harness.ports);
        assert!(harness.state.screen_text("tab-1").contains("old-shell"));
        harness.tab.kind = TabKind::Terminal {
            session_id: "term-2".into(),
            cwd: None,
        };
        harness.frame(Vec::new());
        assert_eq!(
            server_args::<ServerPtyDetach>(&harness.ports, "pty_detach"),
            [ServerPtyDetach {
                session_id: "term-1".into(),
                subscription_id: 3,
            }]
        );
        let attaches: Vec<ServerPtyAttach> = server_args(&harness.ports, "pty_attach");
        assert_eq!(attaches.len(), 2);
        assert_eq!(attaches[1].session_id, "term-2");
        assert_eq!(harness.ports.count("pty_kill"), 0);
        assert!(!harness.state.screen_text("tab-1").contains("old-shell"));
        harness.frame(Vec::new());
        assert_eq!(harness.ports.count("pty_attach"), 2);
    }

    #[test]
    fn 동기화_출력_끝_표시가_오지_않아도_deadline이_지나면_poll이_화면에_반영한다() {
        let mut harness = Harness::new("term-7");
        harness.frame(Vec::new());
        let channel = attach_channel(&harness.ports, 0);
        let attach = harness.ports.seq("pty_attach");
        harness
            .state
            .response(attach, &attached(1), &mut harness.ports);
        let before = std::time::Instant::now();
        harness.ports.push(channel, b"\x1b[?2026hsynced-frame");
        harness.state.poll_with_clock(&mut harness.ports, || before);
        assert!(!harness.state.screen_text("tab-1").contains("synced-frame"));
        let deadline = harness
            .state
            .session("tab-1")
            .unwrap()
            .core
            .sync_deadline()
            .expect("sync deadline");
        harness
            .state
            .poll_with_clock(&mut harness.ports, || deadline);
        assert!(harness.state.screen_text("tab-1").contains("synced-frame"));
        assert!(
            harness
                .state
                .session("tab-1")
                .unwrap()
                .core
                .sync_deadline()
                .is_none()
        );
    }

    #[test]
    fn spawn은_opts와_on_data_채널로_보내고_응답의_session_id를_탭에_기록한다() {
        let mut state = State::default();
        let mut ports = FakePorts::default();
        let project = ProjectId::new();
        let pane = PaneId::new();
        state.ensure(
            &mut ports,
            open("tab-1", &project, &pane, Some("/repo"), ""),
        );
        let spawn = ports.call("pty_spawn").expect("pty_spawn");
        assert_eq!(spawn["opts"]["projectId"], json!(project));
        assert_eq!(spawn["opts"]["cwd"], json!("/repo"));
        assert_eq!(spawn["opts"]["cols"], json!(80));
        assert_eq!(spawn["opts"]["rows"], json!(24));
        assert!(
            spawn["onData"]
                .as_str()
                .is_some_and(|value| value.starts_with("__CHANNEL__:"))
        );

        assert!(state.response(1, &Ok(ResponsePayload::Json(json!("term-9"))), &mut ports));
        assert_eq!(state.session("tab-1").unwrap().session_id, "term-9");
        let persisted = ports
            .call("layout_set_terminal_session")
            .expect("session persisted");
        assert_eq!(persisted["tabId"], json!("tab-1"));
        assert_eq!(persisted["sessionId"], json!("term-9"));
    }

    #[test]
    fn spawn_응답_뒤_새_채널로_pty_attach를_보내고_attach_채널_바이트를_그린다() {
        let mut state = State::default();
        let mut ports = FakePorts::default();
        let project = ProjectId::new();
        let pane = PaneId::new();
        state.ensure(
            &mut ports,
            open("tab-1", &project, &pane, Some("/repo"), ""),
        );
        let spawn_channel = server_channel_id(&ports.call("pty_spawn").expect("spawn")["onData"]);
        ports.end(spawn_channel);
        state.poll(&mut ports);
        assert!(state.response(1, &Ok(ResponsePayload::Json(json!("term-9"))), &mut ports));

        assert_eq!(ports.count("pty_attach"), 1);
        assert!(ports.seq("layout_set_terminal_session") < ports.seq("pty_attach"));
        let attach = ports.call("pty_attach").expect("attach").clone();
        assert_eq!(
            serde_json::from_value::<String>(attach["sessionId"].clone()).unwrap(),
            "term-9"
        );
        let attach_channel = server_channel_id(&attach["onData"]);
        assert_ne!(attach_channel, spawn_channel);
        let attached = serde_json::to_value(PtyAttachResult {
            subscription_id: 4,
            replay_bytes: 0,
        })
        .unwrap();
        assert!(state.response(
            ports.seq("pty_attach"),
            &Ok(ResponsePayload::Json(attached)),
            &mut ports
        ));
        assert_eq!(state.session("tab-1").unwrap().subscription, Some(4));
        ports.push(attach_channel, b"hello");
        state.poll(&mut ports);
        assert!(state.screen_text("tab-1").contains("hello"));
        assert_eq!(
            state.session("tab-1").unwrap().attach,
            AttachState::Attached
        );

        let event = egui::Event::Text("a".into());
        let bytes = {
            let session = state.session("tab-1").unwrap();
            taide_native_ui::terminal_surface::encode_event(
                &session.core,
                &mut InputState::default(),
                &event,
            )
            .expect("encoded key")
        };
        state.write(&mut ports, "tab-1", &bytes);
        let write = ports.call("pty_write").expect("pty_write");
        assert_eq!(write["sessionId"], json!("term-9"));
        assert_eq!(write["data"], json!("a"));
    }

    #[test]
    fn show는_영역_크기가_바뀔_때만_바뀐_격자_크기로_pty_resize를_보내고_attach는_subscription을_기록한다()
     {
        let mut harness = Harness::new("term-7");
        harness.frame(Vec::new());
        let attaches: Vec<ServerPtyAttach> = server_args(&harness.ports, "pty_attach");
        assert_eq!(attaches.len(), 1);
        assert_eq!(attaches[0].session_id, "term-7");
        assert!(attaches[0].on_data.starts_with(REMOTE_CHANNEL_PREFIX));
        let attach = harness.ports.seq("pty_attach");
        assert!(
            harness
                .state
                .response(attach, &attached(7), &mut harness.ports)
        );
        assert_eq!(
            harness.state.session("tab-1").unwrap().subscription,
            Some(7)
        );
        let first = grid_size(&harness.state, "tab-1");
        let sent = harness.ports.count("pty_resize");
        harness.frame(Vec::new());
        assert_eq!(harness.ports.count("pty_resize"), sent);
        harness.screen = SMALL_SCREEN;
        harness.frame(Vec::new());
        let (cols, rows) = grid_size(&harness.state, "tab-1");
        assert_ne!((cols, rows), first);
        let resizes: Vec<ServerPtyResize> = server_args(&harness.ports, "pty_resize");
        assert_eq!(resizes.len(), sent + 1);
        assert_eq!(
            resizes.last(),
            Some(&ServerPtyResize {
                session_id: "term-7".into(),
                cols,
                rows,
            })
        );
    }

    #[test]
    fn 재연결은_살아있는_세션에_새_채널로_다시_attach한다() {
        let mut state = State::default();
        let mut ports = FakePorts::default();
        let project = ProjectId::new();
        let pane = PaneId::new();
        state.ensure(
            &mut ports,
            open("tab-1", &project, &pane, Some("/repo"), "term-7"),
        );
        assert!(state.response(ports.seq("pty_attach"), &attached(3), &mut ports));
        state.disconnected();
        state.reconnect(&mut ports);
        let attaches = ports
            .calls
            .iter()
            .filter(|(command, _)| command == "pty_attach")
            .count();
        assert_eq!(attaches, 2);
    }

    #[test]
    fn 새_터미널_intent는_layout_open_tab을_터미널_종류로_보낸다() {
        struct Recorder(Vec<(String, Value)>);

        impl RemoteActions for Recorder {
            fn invoke(&mut self, command: &str, args: Value) -> Result<u32, InvokeError> {
                self.0.push((command.to_owned(), args));
                Ok(1)
            }

            fn notify_error(&mut self, _: taide_model::error::AppError) {}
            fn toast_info(&mut self, _: String) {}
            fn open_keybindings(&mut self, _: &Context) -> bool {
                false
            }
            fn show_tab(&mut self, _: &mut Ui, _: &ProjectId, _: &PaneId, _: &Tab) -> bool {
                false
            }
        }

        let mut recorder = Recorder(Vec::new());
        let mut state = State::default();
        let snapshot = ShellSnapshot {
            projects: Vec::new(),
            groups: Vec::new(),
            shell: taide_model::project::SessionShellState {
                tree: None,
                focused: None,
                window_chrome: Default::default(),
            },
            layouts: Default::default(),
            hide_status_in_zen: false,
            resizer_thickness: 0.0,
            welcome_on_empty_editor: false,
        };
        apply_intent(
            &mut state,
            &mut recorder,
            &Strings::new(None),
            &snapshot,
            &Context::default(),
            Intent::NewTerminal {
                project: ProjectId::new(),
                pane: PaneId::new(),
            },
        );
        let (command, args) = &recorder.0[0];
        assert_eq!(command, "layout_open_tab");
        assert_eq!(args["kind"]["kind"], json!("terminal"));
        assert_eq!(args["kind"]["sessionId"], json!(""));
    }

    #[test]
    fn 탭이_사라지면_detach와_kill을_보낸다() {
        let mut state = State::default();
        let mut ports = FakePorts::default();
        let project = ProjectId::new();
        let pane = PaneId::new();
        state.ensure(
            &mut ports,
            open("tab-1", &project, &pane, Some("/repo"), "term-7"),
        );
        state.response(ports.seq("pty_attach"), &attached(5), &mut ports);
        state.retain(&BTreeSet::new(), &mut ports);
        assert_eq!(
            ports.call("pty_detach").unwrap()["subscriptionId"],
            json!(5)
        );
        assert_eq!(
            ports.call("pty_kill").unwrap()["sessionId"],
            json!("term-7")
        );
        assert!(state.session("tab-1").is_none());
    }

    #[test]
    fn ide_명령은_원본_인자_모양으로_보낸다() {
        let mut state = State::default();
        let mut ports = FakePorts::default();
        let project = ProjectId::new();
        state.ide_get_status(&mut ports);
        assert!(ports.call("ide_get_status").is_some());
        state.set_selection(
            &mut ports,
            IdeSelectionInput {
                owner: "remote".into(),
                project_id: project.clone(),
                path: "/repo/a.rs".into(),
                text: "abc".into(),
                start_line: 1,
                start_character: 2,
                end_line: 3,
                end_character: 4,
                is_empty: false,
            },
        );
        let selection = ports.call("ide_set_selection").expect("selection");
        assert_eq!(selection["input"]["owner"], json!("remote"));
        assert_eq!(selection["input"]["projectId"], json!(project));
        assert_eq!(selection["input"]["path"], json!("/repo/a.rs"));
        state.publish_diagnostics(
            &mut ports,
            &project,
            &[IdeDiagnostic {
                path: "/repo/a.rs".into(),
                severity: taide_model::ide::IdeDiagnosticSeverity::Error,
                start_line: 1,
                start_character: 0,
                end_line: 1,
                end_character: 2,
                message: "bad".into(),
                source: None,
            }],
        );
        let diagnostics = ports.call("ide_publish_diagnostics").expect("diagnostics");
        assert_eq!(diagnostics["projectId"], json!(project));
        assert_eq!(diagnostics["items"][0]["severity"], json!("error"));
        state.resolve_diff(&mut ports, "r1", IdeDiffOutcome::Saved, Some("new"));
        assert_eq!(
            ports.call("ide_resolve_diff").unwrap()["outcome"],
            json!("saved")
        );
        state.resolve_save(&mut ports, "r2", true);
        assert_eq!(
            ports.call("ide_resolve_save").unwrap()["saved"],
            json!(true)
        );
        state.notify_at_mention(&mut ports, "/repo/a.rs", 3, 4);
        assert_eq!(
            ports.call("ide_notify_at_mention").unwrap()["lineStart"],
            json!(3)
        );
        state.clear_selection(&mut ports, "remote");
        assert_eq!(
            ports.call("ide_clear_selection").unwrap()["owner"],
            json!("remote")
        );
    }

    #[test]
    fn agent_state_changed_이벤트는_프로젝트_배지로_반영된다() {
        let mut state = State::default();
        let mut ports = FakePorts::default();
        let project = ProjectId::new();
        state.event(
            &mut ports,
            "agent:state-changed",
            &json!({
                "projectId": project,
                "agents": [{
                    "sessionId": "term-1",
                    "name": "claude",
                    "pid": 7,
                    "activity": "awaitingInput",
                    "blockedReason": "permission"
                }]
            })
            .to_string(),
        );
        let agents = state.agents(&project);
        assert_eq!(agents.len(), 1);
        assert_eq!(agents[0].name, "claude");
        assert_eq!(
            agents[0].activity,
            taide_model::agent::AgentActivity::AwaitingInput
        );
        assert_eq!(
            agents[0].blocked_reason,
            Some(taide_model::agent::BlockedReason::Permission)
        );
    }

    #[test]
    fn agent_list_응답은_원본처럼_배지만_갱신하고_에이전트마다_hook_상태를_조회하지_않는다() {
        let mut state = State::default();
        let mut ports = FakePorts::default();
        let project = ProjectId::new();
        state.refresh_agents(&mut ports, &project);
        let seq = ports.seq("agent_list");
        let agents = vec![
            DetectedAgent {
                session_id: "term-1".into(),
                name: "claude".into(),
                pid: 7,
                activity: taide_model::agent::AgentActivity::AwaitingInput,
                blocked_reason: None,
            },
            DetectedAgent {
                session_id: "term-2".into(),
                name: "codex".into(),
                pid: 8,
                activity: taide_model::agent::AgentActivity::AwaitingInput,
                blocked_reason: None,
            },
        ];
        let response = Ok(ResponsePayload::Json(
            serde_json::to_value(&agents).unwrap(),
        ));
        assert!(state.response(seq, &response, &mut ports));
        assert_eq!(state.agents(&project), agents);
        assert_eq!(ports.count("agent_hooks_status"), 0);
        assert_eq!(ports.calls.len(), 1);
    }

    #[test]
    fn detect_tasks와_hook은_project_id와_agent_name으로_호출한다() {
        let mut state = State::default();
        let mut ports = FakePorts::default();
        let project = ProjectId::new();
        state.detect_tasks(&mut ports, &project);
        assert_eq!(
            ports.call("detect_tasks").unwrap()["projectId"],
            json!(project)
        );
        state.install_hooks(&mut ports, &project, "claude");
        assert_eq!(
            ports.call("agent_hooks_install").unwrap()["agentName"],
            json!("claude")
        );
        state.uninstall_hooks(&mut ports, &project, "claude");
        assert_eq!(
            ports.call("agent_hooks_uninstall").unwrap()["projectId"],
            json!(project)
        );
    }

    #[test]
    fn attach_실패는_한_번만_시도하고_채널을_닫는다() {
        let mut state = State::default();
        let mut ports = FakePorts::default();
        let project = ProjectId::new();
        let pane = PaneId::new();
        state.ensure(
            &mut ports,
            open("tab-1", &project, &pane, Some("/repo"), "term-7"),
        );
        assert_eq!(ports.count("pty_attach"), 1);
        state.response(
            ports.seq("pty_attach"),
            &server_error(AppError::NotFound(
                "terminal session not found: term-7".into(),
            )),
            &mut ports,
        );
        assert_eq!(state.session("tab-1").unwrap().attach, AttachState::Failed);
        assert!(state.session("tab-1").unwrap().channel.is_none());
        state.ensure(
            &mut ports,
            open("tab-1", &project, &pane, Some("/repo"), "term-7"),
        );
        state.ensure(
            &mut ports,
            open("tab-1", &project, &pane, Some("/repo"), "term-7"),
        );
        assert_eq!(ports.count("pty_attach"), 1);
    }

    #[test]
    fn 채널_end_뒤에는_명시적_reconnect_전까지_재attach하지_않는다() {
        let mut state = State::default();
        let mut ports = FakePorts::default();
        let project = ProjectId::new();
        let pane = PaneId::new();
        state.ensure(
            &mut ports,
            open("tab-1", &project, &pane, Some("/repo"), "term-7"),
        );
        state.response(ports.seq("pty_attach"), &attached(3), &mut ports);
        let channel = state.session("tab-1").unwrap().channel.expect("channel");
        ports.end(channel.get());
        state.poll(&mut ports);
        assert_eq!(state.session("tab-1").unwrap().attach, AttachState::Ended);
        state.ensure(
            &mut ports,
            open("tab-1", &project, &pane, Some("/repo"), "term-7"),
        );
        state.ensure(
            &mut ports,
            open("tab-1", &project, &pane, Some("/repo"), "term-7"),
        );
        assert_eq!(ports.count("pty_attach"), 1);
        state.reconnect(&mut ports);
        assert_eq!(ports.count("pty_attach"), 2);
    }

    #[test]
    fn spawn_응답_전에_탭을_닫으면_응답에서_kill만_보낸다() {
        let mut state = State::default();
        let mut ports = FakePorts::default();
        let project = ProjectId::new();
        let pane = PaneId::new();
        state.ensure(
            &mut ports,
            open("tab-1", &project, &pane, Some("/repo"), ""),
        );
        state.close(&mut ports, "tab-1");
        assert!(state.session("tab-1").is_none());
        state.response(1, &Ok(ResponsePayload::Json(json!("term-9"))), &mut ports);
        assert_eq!(
            ports.call("pty_kill").unwrap()["sessionId"],
            json!("term-9")
        );
        assert!(
            !ports
                .calls
                .iter()
                .any(|(command, _)| command == "layout_set_terminal_session")
        );
    }

    #[test]
    fn pty_write는_utf8이_아닌_입력을_보내지_않는다() {
        let mut state = State::default();
        let mut ports = FakePorts::default();
        let project = ProjectId::new();
        let pane = PaneId::new();
        state.ensure(
            &mut ports,
            open("tab-1", &project, &pane, Some("/repo"), "term-7"),
        );
        state.write(&mut ports, "tab-1", &[0xff]);
        assert_eq!(ports.count("pty_write"), 0);
        assert!(state.session("tab-1").unwrap().status.is_none());
    }

    #[test]
    fn agent_hooks_intent는_프로젝트_범위_install과_uninstall을_보낸다() {
        struct Recorder(Vec<(String, Value)>);

        impl RemoteActions for Recorder {
            fn invoke(&mut self, command: &str, args: Value) -> Result<u32, InvokeError> {
                self.0.push((command.to_owned(), args));
                Ok(1)
            }

            fn notify_error(&mut self, _: taide_model::error::AppError) {}
            fn toast_info(&mut self, _: String) {}
            fn open_keybindings(&mut self, _: &Context) -> bool {
                false
            }
            fn show_tab(&mut self, _: &mut Ui, _: &ProjectId, _: &PaneId, _: &Tab) -> bool {
                false
            }
        }

        let project = ProjectId::new();
        let snapshot = ShellSnapshot {
            projects: Vec::new(),
            groups: Vec::new(),
            shell: taide_model::project::SessionShellState {
                tree: None,
                focused: None,
                window_chrome: Default::default(),
            },
            layouts: Default::default(),
            hide_status_in_zen: false,
            resizer_thickness: 0.0,
            welcome_on_empty_editor: false,
        };
        let mut state = State::default();
        let mut recorder = Recorder(Vec::new());
        for (action, expected) in [
            (
                taide_native_ui::intents::terminal_agent::HookAction::Install,
                "agent_hooks_install",
            ),
            (
                taide_native_ui::intents::terminal_agent::HookAction::Uninstall,
                "agent_hooks_uninstall",
            ),
        ] {
            apply_intent(
                &mut state,
                &mut recorder,
                &Strings::new(None),
                &snapshot,
                &Context::default(),
                Intent::AgentHooks {
                    project: project.clone(),
                    agent: "claude".into(),
                    action,
                },
            );
            let (command, args) = recorder.0.last().unwrap();
            assert_eq!(command, expected);
            assert_eq!(args["projectId"], json!(project));
            assert_eq!(args["agentName"], json!("claude"));
        }
    }

    const NEW_PATH: &str = "/repo/new.rs";
    const DIFF_TAB_NAME: &str = "new.rs (agent)";
    const CLEAN_PATH: &str = "/repo/clean.rs";
    const DIRTY_PATH: &str = "/repo/dirty.rs";
    const UNOPENED_PATH: &str = "/repo/unopened.rs";

    fn relayed(event: AppEvent) -> (String, String) {
        let (name, payload) = match event {
            AppEvent::IdeDiffRequested {
                request_id,
                project_id,
                old_path,
                new_path,
                new_contents,
                tab_name,
            } => (
                "ide:diff-requested",
                json!({"requestId": request_id, "projectId": project_id, "oldPath": old_path, "newPath": new_path, "newContents": new_contents, "tabName": tab_name}),
            ),
            AppEvent::IdeSaveRequested {
                request_id,
                project_id,
                path,
            } => (
                "ide:save-requested",
                json!({"requestId": request_id, "projectId": project_id, "path": path}),
            ),
            AppEvent::IdeCloseTabRequested {
                tab_name,
                request_id,
            } => (
                "ide:close-tab-requested",
                json!({"tabName": tab_name, "requestId": request_id}),
            ),
            other => panic!("not an IDE request event: {other:?}"),
        };
        let frame = json!({ "t": "event", "event": name, "payload": payload.to_string() });
        match server_text(&frame.to_string()) {
            Delivery::Event { event, payload } => (event, payload),
            other => panic!("event frame expected: {other:?}"),
        }
    }

    fn diff_requested(request_id: &str, project: &ProjectId) -> (String, String) {
        relayed(AppEvent::IdeDiffRequested {
            request_id: request_id.into(),
            project_id: project.clone(),
            old_path: NEW_PATH.into(),
            new_path: NEW_PATH.into(),
            new_contents: "new".into(),
            tab_name: DIFF_TAB_NAME.into(),
        })
    }

    #[derive(Debug, Deserialize, PartialEq)]
    #[serde(rename_all = "camelCase", deny_unknown_fields)]
    struct ServerOpenTab {
        project_id: ProjectId,
        kind: TabKind,
        title: String,
        target: Option<PaneId>,
        preview: bool,
    }

    #[derive(Debug, Deserialize, PartialEq, Eq)]
    #[serde(rename_all = "camelCase", deny_unknown_fields)]
    struct ServerResolveDiff {
        request_id: String,
        outcome: IdeDiffOutcome,
        content: Option<String>,
    }

    #[derive(Debug, Deserialize, PartialEq, Eq)]
    #[serde(rename_all = "camelCase", deny_unknown_fields)]
    struct ServerResolveSave {
        request_id: String,
        saved: bool,
    }

    #[test]
    fn ide_diff_request는_원본처럼_자동_열기가_켜져_있으면_claude_diff_탭을_열고_close_tab에는_응답하지_않는다()
     {
        let mut state = State::default();
        let mut ports = FakePorts {
            auto_open_diff: Some(true),
            ..FakePorts::default()
        };
        let project = ProjectId::new();
        let (event, payload) = diff_requested("diff-1", &project);
        assert!(state.event(&mut ports, &event, &payload).is_none());
        assert_eq!(
            server_args::<ServerOpenTab>(&ports, "layout_open_tab"),
            [ServerOpenTab {
                project_id: project.clone(),
                kind: TabKind::ClaudeDiff {
                    request_id: "diff-1".into(),
                    path: NEW_PATH.into(),
                },
                title: DIFF_TAB_NAME.into(),
                target: None,
                preview: false,
            }]
        );
        assert_eq!(ports.count("ide_resolve_diff"), 0);

        let (event, payload) = relayed(AppEvent::IdeCloseTabRequested {
            tab_name: DIFF_TAB_NAME.into(),
            request_id: Some("diff-1".into()),
        });
        assert!(state.event(&mut ports, &event, &payload).is_none());
        assert_eq!(ports.calls.len(), 1);
    }

    #[test]
    fn ide_diff_request는_원본처럼_자동_열기가_꺼져_있으면_탭_없이_rejected로_응답하고_설정을_모르면_보내지_않는다()
     {
        let mut state = State::default();
        let mut ports = FakePorts {
            auto_open_diff: Some(false),
            ..FakePorts::default()
        };
        let project = ProjectId::new();
        let (event, payload) = diff_requested("diff-2", &project);
        assert!(state.event(&mut ports, &event, &payload).is_none());
        assert_eq!(
            server_args::<ServerResolveDiff>(&ports, "ide_resolve_diff"),
            [ServerResolveDiff {
                request_id: "diff-2".into(),
                outcome: IdeDiffOutcome::Rejected,
                content: None,
            }]
        );
        assert_eq!(ports.count("layout_open_tab"), 0);

        ports.auto_open_diff = None;
        let (event, payload) = diff_requested("diff-3", &project);
        assert!(state.event(&mut ports, &event, &payload).is_none());
        assert_eq!(ports.calls.len(), 1);
    }

    fn file_tab_fixture(path: &str, dirty: bool) -> Tab {
        Tab {
            id: taide_model::ids::TabId::new(),
            kind: TabKind::File { path: path.into() },
            title: path.into(),
            pinned: false,
            preview: false,
            dirty,
            view_state: None,
        }
    }

    fn layout_fixture() -> ProjectLayout {
        let main = PaneId::new();
        let auxiliary = PaneId::new();
        ProjectLayout {
            version: taide_model::layout::LAYOUT_SCHEMA_VERSION,
            root: PaneNode::Leaf {
                id: main.clone(),
                tabs: vec![file_tab_fixture(CLEAN_PATH, false)],
                active: None,
            },
            focused_pane: main,
            revision: 0,
            closed_tabs: Vec::new(),
            auxiliary_windows: vec![taide_model::layout::AuxWindowLayout {
                slot: 1,
                root: PaneNode::Leaf {
                    id: auxiliary.clone(),
                    tabs: vec![file_tab_fixture(DIRTY_PATH, true)],
                    active: None,
                },
                focused_pane: auxiliary,
            }],
            shell_view: taide_model::layout::ShellViewState::default(),
        }
    }

    const SAVE_DOCUMENTS: usize = 4;
    const SAVE_VIEWS: usize = 8;
    const SAVE_UNDO_GROUPS: usize = 4;
    const SAVE_DOCUMENT_BYTES: usize = 1024;
    const DISK_CONTENT: &str = "disk";
    const OPEN_SEQ: u32 = 1_000;

    #[derive(Debug, Deserialize, PartialEq, Eq)]
    #[serde(rename_all = "camelCase", deny_unknown_fields)]
    struct ServerFileSave {
        path: String,
        content: String,
    }

    fn save_files() -> FileViews {
        FileViews::new(taide_native_editor::store::EditorLimits {
            max_documents: SAVE_DOCUMENTS,
            max_views: SAVE_VIEWS,
            max_undo_groups: SAVE_UNDO_GROUPS,
            max_document_bytes: SAVE_DOCUMENT_BYTES,
        })
        .expect("file views")
    }

    fn browser_buffer(
        files: &mut FileViews,
        path: &str,
        read_only: bool,
    ) -> taide_native_editor::view::ViewId {
        let key = taide_native_editor::view::ViewKey {
            window: "remote".into(),
            pane: PaneId::new(),
            tab: taide_model::ids::TabId::new(),
        };
        files.bind(key.clone(), path).expect("bind buffer");
        files.read_sent(path.into(), OPEN_SEQ);
        let opened = taide_model::file::OpenedFile {
            path: path.into(),
            content: DISK_CONTENT.into(),
            language_id: "rust".into(),
            byte_size: DISK_CONTENT.len().try_into().unwrap(),
            line_count: 1,
            tier: taide_model::file::FileSizeTier::Normal,
            read_only,
            encoding_lossy: false,
            modified_ms: 1.0,
            editor_config: taide_model::file::EditorConfigOptions::default(),
        };
        assert!(files.response(
            OPEN_SEQ,
            &Ok(ResponsePayload::Json(serde_json::to_value(opened).unwrap()))
        ));
        files.view(&key).expect("loaded buffer")
    }

    fn type_into(files: &mut FileViews, view: taide_native_editor::view::ViewId) -> String {
        taide_native_editor::editing::replace_selections(files.store_mut(), view, "typed", None)
            .expect("edit buffer");
        let document = files.store().views().get(view).unwrap().document;
        files
            .store()
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string()
    }

    fn save_event(
        state: &mut State,
        ports: &mut FakePorts,
        project: &ProjectId,
        path: &str,
        id: &str,
    ) -> SaveRequest {
        let (event, payload) = relayed(AppEvent::IdeSaveRequested {
            request_id: id.into(),
            project_id: project.clone(),
            path: path.into(),
        });
        let request = state.event(ports, &event, &payload).expect("save request");
        assert_eq!(
            (
                request.request_id.as_str(),
                &request.project_id,
                request.path.as_str()
            ),
            (id, project, path)
        );
        request
    }

    fn file_reply(
        state: &mut State,
        ports: &mut FakePorts,
        files: &mut FileViews,
        seq: u32,
        reply: &Result<ResponsePayload, Value>,
    ) {
        assert!(files.response(seq, reply));
        for event in files.take_events() {
            state.save_finished(ports, &event);
        }
    }

    #[test]
    fn ide_save_request는_원본처럼_사용자_조작_없이_탭_dirty와_문서_상태로_바로_응답한다() {
        let mut state = State::default();
        let mut ports = FakePorts::default();
        let project = ProjectId::new();
        let layout = layout_fixture();
        let opened = |path: &str, read_only: bool| {
            let mut files = save_files();
            browser_buffer(&mut files, path, read_only);
            files
        };

        for (path, id, mut files, layout, expected) in [
            (
                UNOPENED_PATH,
                "save-none",
                save_files(),
                Some(&layout),
                true,
            ),
            (
                CLEAN_PATH,
                "save-clean",
                opened(CLEAN_PATH, false),
                Some(&layout),
                true,
            ),
            (DIRTY_PATH, "save-no-layout", save_files(), None, true),
            (
                DIRTY_PATH,
                "save-missing",
                save_files(),
                Some(&layout),
                false,
            ),
            (
                DIRTY_PATH,
                "save-readonly",
                opened(DIRTY_PATH, true),
                Some(&layout),
                false,
            ),
        ] {
            let request = save_event(&mut state, &mut ports, &project, path, id);
            state.answer_save(&mut ports, &mut files, layout, request);
            assert_eq!(
                server_args::<ServerResolveSave>(&ports, "ide_resolve_save").last(),
                Some(&ServerResolveSave {
                    request_id: id.into(),
                    saved: expected,
                })
            );
        }
        assert_eq!(ports.count("file_save"), 0);
    }

    #[test]
    fn ide_save는_dirty_원격_버퍼를_file_save로_저장한_뒤_서버_응답으로_답하고_끊기면_기다리던_요청을_버린다()
     {
        let mut state = State::default();
        let mut ports = FakePorts::default();
        let project = ProjectId::new();
        let layout = layout_fixture();
        let mut files = save_files();
        let view = browser_buffer(&mut files, DIRTY_PATH, false);

        let content = type_into(&mut files, view);
        let request = save_event(&mut state, &mut ports, &project, DIRTY_PATH, "save-ok");
        state.answer_save(&mut ports, &mut files, Some(&layout), request);
        assert_eq!(
            server_args::<ServerFileSave>(&ports, "file_save"),
            [ServerFileSave {
                path: DIRTY_PATH.into(),
                content,
            }]
        );
        assert_eq!(ports.count("ide_resolve_save"), 0);
        let saved = positions(&ports, "file_save")[0];
        let server_ok = Ok(ResponsePayload::Json(serde_json::to_value(()).unwrap()));
        file_reply(&mut state, &mut ports, &mut files, saved, &server_ok);
        assert_eq!(
            server_args::<ServerResolveSave>(&ports, "ide_resolve_save"),
            [ServerResolveSave {
                request_id: "save-ok".into(),
                saved: true,
            }]
        );

        type_into(&mut files, view);
        let request = save_event(&mut state, &mut ports, &project, DIRTY_PATH, "save-err");
        state.answer_save(&mut ports, &mut files, Some(&layout), request);
        let failed = positions(&ports, "file_save")[1];
        let server_err = server_error(AppError::Io("read-only volume".into()));
        file_reply(&mut state, &mut ports, &mut files, failed, &server_err);
        assert_eq!(
            server_args::<ServerResolveSave>(&ports, "ide_resolve_save").last(),
            Some(&ServerResolveSave {
                request_id: "save-err".into(),
                saved: false,
            })
        );

        type_into(&mut files, view);
        let request = save_event(&mut state, &mut ports, &project, DIRTY_PATH, "save-cut");
        state.answer_save(&mut ports, &mut files, Some(&layout), request);
        assert_eq!(ports.count("file_save"), 3);
        files.disconnected();
        state.disconnected();
        for event in files.take_events() {
            state.save_finished(&mut ports, &event);
        }
        assert_eq!(ports.count("ide_resolve_save"), 2);
    }
}
