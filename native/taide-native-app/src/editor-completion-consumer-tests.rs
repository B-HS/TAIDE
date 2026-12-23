use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use eframe::egui::{self, Color32, Event, FontId, Key, Modifiers, RawInput, Rect};
use taide_model::app_event::AppEvent;
use taide_model::file::{EditorConfigOptions, FileSizeTier, OpenedFile};
use taide_model::ids::{PaneId, ProjectId, TabId};
use taide_model::paths::AppPaths;
use taide_model::snippet::{SnippetEntry, SnippetFile, SnippetStringOrList};
use taide_native_editor::completion::Command;
use taide_native_editor::document::{DocumentId, DocumentSnapshot};
use taide_native_editor::language_configuration::{Language, LineSyntax};
use taide_native_editor::store::{EditorLimits, EditorStore};
use taide_native_editor::syntax::{Token, TokenKind};
use taide_native_editor::view::{ScrollPosition, Selection, SelectionSet, ViewId, ViewKey};
use taide_native_ui::editor_completion::Provider as CompletionProvider;
use taide_native_ui::editor_surface::{
    EditorAppearance, EditorPresentation, EditorRequest, NativeEditor,
};
use taide_runtime::{AppServices, AppState, EventSink, TaskSupervisor, theme_actions};

use super::{Consumer, Provider, State};

#[path = "editor-completion-emmet-consumer-tests.rs"]
mod emmet_tests;

const BYTE_LIMIT: usize = 4096;
const OWNER_LIMIT: usize = 4;
const UNDO_LIMIT: usize = 8;
const FONT_SIZE: f32 = 14.0;
const LINE_HEIGHT: f32 = 20.0;
const SCREEN: egui::Vec2 = egui::vec2(800.0, 600.0);
const FRAME_STEP: f64 = 0.1;
const CLIPBOARD_DEADLINE: Duration = Duration::from_secs(5);
const POPUP_READY_FRAMES: usize = 4;
const MODEL_INDENT_SIZE: u32 = 4;
const MODEL_DISPLAY_SIZE: u32 = 8;
const CHANGED_INDENT_SIZE: u32 = 2;
const SNIPPET_PREFIX_BYTES: usize = 3;

type AiEditReply = (
    taide_model::ai::AiInlineEditRequest,
    tokio::sync::oneshot::Sender<taide_model::error::AppResult<taide_model::ai::AiTextResponse>>,
);

fn ai_edit_fixture(text: &str, byte: usize) -> (Fixture, std::sync::mpsc::Receiver<AiEditReply>) {
    let mut fixture = Fixture::new(text, byte, Arc::from([]));
    Arc::get_mut(&mut fixture.services).unwrap().secrets =
        taide_infra::secret::SecretStoreState::with_store(Arc::new(CredentialStore));
    fixture.services.state.settings.write().ai_provider = Some(taide_model::ai::AiProviderId::Omlx);
    fixture.services.state.settings.write().ai_model = Some("fixture".into());
    let (send, receive) = std::sync::mpsc::channel();
    fixture.state.inline_edit =
        crate::editor_ai_edit::State::with_complete(Arc::new(move |_, request| {
            let send = send.clone();
            Box::pin(async move {
                let (reply, result) = tokio::sync::oneshot::channel();
                send.send((request, reply)).unwrap();
                result.await.unwrap_or_else(|_| {
                    Err(taide_model::error::AppError::Internal(
                        "fixture closed".into(),
                    ))
                })
            })
        }));
    (fixture, receive)
}

#[test]
fn native_ai_edit의_cmdi_지시입력_미리보기_cmdenter_수락은_원문과_undo를_보존한다() {
    let (mut fixture, receive) = ai_edit_fixture("old\nkeep", 0);
    fixture.frame(Vec::new(), &[]);
    fixture.frame(
        vec![key(Key::I, Modifiers::MAC_CMD | Modifiers::COMMAND)],
        &[],
    );
    assert!(
        fixture
            .state
            .inline_edit
            .session(&fixture.store, &fixture.services, fixture.view)
            .is_some()
    );
    assert_eq!(fixture.text(fixture.document), "old\nkeep");
    fixture.frame(
        vec![
            Event::Text("rename".into()),
            key(Key::Enter, Modifiers::NONE),
        ],
        &[],
    );
    let (request, reply) = receive.recv_timeout(CLIPBOARD_DEADLINE).unwrap();
    assert_eq!(request.selection, "old");
    assert_eq!(request.instruction, "rename");
    reply
        .send(Ok(taide_model::ai::AiTextResponse {
            request_id: request.request_id,
            text: Some("```rust\nnew\nnext\n```".into()),
        }))
        .unwrap();
    let deadline = std::time::Instant::now() + CLIPBOARD_DEADLINE;
    loop {
        fixture.frame(Vec::new(), &[]);
        if fixture
            .painted
            .iter()
            .any(|text| text.contains("new\nnext"))
        {
            break;
        }
        assert!(std::time::Instant::now() < deadline);
        crate::idle_step::idle(&fixture.context);
    }
    assert_eq!(fixture.text(fixture.document), "old\nkeep");
    assert!(fixture.frame(
        vec![key(Key::Enter, Modifiers::MAC_CMD | Modifiers::COMMAND)],
        &[]
    ));
    assert_eq!(fixture.text(fixture.document), "new\nnext\nkeep");
    assert!(fixture.store.undo(fixture.document).unwrap());
    assert_eq!(fixture.text(fixture.document), "old\nkeep");
}

#[test]
fn native_ai_edit의_loading_escape는_요청을_취소하고_취소알림과_원문을_보존한다() {
    let (mut fixture, receive) = ai_edit_fixture("old", 0);
    fixture.frame(Vec::new(), &[Command::TriggerEdit]);
    fixture.frame(
        vec![
            Event::Text("rename".into()),
            key(Key::Enter, Modifiers::NONE),
        ],
        &[],
    );
    let (_request, reply) = receive.recv_timeout(CLIPBOARD_DEADLINE).unwrap();
    fixture.frame(Vec::new(), &[]);
    fixture.frame(vec![key(Key::Escape, Modifiers::NONE)], &[]);
    let deadline = std::time::Instant::now() + CLIPBOARD_DEADLINE;
    while !reply.is_closed() {
        assert!(std::time::Instant::now() < deadline);
        crate::idle_step::idle(&fixture.context);
    }
    assert!(
        fixture
            .state
            .inline_edit
            .session(&fixture.store, &fixture.services, fixture.view)
            .is_none()
    );
    assert!(matches!(
        fixture.state.edit_notices.as_slice(),
        [super::EditNotice::Cancelled]
    ));
    assert_eq!(fixture.text(fixture.document), "old");
}

#[test]
fn native_ai_edit의_preview_escape는_수락없이_닫고_반복명령은_지시를_보존한다() {
    let (mut fixture, receive) = ai_edit_fixture("old", 0);
    fixture.frame(Vec::new(), &[Command::TriggerEdit]);
    fixture.frame(vec![Event::Text("rename".into())], &[]);
    fixture.frame(Vec::new(), &[Command::TriggerEdit]);
    assert_eq!(
        fixture
            .state
            .inline_edit
            .session(&fixture.store, &fixture.services, fixture.view)
            .unwrap()
            .instruction,
        "rename"
    );
    fixture.frame(vec![key(Key::Enter, Modifiers::NONE)], &[]);
    let (request, reply) = receive.recv_timeout(CLIPBOARD_DEADLINE).unwrap();
    reply
        .send(Ok(taide_model::ai::AiTextResponse {
            request_id: request.request_id,
            text: Some("new".into()),
        }))
        .unwrap();
    let deadline = std::time::Instant::now() + CLIPBOARD_DEADLINE;
    loop {
        fixture.frame(Vec::new(), &[]);
        if fixture
            .state
            .inline_edit
            .session(&fixture.store, &fixture.services, fixture.view)
            .is_some_and(|session| session.preview().is_some())
        {
            break;
        }
        assert!(std::time::Instant::now() < deadline);
        crate::idle_step::idle(&fixture.context);
    }
    fixture.frame(vec![key(Key::Escape, Modifiers::NONE)], &[]);
    assert!(
        fixture
            .state
            .inline_edit
            .session(&fixture.store, &fixture.services, fixture.view)
            .is_none()
    );
    assert!(fixture.state.edit_notices.is_empty());
    assert_eq!(fixture.text(fixture.document), "old");
}

#[test]
fn native_ai_inline은_선택후보를_확장해_표시하고_후보_수락뒤_잔여제안을_유지한다() {
    for accept in [Key::Tab, Key::Enter] {
        let (mut fixture, receive) = ai_fixture("con", SNIPPET_PREFIX_BYTES);
        let mut files = snippets().to_vec();
        files[0].snippets.get_mut("Mirrored").unwrap().body =
            SnippetStringOrList::Single("console".into());
        fixture.files = Arc::from(files);
        fixture.presentation.options.suggest_preview = false;
        fixture.frame(Vec::new(), &[Command::TriggerInline]);
        ai_respond(&mut fixture, &receive, "sole.extra");
        fixture.frame(Vec::new(), &[Command::Trigger]);
        assert!(fixture.painted.iter().any(|text| text.contains(".extra")));
        assert_eq!(fixture.text(fixture.document), "con");
        fixture.frame(vec![key(accept, Modifiers::NONE)], &[]);
        assert_eq!(fixture.text(fixture.document), "console");
        let ghosts = fixture.state.inline.poll(&fixture.store, fixture.view);
        assert_eq!(ghosts[0].parts[0].text, ".extra");
        fixture.frame(vec![key(Key::Tab, Modifiers::NONE)], &[]);
        assert_eq!(fixture.text(fixture.document), "console.extra");
        assert!(fixture.store.undo(fixture.document).unwrap());
        assert_eq!(fixture.text(fixture.document), "console");
        assert!(fixture.store.undo(fixture.document).unwrap());
        assert_eq!(fixture.text(fixture.document), "con");
    }
}

#[test]
fn native_ai_inline의_후보확장은_escape로_목록과_제안을_회수하고_원문을_보존한다() {
    let (mut fixture, receive) = ai_fixture("con", SNIPPET_PREFIX_BYTES);
    let mut files = snippets().to_vec();
    files[0].snippets.get_mut("Mirrored").unwrap().body =
        SnippetStringOrList::Single("console".into());
    fixture.files = Arc::from(files);
    fixture.presentation.options.suggest_preview = false;
    fixture.frame(Vec::new(), &[Command::Trigger]);
    ai_respond(&mut fixture, &receive, "sole.extra");
    fixture.frame(vec![key(Key::Escape, Modifiers::NONE)], &[]);
    assert!(!fixture.state.entries.contains_key(&fixture.view));
    assert!(
        fixture
            .state
            .inline
            .poll(&fixture.store, fixture.view)
            .is_empty()
    );
    assert_eq!(fixture.text(fixture.document), "con");
}

#[test]
fn ai_augmentation은_문자경계_범위_접두사와_utf16_추가부분을_검증한다() {
    let prefix = "한\u{1f600}";
    let fixture = Fixture::new(prefix, prefix.len(), Arc::from([]));
    let snapshot = fixture
        .store
        .documents()
        .snapshot(fixture.document)
        .unwrap();
    let candidate = format!("{prefix}候補");
    let inline = "候補.more";
    let result = super::augmentation::extend(
        &snapshot,
        &(0..prefix.len()),
        &candidate,
        prefix.len(),
        inline,
    )
    .unwrap();
    assert_eq!(result.0, format!("{prefix}{inline}"));
    assert_eq!(result.1, ".more".encode_utf16().count());
    assert!(
        super::augmentation::extend(&snapshot, &(0..prefix.len()), "wrong", prefix.len(), inline)
            .is_none()
    );
    assert!(
        super::augmentation::extend(
            &snapshot,
            &(0..prefix.len()),
            &candidate,
            prefix.len(),
            "other"
        )
        .is_none()
    );
    assert!(
        super::augmentation::extend(&snapshot, &(0..prefix.len()), &candidate, 0, inline).is_none()
    );
    assert!(
        super::augmentation::extend(
            &snapshot,
            &(1..prefix.len()),
            &candidate,
            prefix.len(),
            inline
        )
        .is_none()
    );
}

