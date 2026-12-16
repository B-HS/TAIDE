use super::*;

use serde_json::Value;
use taide_model::file::LARGE_FILE_BYTES;
use taide_model::ids::{PaneId, TabId};
use taide_native_editor::document::{Edit, UndoGroup, VirtualKey};
use taide_native_editor::store::{EditorLimits, Transaction};
use taide_native_editor::view::{ViewId, ViewKey};

include!("../tests/fixtures/typescript-service-oracle.rs");
include!("../tests/fixtures/typescript-navigation-oracle.rs");
include!("../tests/fixtures/typescript-edits-oracle.rs");

const DEADLINE: Duration = Duration::from_secs(30);
const MAX_DOCUMENTS: usize = 16;
const MAX_UNDO_GROUPS: usize = 4;
const BROKEN: &str = "class Kept { method() {} }\nconst x = ;\n";
const FIXED: &str = "class Kept { method() {} }\nconst x = 1;\n";
const RUSAGE_INFO_V0: i32 = 0;
const BYTES_PER_MEBIBYTE: f64 = 1024.0 * 1024.0;
const MONACO_SEVERITY_HINT: u64 = 1;
const MONACO_SEVERITY_INFO: u64 = 2;
const MONACO_SEVERITY_WARNING: u64 = 4;
const MONACO_SEVERITY_ERROR: u64 = 8;
const MONACO_TAG_DEPRECATED: u64 = 1;
const MONACO_HIGHLIGHT_TEXT: u64 = 0;
const MONACO_HIGHLIGHT_WRITE: u64 = 2;
const MONACO_TRIGGER_INVOKE: u64 = 1;
const MONACO_TRIGGER_CHARACTER: u64 = 2;
const MONACO_TRIGGER_CONTENT: u64 = 3;
const MONACO_INLAY_TYPE: u64 = 1;
const MONACO_INLAY_PARAMETER: u64 = 2;

const ENGINE_TURN_MISSING: &str =
    "a test started the built-in TypeScript engine without exclusive_engine_test";

static ENGINE_TESTS: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
static ENGINE_TURN_HOLDER: std::sync::Mutex<Option<std::thread::ThreadId>> =
    std::sync::Mutex::new(None);

pub(crate) struct EngineTurn {
    _turn: tokio::sync::MutexGuard<'static, ()>,
}

impl EngineTurn {
    fn holding(turn: tokio::sync::MutexGuard<'static, ()>) -> Self {
        *engine_turn_holder() = Some(std::thread::current().id());
        Self { _turn: turn }
    }
}

impl Drop for EngineTurn {
    fn drop(&mut self) {
        *engine_turn_holder() = None;
    }
}

fn engine_turn_holder() -> std::sync::MutexGuard<'static, Option<std::thread::ThreadId>> {
    ENGINE_TURN_HOLDER
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

pub(crate) fn exclusive_engine_test() -> EngineTurn {
    EngineTurn::holding(ENGINE_TESTS.blocking_lock())
}

pub(super) fn assert_engine_turn() {
    let current = std::thread::current();
    if std::thread::panicking() || *engine_turn_holder() == Some(current.id()) {
        return;
    }
    panic!(
        "{ENGINE_TURN_MISSING}: {}",
        current.name().unwrap_or_default()
    );
}

#[repr(C)]
#[derive(Default)]
struct RusageInfoV0 {
    uuid: [u8; 16],
    user_time: u64,
    system_time: u64,
    package_idle_wakeups: u64,
    interrupt_wakeups: u64,
    page_ins: u64,
    wired_size: u64,
    resident_size: u64,
    physical_footprint: u64,
    process_start: u64,
    process_exit: u64,
}

unsafe extern "C" {
    fn proc_pid_rusage(pid: i32, flavor: i32, buffer: *mut RusageInfoV0) -> i32;
}

fn memory() -> (u64, u64) {
    let mut usage = RusageInfoV0::default();
    let pid = i32::try_from(std::process::id()).unwrap();
    assert_eq!(
        unsafe { proc_pid_rusage(pid, RUSAGE_INFO_V0, &mut usage) },
        0
    );
    (usage.resident_size, usage.physical_footprint)
}

