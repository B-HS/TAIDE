use std::collections::{BTreeSet, HashMap};

use egui::{Context, Sense, Ui};
use serde::Deserialize;
use serde_json::{Value, json};
use taide_model::{
    agent::{AgentHooksStatus, DetectedAgent},
    ide::{IdeDiagnostic, IdeDiffOutcome, IdeSelectionInput, IdeStatus},
    ids::{PaneId, ProjectId},
    layout::{Tab, TabKind},
    task::Task,
    terminal::PtyAttachResult,
};
use taide_native_terminal_emulator::{Limits, Size, TerminalCore};
use taide_native_ui::intents::terminal_agent::Intent;
use taide_native_ui::snapshot::ShellSnapshot;
use taide_native_ui::terminal_surface::{Appearance, encode_event, show_grid, terminal_size};

use crate::channels::{ChannelEvent, ChannelId, ChannelMessage, ChannelSubscription};
use crate::remote_surfaces::{RemoteActions, Strings};
use crate::{InvokeError, ResponsePayload};

pub const DEFAULT_HISTORY: usize = 1_000;

pub trait Ports {
    fn invoke(&mut self, command: &str, args: Value) -> Result<u32, InvokeError>;
    fn open_channel(&mut self) -> Option<ChannelSubscription>;
    fn drain_channel(&mut self, id: ChannelId) -> Vec<ChannelEvent>;
    fn close_channel(&mut self, id: ChannelId);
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
    hooks: HashMap<(ProjectId, String), AgentHooksStatus>,
    ide_status: Option<IdeStatus>,
    ide_events: Vec<(String, Value)>,
    terminal_events: Vec<(String, Value)>,
    diff_requests: Vec<DiffRequest>,
    save_requests: Vec<SaveRequest>,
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

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiffRequest {
    pub request_id: String,
    pub project_id: ProjectId,
    pub old_path: String,
    pub new_path: String,
    pub new_contents: String,
    pub tab_name: String,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveRequest {
    pub request_id: String,
    pub project_id: ProjectId,
    pub path: String,
}

pub enum IdeOpen {
    Diff { project: ProjectId, path: String },
    Save { project: ProjectId, path: String },
}

const EVENT_RING: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AttachState {
    NotAttempted,
    Pending,
    Attached,
    Failed,
    Ended,
}

struct Session {
    session_id: String,
    core: TerminalCore,
    channel: Option<ChannelId>,
    subscription: Option<u32>,
    size: Size,
    attach: AttachState,
    failure: Option<String>,
}

enum Pending {
    Spawn {
        tab: String,
        closed: bool,
        channel: ChannelId,
    },
    Attach {
        tab: String,
    },
    Agents {
        project: ProjectId,
    },
    Tasks {
        project: ProjectId,
    },
    Hooks {
        project: ProjectId,
        agent: String,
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
        let cell = appearance.cell_size(ui);
        let available = ui.available_rect_before_wrap();
        let (columns, rows) = terminal_size(available, cell);
        self.ensure(
            ports,
            OpenRequest {
                tab: &key,
                project: request.project,
                pane: request.pane,
                cwd: cwd.as_deref().or(request.default_cwd),
                session_id,
                columns,
                rows,
                history: request.history,
            },
        );
        let Some(session) = self.sessions.get_mut(&key) else {
            return false;
        };
        if session.size.columns != columns || session.size.rows != rows {
            let _ = session.core.resize(Size { columns, rows });
            session.size = Size { columns, rows };
            if !session.session_id.is_empty() {
                let _ = ports.invoke(
                    "pty_resize",
                    json!({
                        "sessionId": session.session_id,
                        "cols": columns,
                        "rows": rows,
                    }),
                );
            }
        }
        let (rect, response) = ui.allocate_exact_size(available.size(), Sense::click());
        if response.clicked() {
            response.request_focus();
        }
        let focused = response.has_focus();
        let writes = {
            let mut writes = Vec::new();
            if let Err(error) = show_grid(ui, rect, &session.core, appearance, focused) {
                session.failure = Some(format!("{error:?}"));
            }
            if focused {
                let events = ui.input(|input| input.events.clone());
                for event in events {
                    if let Some(bytes) = encode_event(&session.core, &event) {
                        writes.push(bytes);
                    }
                }
            }
            writes
        };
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
            let Ok(core) = TerminalCore::new(size, history.max(1), Limits::default()) else {
                return;
            };
            self.sessions.insert(
                tab.to_owned(),
                Session {
                    session_id: session_id.to_owned(),
                    core,
                    channel: None,
                    subscription: None,
                    size,
                    attach: AttachState::NotAttempted,
                    failure: None,
                },
            );
            if session_id.is_empty() {
                self.spawn(ports, tab, project, cwd, columns, rows);
            } else {
                self.attach(ports, tab);
            }
            return;
        }
        let needs_attach = self.sessions.get(tab).is_some_and(|session| {
            session.attach == AttachState::NotAttempted
                && session.channel.is_none()
                && !session.session_id.is_empty()
        });
        if needs_attach {
            self.attach(ports, tab);
        }
    }

    fn spawn(
        &mut self,
        ports: &mut impl Ports,
        tab: &str,
        project: &ProjectId,
        cwd: Option<&str>,
        columns: u16,
        rows: u16,
    ) {
        let Some(channel) = ports.open_channel() else {
            if let Some(session) = self.sessions.get_mut(tab) {
                session.attach = AttachState::Failed;
            }
            self.fail(tab, "terminal channel capacity is exhausted");
            return;
        };
        let args = json!({
            "opts": {
                "projectId": project,
                "cwd": cwd.unwrap_or_default(),
                "shell": Value::Null,
                "cols": columns,
                "rows": rows,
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
                    },
                );
            }
            Err(error) => {
                ports.close_channel(channel.id());
                if let Some(session) = self.sessions.get_mut(tab) {
                    session.attach = AttachState::Failed;
                }
                self.fail(tab, &format!("{error:?}"));
            }
        }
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
            if let Some(session) = self.sessions.get_mut(tab) {
                session.attach = AttachState::Failed;
            }
            self.fail(tab, "terminal channel capacity is exhausted");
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
                self.pending
                    .insert(seq, Pending::Attach { tab: tab.into() });
            }
            Err(error) => {
                ports.close_channel(channel.id());
                if let Some(session) = self.sessions.get_mut(tab) {
                    session.attach = AttachState::Failed;
                }
                self.fail(tab, &format!("{error:?}"));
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
                            self.fail(&tab, "pty_spawn returned a non-string session id");
                            return true;
                        };
                        if let Some(session) = self.sessions.get_mut(&tab) {
                            session.session_id = session_id.to_owned();
                            session.failure = None;
                        }
                        let _ = ports.invoke(
                            "layout_set_terminal_session",
                            json!({"tabId": tab, "sessionId": session_id}),
                        );
                        self.attach(ports, &tab);
                    }
                    Ok(ResponsePayload::Binary(_)) => {
                        if let Some(session) = self.sessions.get_mut(&tab) {
                            session.attach = AttachState::Failed;
                        }
                        self.fail(&tab, "pty_spawn returned a binary payload");
                    }
                    Err(value) => {
                        if let Some(session) = self.sessions.get_mut(&tab) {
                            session.attach = AttachState::Failed;
                        }
                        self.fail(&tab, &format!("{value}"));
                    }
                }
            }
            Pending::Attach { tab } => match result {
                Ok(ResponsePayload::Json(value)) => {
                    match serde_json::from_value::<PtyAttachResult>(value.clone()) {
                        Ok(attached) => {
                            if let Some(session) = self.sessions.get_mut(&tab) {
                                session.subscription = Some(attached.subscription_id);
                                session.attach = AttachState::Attached;
                                session.failure = None;
                            }
                        }
                        Err(error) => self.fail_attach(ports, &tab, &format!("{error}")),
                    }
                }
                Ok(ResponsePayload::Binary(_)) => {
                    self.fail_attach(ports, &tab, "pty_attach returned a binary payload");
                }
                Err(value) => self.fail_attach(ports, &tab, &format!("{value}")),
            },
            Pending::Agents { project } => {
                if let Ok(ResponsePayload::Json(value)) = result
                    && let Ok(agents) = serde_json::from_value::<Vec<DetectedAgent>>(value.clone())
                {
                    let names: Vec<String> =
                        agents.iter().map(|agent| agent.name.clone()).collect();
                    self.agents.insert(project.clone(), agents);
                    for name in names {
                        self.hooks_status(ports, &project, &name);
                    }
                }
            }
            Pending::Tasks { project } => {
                if let Ok(ResponsePayload::Json(value)) = result
                    && let Ok(tasks) = serde_json::from_value::<Vec<Task>>(value.clone())
                {
                    self.tasks.insert(project, tasks);
                }
            }
            Pending::Hooks { project, agent } => {
                if let Ok(ResponsePayload::Json(value)) = result
                    && let Ok(status) = serde_json::from_value::<AgentHooksStatus>(value.clone())
                {
                    self.hooks.insert((project, agent), status);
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

    pub fn event(&mut self, name: &str, payload: &str) -> Option<IdeOpen> {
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
                if let Ok(request) = serde_json::from_value::<DiffRequest>(value.clone()) {
                    let open = IdeOpen::Diff {
                        project: request.project_id.clone(),
                        path: request.new_path.clone(),
                    };
                    self.diff_requests.push(request);
                    return Some(open);
                }
                push_event(&mut self.ide_events, name, value);
            }
            "ide:save-requested" => {
                if let Ok(request) = serde_json::from_value::<SaveRequest>(value.clone()) {
                    let open = IdeOpen::Save {
                        project: request.project_id.clone(),
                        path: request.path.clone(),
                    };
                    self.save_requests.push(request);
                    return Some(open);
                }
                push_event(&mut self.ide_events, name, value);
            }
            "ide:close-tab-requested" => {
                push_event(&mut self.ide_events, name, value);
            }
            "terminal:spawned"
            | "terminal:exited"
            | "terminal:cwd-changed"
            | "terminal:command-finished" => {
                push_event(&mut self.terminal_events, name, value);
            }
            _ => {}
        }
        None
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

    pub fn ide_events(&self) -> &[(String, Value)] {
        &self.ide_events
    }

    pub fn terminal_events(&self) -> &[(String, Value)] {
        &self.terminal_events
    }

    pub fn diff_request_for(&self, path: &str) -> Option<&DiffRequest> {
        self.diff_requests
            .iter()
            .find(|request| request.new_path == path)
    }

    pub fn save_request_for(&self, path: &str) -> Option<&SaveRequest> {
        self.save_requests
            .iter()
            .find(|request| request.path == path)
    }

    pub fn answer_diff(
        &mut self,
        ports: &mut impl Ports,
        request_id: &str,
        saved: bool,
        content: Option<&str>,
    ) {
        self.diff_requests
            .retain(|request| request.request_id != request_id);
        let outcome = if saved {
            IdeDiffOutcome::Saved
        } else {
            IdeDiffOutcome::Rejected
        };
        self.resolve_diff(ports, request_id, outcome, content);
    }

    pub fn answer_save(&mut self, ports: &mut impl Ports, request_id: &str, saved: bool) {
        self.save_requests
            .retain(|request| request.request_id != request_id);
        self.resolve_save(ports, request_id, saved);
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

    pub fn hooks_status(&mut self, ports: &mut impl Ports, project: &ProjectId, agent: &str) {
        if let Ok(seq) = ports.invoke(
            "agent_hooks_status",
            json!({"projectId": project, "agentName": agent}),
        ) {
            self.pending.insert(
                seq,
                Pending::Hooks {
                    project: project.clone(),
                    agent: agent.to_owned(),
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
        for session in self.sessions.values_mut() {
            let Some(channel) = session.channel else {
                continue;
            };
            for event in ports.drain_channel(channel) {
                match event {
                    ChannelEvent::Message {
                        message: ChannelMessage::Binary(bytes),
                        ..
                    } => {
                        if let Err(error) = session.core.advance(&bytes) {
                            session.failure = Some(format!("{error:?}"));
                        }
                    }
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
        }
    }

    pub fn write(&mut self, ports: &mut impl Ports, tab: &str, bytes: &[u8]) {
        let Some(session) = self.sessions.get_mut(tab) else {
            return;
        };
        if session.session_id.is_empty() {
            return;
        }
        let Ok(data) = std::str::from_utf8(bytes) else {
            session.failure = Some("terminal input is not valid UTF-8".into());
            return;
        };
        let _ = ports.invoke(
            "pty_write",
            json!({"sessionId": session.session_id, "data": data}),
        );
    }

    pub fn disconnected(&mut self) {
        for session in self.sessions.values_mut() {
            session.channel = None;
            session.subscription = None;
            if matches!(session.attach, AttachState::Pending | AttachState::Attached) {
                session.attach = AttachState::NotAttempted;
            }
        }
        self.pending.clear();
    }

    pub fn reconnect(&mut self, ports: &mut impl Ports) {
        let tabs: Vec<String> = self
            .sessions
            .iter()
            .filter(|(_, session)| session.channel.is_none() && !session.session_id.is_empty())
            .map(|(tab, _)| tab.clone())
            .collect();
        for tab in tabs {
            if let Some(session) = self.sessions.get_mut(&tab) {
                session.attach = AttachState::NotAttempted;
            }
            self.attach(ports, &tab);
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
        for pending in self.pending.values_mut() {
            if let Pending::Spawn {
                tab: pending_tab,
                closed,
                ..
            } = pending
                && pending_tab == tab
            {
                *closed = true;
            }
        }
        self.pending
            .retain(|_, pending| !matches!(pending, Pending::Attach { tab: pending_tab } if pending_tab == tab));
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

    fn fail(&mut self, tab: &str, message: &str) {
        if let Some(session) = self.sessions.get_mut(tab) {
            session.failure = Some(message.to_owned());
        }
    }

    fn fail_attach(&mut self, ports: &mut impl Ports, tab: &str, message: &str) {
        if let Some(session) = self.sessions.get_mut(tab) {
            session.attach = AttachState::Failed;
            session.subscription = None;
            let channel = session.channel.take();
            session.failure = Some(message.to_owned());
            if let Some(channel) = channel {
                ports.close_channel(channel);
            }
        }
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

fn push_event(events: &mut Vec<(String, Value)>, name: &str, value: Value) {
    events.push((name.to_owned(), value));
    if events.len() > EVENT_RING {
        events.remove(0);
    }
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
            encode_event(&session.core, &event).expect("encoded key")
        };
        state.write(&mut ports, "tab-1", &bytes);
        let write = ports.call("pty_write").expect("pty_write");
        assert_eq!(write["sessionId"], json!("term-9"));
        assert_eq!(write["data"], json!("a"));
    }

    #[test]
    fn resize는_pty_resize로_인자를_보내고_attach는_subscription을_기록한다() {
        let mut state = State::default();
        let mut ports = FakePorts::default();
        let project = ProjectId::new();
        let pane = PaneId::new();
        state.ensure(
            &mut ports,
            open("tab-1", &project, &pane, Some("/repo"), "term-7"),
        );
        let attach = ports.call("pty_attach").expect("pty_attach");
        assert_eq!(attach["sessionId"], json!("term-7"));
        assert!(
            attach["onData"]
                .as_str()
                .is_some_and(|value| value.starts_with("__CHANNEL__:"))
        );
        assert!(state.response(
            1,
            &Ok(ResponsePayload::Json(
                json!({"subscriptionId": 7, "replayBytes": 0})
            )),
            &mut ports
        ));
        assert_eq!(state.session("tab-1").unwrap().subscription, Some(7));

        state.sessions.get_mut("tab-1").unwrap().size = Size {
            columns: 80,
            rows: 24,
        };
        let session_id = state.session("tab-1").unwrap().session_id.clone();
        let _ = ports.invoke(
            "pty_resize",
            json!({"sessionId": session_id, "cols": 100, "rows": 30}),
        );
        let resize = ports.call("pty_resize").expect("pty_resize");
        assert_eq!(resize["sessionId"], json!("term-7"));
        assert_eq!(resize["cols"], json!(100));
        assert_eq!(resize["rows"], json!(30));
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
        assert!(state.response(
            1,
            &Ok(ResponsePayload::Json(
                json!({"subscriptionId": 3, "replayBytes": 0})
            )),
            &mut ports
        ));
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
        state.response(
            1,
            &Ok(ResponsePayload::Json(
                json!({"subscriptionId": 5, "replayBytes": 0}),
            )),
            &mut ports,
        );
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
        let project = ProjectId::new();
        state.event(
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
    fn detect_tasks와_hook은_project_id와_agent_name으로_호출한다() {
        let mut state = State::default();
        let mut ports = FakePorts::default();
        let project = ProjectId::new();
        state.detect_tasks(&mut ports, &project);
        assert_eq!(
            ports.call("detect_tasks").unwrap()["projectId"],
            json!(project)
        );
        state.hooks_status(&mut ports, &project, "claude");
        let status = ports.call("agent_hooks_status").expect("hooks status");
        assert_eq!(status["projectId"], json!(project));
        assert_eq!(status["agentName"], json!("claude"));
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
        state.response(1, &Err(json!({"code": "NotFound"})), &mut ports);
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
        state.response(
            1,
            &Ok(ResponsePayload::Json(
                json!({"subscriptionId": 3, "replayBytes": 0}),
            )),
            &mut ports,
        );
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
        assert_eq!(
            state.session("tab-1").unwrap().failure.as_deref(),
            Some("terminal input is not valid UTF-8")
        );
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

    #[test]
    fn ide_diff_request는_파일을_열고_accept와_reject가_resolve_diff로_응답한다() {
        let mut state = State::default();
        let mut ports = FakePorts::default();
        let project = ProjectId::new();
        let open = state.event(
            "ide:diff-requested",
            &json!({
                "requestId": "diff-1",
                "projectId": project,
                "oldPath": "/repo/old.rs",
                "newPath": "/repo/new.rs",
                "newContents": "new",
                "tabName": "new.rs (agent)"
            })
            .to_string(),
        );
        assert!(matches!(
            open,
            Some(IdeOpen::Diff { path, .. }) if path == "/repo/new.rs"
        ));
        assert_eq!(
            state.diff_request_for("/repo/new.rs").unwrap().tab_name,
            "new.rs (agent)"
        );
        state.answer_diff(&mut ports, "diff-1", true, Some("new"));
        let accept = ports.call("ide_resolve_diff").expect("resolve diff");
        assert_eq!(accept["requestId"], json!("diff-1"));
        assert_eq!(accept["outcome"], json!("saved"));
        assert_eq!(accept["content"], json!("new"));

        state.event(
            "ide:diff-requested",
            &json!({
                "requestId": "diff-2",
                "projectId": project,
                "oldPath": "/repo/old.rs",
                "newPath": "/repo/new.rs",
                "newContents": "new",
                "tabName": "new.rs (agent)"
            })
            .to_string(),
        );
        state.answer_diff(&mut ports, "diff-2", false, None);
        let reject = ports.calls.last().unwrap();
        assert_eq!(reject.1["outcome"], json!("rejected"));
        assert_eq!(reject.1["content"], Value::Null);
    }

    #[test]
    fn ide_save_request는_resolve_save로_응답한다() {
        let mut state = State::default();
        let mut ports = FakePorts::default();
        let project = ProjectId::new();
        let open = state.event(
            "ide:save-requested",
            &json!({
                "requestId": "save-1",
                "projectId": project,
                "path": "/repo/a.rs"
            })
            .to_string(),
        );
        assert!(matches!(
            open,
            Some(IdeOpen::Save { path, .. }) if path == "/repo/a.rs"
        ));
        assert!(state.save_request_for("/repo/a.rs").is_some());
        state.answer_save(&mut ports, "save-1", true);
        let saved = ports.call("ide_resolve_save").expect("resolve save");
        assert_eq!(saved["requestId"], json!("save-1"));
        assert_eq!(saved["saved"], json!(true));
        assert!(state.save_request_for("/repo/a.rs").is_none());
    }
}