#[test]
fn native_ai_inline의_후보확장은_스니펫_선택과_tab_이동을_침범하지않는다() {
    let (mut fixture, receive) = ai_fixture("con", SNIPPET_PREFIX_BYTES);
    let mut files = snippets().to_vec();
    files[0].snippets.get_mut("Mirrored").unwrap().body =
        SnippetStringOrList::Single("con${1:sole}$0".into());
    fixture.files = Arc::from(files);
    fixture.presentation.options.suggest_preview = false;
    fixture.frame(Vec::new(), &[Command::Trigger]);
    ai_respond(&mut fixture, &receive, "sole.extra");
    fixture.frame(vec![key(Key::Tab, Modifiers::NONE)], &[]);
    assert_eq!(fixture.text(fixture.document), "console");
    assert!(fixture.state.snippet_sessions.contains_key(&fixture.view));
    let selection = &fixture.store.views().get(fixture.view).unwrap().selection;
    assert_eq!(
        selection.selections[selection.primary],
        Selection {
            anchor: SNIPPET_PREFIX_BYTES,
            head: "console".len()
        }
    );
    assert!(
        fixture
            .state
            .inline
            .poll(&fixture.store, fixture.view)
            .is_empty()
    );
    fixture.frame(vec![key(Key::Tab, Modifiers::NONE)], &[]);
    assert_eq!(fixture.text(fixture.document), "console");
}

#[test]
fn native_ai_inline의_불일치_후보는_합성하지않고_목록을_닫으면_ai표시를_복원한다() {
    let (mut fixture, receive) = ai_fixture("con", SNIPPET_PREFIX_BYTES);
    let mut files = snippets().to_vec();
    files[0].snippets.get_mut("Mirrored").unwrap().body =
        SnippetStringOrList::Single("console".into());
    fixture.files = Arc::from(files);
    fixture.presentation.options.suggest_preview = false;
    fixture.frame(Vec::new(), &[Command::TriggerInline]);
    ai_respond(&mut fixture, &receive, "different");
    fixture.frame(Vec::new(), &[Command::Trigger]);
    assert!(
        !fixture
            .painted
            .iter()
            .any(|text| text.contains("different"))
    );
    fixture.state.close(fixture.view);
    fixture.frame(Vec::new(), &[]);
    assert!(
        fixture
            .painted
            .iter()
            .any(|text| text.contains("different"))
    );
    assert_eq!(fixture.text(fixture.document), "con");
}

#[test]
fn native_ai_inline의_후보확장_캐시는_응답이_도착하면_갱신하고_추가부분을_구분한다() {
    let (mut fixture, receive) = ai_fixture("con", SNIPPET_PREFIX_BYTES);
    let mut files = snippets().to_vec();
    files[0].snippets.get_mut("Mirrored").unwrap().body =
        SnippetStringOrList::Single("console".into());
    fixture.files = Arc::from(files);
    fixture.presentation.options.suggest_preview = true;
    fixture.frame(Vec::new(), &[Command::TriggerInline]);
    let (request, reply) = receive.recv_timeout(CLIPBOARD_DEADLINE).unwrap();
    fixture.frame(Vec::new(), &[Command::Trigger]);
    assert!(
        fixture.state.entries[&fixture.view]
            .preview
            .as_ref()
            .unwrap()
            .augmentation()
            .is_none()
    );
    reply
        .send(Ok(taide_model::ai::AiTextResponse {
            request_id: request.request_id,
            text: Some("sole.extra".into()),
        }))
        .unwrap();
    let deadline = std::time::Instant::now() + CLIPBOARD_DEADLINE;
    loop {
        fixture.frame(Vec::new(), &[]);
        if fixture.state.entries[&fixture.view]
            .preview
            .as_ref()
            .is_some_and(|preview| preview.augmentation().is_some())
        {
            break;
        }
        assert!(std::time::Instant::now() < deadline);
        crate::idle_step::idle(&fixture.context);
    }
    let preview = fixture.state.entries[&fixture.view]
        .preview
        .as_ref()
        .unwrap();
    assert!(
        preview
            .augmentation()
            .unwrap()
            .1
            .iter()
            .flat_map(|ghost| &ghost.parts)
            .any(|part| part.text == ".extra" && part.is_preview)
    );
    assert_eq!(fixture.text(fixture.document), "con");
}

#[test]
fn native_ai_inline은_선택후보만_열려도_공급자를_요청하고_확장해_표시한다() {
    let (mut fixture, receive) = ai_fixture("con", SNIPPET_PREFIX_BYTES);
    let mut files = snippets().to_vec();
    files[0].snippets.get_mut("Mirrored").unwrap().body =
        SnippetStringOrList::Single("console".into());
    fixture.files = Arc::from(files);
    fixture.presentation.options.suggest_preview = false;
    fixture.frame(Vec::new(), &[Command::Trigger]);
    ai_respond(&mut fixture, &receive, "sole.extra");
    assert!(fixture.painted.iter().any(|text| text.contains(".extra")));
    assert_eq!(fixture.text(fixture.document), "con");
}

#[test]
fn native_ai_inline의_다중커서_후보확장은_각_접두사를_보존하고_순서대로_수락한다() {
    let (mut fixture, receive) = ai_fixture("con\ncon", SNIPPET_PREFIX_BYTES);
    let mut files = snippets().to_vec();
    files[0].snippets.get_mut("Mirrored").unwrap().body =
        SnippetStringOrList::Single("console".into());
    fixture.files = Arc::from(files);
    fixture.presentation.options.suggest_preview = false;
    let second = "con\ncon".len();
    fixture
        .store
        .set_view_state(
            fixture.view,
            SelectionSet {
                primary: 0,
                selections: vec![
                    Selection {
                        anchor: SNIPPET_PREFIX_BYTES,
                        head: SNIPPET_PREFIX_BYTES,
                    },
                    Selection {
                        anchor: second,
                        head: second,
                    },
                ],
            },
            ScrollPosition::default(),
            Vec::new(),
        )
        .unwrap();
    fixture.frame(Vec::new(), &[Command::Trigger]);
    ai_respond(&mut fixture, &receive, "sole.extra");
    fixture.frame(vec![key(Key::Tab, Modifiers::NONE)], &[]);
    assert_eq!(fixture.text(fixture.document), "console\nconsole");
    let ghosts = fixture.state.inline.poll(&fixture.store, fixture.view);
    assert_eq!(ghosts.len(), "con\ncon".lines().count());
    assert!(ghosts.iter().all(|ghost| ghost.parts[0].text == ".extra"));
    fixture.frame(vec![key(Key::Tab, Modifiers::NONE)], &[]);
    assert_eq!(
        fixture.text(fixture.document),
        "console.extra\nconsole.extra"
    );
}

#[test]
fn native_ai_inline은_최초포커스에서_요청하지않고_커서이동에서_제안을_중단한다() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let (mut fixture, _) = ai_fixture("", 0);
    let count = Arc::new(AtomicUsize::new(0));
    let sent = count.clone();
    fixture.state.inline =
        crate::editor_ai_completion::State::with_complete(Arc::new(move |_, request, _| {
            sent.fetch_add(1, Ordering::AcqRel);
            Box::pin(async move {
                Ok(taide_model::ai::AiTextResponse {
                    request_id: request.request_id,
                    text: Some("visible_text".into()),
                })
            })
        }));
    fixture.frame(Vec::new(), &[]);
    assert_eq!(count.load(Ordering::Acquire), 0);
    fixture.frame(vec![Event::Text(";".into())], &[]);
    let deadline = std::time::Instant::now() + CLIPBOARD_DEADLINE;
    while fixture
        .state
        .inline
        .poll(&fixture.store, fixture.view)
        .is_empty()
    {
        fixture.frame(Vec::new(), &[]);
        assert!(std::time::Instant::now() < deadline);
        crate::idle_step::idle(&fixture.context);
    }
    assert_eq!(count.load(Ordering::Acquire), 1);
    fixture.frame(vec![key(Key::ArrowLeft, Modifiers::NONE)], &[]);
    assert!(
        fixture
            .state
            .inline
            .poll(&fixture.store, fixture.view)
            .is_empty()
    );
    assert_eq!(count.load(Ordering::Acquire), 1);
}

type AiReply = (
    taide_model::ai::AiInlineCompleteRequest,
    tokio::sync::oneshot::Sender<taide_model::error::AppResult<taide_model::ai::AiTextResponse>>,
);

#[test]
fn native_ai_inline의_명시요청은_원본_명령과_사용자_재정의에서_동작한다() {
    let (mut fixture, receive) = ai_fixture("let value = ", "let value = ".len());
    fixture.frame(Vec::new(), &[Command::TriggerInline]);
    let request = ai_respond(&mut fixture, &receive, "explicit");
    assert_eq!(request.prefix, "let value = ");
    fixture.frame(vec![key(Key::Tab, Modifiers::NONE)], &[]);
    assert_eq!(fixture.text(fixture.document), "let value = explicit");
    fixture.state.inline.clear();
    fixture.overrides = Some(
        r#"[{"actionId":"monaco.editor.action.inlineSuggest.trigger","key":"q","mods":["mod"]}]"#
            .into(),
    );
    fixture.frame(
        vec![key(Key::Q, Modifiers::MAC_CMD | Modifiers::COMMAND)],
        &[],
    );
    let request = ai_respond(&mut fixture, &receive, "override");
    assert_eq!(request.prefix, "let value = explicit");
    assert!(fixture.actions.is_empty());
}

#[test]
fn native_ai_inline은_본문_포커스_상실에서_현재제안을_회수한다() {
    let (mut fixture, receive) = ai_fixture("", 0);
    fixture.frame(vec![Event::Text(";".into())], &[]);
    ai_respond(&mut fixture, &receive, "old");
    fixture.context.memory_mut(|memory| {
        if let Some(id) = memory.focused() {
            memory.surrender_focus(id);
        }
    });
    fixture.frame(Vec::new(), &[]);
    assert!(
        fixture
            .state
            .inline
            .poll(&fixture.store, fixture.view)
            .is_empty()
    );
    assert_eq!(fixture.text(fixture.document), ";");
}

#[test]
fn native_ai_inline의_명시_문서명령은_팔레트_포커스에서_본문으로_돌아온다() {
    let (mut fixture, receive) = ai_fixture("", 0);
    fixture.frame(Vec::new(), &[]);
    fixture
        .context
        .memory_mut(|memory| memory.request_focus(egui::Id::new("synthetic-command-palette")));
    fixture.frame(Vec::new(), &[Command::TriggerInline]);
    ai_respond(&mut fixture, &receive, "from_palette");
    fixture.frame(vec![key(Key::Tab, Modifiers::NONE)], &[]);
    assert_eq!(fixture.text(fixture.document), "from_palette");
}

#[test]
fn native_ai_inline의_peek요청은_owner가_아닌_실제소스_경로와_언어를_사용한다() {
    let (mut fixture, receive) = ai_fixture("owner", "owner".len());
    let owner_document = fixture.document;
    let source_path = PathBuf::from("/synthetic/peek.py");
    let document = fixture
        .store
        .open_file(
            source_path.clone(),
            OpenedFile {
                path: source_path.to_string_lossy().into_owned(),
                content: ";".into(),
                encoding_lossy: false,
                language_id: "python".into(),
                tier: FileSizeTier::Normal,
                byte_size: 1,
                line_count: 1,
                modified_ms: 0.0,
                read_only: false,
                editor_config: EditorConfigOptions::default(),
            },
        )
        .unwrap();
    fixture.view = fixture
        .store
        .attach_view(
            ViewKey {
                window: "synthetic".into(),
                pane: PaneId::new(),
                tab: TabId::new(),
            },
            document,
        )
        .unwrap();
    fixture.document = document;
    fixture.frame(Vec::new(), &[Command::TriggerInline]);
    let request = ai_respond(&mut fixture, &receive, "source_only");
    assert_eq!(request.file_path, source_path.to_string_lossy());
    assert_eq!(request.language, "python");
    assert_eq!(request.prefix, "");
    assert_eq!(request.suffix, ";");
    fixture.frame(vec![key(Key::Tab, Modifiers::NONE)], &[]);
    assert_eq!(fixture.text(document), "source_only;");
    assert_eq!(fixture.text(owner_document), "owner");
    fixture.store.undo(document).unwrap();
    assert_eq!(fixture.text(document), ";");
}

