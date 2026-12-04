use std::path::PathBuf;

use serde_json::{Value, json};
use taide_model::file::{EditorConfigOptions, FileSizeTier, OpenedFile};
use taide_model::ids::{PaneId, ProjectId, TabId};
use taide_native_editor::editing::replace_selections;
use taide_native_editor::store::{EditorLimits, EditorStore};
use taide_native_editor::view::{ViewId, ViewKey};
use taide_remote_web::channels::Channels;
use taide_remote_web::remote_editor::LspState;
use taide_remote_web::shell::Call;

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

fn started() -> (LspState, String) {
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
    let initialized = lsp.message(&key, &json!({"jsonrpc":"2.0","id":1,"result":{}}));
    assert_eq!(initialized.len(), 1);
    assert_eq!(message(&initialized[0])["method"], "initialized");
    (lsp, key)
}

fn message(call: &Call) -> Value {
    serde_json::from_str(call.args["message"].as_str().unwrap()).unwrap()
}

#[test]
fn didchange는_편집마다_version을_올리고_전체_본문을_보낸다() {
    let (mut lsp, key) = started();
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
fn didclose는_uri만_담고_닫은_뒤에는_변경을_보내지_않는다() {
    let (mut lsp, key) = started();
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
    let (mut lsp, key) = started();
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
    let (mut lsp, first) = started();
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
    let (lsp, key) = started();
    assert_eq!(key, "prj-d4a/vtsls");
    assert_eq!(lsp.keys().len(), 1);
}