fn store() -> EditorStore {
    EditorStore::new(EditorLimits {
        max_documents: MAX_DOCUMENTS,
        max_views: MAX_DOCUMENTS,
        max_undo_groups: MAX_UNDO_GROUPS,
        max_document_bytes: LARGE_FILE_BYTES as usize,
    })
    .unwrap()
}

fn open(store: &mut EditorStore, text: &str, language: &str) -> (DocumentId, ViewId) {
    let tab = TabId::new();
    let document = store
        .open_untitled(tab.clone(), text, language.into())
        .unwrap();
    let view = store
        .attach_view(
            ViewKey {
                window: "native-typescript-test".into(),
                pane: PaneId::new(),
                tab,
            },
            document,
        )
        .unwrap();
    (document, view)
}

fn request<T>(language: Language, file: &str, snapshot: DocumentSnapshot) -> Request<T> {
    Request {
        language,
        file: file.into(),
        snapshot,
        cancelled: Arc::new(AtomicBool::new(false)),
        reply: oneshot::channel().0,
    }
}

fn on_service_thread<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> T {
    std::thread::Builder::new()
        .stack_size(THREAD_STACK_BYTES)
        .spawn(work)
        .unwrap()
        .join()
        .unwrap()
}

fn position(text: &str, byte: usize) -> (u64, u64) {
    let before = &text[..byte];
    let line = before.matches('\n').count() + 1;
    let column = before
        .rsplit('\n')
        .next()
        .unwrap_or_default()
        .encode_utf16()
        .count()
        + 1;
    (line as u64, column as u64)
}

fn range(text: &str, bytes: &std::ops::Range<usize>) -> Vec<u64> {
    let (start_line, start_column) = position(text, bytes.start);
    let (end_line, end_column) = position(text, bytes.end);
    vec![start_line, start_column, end_line, end_column]
}

fn numbers(value: &Value) -> Vec<u64> {
    value
        .as_array()
        .unwrap()
        .iter()
        .map(|number| number.as_u64().unwrap())
        .collect()
}

type OracleSymbol = (String, u64, Vec<u64>, Vec<u64>, Option<usize>);

fn oracle_symbols(tree: &Value) -> Vec<OracleSymbol> {
    let mut flat = Vec::new();
    let mut pending = tree
        .as_array()
        .unwrap()
        .iter()
        .rev()
        .map(|node| (node, None))
        .collect::<Vec<_>>();
    while let Some((node, parent)) = pending.pop() {
        let index = flat.len();
        flat.push((
            node["name"].as_str().unwrap().to_owned(),
            node["kind"].as_u64().unwrap() + 1,
            numbers(&node["range"]),
            numbers(&node["selection"]),
            parent,
        ));
        pending.extend(
            node["children"]
                .as_array()
                .unwrap()
                .iter()
                .rev()
                .map(|child| (child, Some(index))),
        );
    }
    flat
}

fn native_severity(monaco: u64) -> Severity {
    match monaco {
        MONACO_SEVERITY_ERROR => Severity::Error,
        MONACO_SEVERITY_WARNING => Severity::Warning,
        MONACO_SEVERITY_INFO => Severity::Information,
        MONACO_SEVERITY_HINT => Severity::Hint,
        other => panic!("unexpected monaco severity {other}"),
    }
}