#[test]
fn native_ai_inline의_mirror_편집은_이전뷰_응답을_거절하고_현재창_소유를_보존한다() {
    let (mut fixture, receive) = ai_fixture("", 0);
    let first = fixture.view;
    fixture.frame(vec![Event::Text(";".into())], &[]);
    let (old, reply) = receive.recv_timeout(CLIPBOARD_DEADLINE).unwrap();
    let second = fixture
        .store
        .attach_view(
            ViewKey {
                window: "second-window".into(),
                pane: PaneId::new(),
                tab: TabId::new(),
            },
            fixture.document,
        )
        .unwrap();
    fixture.view = second;
    fixture.owner = second;
    fixture.focus = true;
    fixture.frame(vec![Event::Text(";".into())], &[]);
    fixture.state.inline.reconcile(
        &fixture.store,
        &fixture.services.state.settings.read(),
        |_| true,
    );
    let deadline = std::time::Instant::now() + CLIPBOARD_DEADLINE;
    while !reply.is_closed() {
        assert!(std::time::Instant::now() < deadline);
        crate::idle_step::idle(&fixture.context);
    }
    assert!(fixture.state.inline.poll(&fixture.store, first).is_empty());
    let new = ai_respond(&mut fixture, &receive, "current");
    assert_ne!(new.request_id, old.request_id);
    assert_eq!(new.owner, "second-window");
    fixture.frame(vec![key(Key::Tab, Modifiers::NONE)], &[]);
    assert_eq!(fixture.text(fixture.document), ";current;");
}

#[derive(Default)]
struct CredentialStore;

impl taide_infra::secret::SecretStore for CredentialStore {
    fn set(
        &self,
        _: taide_infra::secret::SecretAccount,
        _: &str,
    ) -> taide_model::error::AppResult<()> {
        Ok(())
    }
    fn get(
        &self,
        _: taide_infra::secret::SecretAccount,
    ) -> taide_model::error::AppResult<Option<String>> {
        panic!("injected completion must not read credentials");
    }
    fn delete(&self, _: taide_infra::secret::SecretAccount) -> taide_model::error::AppResult<()> {
        Ok(())
    }
}

fn ai_fixture(text: &str, byte: usize) -> (Fixture, std::sync::mpsc::Receiver<AiReply>) {
    let mut fixture = Fixture::new(text, byte, Arc::from([]));
    Arc::get_mut(&mut fixture.services).unwrap().secrets =
        taide_infra::secret::SecretStoreState::with_store(Arc::new(CredentialStore));
    {
        let mut settings = fixture.services.state.settings.write();
        settings.ai_auto_tab_enabled = true;
        settings.ai_provider = Some(taide_model::ai::AiProviderId::Omlx);
        settings.ai_model = Some("fixture".into());
    }
    let (send, receive) = std::sync::mpsc::channel();
    fixture.state.inline =
        crate::editor_ai_completion::State::with_complete(Arc::new(move |_, request, cached| {
            let send = send.clone();
            Box::pin(async move {
                if cached.is_some() {
                    return Ok(taide_model::ai::AiTextResponse {
                        request_id: request.request_id,
                        text: cached,
                    });
                }
                let (reply, result) = tokio::sync::oneshot::channel();
                send.send((request, reply)).unwrap();
                result.await.unwrap_or_else(|_| {
                    Err(taide_model::error::AppError::Internal(
                        "fixture closed".into(),
                    ))
                })
            })
        }));
    (fixture, receive)
}

#[test]
fn native_ai_inline은_자격증명_삭제에서_현재제안을_회수한다() {
    let (mut fixture, receive) = ai_fixture("", 0);
    fixture.frame(vec![Event::Text(";".into())], &[]);
    ai_respond(&mut fixture, &receive, "old");
    fixture
        .services
        .secrets
        .0
        .delete(taide_infra::secret::SecretAccount::AiOmlx)
        .unwrap();
    fixture.frame(Vec::new(), &[]);
    assert!(
        fixture
            .state
            .inline
            .poll(&fixture.store, fixture.view)
            .is_empty()
    );
    assert_eq!(fixture.text(fixture.document), ";");
}

#[test]
fn native_ai_inline은_다른계정_변경을_보존하고_현재계정_교체는_캐시를_회수한다() {
    let (mut fixture, receive) = ai_fixture("", 0);
    fixture.frame(vec![Event::Text(";".into())], &[]);
    ai_respond(&mut fixture, &receive, "old");
    fixture
        .services
        .secrets
        .0
        .set(taide_infra::secret::SecretAccount::AiCodex, "fixture")
        .unwrap();
    fixture.frame(Vec::new(), &[]);
    assert!(
        !fixture
            .state
            .inline
            .poll(&fixture.store, fixture.view)
            .is_empty()
    );
    fixture
        .services
        .secrets
        .0
        .set(taide_infra::secret::SecretAccount::AiOmlx, "fixture")
        .unwrap();
    fixture.frame(Vec::new(), &[]);
    assert!(
        fixture
            .state
            .inline
            .poll(&fixture.store, fixture.view)
            .is_empty()
    );
    fixture
        .state
        .inline
        .observe(
            &fixture.store,
            &fixture.services,
            crate::editor_ai_completion::RequestTarget {
                project: fixture.project.clone(),
                source: fixture.view,
                owner: fixture.owner,
                file: "/synthetic/main.rs".into(),
            },
            &fixture.context,
        )
        .unwrap();
    let request = ai_respond(&mut fixture, &receive, "new");
    assert_eq!(request.prefix, ";");
    fixture.frame(vec![key(Key::Tab, Modifiers::NONE)], &[]);
    assert_eq!(fixture.text(fixture.document), ";new");
}

#[test]
fn native_ai_inline은_자격증명_변경에서_대기요청을_취소한다() {
    let (mut fixture, receive) = ai_fixture("", 0);
    fixture.frame(vec![Event::Text(";".into())], &[]);
    let (_, reply) = receive.recv_timeout(CLIPBOARD_DEADLINE).unwrap();
    fixture
        .services
        .secrets
        .0
        .delete(taide_infra::secret::SecretAccount::AiOmlx)
        .unwrap();
    fixture.frame(Vec::new(), &[]);
    let deadline = std::time::Instant::now() + CLIPBOARD_DEADLINE;
    while !reply.is_closed() {
        assert!(std::time::Instant::now() < deadline);
        crate::idle_step::idle(&fixture.context);
    }
    assert!(
        fixture
            .state
            .inline
            .poll(&fixture.store, fixture.view)
            .is_empty()
    );
    assert_eq!(fixture.text(fixture.document), ";");
}

fn ai_respond(
    fixture: &mut Fixture,
    receive: &std::sync::mpsc::Receiver<AiReply>,
    text: &str,
) -> taide_model::ai::AiInlineCompleteRequest {
    let (request, reply) = receive.recv_timeout(CLIPBOARD_DEADLINE).unwrap();
    reply
        .send(Ok(taide_model::ai::AiTextResponse {
            request_id: request.request_id.clone(),
            text: Some(text.into()),
        }))
        .unwrap();
    let deadline = std::time::Instant::now() + CLIPBOARD_DEADLINE;
    loop {
        let is_ready = !fixture
            .state
            .inline
            .poll(&fixture.store, fixture.view)
            .is_empty();
        fixture.frame(Vec::new(), &[]);
        if is_ready {
            break;
        }
        assert!(std::time::Instant::now() < deadline);
        crate::idle_step::idle(&fixture.context);
    }
    request
}

#[test]
fn native_ai_inline은_설정된_문맥과_ghost를_보내고_tab수락과_undo를_연결한다() {
    let (mut fixture, receive) = ai_fixture("let value = ", "let value = ".len());
    fixture.presentation.options.suggest_preview = false;
    fixture.frame(vec![Event::Text(";".into())], &[]);
    let original = fixture.text(fixture.document);
    let request = ai_respond(&mut fixture, &receive, "완성\n다음");
    assert_eq!(request.owner, "synthetic");
    assert_eq!(request.prefix, original);
    assert_eq!(request.suffix, "");
    assert_eq!(request.file_path, "/synthetic/main.rs");
    assert_eq!(request.language, "rust");
    assert_eq!(fixture.text(fixture.document), original);
    assert!(fixture.painted.iter().any(|text| text.contains("완성")));
    assert!(fixture.painted.iter().any(|text| text.contains("다음")));
    fixture.frame(vec![key(Key::Tab, Modifiers::NONE)], &[]);
    assert_eq!(
        fixture.text(fixture.document),
        format!("{original}완성\n다음")
    );
    fixture.store.undo(fixture.document).unwrap();
    assert_eq!(fixture.text(fixture.document), original);
}

#[test]
fn native_ai_inline의_escape는_원문을_보존하고_즉시_재요청하지않는다() {
    let (mut fixture, receive) = ai_fixture("", 0);
    fixture.frame(vec![Event::Text(";".into())], &[]);
    ai_respond(&mut fixture, &receive, "kept");
    fixture.frame(vec![key(Key::Escape, Modifiers::NONE)], &[]);
    assert_eq!(fixture.text(fixture.document), ";");
    assert!(
        fixture
            .state
            .inline
            .poll(&fixture.store, fixture.view)
            .is_empty()
    );
    assert!(receive.try_recv().is_err());
}

#[test]
fn native_ai_inline은_새입력에서_이전요청을_취소하고_늦은응답을_무시한다() {
    let (mut fixture, receive) = ai_fixture("", 0);
    fixture.frame(vec![Event::Text(";".into())], &[]);
    let (old, reply) = receive.recv_timeout(CLIPBOARD_DEADLINE).unwrap();
    fixture.frame(vec![Event::Text(";".into())], &[]);
    let deadline = std::time::Instant::now() + CLIPBOARD_DEADLINE;
    while !reply.is_closed() {
        assert!(std::time::Instant::now() < deadline);
        crate::idle_step::idle(&fixture.context);
    }
    let new = ai_respond(&mut fixture, &receive, "new");
    assert_ne!(new.request_id, old.request_id);
    assert_eq!(new.prefix, ";;");
    fixture.frame(vec![key(Key::Tab, Modifiers::NONE)], &[]);
    assert_eq!(fixture.text(fixture.document), ";;new");
}

#[test]
fn native_ai_inline은_설정교체와_owner회수에서_표시와_요청을_버린다() {
    let (mut fixture, receive) = ai_fixture("", 0);
    fixture.frame(vec![Event::Text(";".into())], &[]);
    ai_respond(&mut fixture, &receive, "old");
    fixture.services.state.settings.write().ai_model = Some("changed".into());
    fixture.state.inline.reconcile(
        &fixture.store,
        &fixture.services.state.settings.read(),
        |_| true,
    );
    assert!(
        fixture
            .state
            .inline
            .poll(&fixture.store, fixture.view)
            .is_empty()
    );
    fixture.frame(vec![Event::Text(";".into())], &[]);
    ai_respond(&mut fixture, &receive, "new");
    fixture.state.inline.reconcile(
        &fixture.store,
        &fixture.services.state.settings.read(),
        |_| false,
    );
    assert!(
        fixture
            .state
            .inline
            .poll(&fixture.store, fixture.view)
            .is_empty()
    );
    assert_eq!(fixture.text(fixture.document), ";;");
}

#[test]
fn native_ai_inline의_캐시는_같은문맥만_재사용하고_설정교체는_새요청을_보낸다() {
    let (mut fixture, receive) = ai_fixture("", 0);
    fixture.frame(vec![Event::Text(";".into())], &[]);
    ai_respond(&mut fixture, &receive, "cached");
    fixture.state.inline.close(fixture.view);
    fixture
        .state
        .inline
        .observe(
            &fixture.store,
            &fixture.services,
            crate::editor_ai_completion::RequestTarget {
                project: fixture.project.clone(),
                source: fixture.view,
                owner: fixture.owner,
                file: "/synthetic/main.rs".into(),
            },
            &fixture.context,
        )
        .unwrap();
    let deadline = std::time::Instant::now() + CLIPBOARD_DEADLINE;
    while fixture
        .state
        .inline
        .poll(&fixture.store, fixture.view)
        .is_empty()
    {
        assert!(std::time::Instant::now() < deadline);
        crate::idle_step::idle(&fixture.context);
    }
    assert!(receive.try_recv().is_err());
    fixture.services.state.settings.write().ai_model = Some("another".into());
    fixture
        .state
        .inline
        .observe(
            &fixture.store,
            &fixture.services,
            crate::editor_ai_completion::RequestTarget {
                project: fixture.project.clone(),
                source: fixture.view,
                owner: fixture.owner,
                file: "/synthetic/main.rs".into(),
            },
            &fixture.context,
        )
        .unwrap();
    let request = ai_respond(&mut fixture, &receive, "new");
    assert_eq!(request.model, "another");
}

