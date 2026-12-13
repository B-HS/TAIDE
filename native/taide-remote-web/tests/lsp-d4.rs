use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use serde_json::{Value, json};
use taide_model::file::{EditorConfigOptions, FileSizeTier, OpenedFile};
use taide_model::ids::{PaneId, ProjectId, TabId};
use taide_native_editor::editing::replace_selections;
use taide_native_editor::store::{EditorLimits, EditorStore};
use taide_native_editor::symbol_locations::Mode;
use taide_native_editor::view::{Selection, SelectionSet, ViewId, ViewKey};
use taide_native_ui::editor_completion::Trigger;
use taide_native_ui::editor_locations::Provider as _;
use taide_remote_web::channels::Channels;
use taide_remote_web::remote_editor::{LspState, RemoteLocations, completion_model};
use taide_remote_web::shell::Call;
use taide_remote_wire::client::{Client, Delivery};
use taide_remote_wire::protocol::{channel_end_frame, channel_json_frame};

const ROOT: &str = "/synthetic/root";
const PATH: &str = "/synthetic/root/file.ts";
const SESSION: &str = "session-1";

fn limits() -> EditorLimits {
    EditorLimits {
        max_documents: 2,
        max_views: 2,
        max_undo_groups: 4,
        max_document_bytes: 4096,
    }
}

fn file(content: &str) -> OpenedFile {
    OpenedFile {
        path: PATH.into(),
        content: content.into(),
        language_id: "typescript".into(),
        byte_size: content.len().try_into().unwrap(),
        line_count: content.lines().count().try_into().unwrap(),
        tier: FileSizeTier::Normal,
        read_only: false,
        encoding_lossy: false,
        modified_ms: 1.0,
        editor_config: EditorConfigOptions::default(),
    }
}

fn store() -> (EditorStore, ViewId) {
    let mut store = EditorStore::new(limits()).unwrap();
    let document = store
        .open_file(PathBuf::from(PATH), file("const a = 1\n"))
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

fn started() -> (LspState, String, Channels) {
    let mut channels = Channels::new();
    let subscription = channels.open().unwrap();
    let mut lsp = LspState::default();
    let key = lsp.begin(
        ProjectId("prj-d4a".into()),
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

fn reply(
    lsp: &mut LspState,
    key: &str,
    channels: &mut Channels,
    index: u32,
    body: Value,
) -> Vec<Call> {
    let channel = lsp.channel(key).unwrap();
    assert!(channels.dispatch(server_lsp_frame(channel.get(), index, &body)));
    let flush = lsp.flush_channels(channels);
    assert!(flush.ended.is_empty());
    flush.calls
}

fn message(call: &Call) -> Value {
    serde_json::from_str(call.args["message"].as_str().unwrap()).unwrap()
}

#[test]
fn didchange는_편집마다_version을_올리고_전체_본문을_보낸다() {
    let (mut lsp, key, _channels) = started();
    let (mut store, view) = store();
    let snapshot = store
        .documents()
        .snapshot(store.views().get(view).unwrap().document)
        .unwrap();

    let open = lsp.open_document(&key, &snapshot).unwrap();
    assert_eq!(open.command, "lsp_send");
    let open = message(&open);
    assert_eq!(open["method"], "textDocument/didOpen");
    assert_eq!(open["params"]["textDocument"]["version"], 1);
    assert_eq!(open["params"]["textDocument"]["text"], "const a = 1\n");
    assert!(lsp.open_document(&key, &snapshot).is_none());
    assert!(lsp.change_document(&key, &snapshot).is_none());

    replace_selections(&mut store, view, "const b = 2\n", None).unwrap();
    let changed = store
        .documents()
        .snapshot(store.views().get(view).unwrap().document)
        .unwrap();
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
    let changed = store
        .documents()
        .snapshot(store.views().get(view).unwrap().document)
        .unwrap();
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
    assert!(lsp.desired_sessions().is_empty());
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
    assert!(lsp.desired_sessions().is_empty());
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
    let document = store.views().get(view).unwrap().document;
    let snapshot = store.documents().snapshot(document).unwrap();
    lsp.open_document(&key, &snapshot).unwrap();
    let head = store.views().get(view).unwrap().selection.selections[0].head;
    let calls = Rc::new(RefCell::new(Vec::new()));
    let handle = lsp
        .definition_handle(&key, ProjectId("prj-d4a".into()), Rc::clone(&calls))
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
    let document = store.views().get(view).unwrap().document;
    let snapshot = store.documents().snapshot(document).unwrap();
    lsp.open_document(&key, &snapshot).unwrap();
    let calls = Rc::new(RefCell::new(Vec::new()));
    let handle = lsp
        .definition_handle(&key, ProjectId("prj-d4a".into()), Rc::clone(&calls))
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
        .definition_handle(&key, ProjectId("prj-d4a".into()), Rc::clone(&calls))
        .unwrap();
    handle.request_at(&store, view, 0, Mode::GoTo).unwrap();
    let id = message(&calls.borrow()[0])["id"].as_i64().unwrap();
    replace_selections(&mut store, view, "x", None).unwrap();
    let changed = store.documents().snapshot(document).unwrap();
    lsp.change_document(&key, &changed).unwrap();
    let current = store.views().get(view).unwrap();
    store
        .set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections: vec![Selection { anchor: 0, head: 0 }],
            },
            current.scroll.clone(),
            current.folds.clone(),
        )
        .unwrap();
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
    let current = store.views().get(view).unwrap();
    store
        .set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections: vec![Selection { anchor: 2, head: 2 }],
            },
            current.scroll.clone(),
            current.folds.clone(),
        )
        .unwrap();
    assert!(provider.current(&store, view).is_none());
}