#[test]
fn 원본_서비스와_어댑터_oracle과_문서_심볼_syntax_진단이_같다() {
    let _turn = exclusive_engine_test();
    let compared = on_service_thread(|| {
        let mut engine = Engine::start().unwrap();
        let mut store = store();
        let mut compared = (0, 0);
        for (name, language_id, file, text, symbols, markers) in TYPESCRIPT_SERVICE_CASES {
            let (document, _) = open(&mut store, text, language_id);
            let snapshot = store.documents().snapshot(document).unwrap();
            let language = Language::of(&snapshot).unwrap();
            let native = engine
                .symbols(&request(language, file, snapshot.clone()))
                .unwrap();
            let actual = native
                .symbols()
                .iter()
                .map(|symbol| {
                    (
                        symbol.name.clone(),
                        serde_json::to_value(symbol.kind).unwrap().as_u64().unwrap(),
                        range(text, &symbol.bytes),
                        range(text, &symbol.selection),
                        symbol.parent,
                    )
                })
                .collect::<Vec<_>>();
            let expected = oracle_symbols(&serde_json::from_str(symbols).unwrap());
            assert_eq!(actual, expected, "symbols of {name}");
            let native = engine
                .diagnostics(&request(language, file, snapshot))
                .unwrap();
            let expected = serde_json::from_str::<Vec<Value>>(markers).unwrap();
            assert_eq!(native.len(), expected.len(), "markers of {name}");
            for (marker, expected) in native.iter().zip(&expected) {
                assert_eq!(expected["tags"], Value::Array(Vec::new()), "{name}");
                assert_eq!(
                    (
                        marker.message.severity,
                        range(text, &marker.bytes),
                        marker.message.text.as_str(),
                        marker.message.code.as_deref(),
                        marker.message.source.as_deref(),
                    ),
                    (
                        native_severity(expected["severity"].as_u64().unwrap()),
                        numbers(&expected["range"]),
                        expected["message"].as_str().unwrap(),
                        expected["code"].as_str(),
                        None,
                    ),
                    "marker of {name}"
                );
            }
            compared.0 += expected_symbols_count(symbols);
            compared.1 += expected.len();
        }
        compared
    });
    assert!(compared.0 > 0 && compared.1 > 0);
}

fn monaco_kind(kind: CompletionItemKind) -> u64 {
    match kind {
        CompletionItemKind::FUNCTION => 1,
        CompletionItemKind::FIELD => 3,
        CompletionItemKind::VARIABLE => 4,
        CompletionItemKind::CLASS => 5,
        CompletionItemKind::INTERFACE => 7,
        CompletionItemKind::MODULE => 8,
        CompletionItemKind::PROPERTY => 9,
        CompletionItemKind::ENUM => 15,
        CompletionItemKind::KEYWORD => 17,
        CompletionItemKind::FILE => 20,
        other => panic!("unexpected completion kind {other:?}"),
    }
}

fn monaco_range(range: LspRange) -> Value {
    serde_json::json!([
        range.start.line + 1,
        range.start.character + 1,
        range.end.line + 1,
        range.end.character + 1,
    ])
}

fn lsp_range(value: &Value) -> LspRange {
    let numbers = numbers(value);
    LspRange::new(
        Position::new(numbers[0] as u32 - 1, numbers[1] as u32 - 1),
        Position::new(numbers[2] as u32 - 1, numbers[3] as u32 - 1),
    )
}

fn markup(documentation: Option<&Documentation>) -> Value {
    match documentation {
        Some(Documentation::MarkupContent(content)) if content.kind == MarkupKind::Markdown => {
            Value::String(content.value.clone())
        }
        other => panic!("unexpected documentation {other:?}"),
    }
}

fn trigger(argument: &Value) -> SignatureTrigger {
    let character = argument["triggerCharacter"]
        .as_str()
        .and_then(|text| text.chars().next());
    let retrigger = argument["isRetrigger"].as_bool().unwrap();
    match argument["triggerKind"].as_u64().unwrap() {
        MONACO_TRIGGER_CHARACTER if character.is_some() && retrigger => {
            SignatureTrigger::Retrigger(character)
        }
        MONACO_TRIGGER_CHARACTER if character.is_some() => {
            SignatureTrigger::CharacterTyped(character.unwrap())
        }
        MONACO_TRIGGER_CONTENT if retrigger => SignatureTrigger::Retrigger(None),
        MONACO_TRIGGER_CHARACTER | MONACO_TRIGGER_CONTENT | MONACO_TRIGGER_INVOKE => {
            SignatureTrigger::Invoked
        }
        other => panic!("unexpected trigger kind {other}"),
    }
}