#[test]
fn native_ai_inline의_다중커서는_같은_제안을_각위치에_삽입하고_한번에_되돌린다() {
    let (mut fixture, receive) = ai_fixture(";\n;", 1);
    fixture
        .store
        .set_view_state(
            fixture.view,
            SelectionSet {
                primary: 0,
                selections: vec![
                    Selection { anchor: 1, head: 1 },
                    Selection { anchor: 3, head: 3 },
                ],
            },
            ScrollPosition::default(),
            Vec::new(),
        )
        .unwrap();
    fixture.frame(vec![Event::Text(";".into())], &[]);
    let original = fixture.text(fixture.document);
    ai_respond(&mut fixture, &receive, "multi");
    assert_eq!(
        fixture
            .state
            .inline
            .poll(&fixture.store, fixture.view)
            .len(),
        2
    );
    fixture.frame(vec![key(Key::Tab, Modifiers::NONE)], &[]);
    assert_eq!(fixture.text(fixture.document), ";;multi\n;;multi");
    fixture.store.undo(fixture.document).unwrap();
    assert_eq!(fixture.text(fixture.document), original);
}

#[test]
fn native_ai_inline은_ime중에는_제안을_버리고_확정뒤_새문맥을_요청한다() {
    let (mut fixture, receive) = ai_fixture("", 0);
    fixture.frame(vec![Event::Text(";".into())], &[]);
    ai_respond(&mut fixture, &receive, "old");
    fixture.frame(
        vec![Event::Ime(egui::ImeEvent::Preedit {
            text: "한".into(),
            active_range_chars: None,
        })],
        &[],
    );
    assert!(
        fixture
            .state
            .inline
            .poll(&fixture.store, fixture.view)
            .is_empty()
    );
    assert_eq!(fixture.text(fixture.document), ";");
    fixture.frame(vec![Event::Ime(egui::ImeEvent::Commit("한".into()))], &[]);
    let request = ai_respond(&mut fixture, &receive, "new");
    assert!(request.prefix.ends_with('한'));
}

#[test]
fn native_ai_inline은_제안과_일치하는_입력에서_남은_텍스트를_유지한다() {
    let (mut fixture, receive) = ai_fixture("", 0);
    fixture.frame(vec![Event::Text(";".into())], &[]);
    ai_respond(&mut fixture, &receive, "한\u{1f600}rest");
    fixture.frame(vec![Event::Text("한\u{1f600}".into())], &[]);
    let ghosts = fixture.state.inline.poll(&fixture.store, fixture.view);
    assert_eq!(ghosts[0].parts[0].text, "rest");
    assert!(receive.try_recv().is_err());
    fixture.frame(vec![key(Key::Tab, Modifiers::NONE)], &[]);
    assert_eq!(fixture.text(fixture.document), ";한\u{1f600}rest");
}

#[test]
fn native_ai_inline은_읽기전용_파일에서_요청이나_삽입을_하지않는다() {
    let (mut fixture, receive) = ai_fixture("", 0);
    let path = PathBuf::from("/synthetic/readonly.rs");
    let document = fixture
        .store
        .open_file(
            path.clone(),
            OpenedFile {
                path: path.to_string_lossy().into_owned(),
                content: ";".into(),
                encoding_lossy: false,
                language_id: "rust".into(),
                tier: FileSizeTier::ReadOnly,
                byte_size: 1,
                line_count: 1,
                modified_ms: 0.0,
                read_only: true,
                editor_config: EditorConfigOptions::default(),
            },
        )
        .unwrap();
    let view = fixture
        .store
        .attach_view(
            ViewKey {
                window: "synthetic".into(),
                pane: PaneId::new(),
                tab: TabId::new(),
            },
            document,
        )
        .unwrap();
    fixture.view = view;
    fixture.owner = view;
    fixture.document = document;
    fixture.frame(Vec::new(), &[Command::Trigger, Command::TriggerInline]);
    fixture
        .state
        .inline
        .observe(
            &fixture.store,
            &fixture.services,
            crate::editor_ai_completion::RequestTarget {
                project: fixture.project.clone(),
                source: fixture.view,
                owner: fixture.owner,
                file: "/synthetic/readonly.rs".into(),
            },
            &fixture.context,
        )
        .unwrap();
    assert!(
        !fixture
            .state
            .inline
            .event(
                &mut fixture.store,
                view,
                &key(Key::Tab, Modifiers::NONE),
                None
            )
            .unwrap()
    );
    assert!(receive.try_recv().is_err());
    assert!(fixture.state.inline.poll(&fixture.store, view).is_empty());
    assert_eq!(fixture.text(document), ";");
}

fn indentation_fixture(embedded: bool) -> Fixture {
    use taide_native_editor::indent::{IndentConfiguration, IndentOptions, IndentationChange};
    let mut files = snippets().to_vec();
    files[0].snippets.get_mut("Mirrored").unwrap().body =
        SnippetStringOrList::Single("console\n\t${1:body}$0".into());
    let mut fixture = Fixture::new("con", SNIPPET_PREFIX_BYTES, Arc::from(files));
    if embedded {
        let document = fixture
            .store
            .open_untitled(TabId::new(), "owner", "rust".into())
            .unwrap();
        fixture.owner = fixture
            .store
            .attach_view(
                ViewKey {
                    window: "synthetic".into(),
                    pane: PaneId::new(),
                    tab: TabId::new(),
                },
                document,
            )
            .unwrap();
    }
    let configuration = IndentConfiguration {
        defaults: IndentOptions {
            tab_size: MODEL_INDENT_SIZE,
            insert_spaces: true,
        },
        detect_indentation: false,
    };
    fixture
        .store
        .set_indentation(
            fixture.document,
            configuration,
            IndentationChange::UseSpaces(MODEL_INDENT_SIZE),
        )
        .unwrap();
    fixture
        .store
        .set_indentation(
            fixture.document,
            configuration,
            IndentationChange::DisplaySize(MODEL_DISPLAY_SIZE),
        )
        .unwrap();
    fixture
}

#[test]
fn 실제_snippet_미리보기는_표시_폭과_독립된_편집_폭과_옵션_변경을_소비한다() {
    use taide_native_editor::indent::{IndentConfiguration, IndentOptions, IndentationChange};
    for embedded in [false, true] {
        let mut fixture = indentation_fixture(embedded);
        fixture.presentation.options.suggest_preview = true;
        let before = fixture
            .store
            .documents()
            .snapshot(fixture.document)
            .unwrap();
        fixture.frame(Vec::new(), &[Command::Trigger]);
        assert!(fixture.state.entries[&fixture.view].preview.is_some());
        assert!(
            fixture.painted.iter().any(|text| text == "    body"),
            "embedded={embedded}; painted={:?}",
            fixture.painted
        );
        let configuration = IndentConfiguration {
            defaults: IndentOptions {
                tab_size: MODEL_INDENT_SIZE,
                insert_spaces: true,
            },
            detect_indentation: false,
        };
        fixture
            .store
            .set_indentation(
                fixture.document,
                configuration,
                IndentationChange::UseSpaces(CHANGED_INDENT_SIZE),
            )
            .unwrap();
        fixture
            .store
            .set_indentation(
                fixture.document,
                configuration,
                IndentationChange::DisplaySize(MODEL_DISPLAY_SIZE),
            )
            .unwrap();
        fixture.frame(Vec::new(), &[]);
        assert!(fixture.state.entries[&fixture.view].preview.is_some());
        assert!(
            fixture.painted.iter().any(|text| text == "  body"),
            "embedded={embedded}; painted={:?}",
            fixture.painted
        );
        let after = fixture
            .store
            .documents()
            .snapshot(fixture.document)
            .unwrap();
        assert_eq!(
            (after.rope, after.revision, after.dirty),
            (before.rope, before.revision, before.dirty)
        );
    }
}

#[test]
fn 실제_snippet_수락은_본문과_peek에서_편집_폭을_쓰고_undo와_소유_문서를_보존한다() {
    for embedded in [false, true] {
        let mut fixture = indentation_fixture(embedded);
        let owner = fixture.store.views().get(fixture.owner).unwrap().document;
        let owner_before = fixture.store.documents().snapshot(owner).unwrap();
        fixture.frame(Vec::new(), &[Command::Trigger]);
        assert!(fixture.frame(vec![key(Key::Enter, Modifiers::NONE)], &[]));
        assert_eq!(
            fixture.text(fixture.document),
            "console\n    body",
            "embedded={embedded}"
        );
        assert!(fixture.state.snippet_sessions.contains_key(&fixture.view));
        if embedded {
            let owner_after = fixture.store.documents().snapshot(owner).unwrap();
            assert_eq!(
                (owner_after.rope, owner_after.revision, owner_after.dirty),
                (owner_before.rope, owner_before.revision, owner_before.dirty)
            );
        }
        assert!(fixture.store.undo(fixture.document).unwrap());
        assert_eq!(fixture.text(fixture.document), "con");
        assert_eq!(
            fixture
                .store
                .documents()
                .snapshot(fixture.document)
                .unwrap()
                .indent_options
                .unwrap()
                .tab_size,
            MODEL_DISPLAY_SIZE
        );
    }
}

#[test]
fn 실제_completion_provider는_색_견본을_표시하고_후보_교체와_닫힘에서_캐시를_회수한다() {
    use taide_lsp::native::protocol::lsp_types::{CompletionItem, CompletionItemKind};
    use taide_native_editor::completion::{Candidate, Candidates};

    let mut fixture = Fixture::new("con", 3, Arc::from([]));
    let identity = super::ProviderIdentity {
        owner: crate::diagnostics::Owner::new(),
        generation: 1,
        capability_revision: 0,
    };
    let providers = std::collections::HashSet::from([identity]);
    let request = fixture
        .state
        .begin(
            &fixture.store,
            super::Context {
                project: fixture.project.clone(),
                source: fixture.view,
                owner: fixture.owner,
                word: 0..3,
                viewport: egui::ViewportId::ROOT,
                automatic: false,
                trigger: None,
            },
            providers.clone(),
        )
        .unwrap();
    let reply = |color: &str| {
        let item = CompletionItem {
            label: "contrast".into(),
            detail: Some(color.into()),
            kind: Some(CompletionItemKind::COLOR),
            ..Default::default()
        };
        super::Response {
            groups: vec![super::Group {
                provider: identity,
                ordinal: 0,
                candidates: Candidates {
                    items: vec![
                        Candidate::new(&request.snapshot, request.position, request.word, item)
                            .unwrap(),
                    ],
                    is_incomplete: false,
                },
            }],
        }
    };
    fixture
        .state
        .accept(
            &fixture.store,
            &request,
            providers.clone(),
            Ok(reply("rgba(51,102,153,.5)")),
        )
        .unwrap();
    for _ in 0..POPUP_READY_FRAMES {
        fixture.frame(Vec::new(), &[]);
    }
    let first = Color32::from_rgba_unmultiplied(0x33, 0x66, 0x99, 128);
    assert!(fixture.rectangles.iter().any(|shape| shape.fill == first));
    assert_eq!(
        fixture.state.entries[&fixture.view]
            .colors
            .values()
            .filter(|color| **color == Some(first))
            .count(),
        1
    );
    fixture
        .state
        .accept(&fixture.store, &request, providers, Ok(reply("#ff0000")))
        .unwrap();
    assert!(fixture.state.entries[&fixture.view].colors.is_empty());
    fixture.frame(Vec::new(), &[]);
    assert!(
        fixture
            .rectangles
            .iter()
            .any(|shape| shape.fill == Color32::RED)
    );
    assert!(!fixture.rectangles.iter().any(|shape| shape.fill == first));
    assert_eq!(fixture.text(fixture.document), "con");
    fixture.frame(Vec::new(), &[Command::Hide]);
    assert!(!fixture.state.entries.contains_key(&fixture.view));
}

