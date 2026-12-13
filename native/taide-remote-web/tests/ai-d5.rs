use egui::{Color32, Event, FontId, Key, Modifiers, Ui};
use serde_json::json;
use taide_model::ai::{AiInlineCompleteRequest, AiInlineEditRequest, AiProviderId, AiTextResponse};
use taide_model::file::{EditorConfigOptions, FileSizeTier, OpenedFile};
use taide_model::ids::{PaneId, TabId};
use taide_model::locale::ResolvedLocale;
use taide_native_editor::editing::replace_selections;
use taide_native_editor::store::{EditorLimits, EditorStore};
use taide_native_editor::view::{Selection, SelectionSet, ViewId, ViewKey};
use taide_native_ui::conflict_banner::BannerAppearance;
use taide_native_ui::editor_completion::Provider as _;
use taide_native_ui::editor_surface::{EditorAppearance, EditorPresentation, NativeEditor};
use taide_remote_web::ResponsePayload;
use taide_remote_web::files::{FileSurface, FileViews};
use taide_remote_web::remote_editor::AiState;

const OWNER: &str = "remote";
const MODEL: &str = "m";
const PATH: &str = "/synthetic/root/a.ts";
const OTHER_PATH: &str = "/synthetic/root/b.ts";
const SOURCE: &str = "hello\nworld\n";
const HELLO_END: usize = 5;
const OPEN_SEQ: u32 = 900;
const FONT_SIZE: f32 = 13.0;
const LINE_HEIGHT: f32 = 20.0;
const PADDING: f32 = 8.0;
const SURFACE_WIDTH: f32 = 900.0;
const SURFACE_HEIGHT: f32 = 500.0;
const FRAME_SECONDS: f64 = 0.1;
const DEBOUNCE_SECONDS: f64 = 0.3;
const JUST_BEFORE_DEBOUNCE_SECONDS: f64 = 0.29;

type Keymap<'a> = dyn FnMut(&Ui, &mut EditorStore, ViewId, &Event, bool) -> bool + 'a;

struct Surface {
    context: egui::Context,
    views: FileViews,
    keys: Vec<ViewKey>,
    editor: NativeEditor,
    locale: ResolvedLocale,
    banner: BannerAppearance,
}

impl Surface {
    fn new(files: &[(&str, &str)]) -> Self {
        let locale =
            serde_json::from_value(json!({"id":"ko","name":"synthetic","messages":{}})).unwrap();
        let theme =
            serde_json::from_value(json!({"id":"synthetic","name":"synthetic","type":"dark",
            "colors":{"statusIndicator.error":"#ff0000", "statusIndicator.warning":"#ffff00"},
            "syntax":{},"terminal":{}}))
            .unwrap();
        let banner = taide_native_ui::presentation::banner_appearance(&theme).unwrap();
        let mut views = FileViews::new(file_limits()).unwrap();
        let mut keys = Vec::new();
        for (index, (path, content)) in files.iter().enumerate() {
            let key = ViewKey {
                window: OWNER.into(),
                pane: PaneId::new(),
                tab: TabId::new(),
            };
            views.bind(key.clone(), path).unwrap();
            let seq = OPEN_SEQ + u32::try_from(index).unwrap();
            views.read_sent((*path).into(), seq);
            assert!(views.response(
                seq,
                &Ok(ResponsePayload::Json(
                    serde_json::to_value(opened_file(path, content)).unwrap()
                ))
            ));
            keys.push(key);
        }
        Self {
            context: egui::Context::default(),
            views,
            keys,
            editor: native_editor(),
            locale,
            banner,
        }
    }

    fn view(&self, index: usize) -> ViewId {
        self.views.view(&self.keys[index]).unwrap()
    }

    fn store(&self) -> &EditorStore {
        self.views.store()
    }

    fn text(&self, index: usize) -> String {
        let document = self.store().views().get(self.view(index)).unwrap().document;
        self.store()
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string()
    }

    fn focus(&mut self, ai: &mut AiState, time: f64) {
        self.draw(ai, None, time, Vec::new(), true);
    }

