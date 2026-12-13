use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use egui::{Context, Ui};
use serde_json::{Value, json};
use taide_model::error::{AppError, AppErrorKind};
use taide_model::ids::{PaneId, ProjectId, ShellSlotId, TabId};
use taide_model::layout::{LAYOUT_SCHEMA_VERSION, PaneNode, ProjectLayout, Tab, TabKind};
use taide_model::project::{
    ProjectDisplay, ProjectRef, SessionShellState, ShellSlotTree, WindowChrome,
};
use taide_model::search::{SearchFileMatches, SearchLineMatch, SearchQuery};
use taide_model::tree::TreeEntryKind;
use taide_native_ui::delete_dialog::Request as DeleteRequest;
use taide_native_ui::explorer::{
    ClipboardEntry, ClipboardMode, CreateRequest, PasteRequest, RenameRequest,
};
use taide_native_ui::search_panel::Panel;
use taide_native_ui::search_stream::{Session, Streams};
use taide_native_ui::shell::ExplorerMount;
use taide_native_ui::snapshot::ShellSnapshot;
use taide_native_ui::surfaces::explorer_search::ExplorerSearchSurfaces;
use taide_native_ui::symbol_sidebar::View;
use taide_remote_web::channels::{ChannelId, ChannelSubscription, Channels};
use taide_remote_web::explorer_ui::{ExplorerUi, MountKey, Request};
use taide_remote_web::remote_surfaces::{
    Rejected, RemoteActions, RemoteRequests, RemoteState, RemoteSurfaces,
};
use taide_remote_web::{Delivery, InvokeError, ResponsePayload};
use taide_remote_wire::REMOTE_CHANNEL_PREFIX;
use taide_remote_wire::client::Client;
use taide_remote_wire::protocol::{channel_end_frame, channel_json_frame, response_frame};

const PROJECT: &str = "prj-synthetic";
const SLOT: &str = "slot-synthetic";
const PANE: &str = "pane-synthetic";
const TAB: &str = "tab-synthetic";
const ROOT: &str = "/synthetic";

struct Recorder {
    calls: Vec<(String, Value)>,
    explorer: ExplorerUi,
    channels: Channels,
    client: Client,
    requests: RemoteRequests,
    reported: Vec<Rejected>,
    notified: Vec<AppError>,
}

impl Default for Recorder {
    fn default() -> Self {
        let mut client = Client::new();
        let connection = client.connection();
        client.opened(connection).unwrap();
        Self {
            calls: Vec::new(),
            explorer: ExplorerUi::default(),
            channels: Channels::new(),
            client,
            requests: RemoteRequests::default(),
            reported: Vec::new(),
            notified: Vec::new(),
        }
    }
}

impl Recorder {
    fn server_text(&mut self, frame: &str) -> Delivery {
        let connection = self.client.connection();
        self.client.text(connection, frame).unwrap()
    }

    fn server_search_batch(&mut self, channel: u32, index: u32, batch: &SearchFileMatches) {
        let text = serde_json::to_string(batch).unwrap();
        let message = serde_json::from_str(&text).unwrap_or(Value::Null);
        let delivery = self.server_text(&channel_json_frame(channel, index, message));
        assert!(self.channels.dispatch(delivery));
    }

    fn server_channel_end(&mut self, channel: u32, index: u32) -> bool {
        let delivery = self.server_text(&channel_end_frame(channel, index));
        self.channels.dispatch(delivery)
    }

    fn server_response(&mut self, seq: u32, ok: bool, payload: Value) -> bool {
        let Delivery::Response { seq, result } =
            self.server_text(&response_frame(seq, ok, payload))
        else {
            panic!("response frame");
        };
        if let Some(rejected) = self.requests.response(seq, &result) {
            self.report_rejection(rejected);
        }
        self.explorer.response(seq, &result)
    }

    fn sent(&self, command: &str) -> Vec<(u32, Value)> {
        self.calls
            .iter()
            .enumerate()
            .filter(|(_, (name, _))| name == command)
            .map(|(index, (_, args))| (u32::try_from(index + 1).unwrap(), args.clone()))
            .collect()
    }
}

impl RemoteActions for Recorder {
    fn invoke(&mut self, command: &str, args: Value) -> Result<u32, InvokeError> {
        let invocation = self.client.invoke(command, args.clone())?;
        self.calls.push((command.into(), args));
        assert_eq!(usize::try_from(invocation.seq).unwrap(), self.calls.len());
        self.requests.sent(invocation.seq, command);
        Ok(invocation.seq)
    }