#[test]
fn native_completion_clipboard는_값이_준비되기_전_수락가능한_목록을_노출하지_않는다() {
    let mut files = snippets().to_vec();
    files[0].snippets.get_mut("Mirrored").unwrap().body =
        SnippetStringOrList::Single("${CLIPBOARD:empty}$0".into());
    let mut fixture = Fixture::new("con\ncon", 7, Arc::from(files));
    fixture
        .store
        .set_view_state(
            fixture.view,
            SelectionSet {
                primary: 1,
                selections: vec![
                    Selection { anchor: 3, head: 3 },
                    Selection { anchor: 7, head: 7 },
                ],
            },
            ScrollPosition::default(),
            Vec::new(),
        )
        .unwrap();
    fixture.frame(Vec::new(), &[Command::Trigger]);
    assert!(fixture.state.pending(&fixture.store, fixture.view));
    assert!(
        fixture
            .state
            .model(&fixture.store, fixture.view)
            .unwrap()
            .is_none()
    );
    assert_eq!(fixture.text(fixture.document), "con\ncon");
    let requests = fixture.state.take_clipboard_requests(&fixture.store);
    assert_eq!(requests.len(), 1);
    assert!(
        fixture
            .state
            .take_clipboard_requests(&fixture.store)
            .is_empty()
    );
    let reads = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let captured = reads.clone();
    let mut bridge = crate::host::HostBridge::connect_with_clipboard_ports(
        fixture.services.clone(),
        Arc::new(|| {}),
        Arc::new(|_| panic!("unexpected clipboard write")),
        Arc::new(move || {
            captured.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Ok("first\r\n \r\nsecond".into())
        }),
        None,
    )
    .unwrap();
    bridge
        .submit(crate::host::HostCommand::Editor(
            crate::domains::editor::Command::ReadCompletionClipboard(Box::new(requests[0].clone())),
        ))
        .unwrap();
    let crate::host::HostReply::Editor(crate::domains::editor::Reply::CompletionClipboard {
        request,
        result,
    }) = fixture.receive(&mut bridge)
    else {
        panic!("expected completion clipboard reply");
    };
    assert!(
        fixture
            .state
            .accept_clipboard(&fixture.store, &request, result.unwrap())
    );
    fixture.frame(Vec::new(), &[]);
    assert!(!fixture.state.pending(&fixture.store, fixture.view));
    assert!(fixture.frame(vec![key(Key::Enter, Modifiers::NONE)], &[]));
    assert_eq!(fixture.text(fixture.document), "first\nsecond");
    assert_eq!(
        fixture
            .store
            .views()
            .get(fixture.view)
            .unwrap()
            .selection
            .primary,
        1
    );
    assert_eq!(reads.load(std::sync::atomic::Ordering::SeqCst), 1);
    fixture.finish_bridge(bridge);
}

#[test]
fn native_completion_clipboard는_재입력의_늦은응답과_닫힌요청을_폐기하고_빈값을_해결한다() {
    let mut files = snippets().to_vec();
    files[0].snippets.get_mut("Mirrored").unwrap().prefix =
        SnippetStringOrList::Single("console".into());
    files[0].snippets.get_mut("Mirrored").unwrap().body =
        SnippetStringOrList::Single("${CLIPBOARD:empty}$0".into());
    let mut fixture = Fixture::new("con", 3, Arc::from(files));
    fixture.frame(Vec::new(), &[Command::Trigger]);
    let old = fixture
        .state
        .take_clipboard_requests(&fixture.store)
        .pop()
        .unwrap();
    fixture.frame(vec![Event::Text("s".into())], &[]);
    assert!(old.is_cancelled());
    assert!(
        !fixture
            .state
            .accept_clipboard(&fixture.store, &old, "late".into())
    );
    let current = fixture
        .state
        .take_clipboard_requests(&fixture.store)
        .pop()
        .unwrap();
    assert!(
        fixture
            .state
            .accept_clipboard(&fixture.store, &current, String::new())
    );
    fixture.frame(Vec::new(), &[]);
    assert!(fixture.frame(vec![key(Key::Enter, Modifiers::NONE)], &[]));
    assert_eq!(fixture.text(fixture.document), "empty");
    fixture.frame(Vec::new(), &[Command::Trigger]);
    fixture.state.close(fixture.view);
    assert!(
        !fixture
            .state
            .accept_clipboard(&fixture.store, &current, "late".into())
    );
    assert_eq!(fixture.text(fixture.document), "empty");
}

#[test]
fn native_completion_clipboard_host는_읽는중_취소와_이미취소한_요청을_실제포트에서_차단한다() {
    let mut files = snippets().to_vec();
    files[0].snippets.get_mut("Mirrored").unwrap().body =
        SnippetStringOrList::Single("$CLIPBOARD".into());
    let mut fixture = Fixture::new("con", 3, Arc::from(files));
    fixture.frame(Vec::new(), &[Command::Trigger]);
    let request = fixture
        .state
        .take_clipboard_requests(&fixture.store)
        .pop()
        .unwrap();
    let (started, ready) = std::sync::mpsc::channel();
    let (release, gate) = std::sync::mpsc::channel();
    let gate = std::sync::Mutex::new(gate);
    let reads = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let captured = reads.clone();
    let mut bridge = crate::host::HostBridge::connect_with_clipboard_ports(
        fixture.services.clone(),
        Arc::new(|| {}),
        Arc::new(|_| panic!("unexpected clipboard write")),
        Arc::new(move || {
            captured.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            started.send(()).unwrap();
            gate.lock()
                .unwrap()
                .recv_timeout(CLIPBOARD_DEADLINE)
                .unwrap();
            Ok("late".into())
        }),
        None,
    )
    .unwrap();
    bridge
        .submit(crate::host::HostCommand::Editor(
            crate::domains::editor::Command::ReadCompletionClipboard(Box::new(request.clone())),
        ))
        .unwrap();
    ready.recv_timeout(CLIPBOARD_DEADLINE).unwrap();
    fixture.state.close(fixture.view);
    release.send(()).unwrap();
    let crate::host::HostReply::Editor(crate::domains::editor::Reply::CompletionClipboard {
        result,
        ..
    }) = fixture.receive(&mut bridge)
    else {
        panic!("expected completion clipboard cancellation");
    };
    assert!(result.is_err());
    bridge
        .submit(crate::host::HostCommand::Editor(
            crate::domains::editor::Command::ReadCompletionClipboard(Box::new(request)),
        ))
        .unwrap();
    let crate::host::HostReply::Editor(crate::domains::editor::Reply::CompletionClipboard {
        result,
        ..
    }) = fixture.receive(&mut bridge)
    else {
        panic!("expected cancelled completion clipboard reply");
    };
    assert!(result.is_err());
    assert_eq!(reads.load(std::sync::atomic::Ordering::SeqCst), 1);
    assert_eq!(fixture.text(fixture.document), "con");
    fixture.finish_bridge(bridge);
}

struct Events;
impl EventSink for Events {
    fn publish(&self, _: AppEvent) {}
}

struct Syntax(TokenKind);
impl LineSyntax for Syntax {
    fn tokens(&self, _document: &DocumentSnapshot, _line: usize) -> Option<Vec<Token>> {
        Some(vec![Token {
            start_byte: 0,
            kind: self.0,
        }])
    }
    fn kind_if_inserting(
        &self,
        _document: &DocumentSnapshot,
        _line: usize,
        _byte: usize,
        _character: char,
    ) -> TokenKind {
        self.0
    }
}

struct Fixture {
    directory: PathBuf,
    _runtime: tokio::runtime::Runtime,
    services: Arc<AppServices>,
    context: egui::Context,
    store: EditorStore,
    document: DocumentId,
    view: ViewId,
    owner: ViewId,
    project: ProjectId,
    state: State,
    editor: NativeEditor,
    presentation: EditorPresentation,
    files: Arc<[SnippetFile]>,
    syntax: Syntax,
    time: f64,
    focus: bool,
    keymaps: crate::terminal_surface::Views,
    overrides: Option<String>,
    actions: Vec<String>,
    painted: Vec<String>,
    rectangles: Vec<egui::epaint::RectShape>,
    geometry: taide_native_ui::editor_completion::Geometry,
}

fn key(key: Key, modifiers: Modifiers) -> Event {
    Event::Key {
        key,
        physical_key: Some(key),
        pressed: true,
        repeat: false,
        modifiers,
    }
}

fn snippets() -> Arc<[SnippetFile]> {
    Arc::from([SnippetFile {
        file_name: "rust.json".into(),
        snippets: BTreeMap::from([(
            "Mirrored".into(),
            SnippetEntry {
                prefix: SnippetStringOrList::Single("con".into()),
                body: SnippetStringOrList::Single("${1:한}$1 ${2:next}$0".into()),
                description: Some(SnippetStringOrList::Single("**실제 후보 문서**".into())),
                scope: None,
            },
        )]),
    }])
}

impl Fixture {
    fn receive(&self, bridge: &mut crate::host::HostBridge) -> crate::host::HostReply {
        self._runtime.block_on(async {
            tokio::time::timeout(CLIPBOARD_DEADLINE, async {
                loop {
                    if let Some(reply) = bridge.poll() {
                        return reply;
                    }
                    crate::idle_step::idle_async(None).await;
                }
            })
            .await
            .unwrap()
        })
    }

    fn finish_bridge(&self, bridge: crate::host::HostBridge) {
        self._runtime.block_on(async {
            tokio::time::timeout(CLIPBOARD_DEADLINE, bridge.disconnect())
                .await
                .unwrap()
                .unwrap();
            tokio::time::timeout(CLIPBOARD_DEADLINE, self.services.tasks.shutdown())
                .await
                .unwrap();
        });
        assert_eq!(self.services.tasks.tracked_count(), 0);
    }

    fn new(text: &str, byte: usize, files: Arc<[SnippetFile]>) -> Self {
        Self::with_language(text, byte, files, "rust")
    }