    fn frame(&mut self, ai: &mut AiState, time: f64, events: Vec<Event>) {
        self.draw(ai, None, time, events, false);
    }

    fn draw(
        &mut self,
        ai: &mut AiState,
        mut keymap: Option<&mut Keymap<'_>>,
        time: f64,
        events: Vec<Event>,
        focus: bool,
    ) {
        let Self {
            context,
            views,
            keys,
            editor,
            locale,
            banner,
        } = self;
        let presentation = EditorPresentation::default();
        let mut output = context.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(SURFACE_WIDTH, SURFACE_HEIGHT),
                )),
                time: Some(time),
                events,
                ..Default::default()
            },
            |ui| {
                ui.columns(keys.len(), |columns| {
                    for (index, (column, key)) in columns.iter_mut().zip(keys.iter()).enumerate() {
                        views
                            .show_surface(
                                column,
                                key,
                                FileSurface {
                                    editor,
                                    presentation: &presentation,
                                    tokens: None,
                                    completion: Some(&mut *ai),
                                    locations: None,
                                    location_keymap: keymap
                                        .as_mut()
                                        .filter(|_| index == 0)
                                        .map(|keymap| &mut **keymap as &mut Keymap<'_>),
                                    fold_controls: None,
                                    save_cleanup: None,
                                    locale,
                                    banner,
                                },
                                focus && index == 0,
                            )
                            .unwrap();
                    }
                });
            },
        );
        output.textures_delta.clear();
    }
}

fn file_limits() -> EditorLimits {
    EditorLimits {
        max_documents: 2,
        max_views: 2,
        max_undo_groups: 16,
        max_document_bytes: 4096,
    }
}