    fn notify_error(&mut self, error: AppError) {
        self.notified.push(error);
    }

    fn report_rejection(&mut self, rejected: Rejected) {
        self.reported.push(rejected);
    }

    fn toast_info(&mut self, _: String) {}

    fn open_keybindings(&mut self, _: &Context) -> bool {
        true
    }

    fn show_tab(&mut self, _: &mut Ui, _: &ProjectId, _: &PaneId, _: &Tab) -> bool {
        true
    }

    fn explorer_ui(&mut self) -> Option<&mut ExplorerUi> {
        Some(&mut self.explorer)
    }

    fn open_channel(&mut self) -> Option<ChannelSubscription> {
        self.channels.open()
    }

    fn close_channel(&mut self, id: ChannelId) {
        let _ = self.channels.close(id);
    }
}

fn project() -> ProjectId {
    ProjectId(PROJECT.into())
}

fn slot() -> ShellSlotId {
    ShellSlotId(SLOT.into())
}

fn page() -> taide_model::tree::TreeRowPage {
    serde_json::from_value(json!({
        "total": 1,
        "rows": [{
            "path": "/synthetic/src/main.rs",
            "name": "main.rs",
            "kind": "file",
            "depth": 0,
            "expanded": false,
            "hasChildren": false,
        }],
    }))
    .unwrap()
}

fn snapshot() -> ShellSnapshot {
    let project = project();
    let pane = PaneId(PANE.into());
    let slot = slot();
    ShellSnapshot {
        projects: vec![ProjectRef {
            id: project.clone(),
            root: ROOT.into(),
            name: "Synthetic".into(),
            display: ProjectDisplay::default(),
            root_missing: false,
        }],
        groups: Vec::new(),
        shell: SessionShellState {
            tree: Some(ShellSlotTree::Leaf {
                slot_id: slot.clone(),
                project_id: project.clone(),
            }),
            focused: Some(slot),
            window_chrome: WindowChrome::default(),
        },
        layouts: HashMap::from([(
            project,
            ProjectLayout {
                version: LAYOUT_SCHEMA_VERSION,
                root: PaneNode::Leaf {
                    id: pane.clone(),
                    tabs: vec![Tab {
                        id: TabId(TAB.into()),
                        kind: TabKind::File {
                            path: "/synthetic/src/main.rs".into(),
                        },
                        title: "main.rs".into(),
                        pinned: false,
                        preview: false,
                        dirty: false,
                        view_state: None,
                    }],
                    active: Some(TabId(TAB.into())),
                },
                focused_pane: pane,
                revision: 1,
                closed_tabs: Vec::new(),
                auxiliary_windows: Vec::new(),
                shell_view: Default::default(),
            },
        )]),
        hide_status_in_zen: false,
        resizer_thickness: 4.0,
        welcome_on_empty_editor: false,
    }
}

#[test]
fn tree_rows_응답은_프로젝트_slot_페이지로_반영된다() {
    let snapshot = snapshot();
    let project = project();
    let slot = slot();
    let mount = ExplorerMount::Slot(&slot);
    let key = MountKey::new(&project, mount);
    let mut recorder = Recorder::default();
    let context = Context::default();
    let mut state = RemoteState::default();
    {
        let mut surfaces = RemoteSurfaces::new(&mut recorder, &snapshot, None, &mut state);
        let frame = surfaces.begin_explorer(&project, mount);
        surfaces.finish_explorer(&context, &project, mount, frame);
    }
    assert_eq!(recorder.calls.len(), 1);
    assert_eq!(recorder.calls[0].0, "tree_rows");
    assert_eq!(
        recorder.calls[0].1,
        json!({"projectId": PROJECT, "offset": 0, "limit": null})
    );
    let result = Ok(ResponsePayload::Json(json!({
        "total": 1,
        "rows": [{
            "path": "/synthetic/src/main.rs",
            "name": "main.rs",
            "kind": "file",
            "depth": 0,
            "expanded": false,
            "hasChildren": false,
        }],
    })));
    assert!(recorder.explorer.response(1, &result));
    let page = recorder.explorer.page(&key).expect("page cached");
    assert_eq!(page.total, 1);
    assert_eq!(page.rows[0].path, "/synthetic/src/main.rs");
}