    fn with_language(text: &str, byte: usize, files: Arc<[SnippetFile]>, language: &str) -> Self {
        let project = ProjectId::new();
        let directory =
            std::env::temp_dir().join(format!("taide-batch22-completion-consumer-{project}"));
        std::fs::create_dir_all(&directory).unwrap();
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .unwrap();
        let app = AppState::new(AppPaths::new(directory.join("data")));
        let theme = theme_actions::theme_get(&app, "taide-dark".into()).unwrap();
        let services = crate::bootstrap::services(
            app,
            TaskSupervisor::new(runtime.handle().clone()),
            Arc::new(Events),
        );
        let context = egui::Context::default();
        context.set_os(egui::os::OperatingSystem::Mac);
        let mut fonts = egui::FontDefinitions::default();
        fonts.families.insert(
            egui::FontFamily::Name(taide_native_ui::font_families::EDITOR_BOLD_FAMILY.into()),
            fonts.families[&egui::FontFamily::Monospace].clone(),
        );
        context.set_fonts(fonts);
        let mut store = EditorStore::new(EditorLimits {
            max_documents: OWNER_LIMIT,
            max_views: OWNER_LIMIT,
            max_undo_groups: UNDO_LIMIT,
            max_document_bytes: BYTE_LIMIT,
        })
        .unwrap();
        let tab = TabId::new();
        let document = store
            .open_untitled(tab.clone(), text, language.into())
            .unwrap();
        let view = store
            .attach_view(
                ViewKey {
                    window: "synthetic".into(),
                    pane: PaneId::new(),
                    tab,
                },
                document,
            )
            .unwrap();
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
                ScrollPosition::default(),
                Vec::new(),
            )
            .unwrap();
        let mut presentation = EditorPresentation::default();
        presentation.options.completion_colors =
            Some(taide_native_ui::presentation::editor_completion_colors(&theme).unwrap());
        Self {
            directory,
            _runtime: runtime,
            services,
            context,
            store,
            document,
            view,
            owner: view,
            project,
            state: State::default(),
            editor: NativeEditor {
                appearance: EditorAppearance {
                    font: FontId::monospace(FONT_SIZE),
                    line_height: LINE_HEIGHT,
                    horizontal_padding: 0.0,
                    background: Color32::BLACK,
                    foreground: Color32::WHITE,
                    muted: Color32::GRAY,
                    selection: Color32::BLUE,
                    cursor: Color32::WHITE,
                    current_line: Color32::TRANSPARENT,
                    line_numbers: false,
                    indent: "    ".into(),
                },
            },
            presentation,
            files,
            syntax: Syntax(TokenKind::Other),
            time: 0.0,
            focus: true,
            keymaps: crate::terminal_surface::Views::default(),
            overrides: None,
            actions: Vec::new(),
            painted: Vec::new(),
            rectangles: Vec::new(),
            geometry: Default::default(),
        }
    }

    fn frame(&mut self, events: Vec<Event>, commands: &[Command]) -> bool {
        let language_id = self
            .store
            .documents()
            .snapshot(self.document)
            .unwrap()
            .metadata
            .language_id;
        self.time += FRAME_STEP;
        self.state.poll_supply(&self.store);
        self.keymaps
            .set_command_context(crate::command_registry::CommandContext {
                active_project: Some(self.project.clone()),
                active_editor_actions: crate::command_dispatch::active_editor_actions(
                    &self.store,
                    Some(&self.store.views().get(self.view).unwrap().key),
                ),
                ..Default::default()
            });
        let mut changed = false;
        let mut drawing = self.context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
                time: Some(self.time),
                events,
                ..Default::default()
            },
            |ui| {
                let mut host = Vec::new();
                let consumer = Consumer {
                    state: std::rc::Rc::new(std::cell::RefCell::new(&mut self.state)),
                    services: &self.services,
                    files: self.files.clone(),
                    context: self.context.clone(),
                    locale: None,
                    edit_colors: None,
                };
                let mut provider = Provider {
                    consumer: consumer.clone(),
                    project: Some(self.project.clone()),
                    owner: self.owner,
                    owner_key: self.store.views().get(self.owner).unwrap().key.clone(),
                    lsp: None,
                    viewport: self.context.viewport_id(),
                    commands: &mut host,
                    editor: &self.editor,
                    syntax: &self.syntax,
                    model_path: "/synthetic/main.rs".into(),
                    language: language_id.clone(),
                };
                assert_eq!(provider.is_embedded(self.view), self.view != self.owner);
                let language =
                    crate::editor_syntax::language_rules(&language_id).map(|rules| Language {
                        rules,
                        syntax: &self.syntax,
                    });
                let mut next = 0;
                let output = self
                    .editor
                    .show_request(
                        ui,
                        &mut self.store,
                        self.view,
                        EditorRequest {
                            request_focus: self.focus,
                            keymap: |ui: &egui::Ui, event: &Event, composing: bool| {
                                let index = crate::keymap::event_index(ui.ctx(), event, &mut next);
                                self.keymaps
                                    .route_editor_keymap(
                                        crate::keymap::Route {
                                            context: ui.ctx(),
                                            event,
                                            index,
                                            scope: crate::keymap::Context {
                                                terminal: false,
                                                editor: true,
                                            },
                                            composing,
                                            overrides: self.overrides.as_deref(),
                                        },
                                        &mut self.actions,
                                        true,
                                        &consumer,
                                        self.view,
                                    )
                                    .unwrap()
                            },
                            route: |response: &egui::Response| {
                                response.ctx.keyboard_input_route(response.id)
                            },
                            presentation: &self.presentation,
                            tokens: |_: &EditorStore| None,
                            language,
                            decorations: &[],
                            fold_commands: &[],
                            fold_controls: None,
                            problems: None,
                            locations: None,
                            syntax_folds: None,
                            documentation: None,
                            documentation_commands: &[],
                            completion: Some(&mut provider),
                            completion_commands: commands,
                        },
                    )
                    .unwrap();
                assert!(output.errors.is_empty(), "{:?}", output.errors);
                changed = output.changed;
                self.geometry = output.completion_geometry;
                self.focus = false;
            },
        );
        self.rectangles = drawing
            .shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                egui::Shape::Rect(rectangle) => Some(rectangle.clone()),
                _ => None,
            })
            .collect();
        self.painted = drawing
            .shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                egui::Shape::Text(text) => Some(text.galley.job.text.clone()),
                _ => None,
            })
            .collect();
        drawing.textures_delta.clear();
        changed
    }

    fn text(&self, document: DocumentId) -> String {
        self.store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        self.state.clear();
        std::fs::remove_dir_all(&self.directory).unwrap();
    }
}

#[test]
fn native_completion_consumer의_마우스_상세버튼은_실제문서만_열고_스니펫을_수락하지_않는다() {
    let mut fixture = Fixture::new("con", 3, snippets());
    assert!(!fixture.frame(Vec::new(), &[Command::Trigger]));
    let row = fixture.geometry.rows[0].1.center();
    assert!(!fixture.frame(vec![Event::PointerMoved(row)], &[]));
    let button = fixture.geometry.details_toggle.expect("Read More button");
    assert!(!fixture.frame(
        vec![
            Event::PointerMoved(button.center()),
            Event::PointerButton {
                pos: button.center(),
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            }
        ],
        &[]
    ));
    assert!(!fixture.frame(
        vec![Event::PointerButton {
            pos: button.center(),
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }],
        &[]
    ));
    assert!(!fixture.frame(Vec::new(), &[]));
    assert!(fixture.geometry.details.is_some());
    assert!(fixture.geometry.details_toggle.is_none());
    assert!(fixture.geometry.list.is_some());
    assert!(
        fixture
            .painted
            .iter()
            .any(|text| text.contains("실제 후보 문서"))
    );
    assert!(
        fixture
            .state
            .model(&fixture.store, fixture.view)
            .unwrap()
            .is_some()
    );
    assert!(fixture.state.snippet_sessions.is_empty());
    assert_eq!(fixture.text(fixture.document), "con");
    assert!(fixture.context.memory(|memory| memory.focused()).is_some());
}

#[test]
fn native_completion_consumer는_파일tier에_따라_실제목록과_삽입을_제어하고_readonly를_보존한다() {
    for tier in [
        FileSizeTier::Normal,
        FileSizeTier::Large,
        FileSizeTier::ReadOnly,
    ] {
        let mut fixture = Fixture::new("con", 3, snippets());
        let path = PathBuf::from("/synthetic/completion-tier.rs");
        let read_only = tier == FileSizeTier::ReadOnly;
        let document = fixture
            .store
            .open_file(
                path.clone(),
                OpenedFile {
                    path: path.to_string_lossy().into_owned(),
                    content: "con".into(),
                    encoding_lossy: false,
                    language_id: "rust".into(),
                    tier,
                    byte_size: 3,
                    line_count: 1,
                    modified_ms: 0.0,
                    read_only,
                    editor_config: EditorConfigOptions::default(),
                },
            )
            .unwrap();
        let view = fixture
            .store
            .attach_view(
                ViewKey {
                    window: "synthetic".into(),
                    pane: PaneId::new(),
                    tab: TabId::new(),
                },
                document,
            )
            .unwrap();
        fixture
            .store
            .set_view_state(
                view,
                SelectionSet {
                    primary: 0,
                    selections: vec![Selection { anchor: 3, head: 3 }],
                },
                ScrollPosition::default(),
                Vec::new(),
            )
            .unwrap();
        fixture.document = document;
        fixture.view = view;
        fixture.owner = view;
        assert!(!fixture.frame(Vec::new(), &[Command::Trigger]));
        assert_eq!(fixture.geometry.list.is_none(), read_only);
        assert_eq!(
            fixture.state.model(&fixture.store, view).unwrap().is_none(),
            read_only
        );
        let changed = fixture.frame(Vec::new(), &[Command::Accept { alternate: false }]);
        assert_eq!(changed, !read_only);
        assert_eq!(fixture.text(document) == "con", read_only);
        assert_eq!(
            fixture.state.snippet_sessions.contains_key(&view),
            !read_only
        );
    }
}

#[test]
fn native_completion_consumer는_실제snippet공급과_같은프레임_수락_기본입력_tabstop을_보존한다() {
    let mut fixture = Fixture::new("con", 3, snippets());
    assert!(!fixture.frame(Vec::new(), &[Command::Trigger]));
    assert_eq!(
        fixture
            .state
            .model(&fixture.store, fixture.view)
            .unwrap()
            .unwrap()
            .borrow()
            .len(),
        1
    );
    let changed = fixture.frame(
        vec![
            key(Key::Enter, Modifiers::NONE),
            Event::Text("\u{1f600}ab".into()),
            key(Key::Tab, Modifiers::NONE),
        ],
        &[],
    );
    assert!(
        changed,
        "text {:?}, focus {:?}, entries {}, sessions {}",
        fixture.text(fixture.document),
        fixture.context.memory(|memory| memory.focused()),
        fixture.state.entries.len(),
        fixture.state.snippet_sessions.len()
    );
    assert_eq!(
        fixture.text(fixture.document),
        "\u{1f600}ab\u{1f600}ab next"
    );
    assert_eq!(
        fixture
            .store
            .views()
            .get(fixture.view)
            .unwrap()
            .selection
            .selections,
        [Selection {
            anchor: 13,
            head: 17
        }]
    );
    assert!(fixture.state.snippet_sessions.contains_key(&fixture.view));
    assert!(fixture.frame(
        vec![Event::Text("done".into()), key(Key::Tab, Modifiers::SHIFT)],
        &[]
    ));
    assert_eq!(
        fixture.text(fixture.document),
        "\u{1f600}ab\u{1f600}ab done"
    );
    assert_eq!(
        fixture
            .store
            .views()
            .get(fixture.view)
            .unwrap()
            .selection
            .selections,
        [
            Selection { anchor: 0, head: 6 },
            Selection {
                anchor: 6,
                head: 12
            }
        ]
    );
    fixture.frame(vec![key(Key::Escape, Modifiers::NONE)], &[]);
    assert!(!fixture.state.snippet_sessions.contains_key(&fixture.view));
}

#[test]
fn native_completion_preview는_실제snippet과_다중커서에서_표시_취소_수락을_원문_변경_없이_소비한다()
{
    let mut files = snippets().to_vec();
    files[0].snippets.get_mut("Mirrored").unwrap().body =
        SnippetStringOrList::Single("console(${1:value})$0".into());
    let mut fixture = Fixture::new("con\ncon", 7, Arc::from(files));
    fixture
        .store
        .set_view_state(
            fixture.view,
            SelectionSet {
                primary: 1,
                selections: vec![
                    Selection { anchor: 3, head: 3 },
                    Selection { anchor: 7, head: 7 },
                ],
            },
            ScrollPosition::default(),
            Vec::new(),
        )
        .unwrap();
    fixture.presentation.options.suggest_preview = true;
    assert!(!fixture.frame(Vec::new(), &[Command::Trigger]));
    assert_eq!(fixture.text(fixture.document), "con\ncon");
    assert_eq!(
        fixture
            .painted
            .iter()
            .filter(|text| *text == "console(value)")
            .count(),
        2
    );
    assert!(
        fixture
            .state
            .entries
            .get(&fixture.view)
            .unwrap()
            .preview
            .is_some()
    );
    fixture.frame(vec![key(Key::Escape, Modifiers::NONE)], &[]);
    assert_eq!(fixture.text(fixture.document), "con\ncon");
    assert!(!fixture.painted.iter().any(|text| text == "console(value)"));
    assert!(fixture.state.entries.is_empty());
    fixture.frame(Vec::new(), &[Command::Trigger]);
    assert!(fixture.frame(vec![key(Key::Enter, Modifiers::NONE)], &[]));
    assert_eq!(
        fixture.text(fixture.document),
        "console(value)\nconsole(value)"
    );
    assert!(fixture.state.snippet_sessions.contains_key(&fixture.view));
    assert!(fixture.state.entries.is_empty());
    assert_eq!(
        fixture
            .store
            .views()
            .get(fixture.view)
            .unwrap()
            .selection
            .primary,
        1
    );
}

#[test]
fn native_completion_consumer의_peek는_실제소스만_편집하고_owner회수에서_세션을_닫는다() {
    let mut fixture = Fixture::new("con", 3, snippets());
    let owner_document = fixture
        .store
        .open_untitled(TabId::new(), "owner", "rust".into())
        .unwrap();
    fixture.owner = fixture
        .store
        .attach_view(
            ViewKey {
                window: "synthetic".into(),
                pane: PaneId::new(),
                tab: TabId::new(),
            },
            owner_document,
        )
        .unwrap();
    fixture.frame(Vec::new(), &[Command::Trigger]);
    fixture.frame(vec![key(Key::Enter, Modifiers::NONE)], &[]);
    assert_eq!(fixture.text(fixture.document), "한한 next");
    assert_eq!(fixture.text(owner_document), "owner");
    assert!(fixture.state.snippet_sessions.contains_key(&fixture.view));
    fixture.store.detach_view(fixture.owner).unwrap();
    fixture.state.reconcile(
        &fixture.store,
        &std::collections::HashSet::from([fixture.project.clone()]),
        |_| true,
        |_, _| std::collections::HashSet::new(),
    );
    assert!(fixture.state.snippet_sessions.is_empty());
    assert_eq!(fixture.text(fixture.document), "한한 next");
}