fn opened_file(path: &str, content: &str) -> OpenedFile {
    OpenedFile {
        path: path.into(),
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

fn native_editor() -> NativeEditor {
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

fn configured(context: &egui::Context) -> AiState {
    let mut ai = AiState::default();
    ai.set_context(context);
    ai.configure(
        true,
        Some(AiProviderId::OllamaCloud),
        Some(MODEL.into()),
        None,
    );
    ai
}

fn key(key: Key, modifiers: Modifiers) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

fn set_selections(store: &mut EditorStore, view: ViewId, selections: Vec<Selection>) {
    let current = store.views().get(view).unwrap().clone();
    store
        .set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections,
            },
            current.scroll,
            current.folds,
        )
        .unwrap();
}

fn text_response(request_id: &str, text: &str) -> Result<ResponsePayload, serde_json::Value> {
    Ok(ResponsePayload::Json(
        serde_json::to_value(AiTextResponse {
            request_id: request_id.into(),
            text: Some(text.into()),
        })
        .unwrap(),
    ))
}

fn completes(calls: &[taide_remote_web::remote_editor::AiCall]) -> Vec<AiInlineCompleteRequest> {
    calls
        .iter()
        .filter(|call| call.command == "ai_inline_complete")
        .map(|call| serde_json::from_value(call.args["request"].clone()).unwrap())
        .collect()
}

fn cancelled(calls: &[taide_remote_web::remote_editor::AiCall]) -> Vec<String> {
    calls
        .iter()
        .filter(|call| call.command == "ai_request_cancel")
        .map(|call| {
            assert_eq!(call.args["owner"], OWNER);
            serde_json::from_value(call.args["requestId"].clone()).unwrap()
        })
        .collect()
}

#[test]
fn 인라인_편집_입력란이_포커스를_가져가도_세션이_남아_지시를_제출한다() {
    let mut surface = Surface::new(&[(PATH, SOURCE)]);
    let mut ai = configured(&surface.context);
    let view = surface.view(0);
    surface.focus(&mut ai, 0.0);
    assert!(ai.request_inline_edit(surface.store(), view).unwrap());
    for frame in 1..=3 {
        surface.frame(&mut ai, f64::from(frame) * FRAME_SECONDS, Vec::new());
        assert!(
            ai.inline_edit(surface.store(), view).is_some(),
            "inline edit session closed at frame {frame}"
        );
    }
    surface.frame(&mut ai, 0.4, vec![Event::Text("rename".into())]);
    surface.frame(&mut ai, 0.5, vec![key(Key::Enter, Modifiers::NONE)]);
    let calls = ai.take_calls();
    let edit = calls
        .iter()
        .find(|call| call.command == "ai_inline_edit")
        .expect("ai_inline_edit was not submitted");
    let request: AiInlineEditRequest =
        serde_json::from_value(edit.args["request"].clone()).unwrap();
    assert_eq!(request.instruction, "rename");
    assert_eq!(request.selection, "hello");
    assert_eq!(surface.text(0), SOURCE);
    assert!(ai.inline_edit(surface.store(), view).unwrap().is_loading);
}

#[test]
fn 응답_대기_중_입력하면_이전_요청을_취소하고_디바운스_뒤_새_요청을_보낸다() {
    let mut surface = Surface::new(&[(PATH, SOURCE)]);
    let mut ai = configured(&surface.context);
    let view = surface.view(0);
    set_selections(
        surface.views.store_mut(),
        view,
        vec![Selection {
            anchor: HELLO_END,
            head: HELLO_END,
        }],
    );
    surface.focus(&mut ai, 0.0);
    surface.frame(&mut ai, 0.1, vec![Event::Text("a".into())]);
    surface.frame(&mut ai, 0.1 + DEBOUNCE_SECONDS, Vec::new());
    let first = completes(&ai.take_calls());
    assert_eq!(first.len(), 1);
    ai.sent(&first[0].request_id, 7);

    surface.frame(&mut ai, 0.5, vec![Event::Text("b".into())]);
    surface.frame(&mut ai, 0.5 + JUST_BEFORE_DEBOUNCE_SECONDS, Vec::new());
    let calls = ai.take_calls();
    assert_eq!(cancelled(&calls), [first[0].request_id.clone()]);
    assert!(completes(&calls).is_empty());

    surface.frame(&mut ai, 0.5 + DEBOUNCE_SECONDS, Vec::new());
    let second = completes(&ai.take_calls());
    assert_eq!(second.len(), 1);
    assert!(second[0].prefix.ends_with("helloab"));
    assert_ne!(second[0].request_id, first[0].request_id);
    ai.sent(&second[0].request_id, 8);

    assert!(!ai.response(
        7,
        &text_response(&first[0].request_id, " stale"),
        surface.store()
    ));
    assert!(ai.ghost(surface.store(), view).is_empty());
    assert!(ai.response(
        8,
        &text_response(&second[0].request_id, " world"),
        surface.store()
    ));
    surface.frame(&mut ai, 1.0, Vec::new());
    assert!(!ai.ghost(surface.store(), view).is_empty());
}

#[test]
fn 분할_화면의_포커스_없는_편집기는_다른_편집기의_디바운스와_ghost를_지우지_않는다() {
    let mut surface = Surface::new(&[(PATH, SOURCE), (OTHER_PATH, SOURCE)]);
    let mut ai = configured(&surface.context);
    let left = surface.view(0);
    set_selections(
        surface.views.store_mut(),
        left,
        vec![Selection {
            anchor: HELLO_END,
            head: HELLO_END,
        }],
    );
    surface.focus(&mut ai, 0.0);
    surface.frame(&mut ai, 0.1, vec![Event::Text("a".into())]);
    surface.frame(&mut ai, 0.1 + DEBOUNCE_SECONDS, Vec::new());
    let requests = completes(&ai.take_calls());
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].file_path, PATH);
    ai.sent(&requests[0].request_id, 7);
    assert!(ai.response(
        7,
        &text_response(&requests[0].request_id, " world"),
        surface.store()
    ));
    surface.frame(&mut ai, 0.5, Vec::new());
    assert!(!ai.ghost(surface.store(), left).is_empty());
    surface.frame(&mut ai, 0.6, vec![key(Key::Tab, Modifiers::NONE)]);
    assert_eq!(surface.text(0), "helloa world\nworld\n");
    assert_eq!(surface.text(1), SOURCE);
}

