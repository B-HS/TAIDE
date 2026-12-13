use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;

use egui::{Color32, FontId};
use serde_json::{Value, json};
use taide_model::error::AppError;
use taide_model::file::{EditorConfigOptions, FileSizeTier, OpenedFile};
use taide_model::ids::{PaneId, ProjectId, TabId};
use taide_model::lsp::{LspInstallStrategy, LspServerDetection, LspSpawnRequest};
use taide_native_editor::diagnostics::Severity;
use taide_native_editor::document::DocumentSnapshot;
use taide_native_editor::editing::replace_selections;
use taide_native_editor::store::{EditorLimits, EditorStore};
use taide_native_editor::symbol_locations::Mode;
use taide_native_editor::view::{Selection, SelectionSet, ViewId, ViewKey};
use taide_native_ui::editor_completion::{Provider as CompletionProvider, Trigger};
use taide_native_ui::editor_locations::Provider as _;
use taide_native_ui::editor_surface::{EditorAppearance, EditorPresentation, NativeEditor};
use taide_remote_web::ResponsePayload;
use taide_remote_web::channels::{
    ChannelEvent, ChannelId, ChannelRegistry, ChannelSubscription, Channels,
};
use taide_remote_web::files::{FileSurface, FileViews};
use taide_remote_web::remote_editor::{
    AiState, LspHost, LspState, RemoteLocations, completion_model, definition_path,
};
use taide_remote_web::shell::Call;
use taide_remote_wire::client::{Client, Delivery};
use taide_remote_wire::protocol::{channel_end_frame, channel_json_frame, response_frame};

const ROOT: &str = "/synthetic/root";
const PATH: &str = "/synthetic/root/file.ts";
const SESSION: &str = "session-1";
const PROJECT: &str = "prj-d4a";
const CHANNEL_PREFIX: &str = "__CHANNEL__:";
const UNICODE_SOURCE: &str = "const 한😀 = foo\nlet x = 1\n";
const OPEN_SEQ: u32 = 900;
const FONT_SIZE: f32 = 13.0;
const LINE_HEIGHT: f32 = 20.0;
const PADDING: f32 = 8.0;
const SURFACE_WIDTH: f32 = 900.0;
const SURFACE_HEIGHT: f32 = 500.0;
const METHOD_NOT_FOUND: i64 = -32601;

fn limits() -> EditorLimits {
    EditorLimits {
        max_documents: 2,
        max_views: 2,
        max_undo_groups: 4,
        max_document_bytes: 4096,
    }
}

fn opened_file(path: &str, content: &str, language: &str) -> OpenedFile {
    OpenedFile {
        path: path.into(),
        content: content.into(),
        language_id: language.into(),
        byte_size: content.len().try_into().unwrap(),
        line_count: content.lines().count().try_into().unwrap(),
        tier: FileSizeTier::Normal,
        read_only: false,
        encoding_lossy: false,
        modified_ms: 1.0,
        editor_config: EditorConfigOptions::default(),
    }
}

fn file(content: &str) -> OpenedFile {
    opened_file(PATH, content, "typescript")
}

fn store_at(path: &str, content: &str, language: &str) -> (EditorStore, ViewId) {
    let mut store = EditorStore::new(limits()).unwrap();
    let document = store
        .open_file(PathBuf::from(path), opened_file(path, content, language))
        .unwrap();
    let view = store
        .attach_view(
            ViewKey {
                window: "remote".into(),
                pane: PaneId::new(),
                tab: TabId::new(),
            },
            document,
        )
        .unwrap();
    (store, view)
}

fn store() -> (EditorStore, ViewId) {
    store_at(PATH, "const a = 1\n", "typescript")
}

fn snapshot(store: &EditorStore, view: ViewId) -> DocumentSnapshot {
    store
        .documents()
        .snapshot(store.views().get(view).unwrap().document)
        .unwrap()
}

fn place_cursor(store: &mut EditorStore, view: ViewId, byte: usize) {
    let current = store.views().get(view).unwrap().clone();
    store
        .set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections: vec![Selection {
                    anchor: byte,
                    head: byte,
                }],
            },
            current.scroll,
            current.folds,
        )
        .unwrap();
}

fn project() -> ProjectId {
    ProjectId(PROJECT.into())
}

fn detection(id: &str, languages: &[&str], available: bool) -> LspServerDetection {
    LspServerDetection {
        id: id.into(),
        name: id.into(),
        language_ids: languages
            .iter()
            .map(|language| (*language).into())
            .collect(),
        resolved_path: None,
        available,
        install_hint: None,
        install_strategy: LspInstallStrategy::Download,
        installed_version: None,
        toolchain_available: None,
        sdk_available: None,
        toolchain_tool: None,
        download_available: None,
        initialization_options: None,
    }
}

fn detections() -> Vec<LspServerDetection> {
    vec![
        detection(
            "vtsls",
            &[
                "typescript",
                "typescriptreact",
                "javascript",
                "javascriptreact",
            ],
            true,
        ),
        detection("basedPyright", &["python"], true),
        detection("ruff", &["python"], true),
        detection("marksman", &["markdown"], false),
    ]
}

fn decoded(frame: &str) -> Delivery {
    let mut client = Client::new();
    let connection = client.connection();
    client.opened(connection).unwrap();
    client.text(connection, frame).unwrap()
}

fn server_lsp_frame(channel: u32, index: u32, body: &Value) -> Delivery {
    let stdout_message = body.to_string();
    let channel_body = serde_json::to_string(&stdout_message).unwrap();
    let message = serde_json::from_str(&channel_body).unwrap_or(Value::Null);
    decoded(&channel_json_frame(channel, index, message))
}

fn message(call: &Call) -> Value {
    serde_json::from_str(call.args["message"].as_str().unwrap()).unwrap()
}

struct Host {
    client: Client,
    channels: Channels,
    indexes: HashMap<u32, u32>,
    sent: Vec<(u32, Call)>,
    is_offline: bool,
}

impl Host {
    fn new() -> Self {
        let mut client = Client::new();
        let connection = client.connection();
        client.opened(connection).unwrap();
        Self {
            client,
            channels: Channels::new(),
            indexes: HashMap::new(),
            sent: Vec::new(),
            is_offline: false,
        }
    }