#[test]
fn toggle_요청은_tree_toggle_path_인자를_보낸다() {
    let snapshot = snapshot();
    let project = project();
    let slot = slot();
    let mount = ExplorerMount::Slot(&slot);
    let key = MountKey::new(&project, mount);
    let mut recorder = Recorder::default();
    recorder.explorer.set_page(key.clone(), page());
    let context = Context::default();
    let mut state = RemoteState::default();
    {
        let mut surfaces = RemoteSurfaces::new(&mut recorder, &snapshot, None, &mut state);
        let mut frame = surfaces.begin_explorer(&project, mount);
        frame.push(Request::Toggle {
            key: key.clone(),
            path: "/synthetic/src".into(),
        });
        surfaces.finish_explorer(&context, &project, mount, frame);
    }
    assert_eq!(
        recorder.calls,
        vec![(
            "tree_toggle".into(),
            json!({"projectId": PROJECT, "path": "/synthetic/src"})
        )]
    );
}

#[test]
fn fs_changed는_해당_프로젝트_페이지를_무효화하고_rows를_다시_요청한다() {
    let project = project();
    let slot = slot();
    let key = MountKey::new(&project, ExplorerMount::Slot(&slot));
    let mut ui = ExplorerUi::default();
    ui.set_page(key.clone(), page());
    assert!(ui.page(&key).is_some());
    let calls = ui.event("fs:changed", &json!({"projectId": PROJECT}).to_string());
    assert!(ui.page(&key).is_none());
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].0, key);
    assert_eq!(calls[0].1.command, "tree_rows");
    assert_eq!(
        calls[0].1.args,
        json!({"projectId": PROJECT, "offset": 0, "limit": null})
    );
}

#[test]
fn delete_확정은_file_delete와_deleted_path_change를_보낸다() {
    let project = project();
    let key = MountKey::new(&project, ExplorerMount::Slot(&slot()));
    let request = DeleteRequest {
        project: project.clone(),
        path: "/synthetic/a.rs".into(),
        name: "a.rs".into(),
    };
    let call = Request::Delete {
        key: key.clone(),
        request: request.clone(),
    }
    .call();
    assert_eq!(call.command, "file_delete");
    assert_eq!(call.args, json!({"path": "/synthetic/a.rs"}));

    let mut ui = ExplorerUi::default();
    ui.sent_delete(1, request);
    assert!(ui.response(1, &Ok(ResponsePayload::Json(json!({})))));
    let follow = ui.take_follow_ups();
    assert_eq!(follow.len(), 1);
    let change = follow[0].call();
    assert_eq!(change.command, "layout_apply_path_change");
    assert_eq!(
        change.args,
        json!({
            "projectId": PROJECT,
            "change": {"kind": "deleted", "path": "/synthetic/a.rs"},
        })
    );
}

#[test]
fn create는_file_create_is_dir_인자를_보낸다() {
    let project = project();
    let key = MountKey::new(&project, ExplorerMount::Slot(&slot()));
    let request = CreateRequest {
        token: 1,
        mount: None,
        path: "/synthetic/new.rs".into(),
        parent: "/synthetic".into(),
        kind: TreeEntryKind::File,
    };
    let call = Request::Create { key, request }.call();
    assert_eq!(call.command, "file_create");
    assert_eq!(
        call.args,
        json!({"path": "/synthetic/new.rs", "isDir": false})
    );
}

#[test]
fn rename은_file_rename과_renamed_path_change_인자를_보낸다() {
    let project = project();
    let key = MountKey::new(&project, ExplorerMount::Slot(&slot()));
    let request = RenameRequest {
        token: 1,
        mount: None,
        from: "/synthetic/old.rs".into(),
        to: "/synthetic/new.rs".into(),
    };
    let call = Request::Rename {
        key: key.clone(),
        request: request.clone(),
    }
    .call();
    assert_eq!(call.command, "file_rename");
    assert_eq!(
        call.args,
        json!({"from": "/synthetic/old.rs", "to": "/synthetic/new.rs"})
    );

    let mut ui = ExplorerUi::default();
    ui.sent(2, Request::Rename { key, request });
    assert!(ui.response(2, &Ok(ResponsePayload::Json(json!({})))));
    let follow = ui.take_follow_ups();
    assert_eq!(follow.len(), 2);
    let change = follow[0].call();
    assert_eq!(change.command, "layout_apply_path_change");
    assert_eq!(
        change.args,
        json!({
            "projectId": PROJECT,
            "change": {"kind": "renamed", "from": "/synthetic/old.rs", "to": "/synthetic/new.rs"},
        })
    );
    let refresh = follow[1].call();
    assert_eq!(refresh.command, "tree_refresh");
    assert_eq!(
        refresh.args,
        json!({"projectId": PROJECT, "dir": "/synthetic"})
    );
}