#[test]
fn native_completion_consumer의_자동요청은_실제단어_숫자_토큰_커서조건을_따른다() {
    for (text, byte, kind, expected) in [
        ("console", 7, TokenKind::Other, true),
        ("conTail", 1, TokenKind::Other, true),
        ("conTail", 3, TokenKind::Other, false),
        ("한Tail", 3, TokenKind::Other, true),
        ("\u{1f600}Tail", 4, TokenKind::Other, false),
        ("1e3", 3, TokenKind::Other, false),
        ("\"con\"", 4, TokenKind::String, false),
        ("//con", 5, TokenKind::Comment, false),
    ] {
        let mut fixture = Fixture::new(text, byte, Arc::from([]));
        fixture.syntax = Syntax(kind);
        let mut host = Vec::new();
        let provider = Provider {
            consumer: Consumer {
                state: std::rc::Rc::new(std::cell::RefCell::new(&mut fixture.state)),
                services: &fixture.services,
                files: fixture.files.clone(),
                context: fixture.context.clone(),
                locale: None,
                edit_colors: None,
            },
            project: Some(fixture.project.clone()),
            owner: fixture.owner,
            owner_key: fixture
                .store
                .views()
                .get(fixture.owner)
                .unwrap()
                .key
                .clone(),
            lsp: None,
            viewport: fixture.context.viewport_id(),
            commands: &mut host,
            editor: &fixture.editor,
            syntax: &fixture.syntax,
            model_path: "/synthetic/main.rs".into(),
            language: "rust".into(),
        };
        assert_eq!(
            provider.should_auto_trigger(&fixture.store, fixture.view),
            expected,
            "{text:?} at {byte}"
        );
    }
}