    fn respond(&mut self, seq: u32, ok: bool, payload: Value) -> Result<ResponsePayload, Value> {
        let connection = self.client.connection();
        match self
            .client
            .text(connection, &response_frame(seq, ok, payload))
            .unwrap()
        {
            Delivery::Response { result, .. } => result,
            other => panic!("{other:?}"),
        }
    }

    fn next_index(&mut self, channel: ChannelId) -> u32 {
        let index = self.indexes.entry(channel.get()).or_default();
        let current = *index;
        *index += 1;
        current
    }

    fn server(&mut self, channel: ChannelId, body: Value) {
        let index = self.next_index(channel);
        assert!(
            self.channels
                .dispatch(server_lsp_frame(channel.get(), index, &body))
        );
    }

    fn end(&mut self, channel: ChannelId) {
        let index = self.next_index(channel);
        assert!(
            self.channels
                .dispatch(decoded(&channel_end_frame(channel.get(), index)))
        );
    }

    fn take(&mut self) -> Vec<(u32, Call)> {
        std::mem::take(&mut self.sent)
    }

    fn take_messages(&mut self) -> Vec<Value> {
        self.take()
            .into_iter()
            .map(|(_, call)| {
                assert_eq!(call.command, "lsp_send");
                message(&call)
            })
            .collect()
    }
}

impl ChannelRegistry for Host {
    fn drain_channel(&mut self, id: ChannelId) -> Vec<ChannelEvent> {
        self.channels.drain(id)
    }

    fn close_channel(&mut self, id: ChannelId) {
        self.channels.close(id);
    }
}

impl LspHost for Host {
    fn send(&mut self, call: Call) -> Option<u32> {
        if self.is_offline {
            return None;
        }
        let seq = self
            .client
            .invoke(call.command, call.args.clone())
            .ok()?
            .seq;
        self.sent.push((seq, call));
        Some(seq)
    }

    fn open_channel(&mut self) -> Option<ChannelSubscription> {
        self.channels.open()
    }
}

fn answer_detect(host: &mut Host, lsp: &mut LspState) {
    let (detect, rest): (Vec<_>, Vec<_>) = host
        .take()
        .into_iter()
        .partition(|(_, call)| call.command == "lsp_detect_servers");
    host.sent = rest;
    if let Some((seq, _)) = detect.into_iter().next() {
        let result = host.respond(seq, true, serde_json::to_value(detections()).unwrap());
        assert!(lsp.response(host, seq, &result));
    }
}

fn spawn_requests(calls: &[(u32, Call)]) -> Vec<(u32, LspSpawnRequest, String)> {
    calls
        .iter()
        .filter(|(_, call)| call.command == "lsp_spawn")
        .map(|(seq, call)| {
            let request: LspSpawnRequest =
                serde_json::from_value(call.args["request"].clone()).unwrap();
            let channel: String = serde_json::from_value(call.args["onMessage"].clone()).unwrap();
            (*seq, request, channel)
        })
        .collect()
}

fn attach(
    host: &mut Host,
    lsp: &mut LspState,
    tab: &TabId,
    document: &DocumentSnapshot,
    root: &str,
) -> String {
    lsp.ensure(host, &project(), tab, document, root);
    answer_detect(host, lsp);
    lsp.ensure(host, &project(), tab, document, root);
    let spawned = spawn_requests(&host.take());
    let [(seq, request, _)] = spawned.as_slice() else {
        panic!("{spawned:?}")
    };
    let key = LspState::key(&request.project_id, request.server_id.as_str());
    let result = host.respond(*seq, true, json!(SESSION));
    assert!(lsp.response(host, *seq, &result));
    let initialize = host.take_messages();
    assert_eq!(initialize[0]["method"], "initialize");
    let channel = lsp.channel(&key).unwrap();
    host.server(
        channel,
        json!({"jsonrpc": "2.0", "id": 1, "result": {"capabilities": {}}}),
    );
    lsp.flush(host);
    assert_eq!(host.take_messages()[0]["method"], "initialized");
    lsp.ensure(host, &project(), tab, document, root);
    assert_eq!(host.take_messages()[0]["method"], "textDocument/didOpen");
    key
}

fn started() -> (LspState, String, Channels) {
    let mut channels = Channels::new();
    let subscription = channels.open().unwrap();
    let mut lsp = LspState::default();
    let key = lsp.begin(
        ProjectId(PROJECT.into()),
        "vtsls".into(),
        ROOT.into(),
        subscription.id(),
        subscription.argument().into(),
    );
    assert_eq!(lsp.spawn_call(&key).unwrap().command, "lsp_spawn");
    let initialize = lsp.spawned(&key, SESSION.into());
    assert_eq!(initialize.len(), 1);
    assert_eq!(message(&initialize[0])["method"], "initialize");
    let initialized = reply(
        &mut lsp,
        &key,
        &mut channels,
        0,
        json!({"jsonrpc":"2.0","id":1,"result":{}}),
    );
    assert_eq!(initialized.len(), 1);
    assert_eq!(message(&initialized[0])["method"], "initialized");
    (lsp, key, channels)
}

fn reply(
    lsp: &mut LspState,
    key: &str,
    channels: &mut Channels,
    index: u32,
    body: Value,
) -> Vec<Call> {
    let channel = lsp.channel(key).unwrap();
    assert!(channels.dispatch(server_lsp_frame(channel.get(), index, &body)));
    lsp.flush_channels(channels)
}

fn editor() -> NativeEditor {
    NativeEditor {
        appearance: EditorAppearance {
            font: FontId::monospace(FONT_SIZE),
            line_height: LINE_HEIGHT,
            horizontal_padding: PADDING,
            background: Color32::BLACK,
            foreground: Color32::WHITE,
            muted: Color32::GRAY,
            selection: Color32::BLUE,
            cursor: Color32::WHITE,
            current_line: Color32::BLACK,
            line_numbers: true,
            indent: "\t".into(),
        },
    }
}