#[test]
fn ghost가_없으면_escape는_여러_커서와_선택을_편집기_기본_동작으로_푼다() {
    let mut surface = Surface::new(&[(PATH, SOURCE)]);
    let mut ai = configured(&surface.context);
    let view = surface.view(0);
    let cursors = vec![
        Selection { anchor: 0, head: 0 },
        Selection {
            anchor: HELLO_END + 1,
            head: HELLO_END + 1,
        },
    ];
    set_selections(surface.views.store_mut(), view, cursors);
    surface.focus(&mut ai, 0.0);
    surface.frame(&mut ai, 0.1, vec![key(Key::Escape, Modifiers::NONE)]);
    assert_eq!(
        surface
            .store()
            .views()
            .get(view)
            .unwrap()
            .selection
            .selections
            .len(),
        1
    );

    set_selections(
        surface.views.store_mut(),
        view,
        vec![Selection {
            anchor: 0,
            head: HELLO_END,
        }],
    );
    surface.frame(&mut ai, 0.2, vec![key(Key::Escape, Modifiers::NONE)]);
    let current = surface.store().views().get(view).unwrap().selection.clone();
    assert_eq!(
        current.selections,
        [Selection {
            anchor: HELLO_END,
            head: HELLO_END
        }]
    );
    assert!(ai.take_calls().is_empty());
}

#[test]
fn 인라인_편집_단축키는_mac에서_cmd_i_그_외에서_ctrl_i만_받아_세션을_열고_제출한다() {
    let ctrl = Modifiers {
        ctrl: true,
        command: true,
        ..Modifiers::NONE
    };
    let meta = Modifiers {
        mac_cmd: true,
        command: true,
        ..Modifiers::NONE
    };
    for (os, modifiers, opens) in [
        (egui::os::OperatingSystem::Windows, ctrl, true),
        (egui::os::OperatingSystem::Nix, ctrl, true),
        (egui::os::OperatingSystem::Windows, meta, false),
        (egui::os::OperatingSystem::Mac, meta, true),
        (egui::os::OperatingSystem::Mac, ctrl, false),
    ] {
        let mut surface = Surface::new(&[(PATH, SOURCE)]);
        surface.context.set_os(os);
        let mut ai = configured(&surface.context);
        let mut keymap = ai.editor_keymap(None);
        let view = surface.view(0);
        surface.draw(&mut ai, Some(&mut *keymap), 0.0, Vec::new(), true);
        surface.draw(
            &mut ai,
            Some(&mut *keymap),
            0.1,
            vec![key(Key::I, modifiers)],
            false,
        );
        assert_eq!(
            ai.inline_edit(surface.store(), view).is_some(),
            opens,
            "{os:?} {modifiers:?}"
        );
        if !opens {
            continue;
        }
        for (index, events) in [
            Vec::new(),
            vec![Event::Text("rename".into())],
            vec![key(Key::Enter, Modifiers::NONE)],
        ]
        .into_iter()
        .enumerate()
        {
            let time = 0.2 + FRAME_SECONDS * f64::from(u32::try_from(index).unwrap());
            surface.draw(&mut ai, Some(&mut *keymap), time, events, false);
        }
        let calls = ai.take_calls();
        let edit = calls
            .iter()
            .find(|call| call.command == "ai_inline_edit")
            .expect("ai_inline_edit was not submitted");
        let request: AiInlineEditRequest =
            serde_json::from_value(edit.args["request"].clone()).unwrap();
        assert_eq!(request.instruction, "rename", "{os:?}");
        assert_eq!(surface.text(0), SOURCE);
    }
}