#[test]
fn native_completion_consumer의_실제키맵은_재정의_우선순위와_같은프레임_수락을_보존한다() {
    let mut fixture = Fixture::new("c", 1, snippets());
    fixture.overrides = Some(r#"[{"actionId":"monaco.acceptSelectedSuggestion","key":"r","mods":["mod"]},{"actionId":"monaco.editor.action.triggerSuggest","key":"q","mods":["mod"]}]"#.into());
    let command = Modifiers::MAC_CMD | Modifiers::COMMAND;
    fixture.frame(Vec::new(), &[]);
    fixture.frame(vec![key(Key::Q, command)], &[]);
    assert!(fixture.state.entries.contains_key(&fixture.view));
    assert!(fixture.frame(
        vec![
            Event::Text("o".into()),
            key(Key::R, command),
            Event::Text("\u{1f600}".into()),
            key(Key::Tab, Modifiers::NONE)
        ],
        &[]
    ));
    assert_eq!(fixture.text(fixture.document), "\u{1f600}\u{1f600} next");
    assert_eq!(
        fixture
            .store
            .views()
            .get(fixture.view)
            .unwrap()
            .selection
            .selections,
        [Selection {
            anchor: 9,
            head: 13
        }]
    );
    assert!(fixture.actions.is_empty());

    let mut fixture = Fixture::new("con", 3, snippets());
    fixture.overrides = Some(
        r#"[{"actionId":"monaco.editor.action.copyLinesDownAction","key":"Tab","mods":[]}]"#.into(),
    );
    fixture.frame(Vec::new(), &[Command::Trigger]);
    assert!(!fixture.frame(vec![key(Key::Tab, Modifiers::NONE)], &[]));
    assert_eq!(fixture.text(fixture.document), "con");
    assert_eq!(
        fixture.actions,
        ["monaco.editor.action.copyLinesDownAction"]
    );
    assert!(fixture.state.entries.contains_key(&fixture.view));
}

#[test]
fn native_completion_consumer는_문서없는_스니펫의_상세와_실제_크기초기화_명령을_소비한다() {
    const RESIZE_DISTANCE: f32 = 100.0;
    let mut files = snippets().to_vec();
    for file in &mut files {
        for snippet in file.snippets.values_mut() {
            snippet.description = None;
        }
    }
    let mut fixture = Fixture::new("con", 3, Arc::from(files));
    fixture.overrides = Some(
        r#"[{"actionId":"monaco.editor.action.resetSuggestSize","key":"r","mods":["mod"]}]"#.into(),
    );
    fixture.frame(Vec::new(), &[Command::Trigger]);
    fixture.frame(Vec::new(), &[]);
    let original = fixture.geometry.list.unwrap();
    fixture.frame(Vec::new(), &[Command::ToggleDetails]);
    fixture.frame(Vec::new(), &[]);
    assert!(fixture.geometry.details.is_some());
    assert!(fixture.painted.iter().any(|text| text == "Mirrored"));
    let start = original.right_center();
    let end = start + egui::vec2(RESIZE_DISTANCE, 0.0);
    fixture.frame(
        vec![
            Event::PointerMoved(start),
            Event::PointerButton {
                pos: start,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ],
        &[],
    );
    fixture.frame(vec![Event::PointerMoved(end)], &[]);
    fixture.frame(
        vec![Event::PointerButton {
            pos: end,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
        &[],
    );
    fixture.frame(Vec::new(), &[]);
    assert!(
        (fixture.geometry.list.unwrap().width() - original.width() - RESIZE_DISTANCE).abs() < 1.0
    );
    assert!(!fixture.frame(
        vec![key(Key::R, Modifiers::MAC_CMD | Modifiers::COMMAND)],
        &[]
    ));
    fixture.frame(Vec::new(), &[]);
    assert!((fixture.geometry.list.unwrap().width() - original.width()).abs() < 1.0);
    assert!(fixture.actions.is_empty());
    assert_eq!(fixture.text(fixture.document), "con");
    fixture.frame(Vec::new(), &[Command::Hide]);
    fixture.frame(
        vec![key(Key::R, Modifiers::MAC_CMD | Modifiers::COMMAND)],
        &[],
    );
    assert!(fixture.state.commands.is_empty());
    assert_eq!(fixture.text(fixture.document), "con");
}

#[test]
fn native_completion_consumer의_choice는_원본순서_목록과_mirror_수락_다음tabstop을_소비한다() {
    let files = Arc::from([SnippetFile {
        file_name: "rust.json".into(),
        snippets: BTreeMap::from([(
            "Choice".into(),
            SnippetEntry {
                prefix: SnippetStringOrList::Single("con".into()),
                body: SnippetStringOrList::Single("${1|red,green,blue|} $1 ${2:next}$0".into()),
                description: None,
                scope: None,
            },
        )]),
    }]);
    let mut fixture = Fixture::new("con", 3, files);
    fixture.frame(Vec::new(), &[Command::Trigger]);
    assert!(fixture.frame(vec![key(Key::Enter, Modifiers::NONE)], &[]));
    assert_eq!(fixture.text(fixture.document), "red red next");
    let model = fixture
        .state
        .model(&fixture.store, fixture.view)
        .unwrap()
        .expect("choice popup");
    assert_eq!(model.borrow().len(), 3);
    assert!(fixture.frame(
        vec![
            key(Key::ArrowDown, Modifiers::NONE),
            key(Key::Enter, Modifiers::NONE)
        ],
        &[]
    ));
    assert_eq!(fixture.text(fixture.document), "green green next");
    assert_eq!(
        fixture
            .store
            .views()
            .get(fixture.view)
            .unwrap()
            .selection
            .selections,
        [Selection {
            anchor: 12,
            head: 16
        }]
    );
    fixture.frame(vec![key(Key::Tab, Modifiers::SHIFT)], &[]);
    assert_eq!(
        fixture
            .state
            .model(&fixture.store, fixture.view)
            .unwrap()
            .unwrap()
            .borrow()
            .len(),
        3
    );
    fixture.frame(Vec::new(), &[Command::Last]);
    assert!(fixture.frame(vec![key(Key::Enter, Modifiers::NONE)], &[]));
    assert_eq!(fixture.text(fixture.document), "blue blue next");
    assert_eq!(
        fixture
            .store
            .views()
            .get(fixture.view)
            .unwrap()
            .selection
            .selections,
        [Selection {
            anchor: 10,
            head: 14
        }]
    );
    fixture.frame(vec![key(Key::Escape, Modifiers::NONE)], &[]);
    assert!(fixture.state.snippet_sessions.is_empty());
}

#[test]
fn native_completion_consumer의_choice는_다중커서의_primary와_입력후_범위대체를_보존한다() {
    let files = Arc::from([SnippetFile {
        file_name: "rust.json".into(),
        snippets: BTreeMap::from([(
            "Choice".into(),
            SnippetEntry {
                prefix: SnippetStringOrList::Single("con".into()),
                body: SnippetStringOrList::Single("${1|red,green,blue|} $1 ${2:next}$0".into()),
                description: None,
                scope: None,
            },
        )]),
    }]);
    let mut fixture = Fixture::new("con\ncon", 7, files);
    fixture
        .store
        .set_view_state(
            fixture.view,
            SelectionSet {
                primary: 1,
                selections: vec![
                    Selection { anchor: 3, head: 3 },
                    Selection { anchor: 7, head: 7 },
                ],
            },
            ScrollPosition::default(),
            Vec::new(),
        )
        .unwrap();
    fixture.frame(Vec::new(), &[Command::Trigger]);
    fixture.frame(vec![key(Key::Enter, Modifiers::NONE)], &[]);
    assert_eq!(
        fixture
            .state
            .model(&fixture.store, fixture.view)
            .unwrap()
            .unwrap()
            .borrow()
            .len(),
        3
    );
    assert!(fixture.frame(
        vec![Event::Text("g".into()), key(Key::Enter, Modifiers::NONE)],
        &[]
    ));
    assert_eq!(
        fixture.text(fixture.document),
        "green green next\ngreen green next"
    );
    let selection = &fixture.store.views().get(fixture.view).unwrap().selection;
    assert_eq!(selection.primary, 1);
    assert_eq!(
        selection.selections,
        [
            Selection {
                anchor: 12,
                head: 16
            },
            Selection {
                anchor: 29,
                head: 33
            }
        ]
    );
}

#[test]
fn native_completion_consumer의_choice_용량거절은_문서와_부분입력_선택을_보존한다() {
    let large = "x".repeat(BYTE_LIMIT + 1);
    let files = Arc::from([SnippetFile {
        file_name: "rust.json".into(),
        snippets: BTreeMap::from([(
            "Choice".into(),
            SnippetEntry {
                prefix: SnippetStringOrList::Single("con".into()),
                body: SnippetStringOrList::Single(format!("${{1|a,{large}|}} $1 $0")),
                description: None,
                scope: None,
            },
        )]),
    }]);
    let mut fixture = Fixture::new("con", 3, files);
    fixture.frame(Vec::new(), &[Command::Trigger]);
    fixture.frame(vec![key(Key::Enter, Modifiers::NONE)], &[]);
    fixture.frame(vec![Event::Text("a".into())], &[]);
    let before = fixture
        .store
        .documents()
        .snapshot(fixture.document)
        .unwrap();
    let selection = fixture
        .store
        .views()
        .get(fixture.view)
        .unwrap()
        .selection
        .clone();
    let token = fixture
        .state
        .display(&fixture.store, fixture.view)
        .unwrap()
        .0
        .to_string();
    let mut host = Vec::new();
    let mut provider = Provider {
        consumer: Consumer {
            state: std::rc::Rc::new(std::cell::RefCell::new(&mut fixture.state)),
            services: &fixture.services,
            files: fixture.files.clone(),
            context: fixture.context.clone(),
            locale: None,
            edit_colors: None,
        },
        project: Some(fixture.project.clone()),
        owner: fixture.owner,
        owner_key: fixture
            .store
            .views()
            .get(fixture.owner)
            .unwrap()
            .key
            .clone(),
        lsp: None,
        viewport: fixture.context.viewport_id(),
        commands: &mut host,
        editor: &fixture.editor,
        syntax: &fixture.syntax,
        model_path: "/synthetic/main.rs".into(),
        language: "rust".into(),
    };
    assert!(matches!(
        provider.accept(&mut fixture.store, fixture.view, &token, 1, false),
        Err(taide_native_editor::document::EditorError::Capacity)
    ));
    drop(provider);
    let after = fixture
        .store
        .documents()
        .snapshot(fixture.document)
        .unwrap();
    assert_eq!(after.rope.to_string(), before.rope.to_string());
    assert_eq!(after.revision, before.revision);
    assert_eq!(
        fixture.store.views().get(fixture.view).unwrap().selection,
        selection
    );
    assert!(fixture.state.snippet_sessions.contains_key(&fixture.view));
}

#[test]
fn native_completion_consumer의_choice는_밖의편집으로_세션이_끝나면_후보도_회수한다() {
    let files: Arc<[SnippetFile]> = Arc::from([SnippetFile {
        file_name: "rust.json".into(),
        snippets: BTreeMap::from([(
            "Choice".into(),
            SnippetEntry {
                prefix: SnippetStringOrList::Single("con".into()),
                body: SnippetStringOrList::Single("${1|red,green|} $1 ${2:next}$0".into()),
                description: None,
                scope: None,
            },
        )]),
    }]);
    for reconcile in [true, false] {
        let mut fixture = Fixture::new("con", 3, files.clone());
        fixture.frame(Vec::new(), &[Command::Trigger]);
        fixture.frame(vec![key(Key::Enter, Modifiers::NONE)], &[]);
        assert!(fixture.state.entries.contains_key(&fixture.view));
        let snapshot = fixture
            .store
            .documents()
            .snapshot(fixture.document)
            .unwrap();
        let end = snapshot.rope.len_bytes();
        fixture
            .store
            .apply(
                fixture.document,
                taide_native_editor::store::Transaction {
                    revision: snapshot.revision,
                    edits: vec![taide_native_editor::document::Edit {
                        bytes: end..end,
                        text: "!".into(),
                    }],
                    selection_after: None,
                    group: taide_native_editor::document::UndoGroup(0),
                    origin: None,
                },
            )
            .unwrap();
        if reconcile {
            fixture.state.reconcile(
                &fixture.store,
                &std::collections::HashSet::from([fixture.project.clone()]),
                |_| true,
                |_, _| std::collections::HashSet::new(),
            );
        } else {
            fixture.frame(Vec::new(), &[]);
        }
        assert!(
            fixture.state.snippet_sessions.is_empty(),
            "reconcile {reconcile}"
        );
        assert!(fixture.state.entries.is_empty(), "reconcile {reconcile}");
        assert_eq!(fixture.text(fixture.document), "red red next!");
    }
}

#[test]
fn native_completion_nested는_안쪽mirror와_final을_거쳐_바깥tabstop으로_이동한다() {
    let files = Arc::from([SnippetFile {
        file_name: "rust.json".into(),
        snippets: BTreeMap::from([
            (
                "Outer".into(),
                SnippetEntry {
                    prefix: SnippetStringOrList::Single("out".into()),
                    body: SnippetStringOrList::Single("${1:con} $1 ${2:tail}$0".into()),
                    description: None,
                    scope: None,
                },
            ),
            (
                "Inner".into(),
                SnippetEntry {
                    prefix: SnippetStringOrList::Single("con".into()),
                    body: SnippetStringOrList::Single("(${1:x}$1 ${2:y})$0".into()),
                    description: None,
                    scope: None,
                },
            ),
        ]),
    }]);
    let mut fixture = Fixture::new("out", 3, files);
    fixture.frame(Vec::new(), &[Command::Trigger]);
    fixture.frame(vec![key(Key::Enter, Modifiers::NONE)], &[]);
    assert_eq!(fixture.text(fixture.document), "con con tail");
    fixture.frame(Vec::new(), &[Command::Trigger]);
    fixture.frame(vec![key(Key::Enter, Modifiers::NONE)], &[]);
    assert_eq!(fixture.text(fixture.document), "(xx y) (xx y) tail");
    assert_eq!(
        fixture
            .store
            .views()
            .get(fixture.view)
            .unwrap()
            .selection
            .selections
            .len(),
        4
    );
    fixture.frame(
        vec![
            Event::Text("a".into()),
            key(Key::Tab, Modifiers::NONE),
            Event::Text("b".into()),
            key(Key::Tab, Modifiers::NONE),
        ],
        &[],
    );
    assert_eq!(fixture.text(fixture.document), "(aa b) (aa b) tail");
    assert!(
        fixture.state.snippet_sessions.contains_key(&fixture.view),
        "nested final must keep the outer session"
    );
    fixture.frame(vec![key(Key::Tab, Modifiers::NONE)], &[]);
    assert_eq!(
        fixture
            .store
            .views()
            .get(fixture.view)
            .unwrap()
            .selection
            .selections,
        [Selection {
            anchor: 14,
            head: 18
        }]
    );
    fixture.frame(
        vec![
            key(Key::Tab, Modifiers::SHIFT),
            key(Key::Tab, Modifiers::SHIFT),
            key(Key::Tab, Modifiers::SHIFT),
        ],
        &[],
    );
    assert_eq!(
        fixture
            .store
            .views()
            .get(fixture.view)
            .unwrap()
            .selection
            .selections
            .len(),
        4
    );
    fixture.frame(vec![Event::Text("\u{1f600}".into())], &[]);
    assert_eq!(
        fixture.text(fixture.document),
        "(\u{1f600}\u{1f600} b) (\u{1f600}\u{1f600} b) tail"
    );
}

#[test]
fn native_completion_nested의_일반텍스트_수락은_바깥세션과_다음tabstop을_유지한다() {
    let files = Arc::from([SnippetFile {
        file_name: "rust.json".into(),
        snippets: BTreeMap::from([
            (
                "Outer".into(),
                SnippetEntry {
                    prefix: SnippetStringOrList::Single("out".into()),
                    body: SnippetStringOrList::Single("${1:con} $1 ${2:tail}$0".into()),
                    description: None,
                    scope: None,
                },
            ),
            (
                "Plain".into(),
                SnippetEntry {
                    prefix: SnippetStringOrList::Single("con".into()),
                    body: SnippetStringOrList::Single("plain".into()),
                    description: None,
                    scope: None,
                },
            ),
        ]),
    }]);
    let mut fixture = Fixture::new("out", 3, files);
    fixture.frame(Vec::new(), &[Command::Trigger]);
    fixture.frame(vec![key(Key::Enter, Modifiers::NONE)], &[]);
    fixture.frame(Vec::new(), &[Command::Trigger]);
    fixture.frame(vec![key(Key::Enter, Modifiers::NONE)], &[]);
    assert_eq!(fixture.text(fixture.document), "plain plain tail");
    assert!(fixture.state.snippet_sessions.contains_key(&fixture.view));
    fixture.frame(vec![key(Key::Tab, Modifiers::NONE)], &[]);
    assert_eq!(
        fixture
            .store
            .views()
            .get(fixture.view)
            .unwrap()
            .selection
            .selections,
        [Selection {
            anchor: 12,
            head: 16
        }]
    );
}

#[test]
fn native_completion_nested의_새변환과_기존변환은_같은세션에서_독립평가한다() {
    let files = Arc::from([SnippetFile {
        file_name: "rust.json".into(),
        snippets: BTreeMap::from([
            (
                "Outer".into(),
                SnippetEntry {
                    prefix: SnippetStringOrList::Single("out".into()),
                    body: SnippetStringOrList::Single(
                        "${1:con} ${2:tail}${2/(\\w+)/${1:/upcase}/}$0".into(),
                    ),
                    description: None,
                    scope: None,
                },
            ),
            (
                "Inner".into(),
                SnippetEntry {
                    prefix: SnippetStringOrList::Single("con".into()),
                    body: SnippetStringOrList::Single("${1:in}${1/(.*)/${1:/upcase}/}$0".into()),
                    description: None,
                    scope: None,
                },
            ),
        ]),
    }]);
    let mut fixture = Fixture::new("out", 3, files);
    fixture.frame(Vec::new(), &[Command::Trigger]);
    fixture.frame(vec![key(Key::Enter, Modifiers::NONE)], &[]);
    fixture.frame(Vec::new(), &[Command::Trigger]);
    fixture.frame(vec![key(Key::Enter, Modifiers::NONE)], &[]);
    assert_eq!(fixture.text(fixture.document), "inin tailtail");
    fixture.frame(
        vec![Event::Text("yo".into()), key(Key::Tab, Modifiers::NONE)],
        &[],
    );
    assert_eq!(fixture.text(fixture.document), "yoYO tailtail");
    assert!(fixture.state.snippet_sessions.contains_key(&fixture.view));
    fixture.frame(
        vec![
            key(Key::Tab, Modifiers::NONE),
            Event::Text("end".into()),
            key(Key::Tab, Modifiers::NONE),
        ],
        &[],
    );
    assert_eq!(fixture.text(fixture.document), "yoYO endEND");
    assert!(fixture.state.snippet_sessions.is_empty());
}

#[test]
fn native_completion_nested의_선택지수락은_안쪽final과_바깥다음위치를_유지한다() {
    let files = Arc::from([SnippetFile {
        file_name: "rust.json".into(),
        snippets: BTreeMap::from([
            (
                "Outer".into(),
                SnippetEntry {
                    prefix: SnippetStringOrList::Single("out".into()),
                    body: SnippetStringOrList::Single("${1:con} ${2:tail}$0".into()),
                    description: None,
                    scope: None,
                },
            ),
            (
                "Inner".into(),
                SnippetEntry {
                    prefix: SnippetStringOrList::Single("con".into()),
                    body: SnippetStringOrList::Single("${1|red,green|} $1 ${2:x}$0".into()),
                    description: None,
                    scope: None,
                },
            ),
        ]),
    }]);
    let mut fixture = Fixture::new("out", 3, files);
    fixture.frame(Vec::new(), &[Command::Trigger]);
    fixture.frame(vec![key(Key::Enter, Modifiers::NONE)], &[]);
    fixture.frame(Vec::new(), &[Command::Trigger]);
    fixture.frame(vec![key(Key::Enter, Modifiers::NONE)], &[]);
    assert_eq!(fixture.text(fixture.document), "red red x tail");
    assert!(fixture.state.entries.contains_key(&fixture.view));
    fixture.frame(
        vec![
            key(Key::ArrowDown, Modifiers::NONE),
            key(Key::Enter, Modifiers::NONE),
        ],
        &[],
    );
    assert_eq!(fixture.text(fixture.document), "green green x tail");
    assert!(!fixture.state.entries.contains_key(&fixture.view));
    fixture.frame(
        vec![
            key(Key::Tab, Modifiers::NONE),
            key(Key::Tab, Modifiers::NONE),
        ],
        &[],
    );
    assert_eq!(
        fixture
            .store
            .views()
            .get(fixture.view)
            .unwrap()
            .selection
            .selections,
        [Selection {
            anchor: 14,
            head: 18
        }]
    );
    assert!(fixture.state.snippet_sessions.contains_key(&fixture.view));
}

#[test]
fn native_completion_수락은_trigger_suggest_명령이_있을때만_자동요청으로_목록을_다시연다() {
    let files: Arc<[SnippetFile]> = Arc::from([SnippetFile {
        file_name: "rust.json".into(),
        snippets: BTreeMap::from([(
            "Shorter".into(),
            SnippetEntry {
                prefix: SnippetStringOrList::Single("con".into()),
                body: SnippetStringOrList::Single("co".into()),
                description: None,
                scope: None,
            },
        )]),
    }]);
    for retrigger in [false, true] {
        let mut fixture = Fixture::new("con", 3, files.clone());
        assert!(!fixture.frame(Vec::new(), &[Command::Trigger]));
        if retrigger {
            let entry = fixture.state.entries.get_mut(&fixture.view).unwrap();
            entry.snippets[0].item.command =
                Some(taide_lsp::native::protocol::lsp_types::Command {
                    title: "Suggest".into(),
                    command: "editor.action.triggerSuggest".into(),
                    arguments: None,
                });
            entry.model = None;
        }
        assert!(fixture.frame(vec![key(Key::Enter, Modifiers::NONE)], &[]));
        assert_eq!(fixture.text(fixture.document), "co");
        assert_eq!(fixture.state.retriggers.contains(&fixture.view), retrigger);
        fixture.frame(Vec::new(), &[]);
        assert!(fixture.state.retriggers.is_empty());
        assert!(fixture.state.automatic_triggers.is_empty());
        let request = fixture.state.request(&fixture.store, fixture.view);
        assert_eq!(request.is_some(), retrigger);
        assert!(request.is_none_or(|request| request.automatic));
    }
}