#[test]
fn didchange는_편집마다_version을_올리고_전체_본문을_보낸다() {
    let (mut lsp, key, _channels) = started();
    let (mut store, view) = store();
    let snapshot = snapshot(&store, view);

    let open = lsp.open_document(&key, &snapshot).unwrap();
    assert_eq!(open.command, "lsp_send");
    let open = message(&open);
    assert_eq!(open["method"], "textDocument/didOpen");
    assert_eq!(open["params"]["textDocument"]["version"], 1);
    assert_eq!(open["params"]["textDocument"]["text"], "const a = 1\n");
    assert!(lsp.open_document(&key, &snapshot).is_none());
    assert!(lsp.change_document(&key, &snapshot).is_none());

    replace_selections(&mut store, view, "const b = 2\n", None).unwrap();
    let changed = self::snapshot(&store, view);
    let call = lsp.change_document(&key, &changed).unwrap();
    assert_eq!(call.command, "lsp_send");
    let body = message(&call);
    assert_eq!(body["method"], "textDocument/didChange");
    assert_eq!(body["params"]["textDocument"]["version"], 2);
    assert_eq!(
        body["params"]["contentChanges"][0],
        json!({"text": changed.rope.to_string()})
    );
    assert!(lsp.change_document(&key, &changed).is_none());

    replace_selections(&mut store, view, "const c = 3\n", None).unwrap();
    let changed = self::snapshot(&store, view);
    let body = message(&lsp.change_document(&key, &changed).unwrap());
    assert_eq!(body["params"]["textDocument"]["version"], 3);
    assert_eq!(
        body["params"]["contentChanges"][0],
        json!({"text": changed.rope.to_string()})
    );
}

#[test]
fn 보내지_못한_didopen과_didchange는_되감아_다음_프레임에_다시_보낸다() {
    let (mut lsp, key, _channels) = started();
    let (mut store, view) = store();
    let document = store.views().get(view).unwrap().document;
    let snapshot = store.documents().snapshot(document).unwrap();

    let previous = lsp.sent_revision(&key, document);
    assert_eq!(previous, None);
    let open = lsp.open_document(&key, &snapshot).unwrap();
    lsp.unsent(&key, document, previous);
    let reopened = lsp.open_document(&key, &snapshot).unwrap();
    assert_eq!(message(&reopened), message(&open));

    replace_selections(&mut store, view, "const b = 2\n", None).unwrap();
    let changed = store.documents().snapshot(document).unwrap();
    let previous = lsp.sent_revision(&key, document);
    assert_eq!(previous, Some(snapshot.revision));
    let lost = message(&lsp.change_document(&key, &changed).unwrap());
    assert_eq!(lost["params"]["textDocument"]["version"], 2);
    lsp.unsent(&key, document, previous);
    let resent = message(&lsp.change_document(&key, &changed).unwrap());
    assert_eq!(resent["method"], "textDocument/didChange");
    assert_eq!(resent["params"]["textDocument"]["version"], 3);
    assert_eq!(
        resent["params"]["contentChanges"][0],
        json!({"text": changed.rope.to_string()})
    );
    assert!(lsp.change_document(&key, &changed).is_none());
}

#[test]
fn didclose는_uri만_담고_닫은_뒤에는_변경을_보내지_않는다() {
    let (mut lsp, key, _channels) = started();
    let (store, view) = store();
    let document = store.views().get(view).unwrap().document;
    let snapshot = store.documents().snapshot(document).unwrap();
    lsp.open_document(&key, &snapshot).unwrap();

    let close = lsp.close_document(&key, document).unwrap();
    assert_eq!(close.command, "lsp_send");
    let body = message(&close);
    assert_eq!(body["method"], "textDocument/didClose");
    assert_eq!(
        body["params"],
        json!({"textDocument": {"uri": "file:///synthetic/root/file.ts"}})
    );
    assert!(lsp.close_document(&key, document).is_none());
    assert!(lsp.change_document(&key, &snapshot).is_none());

    let reopen = lsp.open_document(&key, &snapshot).unwrap();
    assert_eq!(message(&reopen)["params"]["textDocument"]["version"], 1);
}

#[test]
fn 마지막_탭_정리는_lsp_stop을_원본_인자로_보낸다() {
    let (mut lsp, key, _channels) = started();
    let calls = lsp.stop_session(&key);
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].command, "lsp_stop");
    assert_eq!(
        calls[0].args,
        json!({"sessionId": SESSION, "root": ROOT, "owner": "remote"})
    );
    assert!(lsp.channel(&key).is_none());
    assert!(lsp.stop_calls().is_empty());
}

#[test]
fn 연결_종료_정리는_모든_세션의_lsp_stop을_모은다() {
    let (mut lsp, first, _channels) = started();
    let mut channels = Channels::new();
    let subscription = channels.open().unwrap();
    let second = lsp.begin(
        ProjectId("prj-d4b".into()),
        "rustAnalyzer".into(),
        ROOT.into(),
        subscription.id(),
        subscription.argument().into(),
    );
    lsp.spawned(&second, "session-2".into());

    let calls = lsp.stop_calls();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0].command, "lsp_stop");
    assert_eq!(calls[1].command, "lsp_stop");
    assert_eq!(calls[1].args["sessionId"], "session-2");
    assert!(lsp.channel(&first).is_none());
    assert!(lsp.channel(&second).is_none());
}

#[test]
fn lsp_세션_키는_프로젝트와_서버를_구분한다() {
    let (lsp, key, _channels) = started();
    assert_eq!(key, "prj-d4a/vtsls");
    assert_eq!(lsp.keys().len(), 1);
}

#[test]
fn 정의_요청은_현재_문서_uri와_커서_position을_보낸다() {
    let (mut lsp, key, _channels) = started();
    let (store, view) = store();
    let snapshot = snapshot(&store, view);
    lsp.open_document(&key, &snapshot).unwrap();
    let head = store.views().get(view).unwrap().selection.selections[0].head;
    let calls = Rc::new(RefCell::new(Vec::new()));
    let handle = lsp
        .definition_handle(&key, project(), Rc::clone(&calls))
        .unwrap();
    assert!(handle.request_at(&store, view, head, Mode::GoTo).unwrap());
    let calls = calls.borrow();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].command, "lsp_send");
    let body = message(&calls[0]);
    assert_eq!(body["method"], "textDocument/definition");
    assert_eq!(
        body["params"]["textDocument"]["uri"],
        "file:///synthetic/root/file.ts"
    );
    assert_eq!(
        body["params"]["position"],
        json!({"line": 0, "character": 0})
    );
}