#[test]
fn paste는_충돌_이름을_붙인_file_copy_인자를_보낸다() {
    let project = project();
    let key = MountKey::new(&project, ExplorerMount::Slot(&slot()));
    let request = PasteRequest {
        token: 1,
        entry: ClipboardEntry {
            mode: ClipboardMode::Copy,
            path: "/synthetic/main.rs".into(),
            kind: TreeEntryKind::File,
        },
        target: "/synthetic".into(),
        sibling_names: BTreeSet::from(["main.rs".into()]),
        conflict_suffix: "copy".into(),
    };
    let call = Request::Paste { key, request }.call();
    assert_eq!(call.command, "file_copy");
    assert_eq!(
        call.args,
        json!({"from": "/synthetic/main.rs", "to": "/synthetic/main copy.rs"})
    );
}

fn file_operations(key: &MountKey) -> Vec<Request> {
    vec![
        Request::Create {
            key: key.clone(),
            request: CreateRequest {
                token: 1,
                mount: None,
                path: "/synthetic/main.rs".into(),
                parent: "/synthetic".into(),
                kind: TreeEntryKind::File,
            },
        },
        Request::Rename {
            key: key.clone(),
            request: RenameRequest {
                token: 2,
                mount: None,
                from: "/synthetic/old.rs".into(),
                to: "/synthetic/main.rs".into(),
            },
        },
        Request::Paste {
            key: key.clone(),
            request: PasteRequest {
                token: 3,
                entry: ClipboardEntry {
                    mode: ClipboardMode::Copy,
                    path: "/synthetic/src".into(),
                    kind: TreeEntryKind::Directory,
                },
                target: "/synthetic/src/inner".into(),
                sibling_names: BTreeSet::new(),
                conflict_suffix: "copy".into(),
            },
        },
    ]
}

fn finish_with(recorder: &mut Recorder, requests: Vec<Request>) {
    let snapshot = snapshot();
    let project = project();
    let slot = slot();
    let mount = ExplorerMount::Slot(&slot);
    let key = MountKey::new(&project, mount);
    recorder.explorer.set_page(key, page());
    let context = Context::default();
    let mut state = RemoteState::default();
    let mut surfaces = RemoteSurfaces::new(recorder, &snapshot, None, &mut state);
    let mut frame = surfaces.begin_explorer(&project, mount);
    for request in requests {
        frame.push(request);
    }
    surfaces.finish_explorer(&context, &project, mount, frame);
}

#[test]
fn 파일_만들기_이름_변경_붙여넣기_삭제의_서버_거부는_원본처럼_오류_toast로_올라온다() {
    let project = project();
    let key = MountKey::new(&project, ExplorerMount::Slot(&slot()));
    let mut recorder = Recorder::default();
    finish_with(&mut recorder, file_operations(&key));
    let request = DeleteRequest {
        project: project.clone(),
        path: "/synthetic/locked.rs".into(),
        name: "locked.rs".into(),
    };
    let call = Request::Delete {
        key: key.clone(),
        request: request.clone(),
    }
    .call();
    let delete = recorder.invoke(call.command, call.args).unwrap();
    recorder.explorer.sent_delete(delete, request);

    let exists = AppError::InvalidArgument("already exists: /synthetic/main.rs".into());
    let copy_into_self = AppError::localized(
        AppErrorKind::InvalidArgument,
        "error.file.copyIntoSelf",
        "cannot copy a folder into itself",
    );
    let trash = AppError::localized(
        AppErrorKind::Io,
        "error.file.trashFailed",
        "could not move to trash",
    );
    let failures = [
        ("file_create", exists.clone()),
        ("file_rename", exists.clone()),
        ("file_copy", copy_into_self.clone()),
        ("file_delete", trash.clone()),
    ];
    for (command, error) in &failures {
        let (seq, _) = recorder.sent(command)[0].clone();
        assert!(recorder.server_response(seq, false, serde_json::to_value(error).unwrap()));
    }
    assert!(recorder.explorer.take_follow_ups().is_empty());
    assert_eq!(
        format!("{:?}", recorder.reported),
        format!(
            "{:?}",
            vec![
                Rejected::Describe(exists.clone()),
                Rejected::Describe(exists),
                Rejected::Describe(copy_into_self),
                Rejected::Describe(trash),
            ]
        )
    );
}

