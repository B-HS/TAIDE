use serde_json::json;
use taide_model::ai::{AiInlineCompleteRequest, AiInlineEditRequest, AiProviderId, AiTextResponse};
use taide_model::ids::{PaneId, TabId};
use taide_native_editor::editing::replace_selections;
use taide_native_editor::store::{EditorLimits, EditorStore};
use taide_native_editor::view::{Selection, SelectionSet, ViewId, ViewKey};
use taide_native_ui::editor_completion::Provider as _;
use taide_remote_web::ResponsePayload;
use taide_remote_web::remote_editor::{
    AiState, complete_call, inline_edit_call, request_cancel_call,
};

const OWNER: &str = "remote";

fn limits() -> EditorLimits {
    EditorLimits {
        max_documents: 2,
        max_views: 2,
        max_undo_groups: 4,
        max_document_bytes: 4096,
    }
}

fn view(store: &mut EditorStore, tab: TabId) -> taide_native_editor::view::ViewId {
    let document = store
        .open_untitled(tab.clone(), "hello", "rust".into())
        .unwrap();
    store
        .attach_view(
            ViewKey {
                window: OWNER.into(),
                pane: PaneId::new(),
                tab,
            },
            document,
        )
        .unwrap()
}

#[test]
fn ai_명령_호출은_원본_인자_모양을_보존한다() {
    let complete = AiInlineCompleteRequest {
        request_id: "r1".into(),
        owner: OWNER.into(),
        provider: AiProviderId::OllamaCloud,
        model: "m".into(),
        prefix: "p".into(),
        suffix: "s".into(),
        language: "rust".into(),
        file_path: "f.rs".into(),
    };
    let call = complete_call(&complete);
    assert_eq!(call.command, "ai_inline_complete");
    assert_eq!(call.args, json!({"request": complete}));

    let edit = AiInlineEditRequest {
        request_id: "r2".into(),
        owner: OWNER.into(),
        provider: None,
        model: None,
        selection: "x".into(),
        instruction: "do".into(),
        language: "rust".into(),
        file_path: "f.rs".into(),
        prefix: "p".into(),
        suffix: "s".into(),
    };
    let call = inline_edit_call(&edit);
    assert_eq!(call.command, "ai_inline_edit");
    assert_eq!(call.args, json!({"request": edit}));

    let call = request_cancel_call(OWNER, "r3");
    assert_eq!(call.command, "ai_request_cancel");
    assert_eq!(call.args, json!({"owner": OWNER, "requestId": "r3"}));
}

#[test]
fn ai_응답은_요청_id와_문서_revision이_같을_때만_ghost가_된다() {
    let mut store = EditorStore::new(limits()).unwrap();
    let tab = TabId::new();
    let view = view(&mut store, tab);
    let mut ai = AiState::default();
    ai.set_context(&egui::Context::default());
    ai.configure(
        true,
        Some(AiProviderId::OllamaCloud),
        Some("m".into()),
        None,
    );
    ai.request_manual(view);
    ai.poll(&store, view);
    let calls = ai.take_calls();
    assert_eq!(calls[0].command, "ai_inline_complete");
    let request_id = calls[0].request_id.clone().unwrap();
    ai.sent(&request_id, 7);
    let response = AiTextResponse {
        request_id: request_id.clone(),
        text: Some(" world".into()),
    };
    let result = Ok(ResponsePayload::Json(
        serde_json::to_value(response).unwrap(),
    ));
    assert!(ai.response(7, &result, &store));
    assert!(!ai.ghost(&store, view).is_empty());

    let stale = AiTextResponse {
        request_id: "other".into(),
        text: Some(" stale".into()),
    };
    let result = Ok(ResponsePayload::Json(serde_json::to_value(stale).unwrap()));
    ai.dismiss(view, false);
    ai.request_manual(view);
    ai.poll(&store, view);
    let calls = ai.take_calls();
    let second_id = calls[0].request_id.clone().unwrap();
    ai.sent(&second_id, 8);
    assert!(ai.response(8, &result, &store));
    assert!(ai.ghost(&store, view).is_empty());
}

#[test]
fn ai_취소는_대기_요청의_owner와_request_id를_보낸다() {
    let mut store = EditorStore::new(limits()).unwrap();
    let tab = TabId::new();
    let view = view(&mut store, tab);
    let mut ai = AiState::default();
    ai.set_context(&egui::Context::default());
    ai.configure(
        true,
        Some(AiProviderId::OllamaCloud),
        Some("m".into()),
        None,
    );
    ai.request_manual(view);
    ai.poll(&store, view);
    let calls = ai.take_calls();
    let request_id = calls[0].request_id.clone().unwrap();
    ai.dismiss(view, true);
    let calls = ai.take_calls();
    assert_eq!(calls[0].command, "ai_request_cancel");
    assert_eq!(
        calls[0].args,
        json!({"owner": OWNER, "requestId": request_id})
    );
}