fn navigation(
    engine: &mut Engine,
    files: &HashMap<DocumentId, &str>,
    target: &Target,
    op: &str,
    byte: usize,
    input: &Value,
) -> Value {
    match op {
        "completion" => {
            let position = byte_to_position(&target.snapshot, byte).unwrap();
            let items = engine
                .completions(target, position, lsp_range(&input["word"]))
                .unwrap();
            items.map_or(Value::Null, |items| {
                Value::Array(
                    items
                        .into_iter()
                        .map(|item| {
                            let Some(CompletionTextEdit::Edit(edit)) = item.text_edit else {
                                panic!("completion without a text edit");
                            };
                            let tags = item
                                .tags
                                .unwrap_or_default()
                                .into_iter()
                                .map(|tag| {
                                    assert_eq!(tag, CompletionItemTag::DEPRECATED);
                                    MONACO_TAG_DEPRECATED
                                })
                                .collect::<Vec<_>>();
                            serde_json::json!([
                                item.label,
                                monaco_kind(item.kind.unwrap()),
                                item.sort_text.unwrap(),
                                edit.new_text,
                                tags,
                                monaco_range(edit.range),
                            ])
                        })
                        .collect(),
                )
            })
        }
        "details" => {
            let offset = utf16_offset(&target.snapshot, byte);
            let detail = engine
                .completion_details(target, offset, input["argument"].as_str().unwrap())
                .unwrap();
            detail.map_or(Value::Null, |detail| {
                serde_json::json!({
                    "label": detail.label,
                    "kind": monaco_kind(detail.kind),
                    "detail": detail.detail,
                    "documentation": detail.documentation,
                })
            })
        }
        "signature" => {
            let help = engine
                .signature_help(target, byte, trigger(&input["argument"]))
                .unwrap();
            help.map_or(Value::Null, |help| {
                serde_json::json!({
                    "activeSignature": help.active_signature.unwrap(),
                    "activeParameter": help.active_parameter.unwrap(),
                    "signatures": help.signatures.iter().map(|signature| serde_json::json!({
                        "label": signature.label,
                        "documentation": markup(signature.documentation.as_ref()),
                        "parameters": signature.parameters.iter().flatten().map(|parameter| {
                            let ParameterLabel::Simple(label) = &parameter.label else {
                                panic!("offset parameter label");
                            };
                            serde_json::json!({
                                "label": label,
                                "documentation": markup(parameter.documentation.as_ref()),
                            })
                        }).collect::<Vec<_>>(),
                    })).collect::<Vec<_>>(),
                })
            })
        }
        "hover" => {
            let hover = engine.quick_info(target, byte).unwrap();
            hover.map_or(Value::Null, |hover| {
                serde_json::json!({
                    "range": monaco_range(hover.range),
                    "contents": hover.contents.iter().map(|content| match content {
                        Content::Markdown(text) => text.clone(),
                        other => panic!("unexpected hover content {other:?}"),
                    }).collect::<Vec<_>>(),
                })
            })
        }
        "highlights" => {
            let highlights = engine.highlights(target, byte).unwrap();
            highlights.map_or(Value::Null, |highlights| {
                Value::Array(
                    highlights
                        .into_iter()
                        .map(|highlight| {
                            serde_json::json!({
                                "range": range(&target.snapshot.rope.to_string(), &highlight.bytes),
                                "kind": if highlight.written {
                                    MONACO_HIGHLIGHT_WRITE
                                } else {
                                    MONACO_HIGHLIGHT_TEXT
                                },
                            })
                        })
                        .collect(),
                )
            })
        }
        "definition" | "references" => {
            let locations = engine.locations(target, byte, op == "references").unwrap();
            Value::Array(
                locations
                    .into_iter()
                    .map(|location| {
                        serde_json::json!({
                            "uri": files[&location.snapshot.id],
                            "range": monaco_range(location.range),
                            "lib": false,
                        })
                    })
                    .collect(),
            )
        }
        other => panic!("unexpected operation {other}"),
    }
}

fn expected_navigation(op: &str, expected: Value) -> Value {
    match (op, expected) {
        ("hover", Value::Object(mut hover)) => {
            let contents = hover["contents"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|content| !content.as_str().unwrap().is_empty())
                .cloned()
                .collect::<Vec<_>>();
            hover.insert("contents".into(), Value::Array(contents));
            Value::Object(hover)
        }
        ("definition" | "references", Value::Array(locations)) => Value::Array(
            locations
                .into_iter()
                .filter(|location| !location["lib"].as_bool().unwrap())
                .collect(),
        ),
        (_, expected) => expected,
    }
}