#[test]
fn location_배열_응답은_locations_모델로_변환된다() {
    let (mut lsp, key, mut channels) = started();
    let (store, view) = store();
    let snapshot = snapshot(&store, view);
    lsp.open_document(&key, &snapshot).unwrap();
    let calls = Rc::new(RefCell::new(Vec::new()));
    let handle = lsp
        .definition_handle(&key, project(), Rc::clone(&calls))
        .unwrap();
    handle.request_at(&store, view, 0, Mode::GoTo).unwrap();
    let id = message(&calls.borrow()[0])["id"].as_i64().unwrap();
    assert!(reply(
        &mut lsp,
        &key,
        &mut channels,
        1,
        json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": [
                {"uri": "file:///synthetic/root/b.ts", "range": {"start": {"line": 2, "character": 0}, "end": {"line": 2, "character": 3}}},
                {"uri": "file:///synthetic/root/a.ts", "range": {"start": {"line": 1, "character": 4}, "end": {"line": 1, "character": 9}}}
            ]
        })
    ).is_empty());
    let completed = lsp.take_definition_completions();
    assert_eq!(completed.len(), 1);
    let model = &completed[0].model;
    assert_eq!(model.targets().len(), 2);
    assert_eq!(
        model.targets()[0].uri.as_str(),
        "file:///synthetic/root/a.ts"
    );
    assert_eq!(model.targets()[0].range.start.line, 1);
    assert_eq!(
        model.targets()[1].uri.as_str(),
        "file:///synthetic/root/b.ts"
    );
}

#[test]
fn 늦은_revision과_이동한_커서의_정의_응답은_거절된다() {
    let (mut lsp, key, mut channels) = started();
    let (mut store, view) = store();
    let document = store.views().get(view).unwrap().document;
    let snapshot = store.documents().snapshot(document).unwrap();
    lsp.open_document(&key, &snapshot).unwrap();
    let calls = Rc::new(RefCell::new(Vec::new()));
    let handle = lsp
        .definition_handle(&key, project(), Rc::clone(&calls))
        .unwrap();
    handle.request_at(&store, view, 0, Mode::GoTo).unwrap();
    let id = message(&calls.borrow()[0])["id"].as_i64().unwrap();
    replace_selections(&mut store, view, "x", None).unwrap();
    let changed = store.documents().snapshot(document).unwrap();
    lsp.change_document(&key, &changed).unwrap();
    place_cursor(&mut store, view, 0);
    reply(
        &mut lsp,
        &key,
        &mut channels,
        1,
        json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {"uri": "file:///synthetic/root/a.ts", "range": {"start": {"line": 0, "character": 0}, "end": {"line": 0, "character": 1}}}
        }),
    );
    assert!(lsp.take_definition_completions().is_empty());

    handle.request_at(&store, view, 0, Mode::GoTo).unwrap();
    let id = message(&calls.borrow()[1])["id"].as_i64().unwrap();
    reply(
        &mut lsp,
        &key,
        &mut channels,
        2,
        json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": [
                {"uri": "file:///synthetic/root/a.ts", "range": {"start": {"line": 0, "character": 0}, "end": {"line": 0, "character": 1}}},
                {"uri": "file:///synthetic/root/b.ts", "range": {"start": {"line": 0, "character": 0}, "end": {"line": 0, "character": 1}}}
            ]
        }),
    );
    let mut completed = lsp.take_definition_completions();
    assert_eq!(completed.len(), 1);
    lsp.show_definition(completed.pop().unwrap());
    let mut provider = RemoteLocations::new(handle);
    assert!(provider.current(&store, view).is_some());
    place_cursor(&mut store, view, 2);
    assert!(provider.current(&store, view).is_none());
}

#[test]
fn completion_요청은_uri_position_context를_보낸다() {
    let (mut lsp, key, _channels) = started();
    let (store, view) = store();
    let snapshot = snapshot(&store, view);
    lsp.open_document(&key, &snapshot).unwrap();
    let calls = Rc::new(RefCell::new(Vec::new()));
    let handle = lsp.completion_handle(&key, Rc::clone(&calls)).unwrap();
    assert!(
        handle
            .request(&store, view, Trigger::Character(".".into()))
            .unwrap()
    );
    let calls = calls.borrow();
    assert_eq!(calls.len(), 1);
    let body = message(&calls[0]);
    assert_eq!(body["method"], "textDocument/completion");
    assert_eq!(
        body["params"]["textDocument"]["uri"],
        "file:///synthetic/root/file.ts"
    );
    assert_eq!(
        body["params"]["position"],
        json!({"line": 0, "character": 0})
    );
    assert_eq!(body["params"]["context"]["triggerKind"], 2);
    assert_eq!(body["params"]["context"]["triggerCharacter"], ".");
}

#[test]
fn completion_list_응답은_후보_모델로_변환된다() {
    let (mut lsp, key, mut channels) = started();
    let (store, view) = store();
    let snapshot = snapshot(&store, view);
    lsp.open_document(&key, &snapshot).unwrap();
    let calls = Rc::new(RefCell::new(Vec::new()));
    let handle = lsp.completion_handle(&key, Rc::clone(&calls)).unwrap();
    handle.request(&store, view, Trigger::Manual).unwrap();
    let id = message(&calls.borrow()[0])["id"].as_i64().unwrap();
    reply(
        &mut lsp,
        &key,
        &mut channels,
        1,
        json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {
                "isIncomplete": false,
                "items": [
                    {"label": "alpha", "kind": 3},
                    {"label": "beta", "kind": 2}
                ]
            }
        }),
    );
    let completed = lsp.take_completion_completions();
    assert_eq!(completed.len(), 1);
    let model =
        completion_model(&snapshot, completed[0].cursor, completed[0].result.clone()).unwrap();
    assert_eq!(model.borrow().len(), 2);
    let labels = [0, 1]
        .into_iter()
        .map(|index| model.borrow().candidate(index).unwrap().item.label.clone())
        .collect::<Vec<_>>();
    assert_eq!(labels, ["alpha", "beta"]);
}