#[test]
fn 입력_뒤_300ms_디바운스로_요청하고_ghost는_escape로_지우고_tab으로_수락한다() {
    let mut surface = Surface::new(&[(PATH, SOURCE)]);
    let mut ai = configured(&surface.context);
    let view = surface.view(0);
    set_selections(
        surface.views.store_mut(),
        view,
        vec![Selection {
            anchor: HELLO_END,
            head: HELLO_END,
        }],
    );
    surface.focus(&mut ai, 0.0);
    surface.frame(&mut ai, 0.1, vec![Event::Text("a".into())]);
    surface.frame(&mut ai, 0.1 + JUST_BEFORE_DEBOUNCE_SECONDS, Vec::new());
    assert!(ai.take_calls().is_empty());
    surface.frame(&mut ai, 0.1 + DEBOUNCE_SECONDS, Vec::new());
    let requests = completes(&ai.take_calls());
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].prefix, "helloa");
    assert_eq!(requests[0].suffix, "\nworld\n");
    assert_eq!(requests[0].language, "typescript");
    assert_eq!(requests[0].file_path, PATH);
    ai.sent(&requests[0].request_id, 7);
    assert!(ai.response(
        7,
        &text_response(&requests[0].request_id, " world"),
        surface.store()
    ));
    surface.frame(&mut ai, 0.5, Vec::new());
    assert!(!ai.ghost(surface.store(), view).is_empty());
    surface.frame(&mut ai, 0.6, vec![key(Key::Escape, Modifiers::NONE)]);
    assert!(ai.ghost(surface.store(), view).is_empty());
    assert_eq!(surface.text(0), "helloa\nworld\n");
    assert!(ai.take_calls().is_empty());

    surface.frame(&mut ai, 0.7, vec![Event::Text("b".into())]);
    surface.frame(&mut ai, 0.7 + DEBOUNCE_SECONDS, Vec::new());
    let requests = completes(&ai.take_calls());
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].prefix, "helloab");
    ai.sent(&requests[0].request_id, 8);
    assert!(ai.response(
        8,
        &text_response(&requests[0].request_id, " there"),
        surface.store()
    ));
    surface.frame(&mut ai, 1.1, Vec::new());
    surface.frame(&mut ai, 1.2, vec![key(Key::Tab, Modifiers::NONE)]);
    assert_eq!(surface.text(0), "helloab there\nworld\n");
    assert!(ai.ghost(surface.store(), view).is_empty());
}

#[test]
fn 부분_수락_명령은_ghost_앞부분만_넣고_남은_ghost를_이어서_보인다() {
    let (mut store, view, mut ai) = edit_state();
    select(&mut store, view, 5, 5);
    ai.request_manual(&store, view);
    ai.poll(&store, view);
    let request_id = completes(&ai.take_calls())[0].request_id.clone();
    ai.sent(&request_id, 7);
    assert!(ai.response(7, &text_response(&request_id, "big world\nnext"), &store));
    let text = |store: &EditorStore| {
        let document = store.views().get(view).unwrap().document;
        store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string()
    };
    assert!(
        ai.inline_command(
            &mut store,
            view,
            taide_native_editor::completion::Command::AcceptNextWord
        )
        .unwrap()
    );
    assert_eq!(text(&store), "hellobig ");
    assert!(!ai.ghost(&store, view).is_empty());
    assert!(
        ai.inline_command(
            &mut store,
            view,
            taide_native_editor::completion::Command::AcceptNextLine
        )
        .unwrap()
    );
    assert_eq!(text(&store), "hellobig world\n");
    assert!(
        ai.inline_command(
            &mut store,
            view,
            taide_native_editor::completion::Command::CommitInline
        )
        .unwrap()
    );
    assert_eq!(text(&store), "hellobig world\nnext");
    assert!(ai.ghost(&store, view).is_empty());
}