#[test]
fn 원본_어댑터_oracle과_완성_세부_signature_hover_하이라이트_정의_참조가_같다() {
    let _turn = exclusive_engine_test();
    let (compared, lib_locations) = on_service_thread(|| {
        let mut engine = Engine::start().unwrap();
        let mut store = store();
        let targets = TYPESCRIPT_NAVIGATION_FILES
            .iter()
            .map(|(language_id, file, text)| {
                let (document, _) = open(&mut store, text, language_id);
                let snapshot = store.documents().snapshot(document).unwrap();
                let target = Target {
                    language: Language::of(&snapshot).unwrap(),
                    file: (*file).into(),
                    snapshot,
                };
                engine
                    .query_with::<Value>("navigationTree", &target, &[])
                    .unwrap();
                (*file, target)
            })
            .collect::<HashMap<_, _>>();
        let files = targets
            .iter()
            .map(|(file, target)| (target.snapshot.id, *file))
            .collect::<HashMap<_, _>>();
        let mut compared = 0;
        let mut lib_locations = 0;
        for (name, op, _, file, offset, input, expected) in TYPESCRIPT_NAVIGATION_CASES {
            let target = &targets[file];
            let input = serde_json::from_str::<Value>(input).unwrap();
            let expected = serde_json::from_str::<Value>(expected).unwrap();
            lib_locations += expected
                .as_array()
                .filter(|_| matches!(*op, "definition" | "references"))
                .map_or(0, |locations| {
                    locations
                        .iter()
                        .filter(|location| location["lib"].as_bool().unwrap())
                        .count()
                });
            let actual = navigation(
                &mut engine,
                &files,
                target,
                op,
                byte_at(&target.snapshot, *offset),
                &input,
            );
            assert_eq!(actual, expected_navigation(op, expected), "{name}");
            compared += 1;
        }
        (compared, lib_locations)
    });
    assert_eq!(compared, TYPESCRIPT_NAVIGATION_CASES.len());
    assert_eq!(lib_locations, 1);
}

fn edits_json(uri: &str, edits: &[TextEdit]) -> Vec<Value> {
    edits
        .iter()
        .map(|edit| {
            serde_json::json!({
                "uri": uri,
                "range": monaco_range(edit.range),
                "text": edit.new_text,
            })
        })
        .collect()
}

fn sorted(mut edits: Vec<Value>) -> Value {
    edits.sort_by_key(|edit| (edit["uri"].to_string(), edit["range"].to_string()));
    Value::Array(edits)
}

fn edit(
    engine: &mut Engine,
    files: &HashMap<DocumentId, &str>,
    target: &Target,
    op: &str,
    offset: usize,
    input: &Value,
) -> Value {
    let snapshot = &target.snapshot;
    let start = byte_at(snapshot, offset);
    let end = input["end"]
        .as_u64()
        .map(|end| byte_at(snapshot, end as usize));
    let range = || {
        LspRange::new(
            byte_to_position(snapshot, start).unwrap(),
            byte_to_position(snapshot, end.unwrap()).unwrap(),
        )
    };
    let options = || IndentOptions {
        tab_size: input["tabSize"].as_u64().unwrap() as u32,
        insert_spaces: input["insertSpaces"].as_bool().unwrap(),
    };
    let plain = |edits: Vec<TextEdit>| {
        Value::Array(
            edits
                .into_iter()
                .map(|edit| {
                    serde_json::json!({ "range": monaco_range(edit.range), "text": edit.new_text })
                })
                .collect(),
        )
    };
    match op {
        "format" => {
            let kind = if start == 0 && end == Some(snapshot.rope.len_bytes()) {
                crate::editor_formatting::Kind::Document
            } else {
                crate::editor_formatting::Kind::Ranges(vec![range()])
            };
            plain(engine.format(target, &kind, options()).unwrap())
        }
        "onType" => {
            let kind = crate::editor_formatting::Kind::OnType {
                position: byte_to_position(snapshot, start).unwrap(),
                character: input["character"].as_str().unwrap().chars().next().unwrap(),
            };
            plain(engine.format(target, &kind, options()).unwrap())
        }
        "rename" => {
            let position = byte_to_position(snapshot, start).unwrap();
            match engine
                .rename(target, position, input["name"].as_str().unwrap())
                .unwrap()
            {
                Rename::Rejected(reason) => serde_json::json!({ "rejectReason": reason }),
                Rename::Edits(groups) => serde_json::json!({
                    "edits": sorted(
                        groups
                            .iter()
                            .flat_map(|(snapshot, edits)| edits_json(files[&snapshot.id], edits))
                            .collect()
                    ),
                }),
            }
        }
        "codeAction" => {
            let fixes = engine.code_fixes(target, range(), options()).unwrap();
            serde_json::json!({
                "markers": fixes.markers.into_iter().map(monaco_range).collect::<Vec<_>>(),
                "actions": fixes.fixes.iter().map(|fix| serde_json::json!({
                    "title": fix.title,
                    "kind": QUICK_FIX_KIND,
                    "edits": edits_json(&target.file, &fix.edits),
                })).collect::<Vec<_>>(),
            })
        }
        "inlayHints" => Value::Array(
            engine
                .inlay_hints(target, range())
                .unwrap()
                .into_iter()
                .map(|hint| {
                    let InlayHintLabel::String(label) = hint.label else {
                        panic!("inlay hint with label parts");
                    };
                    serde_json::json!({
                        "label": label,
                        "position": [hint.position.line + 1, hint.position.character + 1],
                        "kind": if hint.kind == Some(InlayHintKind::PARAMETER) {
                            MONACO_INLAY_PARAMETER
                        } else {
                            MONACO_INLAY_TYPE
                        },
                    })
                })
                .collect(),
        ),
        other => panic!("unexpected operation {other}"),
    }
}

