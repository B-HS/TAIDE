use serde_json::json;
use taide_model::ai::{AiInlineCompleteRequest, AiInlineEditRequest, AiProviderId, AiTextResponse};
use taide_model::ids::{PaneId, TabId};
use taide_native_editor::store::{EditorLimits, EditorStore};
use taide_native_editor::view::ViewKey;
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