#[test]
fn 연결이_끊겨_거절된_요청은_인라인_편집_로딩과_완성_대기를_남기지_않는다() {
    let (mut store, view, mut ai) = edit_state();
    ai.request_inline_edit(&store, view).unwrap();
    ai.set_inline_edit_instruction(view, "rewrite".into());
    ai.submit_inline_edit(&store, view).unwrap();
    let edit_id = ai.take_calls()[0].request_id.clone().unwrap();
    ai.sent(&edit_id, 11);
    select(&mut store, view, 5, 5);
    ai.request_manual(&store, view);
    ai.poll(&store, view);
    let complete_id = completes(&ai.take_calls())[0].request_id.clone();
    ai.sent(&complete_id, 12);

    ai.disconnected(&[11, 12]);
    assert!(ai.inline_edit(&store, view).is_none());
    ai.dismiss_inline(view);
    assert!(ai.take_calls().is_empty());
    assert!(!ai.response(12, &text_response(&complete_id, " late"), &store));
    assert!(ai.ghost(&store, view).is_empty());

    ai.request_manual(&store, view);
    ai.poll(&store, view);
    assert_eq!(completes(&ai.take_calls()).len(), 1);
}

#[test]
fn 연결이_끊겨도_거절되지_않은_요청은_남긴다() {
    let (mut store, view, mut ai) = edit_state();
    select(&mut store, view, 5, 5);
    ai.request_manual(&store, view);
    ai.poll(&store, view);
    let complete_id = completes(&ai.take_calls())[0].request_id.clone();
    ai.sent(&complete_id, 12);
    ai.disconnected(&[11]);
    ai.dismiss_inline(view);
    assert_eq!(cancelled(&ai.take_calls()), [complete_id]);
}

#[test]
fn 전송에_실패한_요청은_인라인_편집_로딩과_완성_대기를_남기지_않는다() {
    let (mut store, view, mut ai) = edit_state();
    ai.request_inline_edit(&store, view).unwrap();
    ai.set_inline_edit_instruction(view, "rewrite".into());
    ai.submit_inline_edit(&store, view).unwrap();
    let edit_id = ai.take_calls()[0].request_id.clone().unwrap();
    ai.invoke_failed(&edit_id);
    assert!(ai.inline_edit(&store, view).is_none());

    select(&mut store, view, 5, 5);
    ai.request_manual(&store, view);
    ai.poll(&store, view);
    let complete_id = completes(&ai.take_calls())[0].request_id.clone();
    ai.invoke_failed(&complete_id);
    ai.dismiss_inline(view);
    assert!(ai.take_calls().is_empty());
}

#[test]
fn 전송_실패_알림은_원본처럼_인라인_편집만_띄우고_완성과_취소는_조용히_넘긴다() {
    let (mut store, view, mut ai) = edit_state();
    ai.request_inline_edit(&store, view).unwrap();
    ai.set_inline_edit_instruction(view, "rewrite".into());
    ai.submit_inline_edit(&store, view).unwrap();
    let edit = ai.take_calls();
    assert_eq!(edit[0].command, "ai_inline_edit");
    assert!(edit[0].reports_failure());

    select(&mut store, view, 5, 5);
    ai.request_manual(&store, view);
    ai.poll(&store, view);
    let complete = ai.take_calls();
    assert_eq!(complete[0].command, "ai_inline_complete");
    assert!(!complete[0].reports_failure());

    ai.dismiss_inline(view);
    let cancel = ai.take_calls();
    assert_eq!(cancel[0].command, "ai_request_cancel");
    assert!(!cancel[0].reports_failure());
}