fn expected_edit(op: &str, expected: Value) -> Value {
    match (op, expected) {
        ("rename", Value::Object(mut rename)) if rename.contains_key("edits") => {
            let edits = rename["edits"].as_array().unwrap().clone();
            rename.insert("edits".into(), sorted(edits));
            Value::Object(rename)
        }
        (_, expected) => expected,
    }
}

#[test]
fn 원본_어댑터_oracle과_포맷_입력포맷_rename_quick_fix_inlay_hint가_같다() {
    let _turn = exclusive_engine_test();
    let compared = on_service_thread(|| {
        let mut engine = Engine::start().unwrap();
        let mut store = store();
        let targets = TYPESCRIPT_EDITS_FILES
            .iter()
            .map(|(language_id, file, text)| {
                let (document, _) = open(&mut store, text, language_id);
                let snapshot = store.documents().snapshot(document).unwrap();
                let target = Target {
                    language: Language::of(&snapshot).unwrap(),
                    file: (*file).into(),
                    snapshot,
                };
                engine
                    .query_with::<Value>("navigationTree", &target, &[])
                    .unwrap();
                (*file, target)
            })
            .collect::<HashMap<_, _>>();
        let files = targets
            .iter()
            .map(|(file, target)| (target.snapshot.id, *file))
            .collect::<HashMap<_, _>>();
        let mut compared = 0;
        for (name, op, file, offset, input, expected) in TYPESCRIPT_EDITS_CASES {
            let input = serde_json::from_str::<Value>(input).unwrap();
            let expected = serde_json::from_str::<Value>(expected).unwrap();
            let actual = edit(&mut engine, &files, &targets[file], op, *offset, &input);
            assert_eq!(actual, expected_edit(op, expected), "{name}");
            compared += 1;
        }
        compared
    });
    assert_eq!(compared, TYPESCRIPT_EDITS_CASES.len());
}

fn expected_symbols_count(symbols: &str) -> usize {
    oracle_symbols(&serde_json::from_str(symbols).unwrap()).len()
}

#[test]
fn 진단_메시지_사슬은_원본처럼_줄과_들여쓰기로_펼친다() {
    for (message, expected) in FLATTEN_MESSAGE_CASES {
        let message = serde_json::from_str::<MessageText>(message).unwrap();
        assert_eq!(flatten(&message), *expected);
    }
}

#[test]
fn 가상_문서는_diff_양쪽을_구분한_inmemory_이름을_쓴다() {
    let owner = TabId::new();
    let original = file_name(&DocumentKey::Virtual(VirtualKey {
        owner: owner.clone(),
        side: VirtualSide::Original,
    }))
    .unwrap();
    let modified = file_name(&DocumentKey::Virtual(VirtualKey {
        owner: owner.clone(),
        side: VirtualSide::Modified,
    }))
    .unwrap();
    assert_ne!(original, modified);
    assert!(original.starts_with(INMEMORY_MODEL_URI_PREFIX));
    assert_eq!(
        file_name(&DocumentKey::Untitled(owner.clone())),
        Some(format!("untitled:{owner}"))
    );
    assert_eq!(
        file_name(&DocumentKey::File(std::path::PathBuf::from("/a b/c.ts"))).as_deref(),
        Some("file:///a%20b/c.ts")
    );
}