#[test]
fn 늦은_completion_응답과_이동한_커서는_거절된다() {
    let (mut lsp, key, mut channels) = started();
    let (mut store, view) = store();
    let document = store.views().get(view).unwrap().document;
    let snapshot = store.documents().snapshot(document).unwrap();
    lsp.open_document(&key, &snapshot).unwrap();
    let calls = Rc::new(RefCell::new(Vec::new()));
    let handle = lsp.completion_handle(&key, Rc::clone(&calls)).unwrap();
    handle.request(&store, view, Trigger::Manual).unwrap();
    let id = message(&calls.borrow()[0])["id"].as_i64().unwrap();
    replace_selections(&mut store, view, "x", None).unwrap();
    let changed = store.documents().snapshot(document).unwrap();
    lsp.change_document(&key, &changed).unwrap();
    reply(
        &mut lsp,
        &key,
        &mut channels,
        1,
        json!({"jsonrpc": "2.0", "id": id, "result": [{"label": "late"}]}),
    );
    assert!(lsp.take_completion_completions().is_empty());

    place_cursor(&mut store, view, 0);
    handle.request(&store, view, Trigger::Manual).unwrap();
    let id = message(&calls.borrow()[1])["id"].as_i64().unwrap();
    reply(
        &mut lsp,
        &key,
        &mut channels,
        2,
        json!({"jsonrpc": "2.0", "id": id, "result": [{"label": "fresh"}]}),
    );
    let completed = lsp.take_completion_completions();
    assert_eq!(completed.len(), 1);
    let model =
        completion_model(&changed, completed[0].cursor, completed[0].result.clone()).unwrap();
    lsp.store_completion(
        view,
        completed[0].document,
        completed[0].revision,
        completed[0].cursor,
        "remote-completion-1".into(),
        false,
        model,
    );
    assert!(handle.widget(&store, view).is_some());
    place_cursor(&mut store, view, 2);
    assert!(handle.widget(&store, view).is_none());
}

#[test]
fn 서버_문자열_frame의_initialize_응답은_initialized를_보낸다() {
    let mut channels = Channels::new();
    let subscription = channels.open().unwrap();
    let mut lsp = LspState::default();
    let key = lsp.begin(
        ProjectId("prj-d4-wire".into()),
        "vtsls".into(),
        ROOT.into(),
        subscription.id(),
        subscription.argument().into(),
    );
    lsp.spawned(&key, SESSION.into());
    assert!(channels.dispatch(server_lsp_frame(
        subscription.id().get(),
        0,
        &json!({"jsonrpc": "2.0", "id": 1, "result": {"capabilities": {}}}),
    )));

    let calls = lsp.flush_channels(&mut channels);
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].command, "lsp_send");
    assert_eq!(calls[0].args["sessionId"], SESSION);
    assert_eq!(message(&calls[0])["method"], "initialized");
}

#[test]
fn 서버_채널_end는_세션을_멈추고_lsp_stop을_보낸다() {
    let (mut lsp, key, mut channels) = started();
    let channel = lsp.channel(&key).unwrap();
    assert!(channels.dispatch(decoded(&channel_end_frame(channel.get(), 1))));
    let calls = lsp.flush_channels(&mut channels);
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].command, "lsp_stop");
    assert_eq!(
        calls[0].args,
        json!({"sessionId": SESSION, "root": ROOT, "owner": "remote"})
    );
    assert!(lsp.failed(&key));
    assert_eq!(channels.take(channel), None);
}

#[test]
fn 세션_정지는_채널_구독을_해제해_늦은_frame을_남기지_않는다() {
    let (mut lsp, key, mut channels) = started();
    let channel = lsp.channel(&key).unwrap();
    let calls = lsp.close_session(&key, &mut channels);
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].command, "lsp_stop");
    assert!(!channels.dispatch(server_lsp_frame(
        channel.get(),
        1,
        &json!({"jsonrpc": "2.0", "method": "window/logMessage", "params": {}}),
    )));
    assert!(!channels.dispatch(decoded(&channel_end_frame(channel.get(), 2))));
    assert_eq!(channels.take(channel), None);
}

#[test]
fn 서버_목록의_설치된_서버만_붙이고_없는_언어와_미설치_서버는_spawn하지_않는다() {
    let mut host = Host::new();
    let mut lsp = LspState::default();
    let (python, python_view) = store_at("/synthetic/root/app.py", "x = 1\n", "python");
    let python_tab = TabId::new();
    let python = snapshot(&python, python_view);

    lsp.ensure(&mut host, &project(), &python_tab, &python, ROOT);
    let sent = host.take();
    assert_eq!(
        sent.iter()
            .map(|(_, call)| call.command)
            .collect::<Vec<_>>(),
        ["lsp_detect_servers"]
    );
    let detect = sent[0].0;
    let result = host.respond(detect, true, serde_json::to_value(detections()).unwrap());
    assert!(lsp.response(&mut host, detect, &result));

    lsp.ensure(&mut host, &project(), &python_tab, &python, ROOT);
    let spawned = spawn_requests(&host.take());
    let servers = spawned
        .iter()
        .map(|(_, request, _)| request.server_id.as_str().to_owned())
        .collect::<Vec<_>>();
    assert_eq!(servers, ["basedPyright", "ruff"]);
    for (_, request, channel) in &spawned {
        assert_eq!(request.project_id, project());
        assert_eq!(request.root, ROOT);
        assert_eq!(request.owner, "remote");
        assert!(channel.starts_with(CHANNEL_PREFIX));
        assert!(
            detections()
                .iter()
                .any(|server| server.id == request.server_id && server.available)
        );
    }

    for (path, content, language) in [
        ("/synthetic/root/package.json", "{}\n", "json"),
        ("/synthetic/root/site.css", "a {}\n", "css"),
        ("/synthetic/root/index.html", "<p></p>\n", "html"),
        ("/synthetic/root/README.md", "# a\n", "markdown"),
    ] {
        let (other, other_view) = store_at(path, content, language);
        lsp.ensure(
            &mut host,
            &project(),
            &TabId::new(),
            &snapshot(&other, other_view),
            ROOT,
        );
        assert!(host.take().is_empty(), "{language} must not spawn a server");
    }
}