#[test]
fn 보낼_수_없는_파일_조작은_오류로_알리고_트리_명령_실패는_알리지_않는다() {
    let project = project();
    let key = MountKey::new(&project, ExplorerMount::Slot(&slot()));
    let mut recorder = Recorder::default();
    recorder.client.dispose();
    let mut requests = file_operations(&key);
    requests.truncate(1);
    requests.push(Request::Toggle {
        key: key.clone(),
        path: "/synthetic/src".into(),
    });
    finish_with(&mut recorder, requests);
    assert!(recorder.calls.is_empty());
    assert_eq!(
        format!("{:?}", recorder.reported),
        format!(
            "{:?}",
            vec![Rejected::Describe(AppError::Internal(format!(
                "file_create: {:?}",
                InvokeError::Closed
            )))]
        )
    );
}

const SEARCH_OWNER: &str = "remote";

fn search_query() -> SearchQuery {
    serde_json::from_value(json!({"text": "needle"})).unwrap()
}

fn search_batch() -> SearchFileMatches {
    SearchFileMatches {
        path: "/synthetic/src/main.rs".into(),
        matches: vec![SearchLineMatch {
            line: 1,
            column: 1,
            preview: "needle".into(),
            match_start: 0,
            match_end: 6,
            before: Vec::new(),
            after: Vec::new(),
        }],
    }
}

struct StartedSearch {
    session: Session,
    generation: u64,
    streams: Arc<Streams>,
}

fn start_search(recorder: &mut Recorder, session_id: &str) -> StartedSearch {
    let snapshot = snapshot();
    let project = project();
    let slot = slot();
    let mount = ExplorerMount::Slot(&slot);
    let context = Context::default();
    let mut state = RemoteState::default();
    let session = Session {
        owner: SEARCH_OWNER.into(),
        id: session_id.into(),
    };
    let mut surfaces = RemoteSurfaces::new(recorder, &snapshot, None, &mut state);
    let mut frame = surfaces.begin_explorer(&project, mount);
    let streams = Arc::clone(&frame.streams);
    let mut panel = Panel::editor(session.clone(), &search_query());
    let run = panel.auto_run(&streams, None).unwrap();
    let generation = run.generation;
    let slot_state = frame.slot.as_mut().unwrap();
    slot_state.sidebar.view = View::Search;
    slot_state.search = Some(panel);
    frame.push(Request::SearchRun {
        project: project.clone(),
        run,
    });
    surfaces.finish_explorer(&context, &project, mount, frame);
    StartedSearch {
        session,
        generation,
        streams,
    }
}

fn next_frame(recorder: &mut Recorder, view: View, discard: bool) {
    let snapshot = snapshot();
    let project = project();
    let slot = slot();
    let mount = ExplorerMount::Slot(&slot);
    let context = Context::default();
    let mut state = RemoteState::default();
    let mut surfaces = RemoteSurfaces::new(recorder, &snapshot, None, &mut state);
    let mut frame = surfaces.begin_explorer(&project, mount);
    frame.slot.as_mut().unwrap().sidebar.view = view;
    if discard {
        surfaces.discard_explorer(&project, mount, frame);
    } else {
        surfaces.finish_explorer(&context, &project, mount, frame);
    }
}

fn running_search(recorder: &mut Recorder) -> Option<Session> {
    let project = project();
    let slot = slot();
    let frame = recorder
        .explorer
        .begin(&project, ExplorerMount::Slot(&slot), None, None);
    let running = frame
        .slot
        .as_ref()
        .and_then(|slot| slot.search.as_ref())
        .and_then(Panel::running_session);
    let _ = recorder.explorer.finish(frame);
    running
}

fn server_channel_id(argument: &Value) -> u32 {
    argument
        .as_str()
        .and_then(|raw| raw.strip_prefix(REMOTE_CHANNEL_PREFIX))
        .and_then(|id| id.parse().ok())
        .expect("server parses onMatch")
}