async fn settle(
    state: &mut State,
    store: &EditorStore,
    tasks: &TaskSupervisor,
    sessions: &HashSet<String>,
    done: impl Fn(&State) -> bool,
) -> Update {
    let context = Context::default();
    tokio::time::timeout(DEADLINE, async {
        let mut update = Update::default();
        loop {
            let next = state.tick(store, tasks, &context, sessions, Instant::now());
            update.symbols.extend(next.symbols);
            update.diagnostics.extend(next.diagnostics);
            if done(state) {
                return update;
            }
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    })
    .await
    .unwrap()
}

fn is_settled(state: &State) -> bool {
    state.entries.values().all(|entry| {
        entry.symbols.complete && entry.diagnostics.as_ref().is_none_or(|work| work.complete)
    })
}

#[tokio::test(flavor = "multi_thread")]
async fn 작업_스레드는_보이는_ts_js_문서에만_심볼과_진단을_주고_편집과_세션_소유와_종료를_따른다() {
    let _turn = EngineTurn::holding(ENGINE_TESTS.lock().await);
    let tasks = TaskSupervisor::new(tokio::runtime::Handle::current());
    let mut store = store();
    let (typescript, typescript_view) = open(&mut store, BROKEN, "typescript");
    let (javascript, _) = open(&mut store, "function f(a: number) {}\n", "javascript");
    let (react, _) = open(&mut store, "const a = <div/>;\n", "typescriptreact");
    let hidden = store
        .open_untitled(TabId::new(), "const hidden = ;", "typescript".into())
        .unwrap();
    let mut state = State::default();
    let none = HashSet::new();
    assert_eq!(tasks.tracked_count(), 0);
    let update = settle(&mut state, &store, &tasks, &none, is_settled).await;
    assert_eq!(
        state.symbol_documents(),
        HashSet::from([typescript, javascript])
    );
    assert_eq!(state.diagnostic_documents(), state.symbol_documents());
    assert!(!state.symbol_documents().contains(&react));
    assert!(!state.symbol_documents().contains(&hidden));
    assert_eq!(tasks.tracked_count(), 1);
    let symbols = update
        .symbols
        .iter()
        .find(|(snapshot, _)| snapshot.id == typescript)
        .unwrap()
        .1
        .as_ref()
        .unwrap();
    assert_eq!(
        symbols
            .symbols()
            .iter()
            .map(|symbol| (symbol.name.as_str(), symbol.container_label.as_str()))
            .collect::<Vec<_>>(),
        [("Kept", ""), ("method", "Kept"), ("x", "")]
    );
    let markers = update
        .diagnostics
        .iter()
        .find(|(snapshot, _)| snapshot.id == typescript)
        .unwrap()
        .1
        .as_ref()
        .unwrap();
    assert_eq!(
        markers
            .iter()
            .map(|marker| (marker.message.text.as_str(), marker.message.code.as_deref()))
            .collect::<Vec<_>>(),
        [("Expression expected.", Some("1109"))]
    );
    let javascript_markers = update
        .diagnostics
        .iter()
        .find(|(snapshot, _)| snapshot.id == javascript)
        .unwrap()
        .1
        .as_ref()
        .unwrap();
    assert_eq!(
        javascript_markers
            .iter()
            .map(|marker| marker.message.code.as_deref())
            .collect::<Vec<_>>(),
        [Some("8010")]
    );

    let edited = Instant::now();
    store
        .apply(
            typescript,
            Transaction {
                revision: 0,
                edits: vec![Edit {
                    bytes: 0..BROKEN.len(),
                    text: FIXED.into(),
                }],
                group: UndoGroup(1),
                origin: Some(typescript_view),
                selection_after: None,
            },
        )
        .unwrap();
    let update = settle(&mut state, &store, &tasks, &none, is_settled).await;
    assert!(edited.elapsed() >= DEBOUNCE);
    assert!(update.symbols.iter().any(|(snapshot, result)| {
        snapshot.id == typescript && result.as_ref().is_ok_and(|model| model.describes(snapshot))
    }));
    assert!(update.diagnostics.iter().any(|(snapshot, result)| {
        snapshot.id == typescript && result.as_ref().is_ok_and(Vec::is_empty)
    }));

    let session = HashSet::from([String::from("typescriptreact")]);
    settle(&mut state, &store, &tasks, &session, is_settled).await;
    assert_eq!(state.symbol_documents(), HashSet::from([javascript]));
    let update = settle(&mut state, &store, &tasks, &none, is_settled).await;
    assert_eq!(
        state.symbol_documents(),
        HashSet::from([typescript, javascript])
    );
    assert!(
        update
            .symbols
            .iter()
            .any(|(snapshot, result)| snapshot.id == typescript && result.is_ok())
    );

    state.clear();
    assert!(state.symbol_documents().is_empty());
    tokio::time::timeout(DEADLINE, async {
        while tasks.tracked_count() != 0 {
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn 차례_없이_내장_엔진을_띄우려는_검사는_엔진을_띄우기_전에_실패한다() {
    let tasks = TaskSupervisor::new(tokio::runtime::Handle::current());
    let mut store = store();
    open(&mut store, BROKEN, "typescript");
    let mut state = State::default();
    let started = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        state.tick(
            &store,
            &tasks,
            &Context::default(),
            &HashSet::new(),
            Instant::now(),
        )
    }));
    let message = started
        .err()
        .and_then(|panic| panic.downcast::<String>().ok())
        .unwrap();
    assert!(message.starts_with(ENGINE_TURN_MISSING), "{message}");
    assert_eq!(tasks.tracked_count(), 0);
}

#[test]
fn 측정_엔진_시작과_첫_요청의_시간과_메모리() {
    let _turn = exclusive_engine_test();
    let report = on_service_thread(|| {
        let before = memory();
        let started = Instant::now();
        let services = decompress(SERVICES).unwrap();
        let libraries = decompress(LIBRARIES).unwrap();
        let decompressed = started.elapsed();
        let context = javascript_core::Context::new().unwrap();
        let step = Instant::now();
        assert_eq!(context.evaluate(&services).unwrap(), "undefined");
        let services_evaluated = step.elapsed();
        let step = Instant::now();
        context.evaluate(&libraries).unwrap();
        let libraries_evaluated = step.elapsed();
        drop(context);
        let step = Instant::now();
        let mut engine = Engine::start().unwrap();
        let engine_started = step.elapsed();
        let mut store = store();
        let text = TYPESCRIPT_SERVICE_CASES[1].3;
        let (document, _) = open(&mut store, text, "typescript");
        let snapshot = store.documents().snapshot(document).unwrap();
        let step = Instant::now();
        engine
            .symbols(&request(
                Language::TypeScript,
                "file:///m.ts",
                snapshot.clone(),
            ))
            .unwrap();
        let first_symbols = step.elapsed();
        let step = Instant::now();
        engine
            .diagnostics(&request(
                Language::TypeScript,
                "file:///m.ts",
                snapshot.clone(),
            ))
            .unwrap();
        let first_diagnostics = step.elapsed();
        let step = Instant::now();
        engine
            .diagnostics(&request(Language::TypeScript, "file:///m.ts", snapshot))
            .unwrap();
        let next_diagnostics = step.elapsed();
        let after = memory();
        format!(
            "gzip {} + {} bytes; decompress {decompressed:?}; evaluate services {services_evaluated:?}, lib {libraries_evaluated:?}; engine start {engine_started:?}; first symbols {first_symbols:?}; first diagnostics {first_diagnostics:?}; next diagnostics {next_diagnostics:?}; resident +{:.1} MiB; footprint +{:.1} MiB",
            SERVICES.len(),
            LIBRARIES.len(),
            after.0.saturating_sub(before.0) as f64 / BYTES_PER_MEBIBYTE,
            after.1.saturating_sub(before.1) as f64 / BYTES_PER_MEBIBYTE,
        )
    });
    println!("{report}");
}