#[test]
fn completion_요청은_uri_position_context를_보낸다() {
    let (mut lsp, key, _channels) = started();
    let (store, view) = store();
    let document = store.views().get(view).unwrap().document;
    let snapshot = store.documents().snapshot(document).unwrap();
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
    let document = store.views().get(view).unwrap().document;
    let snapshot = store.documents().snapshot(document).unwrap();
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

    let current = store.views().get(view).unwrap();
    store
        .set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections: vec![Selection { anchor: 0, head: 0 }],
            },
            current.scroll.clone(),
            current.folds.clone(),
        )
        .unwrap();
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
    let current = store.views().get(view).unwrap();
    store
        .set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections: vec![Selection { anchor: 2, head: 2 }],
            },
            current.scroll.clone(),
            current.folds.clone(),
        )
        .unwrap();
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

    let flush = lsp.flush_channels(&mut channels);
    assert!(flush.ended.is_empty());
    assert_eq!(flush.calls.len(), 1);
    assert_eq!(flush.calls[0].command, "lsp_send");
    assert_eq!(flush.calls[0].args["sessionId"], SESSION);
    assert_eq!(message(&flush.calls[0])["method"], "initialized");
}

#[test]
fn 서버_채널_end는_세션을_멈추고_lsp_stop을_보낸다() {
    let (mut lsp, key, mut channels) = started();
    let channel = lsp.channel(&key).unwrap();
    assert!(channels.dispatch(decoded(&channel_end_frame(channel.get(), 1))));
    let flush = lsp.flush_channels(&mut channels);
    assert_eq!(flush.ended, vec![key.clone()]);
    assert_eq!(flush.calls.len(), 1);
    assert_eq!(flush.calls[0].command, "lsp_stop");
    assert!(lsp.channel(&key).is_none());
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
fn spawn_실패는_failed로_두고_reset에서_푼다() {
    let mut channels = Channels::new();
    let subscription = channels.open().unwrap();
    let mut lsp = LspState::default();
    let key = lsp.begin(
        ProjectId("prj-d4-spawn-fail".into()),
        "vtsls".into(),
        ROOT.into(),
        subscription.id(),
        subscription.argument().into(),
    );
    assert!(!lsp.failed(&key));
    lsp.spawn_failed(&key);
    assert!(lsp.failed(&key));
    lsp.reset_runtime();
    assert!(!lsp.failed(&key));
}