fn select(store: &mut EditorStore, view: ViewId, start: usize, end: usize) {
    let current = store.views().get(view).unwrap().clone();
    store
        .set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections: vec![Selection {
                    anchor: start,
                    head: end,
                }],
            },
            current.scroll,
            current.folds,
        )
        .unwrap();
}

fn edit_state() -> (EditorStore, ViewId, AiState) {
    let mut store = EditorStore::new(limits()).unwrap();
    let view = view(&mut store, TabId::new());
    select(&mut store, view, 0, 5);
    let mut ai = AiState::default();
    ai.set_context(&egui::Context::default());
    ai.configure(
        true,
        Some(AiProviderId::OllamaCloud),
        Some("m".into()),
        None,
    );
    (store, view, ai)
}

#[test]
fn 인라인_편집_요청은_선택_instruction_provider를_보낸다() {
    let (store, view, mut ai) = edit_state();
    assert!(ai.request_inline_edit(&store, view).unwrap());
    ai.set_inline_edit_instruction(view, "rewrite this".into());
    ai.submit_inline_edit(&store, view).unwrap();
    let calls = ai.take_calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].command, "ai_inline_edit");
    let request = &calls[0].args["request"];
    assert_eq!(request["owner"], OWNER);
    assert_eq!(request["selection"], "hello");
    assert_eq!(request["instruction"], "rewrite this");
    assert_eq!(request["language"], "rust");
    assert_eq!(request["prefix"], "");
    assert_eq!(request["suffix"], "");
    assert_eq!(request["provider"], "ollamaCloud");
    assert_eq!(request["model"], "m");
    assert!(
        request["requestId"]
            .as_str()
            .unwrap()
            .starts_with("remote-edit-")
    );
}

#[test]
fn 인라인_편집_preview를_수락하면_선택_범위가_교체된다() {
    let (mut store, view, mut ai) = edit_state();
    ai.request_inline_edit(&store, view).unwrap();
    ai.set_inline_edit_instruction(view, "rewrite".into());
    ai.submit_inline_edit(&store, view).unwrap();
    let request_id = ai.take_calls()[0].request_id.clone().unwrap();
    ai.sent(&request_id, 41);
    let response = AiTextResponse {
        request_id,
        text: Some("```\nworld\n```".into()),
    };
    assert!(ai.response(
        41,
        &Ok(ResponsePayload::Json(
            serde_json::to_value(response).unwrap()
        )),
        &store
    ));
    let session = ai.inline_edit(&store, view).unwrap();
    assert_eq!(session.preview.as_deref(), Some("world"));
    assert!(!session.is_loading);
    assert!(ai.accept_inline_edit(&mut store, view).unwrap());
    let document = store.views().get(view).unwrap().document;
    assert_eq!(
        store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string(),
        "world"
    );
    assert!(ai.inline_edit(&store, view).is_none());
}

#[test]
fn 인라인_편집_취소는_편집과_완성_요청을_모두_취소한다() {
    let (mut store, view, mut ai) = edit_state();
    ai.request_inline_edit(&store, view).unwrap();
    ai.set_inline_edit_instruction(view, "rewrite".into());
    ai.submit_inline_edit(&store, view).unwrap();
    let edit_id = ai.take_calls()[0].request_id.clone().unwrap();
    select(&mut store, view, 5, 5);
    ai.request_manual(view);
    ai.poll(&store, view);
    let complete_id = ai.take_calls()[0].request_id.clone().unwrap();
    ai.dismiss(view, true);
    let calls = ai.take_calls();
    assert_eq!(calls.len(), 2);
    assert!(calls.iter().all(|call| call.command == "ai_request_cancel"));
    assert_eq!(
        calls[0].args,
        json!({"owner": OWNER, "requestId": complete_id})
    );
    assert_eq!(calls[1].args, json!({"owner": OWNER, "requestId": edit_id}));
}

#[test]
fn 오래된_인라인_편집_응답은_preview로_바뀌지_않는다() {
    let (mut store, view, mut ai) = edit_state();
    ai.request_inline_edit(&store, view).unwrap();
    ai.set_inline_edit_instruction(view, "rewrite".into());
    ai.submit_inline_edit(&store, view).unwrap();
    let request_id = ai.take_calls()[0].request_id.clone().unwrap();
    ai.sent(&request_id, 42);
    select(&mut store, view, 0, 0);
    replace_selections(&mut store, view, "x", None).unwrap();
    let response = AiTextResponse {
        request_id,
        text: Some("stale".into()),
    };
    assert!(ai.response(
        42,
        &Ok(ResponsePayload::Json(
            serde_json::to_value(response).unwrap()
        )),
        &store
    ));
    assert!(ai.inline_edit(&store, view).is_none());
}