#[test]
fn spawn_실패는_탭이_열린_동안_다시_띄우지_않고_연결이_끊겼다_다시_붙으면_새로_띄운다() {
    let mut host = Host::new();
    let mut lsp = LspState::default();
    let (store, view) = store();
    let tab = TabId::new();
    let document = snapshot(&store, view);
    lsp.ensure(&mut host, &project(), &tab, &document, ROOT);
    answer_detect(&mut host, &mut lsp);
    lsp.ensure(&mut host, &project(), &tab, &document, ROOT);
    let spawned = spawn_requests(&host.take());
    let [(seq, request, _)] = spawned.as_slice() else {
        panic!("{spawned:?}")
    };
    let key = LspState::key(&request.project_id, request.server_id.as_str());
    let failure = serde_json::to_value(AppError::InvalidArgument(
        "unknown language server: vtsls".into(),
    ))
    .unwrap();
    let result = host.respond(*seq, false, failure);
    assert!(lsp.response(&mut host, *seq, &result));
    assert!(lsp.failed(&key));
    assert!(host.take().is_empty());

    lsp.ensure(&mut host, &project(), &tab, &document, ROOT);
    assert!(host.take().is_empty());

    lsp.disconnected(&mut host);
    assert!(lsp.channel(&key).is_none());
    lsp.ensure(&mut host, &project(), &tab, &document, ROOT);
    let sent = host.take();
    assert_eq!(
        sent.iter()
            .map(|(_, call)| call.command)
            .collect::<Vec<_>>(),
        ["lsp_detect_servers"]
    );
    let result = host.respond(sent[0].0, true, serde_json::to_value(detections()).unwrap());
    assert!(lsp.response(&mut host, sent[0].0, &result));
    lsp.ensure(&mut host, &project(), &tab, &document, ROOT);
    assert_eq!(spawn_requests(&host.take()).len(), 1);
    assert!(!lsp.failed(&key));
}

#[test]
fn 점_입력_프레임의_completion은_그_문자를_담은_didchange_뒤에_나간다() {
    let locale =
        serde_json::from_value(json!({"id":"ko","name":"synthetic","messages":{}})).unwrap();
    let theme = serde_json::from_value(json!({"id":"synthetic","name":"synthetic","type":"dark",
        "colors":{"statusIndicator.error":"#ff0000", "statusIndicator.warning":"#ffff00"},
        "syntax":{},"terminal":{}}))
    .unwrap();
    let banner = taide_native_ui::presentation::banner_appearance(&theme).unwrap();
    let editor = editor();
    let context = egui::Context::default();
    let tab = TabId::new();
    let key = ViewKey {
        window: "remote".into(),
        pane: PaneId::new(),
        tab: tab.clone(),
    };
    let mut views = FileViews::new(limits()).unwrap();
    views.bind(key.clone(), PATH).unwrap();
    views.read_sent(PATH.into(), OPEN_SEQ);
    assert!(views.response(
        OPEN_SEQ,
        &Ok(ResponsePayload::Json(
            serde_json::to_value(file(UNICODE_SOURCE)).unwrap()
        ))
    ));
    let view = views.view(&key).unwrap();
    let end_of_foo = UNICODE_SOURCE.find('\n').unwrap();
    place_cursor(views.store_mut(), view, end_of_foo);

    let mut host = Host::new();
    let mut lsp = LspState::default();
    let lsp_key = attach(
        &mut host,
        &mut lsp,
        &tab,
        &snapshot(views.store(), view),
        ROOT,
    );
    let mut ai = AiState::default();
    ai.set_context(&context);
    let mut draw = |views: &mut FileViews, lsp: &mut LspState, host: &mut Host, events| {
        let calls = Rc::new(RefCell::new(Vec::new()));
        let session = lsp.tab_key(&tab).unwrap();
        assert_eq!(session, lsp_key);
        ai.set_completion(lsp.completion_handle(&session, Rc::clone(&calls)));
        let mut output = context.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(SURFACE_WIDTH, SURFACE_HEIGHT),
                )),
                events,
                ..Default::default()
            },
            |ui| {
                views
                    .show_surface(
                        ui,
                        &key,
                        FileSurface {
                            editor: &editor,
                            presentation: &EditorPresentation::default(),
                            tokens: None,
                            completion: Some(&mut ai),
                            locations: None,
                            location_keymap: None,
                            fold_controls: None,
                            save_cleanup: None,
                            locale: &locale,
                            banner: &banner,
                        },
                        true,
                    )
                    .unwrap();
            },
        );
        output.textures_delta.clear();
        let queued = calls.borrow_mut().drain(..).collect();
        let current = snapshot(views.store(), view);
        lsp.send_queued(host, &tab, Some(&current), queued);
    };
    draw(&mut views, &mut lsp, &mut host, vec![]);
    assert!(host.take().is_empty());
    draw(
        &mut views,
        &mut lsp,
        &mut host,
        vec![egui::Event::Text(".".into())],
    );
    let typed = snapshot(views.store(), view).rope.to_string();
    assert_eq!(typed, "const 한😀 = foo.\nlet x = 1\n");
    let sent = host.take_messages();
    let methods = sent
        .iter()
        .map(|body| body["method"].as_str().unwrap_or_default().to_owned())
        .collect::<Vec<_>>();
    assert_eq!(
        methods,
        ["textDocument/didChange", "textDocument/completion"]
    );
    assert_eq!(sent[0]["params"]["contentChanges"][0]["text"], typed);
    assert_eq!(sent[0]["params"]["textDocument"]["version"], 2);
    assert_eq!(
        sent[1]["params"]["position"],
        json!({"line": 0, "character": 16})
    );
    assert_eq!(sent[1]["params"]["context"]["triggerCharacter"], ".");
}

#[test]
fn cmd_클릭_정의_이동은_클릭한_위치로_커서를_옮겨_응답을_연다() {
    let (mut store, view) = store_at(PATH, UNICODE_SOURCE, "typescript");
    let tab = TabId::new();
    let mut host = Host::new();
    let mut lsp = LspState::default();
    let key = attach(&mut host, &mut lsp, &tab, &snapshot(&store, view), ROOT);
    let clicked = UNICODE_SOURCE.find("foo").unwrap() + 1;
    let calls = Rc::new(RefCell::new(Vec::new()));
    let handle = lsp
        .definition_handle(&key, project(), Rc::clone(&calls))
        .unwrap();
    let mut locations = RemoteLocations::new(handle);
    assert!(
        locations
            .request_at(&mut store, view, clicked, Mode::GoTo)
            .unwrap()
    );
    let selection = store.views().get(view).unwrap().selection.clone();
    assert_eq!(
        selection.selections,
        [Selection {
            anchor: clicked,
            head: clicked
        }]
    );
    let queued = calls.borrow_mut().drain(..).collect();
    lsp.send_queued(&mut host, &tab, Some(&snapshot(&store, view)), queued);
    let sent = host.take_messages();
    let [request] = sent.as_slice() else {
        panic!("{sent:?}")
    };
    assert_eq!(request["method"], "textDocument/definition");
    assert_eq!(
        request["params"]["position"],
        json!({"line": 0, "character": 13})
    );
    host.server(
        lsp.channel(&key).unwrap(),
        json!({"jsonrpc": "2.0", "id": request["id"], "result": [
            {"uri": "file:///synthetic/root/b.ts", "range": {"start": {"line": 3, "character": 2}, "end": {"line": 3, "character": 5}}}
        ]}),
    );
    lsp.flush(&mut host);
    let opens = lsp.take_definition_opens(&store);
    let [open] = opens.as_slice() else {
        panic!("{} opens", opens.len())
    };
    assert_eq!(open.view, view);
    assert_eq!(open.project, project());
    assert_eq!(
        definition_path(&open.target),
        Some(PathBuf::from("/synthetic/root/b.ts"))
    );
}