fn last_search_run(recorder: &Recorder, session: &Session) -> (u32, u32) {
    let (seq, args) = recorder.sent("search_run").pop().expect("search_run sent");
    assert_eq!(
        serde_json::from_value::<ProjectId>(args["projectId"].clone()).unwrap(),
        project()
    );
    assert_eq!(
        serde_json::from_value::<String>(args["owner"].clone()).unwrap(),
        session.owner
    );
    assert_eq!(
        serde_json::from_value::<String>(args["sessionId"].clone()).unwrap(),
        session.id
    );
    assert_eq!(
        serde_json::from_value::<SearchQuery>(args["query"].clone()).unwrap(),
        search_query()
    );
    (seq, server_channel_id(&args["onMatch"]))
}

fn assert_cancelled(recorder: &Recorder, session: &Session) {
    let cancels = recorder.sent("search_cancel");
    assert_eq!(cancels.len(), 1);
    let args = &cancels[0].1;
    assert_eq!(
        serde_json::from_value::<String>(args["owner"].clone()).unwrap(),
        session.owner
    );
    assert_eq!(
        serde_json::from_value::<String>(args["sessionId"].clone()).unwrap(),
        session.id
    );
}

#[test]
fn search_run_onmatch는_셸_채널_레지스트리_id이고_서버_batch는_검색_스트림에_쌓인다() {
    let mut recorder = Recorder::default();
    let started = start_search(&mut recorder, "search-panel-e1");
    let (_, channel) = last_search_run(&recorder, &started.session);
    recorder.server_search_batch(channel, 0, &search_batch());
    assert!(!started.streams.has(&started.session, started.generation));
    recorder
        .explorer
        .flush_search_channels(&mut recorder.channels);
    assert!(started.streams.has(&started.session, started.generation));
    let batches = started.streams.take(&started.session, started.generation);
    assert_eq!(batches, vec![search_batch()]);
}

#[test]
fn 두_번째_검색의_채널_end는_먼저_연_다른_구독을_끝내지_않는다() {
    let mut recorder = Recorder::default();
    let terminal = recorder.channels.open().unwrap();
    let first = start_search(&mut recorder, "search-panel-e2a");
    let (_, first_channel) = last_search_run(&recorder, &first.session);
    let second = start_search(&mut recorder, "search-panel-e2b");
    let (_, second_channel) = last_search_run(&recorder, &second.session);
    assert_ne!(first_channel, terminal.id().get());
    assert_ne!(second_channel, terminal.id().get());
    assert_ne!(second_channel, first_channel);
    recorder.server_channel_end(second_channel, 0);
    assert!(recorder.channels.is_open(terminal.id()));
}

#[test]
fn search_run_응답은_먼저_온_batch를_반영하고_패널을_완료한다() {
    let mut recorder = Recorder::default();
    let started = start_search(&mut recorder, "search-panel-e3");
    let (seq, channel) = last_search_run(&recorder, &started.session);
    recorder.server_search_batch(channel, 0, &search_batch());
    assert!(recorder.server_channel_end(channel, 1));
    recorder
        .explorer
        .flush_search_channels(&mut recorder.channels);
    assert!(started.streams.has(&started.session, started.generation));
    assert_eq!(running_search(&mut recorder), Some(started.session.clone()));

    assert!(recorder.server_response(seq, true, json!(1)));
    assert_eq!(running_search(&mut recorder), None);
    assert!(!started.streams.has(&started.session, started.generation));
    assert!(recorder.explorer.take_search_failures().is_empty());
    assert!(!recorder.server_channel_end(channel, 1));
}

#[test]
fn search_run_실패_응답은_패널을_실패로_두고_오류를_보고한다() {
    let mut recorder = Recorder::default();
    let started = start_search(&mut recorder, "search-panel-e6");
    let (seq, _) = last_search_run(&recorder, &started.session);
    let error =
        serde_json::to_value(AppError::InvalidArgument("regex parse error".into())).unwrap();
    assert!(recorder.server_response(seq, false, error.clone()));
    assert_eq!(running_search(&mut recorder), None);
    let failures = recorder.explorer.take_search_failures();
    assert_eq!(failures.len(), 1);
    assert_eq!(serde_json::to_value(&failures[0]).unwrap(), error);
}