#[test]
fn 백틱만_있는_인라인_편집_응답은_panic_없이_빈_응답으로_세션을_닫는다() {
    for text in ["````", "`````", "````js\ncode"] {
        let (store, view, mut ai) = edit_state();
        assert!(ai.request_inline_edit(&store, view).unwrap());
        ai.set_inline_edit_instruction(view, "rewrite".into());
        ai.submit_inline_edit(&store, view).unwrap();
        let request_id = ai.take_calls()[0].request_id.clone().unwrap();
        ai.sent(&request_id, 43);
        assert!(ai.response(43, &text_response(&request_id, text), &store));
        assert!(ai.inline_edit(&store, view).is_none(), "{text:?}");
    }
}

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
fn ai_명령_호출은_제품_경로가_만든_인자가_서버_dto로_읽힌다() {
    let (mut store, view, mut ai) = edit_state();
    select(&mut store, view, 5, 5);
    ai.request_manual(&store, view);
    ai.poll(&store, view);
    let calls = ai.take_calls();
    assert_eq!(calls[0].command, "ai_inline_complete");
    let complete: AiInlineCompleteRequest =
        serde_json::from_value(calls[0].args["request"].clone()).unwrap();
    assert_eq!(complete.owner, OWNER);
    assert_eq!(complete.provider, AiProviderId::OllamaCloud);
    assert_eq!(complete.model, "m");
    assert_eq!(Some(complete.request_id.clone()), calls[0].request_id);

    ai.dismiss_inline(view);
    let calls = ai.take_calls();
    assert_eq!(calls[0].command, "ai_request_cancel");
    let owner: String = serde_json::from_value(calls[0].args["owner"].clone()).unwrap();
    let request_id: String = serde_json::from_value(calls[0].args["requestId"].clone()).unwrap();
    assert_eq!((owner.as_str(), request_id), (OWNER, complete.request_id));

    select(&mut store, view, 0, 5);
    assert!(ai.request_inline_edit(&store, view).unwrap());
    ai.set_inline_edit_instruction(view, "do".into());
    ai.submit_inline_edit(&store, view).unwrap();
    let calls = ai.take_calls();
    assert_eq!(calls[0].command, "ai_inline_edit");
    let edit: AiInlineEditRequest =
        serde_json::from_value(calls[0].args["request"].clone()).unwrap();
    assert_eq!(edit.owner, OWNER);
    assert_eq!(edit.selection, "hello");
    assert_eq!(edit.instruction, "do");
    assert_eq!(edit.provider, Some(AiProviderId::OllamaCloud));
}

#[test]
fn ai_응답은_요청_id와_문서_revision이_같을_때만_ghost가_된다() {
    let (mut store, view, mut ai) = edit_state();
    select(&mut store, view, 5, 5);
    let requested = |ai: &mut AiState, store: &EditorStore, seq: u32| {
        ai.request_manual(store, view);
        ai.poll(store, view);
        let request_id = completes(&ai.take_calls())[0].request_id.clone();
        ai.sent(&request_id, seq);
        request_id
    };
    let request_id = requested(&mut ai, &store, 7);
    assert!(ai.response(7, &text_response(&request_id, " world"), &store));
    assert!(!ai.ghost(&store, view).is_empty());

    ai.dismiss_inline(view);
    requested(&mut ai, &store, 8);
    assert!(ai.response(8, &text_response("other", " stale"), &store));
    assert!(ai.ghost(&store, view).is_empty());

    let request_id = requested(&mut ai, &store, 9);
    select(&mut store, view, 0, 0);
    replace_selections(&mut store, view, "x", None).unwrap();
    select(&mut store, view, 5, 5);
    assert!(ai.response(9, &text_response(&request_id, " late"), &store));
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
    ai.request_manual(&store, view);
    ai.poll(&store, view);
    let calls = ai.take_calls();
    let request_id = calls[0].request_id.clone().unwrap();
    ai.dismiss_inline(view);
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
fn 완성_dismiss는_완성_요청만_취소하고_인라인_편집_닫기는_편집_요청만_취소한다() {
    let (mut store, view, mut ai) = edit_state();
    ai.request_inline_edit(&store, view).unwrap();
    ai.set_inline_edit_instruction(view, "rewrite".into());
    ai.submit_inline_edit(&store, view).unwrap();
    let edit_id = ai.take_calls()[0].request_id.clone().unwrap();
    select(&mut store, view, 5, 5);
    ai.request_manual(&store, view);
    ai.poll(&store, view);
    let complete_id = ai.take_calls()[0].request_id.clone().unwrap();
    ai.dismiss_inline(view);
    assert_eq!(cancelled(&ai.take_calls()), [complete_id]);
    assert!(ai.inline_edit(&store, view).unwrap().is_loading);
    ai.close_inline_edit(view);
    assert_eq!(cancelled(&ai.take_calls()), [edit_id]);
    assert!(ai.inline_edit(&store, view).is_none());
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