#[test]
fn textedit_없는_완성_후보는_언어_단어_범위만_바꾸고_구분자와_들여쓰기를_지우지_않는다() {
    let source = "log(foo.)\n    \nx = co\n";
    let (mut store, view) = store_at(PATH, source, "typescript");
    let tab = TabId::new();
    let mut host = Host::new();
    let mut lsp = LspState::default();
    let key = attach(&mut host, &mut lsp, &tab, &snapshot(&store, view), ROOT);
    let channel = lsp.channel(&key).unwrap();
    let mut ai = AiState::default();
    ai.set_context(&egui::Context::default());
    let mut complete = |store: &mut EditorStore, cursor: usize, label: &str| {
        place_cursor(store, view, cursor);
        let calls = Rc::new(RefCell::new(Vec::new()));
        ai.set_completion(lsp.completion_handle(&key, Rc::clone(&calls)));
        assert!(CompletionProvider::request(&mut ai, store, view, Trigger::Manual).unwrap());
        let queued = calls.borrow_mut().drain(..).collect();
        lsp.send_queued(&mut host, &tab, Some(&snapshot(store, view)), queued);
        let request = host
            .take_messages()
            .into_iter()
            .find(|body| body["method"] == "textDocument/completion")
            .unwrap();
        host.server(
            channel,
            json!({"jsonrpc": "2.0", "id": request["id"], "result": {
                "isIncomplete": false,
                "items": [{"label": label}]
            }}),
        );
        lsp.flush(&mut host);
        lsp.show_completion_results(store);
        let widget = CompletionProvider::current(&ai, store, view).unwrap();
        assert!(CompletionProvider::accept(&mut ai, store, view, &widget.token, 0, false).unwrap());
        snapshot(store, view).rope.to_string()
    };
    let after_dot = source.find('.').unwrap() + 1;
    assert_eq!(
        complete(&mut store, after_dot, "bar"),
        "log(foo.bar)\n    \nx = co\n"
    );
    let indent_end = "log(foo.bar)\n    ".len();
    assert_eq!(
        complete(&mut store, indent_end, "baz"),
        "log(foo.bar)\n    baz\nx = co\n"
    );
    let word_end = "log(foo.bar)\n    baz\nx = co".len();
    assert_eq!(
        complete(&mut store, word_end, "const"),
        "log(foo.bar)\n    baz\nx = const\n"
    );
}

#[test]
fn 한글_공백_대괄호_경로는_인코딩한_uri로_열고_서버가_인코딩한_진단_uri도_찾는다() {
    let root = "/synthetic/내 폴더";
    let path = "/synthetic/내 폴더/[id]/a.ts";
    let encoded_root = "file:///synthetic/%EB%82%B4%20%ED%8F%B4%EB%8D%94";
    let (store, view) = store_at(path, UNICODE_SOURCE, "typescript");
    let document = snapshot(&store, view);
    let tab = TabId::new();
    let mut host = Host::new();
    let mut lsp = LspState::default();
    lsp.ensure(&mut host, &project(), &tab, &document, root);
    answer_detect(&mut host, &mut lsp);
    lsp.ensure(&mut host, &project(), &tab, &document, root);
    let spawned = spawn_requests(&host.take());
    let [(seq, request, _)] = spawned.as_slice() else {
        panic!("{spawned:?}")
    };
    assert_eq!(request.root, root);
    let key = LspState::key(&request.project_id, request.server_id.as_str());
    let result = host.respond(*seq, true, json!(SESSION));
    assert!(lsp.response(&mut host, *seq, &result));
    let initialize = host.take_messages();
    assert_eq!(initialize[0]["params"]["rootUri"], encoded_root);
    let channel = lsp.channel(&key).unwrap();
    host.server(
        channel,
        json!({"jsonrpc": "2.0", "id": 1, "result": {"capabilities": {}}}),
    );
    lsp.flush(&mut host);
    host.take();
    lsp.ensure(&mut host, &project(), &tab, &document, root);
    let opened = host.take_messages();
    assert_eq!(
        opened[0]["params"]["textDocument"]["uri"],
        format!("{encoded_root}/%5Bid%5D/a.ts")
    );

    host.server(
        channel,
        json!({"jsonrpc": "2.0", "method": "textDocument/publishDiagnostics", "params": {
            "uri": format!("{encoded_root}/%5Bid%5D/a.ts"),
            "diagnostics": [{"range": {"start": {"line": 0, "character": 6}, "end": {"line": 0, "character": 9}}, "message": "unused"}]
        }}),
    );
    lsp.flush(&mut host);
    let markers = lsp.diagnostics(&tab, &document).unwrap();
    assert_eq!(markers.markers().len(), 1);
    assert_eq!(markers.markers()[0].bytes, 6..13);

    host.server(
        channel,
        json!({"jsonrpc": "2.0", "method": "textDocument/publishDiagnostics", "params": {
            "uri": format!("{encoded_root}/[id]/a.ts"),
            "diagnostics": []
        }}),
    );
    lsp.flush(&mut host);
    assert!(
        lsp.diagnostics(&tab, &document)
            .unwrap()
            .markers()
            .is_empty()
    );
}