#[test]
fn 연결이_끊기면_대기_중_검색을_원격_끊김_오류로_끝내고_검색_채널을_잊는다() {
    let mut recorder = Recorder::default();
    let started = start_search(&mut recorder, "search-panel-e7");
    let (_, channel) = last_search_run(&recorder, &started.session);
    recorder.explorer.disconnected();
    assert_eq!(running_search(&mut recorder), None);
    let failures = recorder.explorer.take_search_failures();
    assert_eq!(failures.len(), 1);
    assert_eq!(
        serde_json::to_value(&failures[0]).unwrap(),
        json!({
            "code": "Localized",
            "message": {
                "kind": "Internal",
                "key": "error.remote.disconnected",
                "args": {},
                "fallback": "The remote connection was lost",
            },
        })
    );
    recorder.server_search_batch(channel, 0, &search_batch());
    recorder
        .explorer
        .flush_search_channels(&mut recorder.channels);
    assert!(!started.streams.has(&started.session, started.generation));
}

#[test]
fn 채널을_열_수_없으면_search_run을_보내지_않고_검색을_실패로_끝낸다() {
    struct Exhausted(Recorder);

    impl RemoteActions for Exhausted {
        fn invoke(&mut self, command: &str, args: Value) -> Result<u32, InvokeError> {
            self.0.invoke(command, args)
        }

        fn notify_error(&mut self, _: AppError) {}

        fn toast_info(&mut self, _: String) {}

        fn open_keybindings(&mut self, _: &Context) -> bool {
            true
        }

        fn show_tab(&mut self, _: &mut Ui, _: &ProjectId, _: &PaneId, _: &Tab) -> bool {
            true
        }

        fn explorer_ui(&mut self) -> Option<&mut ExplorerUi> {
            Some(&mut self.0.explorer)
        }
    }

    let mut exhausted = Exhausted(Recorder::default());
    let snapshot = snapshot();
    let project = project();
    let slot = slot();
    let mount = ExplorerMount::Slot(&slot);
    let context = Context::default();
    let mut state = RemoteState::default();
    let session = Session {
        owner: SEARCH_OWNER.into(),
        id: "search-panel-e8".into(),
    };
    {
        let mut surfaces = RemoteSurfaces::new(&mut exhausted, &snapshot, None, &mut state);
        let mut frame = surfaces.begin_explorer(&project, mount);
        let mut panel = Panel::editor(session.clone(), &search_query());
        let run = panel.auto_run(&frame.streams, None).unwrap();
        let slot_state = frame.slot.as_mut().unwrap();
        slot_state.sidebar.view = View::Search;
        slot_state.search = Some(panel);
        frame.push(Request::SearchRun {
            project: project.clone(),
            run,
        });
        surfaces.finish_explorer(&context, &project, mount, frame);
    }
    assert!(exhausted.0.sent("search_run").is_empty());
    assert_eq!(running_search(&mut exhausted.0), None);
    assert_eq!(exhausted.0.explorer.take_search_failures().len(), 1);
}

#[test]
fn search_view를_떠나면_실행_중_검색을_search_cancel로_멈춘다() {
    let mut recorder = Recorder::default();
    let started = start_search(&mut recorder, "search-panel-e4");
    let (_, channel) = last_search_run(&recorder, &started.session);
    recorder.server_search_batch(channel, 0, &search_batch());
    recorder
        .explorer
        .flush_search_channels(&mut recorder.channels);
    assert!(started.streams.has(&started.session, started.generation));
    next_frame(&mut recorder, View::Files, false);
    assert_cancelled(&recorder, &started.session);
    assert!(!started.streams.has(&started.session, started.generation));
    recorder.server_search_batch(channel, 1, &search_batch());
    recorder
        .explorer
        .flush_search_channels(&mut recorder.channels);
    assert!(!started.streams.has(&started.session, started.generation));
}

#[test]
fn slot_폐기는_실행_중_검색을_search_cancel로_멈춘다() {
    let mut recorder = Recorder::default();
    let started = start_search(&mut recorder, "search-panel-e5");
    next_frame(&mut recorder, View::Search, true);
    assert_cancelled(&recorder, &started.session);
}

#[test]
fn 보낼_수_없는_search_cancel은_원본처럼_알리지_않는다() {
    for (session_id, view, discard) in [
        ("search-panel-e9a", View::Files, false),
        ("search-panel-e9b", View::Search, true),
    ] {
        let mut recorder = Recorder::default();
        start_search(&mut recorder, session_id);
        recorder.client.dispose();
        next_frame(&mut recorder, view, discard);
        assert!(recorder.sent("search_cancel").is_empty());
        assert!(recorder.notified.is_empty(), "{:?}", recorder.notified);
        assert!(recorder.reported.is_empty(), "{:?}", recorder.reported);
    }
}