#[test]
fn 형식이_틀린_진단_하나는_그것만_건너뛰고_숫자_code는_문자열로_보인다() {
    let (store, view) = store_at(PATH, UNICODE_SOURCE, "typescript");
    let document = snapshot(&store, view);
    let tab = TabId::new();
    let mut host = Host::new();
    let mut lsp = LspState::default();
    let key = attach(&mut host, &mut lsp, &tab, &document, ROOT);
    host.server(
        lsp.channel(&key).unwrap(),
        json!({"jsonrpc": "2.0", "method": "textDocument/publishDiagnostics", "params": {
            "uri": "file:///synthetic/root/file.ts",
            "diagnostics": [
                {"range": {"start": {"line": 0, "character": 6}, "end": {"line": 0, "character": 9}}, "severity": 2, "code": 2304, "source": "ts", "message": "Cannot find name"},
                {"range": {"start": {"line": 1, "character": 0}, "end": {"line": 1, "character": 3}}, "severity": 1},
                {"range": {"start": {"line": 0, "character": 6}, "end": {"line": 0, "character": 8}}, "severity": 1, "message": "inside a surrogate pair"}
            ]
        }}),
    );
    lsp.flush(&mut host);
    let markers = lsp.diagnostics(&tab, &document).unwrap();
    let [marker] = markers.markers() else {
        panic!("{} markers", markers.markers().len())
    };
    assert_eq!(marker.bytes, 6..13);
    assert_eq!(marker.message.severity, Severity::Warning);
    assert_eq!(marker.message.text, "Cannot find name");
    assert_eq!(marker.message.code.as_deref(), Some("2304"));
    assert_eq!(marker.message.source.as_deref(), Some("ts"));
}

#[test]
fn 같은_id의_서버_요청은_정의_응답으로_쓰지_않고_원본처럼_응답한다() {
    let (mut store, view) = store_at(PATH, UNICODE_SOURCE, "typescript");
    let tab = TabId::new();
    let mut host = Host::new();
    let mut lsp = LspState::default();
    let key = attach(&mut host, &mut lsp, &tab, &snapshot(&store, view), ROOT);
    let channel = lsp.channel(&key).unwrap();
    let calls = Rc::new(RefCell::new(Vec::new()));
    let handle = lsp
        .definition_handle(&key, project(), Rc::clone(&calls))
        .unwrap();
    let mut locations = RemoteLocations::new(handle);
    let clicked = UNICODE_SOURCE.find("foo").unwrap();
    locations
        .request_at(&mut store, view, clicked, Mode::GoTo)
        .unwrap();
    let queued = calls.borrow_mut().drain(..).collect();
    lsp.send_queued(&mut host, &tab, Some(&snapshot(&store, view)), queued);
    let id = host.take_messages()[0]["id"].clone();

    host.server(
        channel,
        json!({"jsonrpc": "2.0", "id": id, "method": "workspace/configuration", "params": {"items": [{"section": "typescript"}, {"section": "javascript"}]}}),
    );
    host.server(
        channel,
        json!({"jsonrpc": "2.0", "id": 7, "method": "client/registerCapability", "params": {"registrations": []}}),
    );
    host.server(
        channel,
        json!({"jsonrpc": "2.0", "id": "s1", "method": "window/unknownRequest", "params": {}}),
    );
    lsp.flush(&mut host);
    assert!(lsp.take_definition_opens(&store).is_empty());
    let replies = host.take();
    let replies = replies
        .iter()
        .map(|(_, call)| {
            let session: String = serde_json::from_value(call.args["sessionId"].clone()).unwrap();
            assert_eq!(session, SESSION);
            message(call)
        })
        .collect::<Vec<_>>();
    assert_eq!(
        replies,
        [
            json!({"jsonrpc": "2.0", "id": id, "result": [null, null]}),
            json!({"jsonrpc": "2.0", "id": 7, "result": null}),
            json!({"jsonrpc": "2.0", "id": "s1", "error": {"code": METHOD_NOT_FOUND, "message": "method not found: window/unknownRequest"}}),
        ]
    );

    host.server(
        channel,
        json!({"jsonrpc": "2.0", "id": id, "result": {"uri": "file:///synthetic/root/b.ts", "range": {"start": {"line": 0, "character": 0}, "end": {"line": 0, "character": 1}}}}),
    );
    lsp.flush(&mut host);
    assert_eq!(lsp.take_definition_opens(&store).len(), 1);
}

#[test]
fn 채널_end_뒤에는_탭이_열려_있는_동안_다시_띄우지_않는다() {
    let (store, view) = store();
    let document = snapshot(&store, view);
    let tab = TabId::new();
    let mut host = Host::new();
    let mut lsp = LspState::default();
    let key = attach(&mut host, &mut lsp, &tab, &document, ROOT);
    host.end(lsp.channel(&key).unwrap());
    lsp.flush(&mut host);
    let stopped = host.take();
    let [(_, stop)] = stopped.as_slice() else {
        panic!("{} calls", stopped.len())
    };
    assert_eq!(stop.command, "lsp_stop");
    for _ in 0..3 {
        lsp.ensure(&mut host, &project(), &tab, &document, ROOT);
        lsp.flush(&mut host);
    }
    assert!(spawn_requests(&host.take()).is_empty());

    lsp.reconcile(&mut host, &HashSet::new());
    lsp.ensure(&mut host, &project(), &TabId::new(), &document, ROOT);
    assert_eq!(spawn_requests(&host.take()).len(), 1);
}

#[test]
fn spawn_응답_전에_탭을_닫으면_늦게_온_세션을_lsp_stop으로_정리한다() {
    let (store, view) = store();
    let document = snapshot(&store, view);
    let tab = TabId::new();
    let mut host = Host::new();
    let mut lsp = LspState::default();
    lsp.ensure(&mut host, &project(), &tab, &document, ROOT);
    answer_detect(&mut host, &mut lsp);
    lsp.ensure(&mut host, &project(), &tab, &document, ROOT);
    let spawned = spawn_requests(&host.take());
    let [(seq, request, _)] = spawned.as_slice() else {
        panic!("{spawned:?}")
    };
    let key = LspState::key(&request.project_id, request.server_id.as_str());
    lsp.reconcile(&mut host, &HashSet::new());
    assert!(lsp.channel(&key).is_none());
    assert!(host.take().is_empty());

    let result = host.respond(*seq, true, json!("late-session"));
    assert!(lsp.response(&mut host, *seq, &result));
    let stopped = host.take();
    let [(_, stop)] = stopped.as_slice() else {
        panic!("{} calls", stopped.len())
    };
    assert_eq!(stop.command, "lsp_stop");
    let session: String = serde_json::from_value(stop.args["sessionId"].clone()).unwrap();
    let root: String = serde_json::from_value(stop.args["root"].clone()).unwrap();
    let owner: String = serde_json::from_value(stop.args["owner"].clone()).unwrap();
    assert_eq!(
        (session.as_str(), root.as_str(), owner.as_str()),
        ("late-session", ROOT, "remote")
    );
    assert!(lsp.channel(&key).is_none());
}
