use std::ops::Range;
use std::path::PathBuf;

use taide_model::file::{EditorConfigOptions, FileSizeTier, LARGE_FILE_BYTES, OpenedFile};
use taide_native_editor::document::{DocumentId, Edit, UndoGroup};
use taide_native_editor::semantic_tokens::{
    DeltaEdit, Failure, Layer, Limits, Target, Token, apply_delta, decode, target,
};
use taide_native_editor::store::{EditorLimits, EditorStore, Transaction};

const DOCUMENT_COUNT: usize = 2;
const VIEW_COUNT: usize = 2;
const HISTORY_COUNT: usize = 8;
const SYNTHETIC_PATH: &str = "/synthetic/main.rs";
const LIMITS: Limits = Limits { max_tokens: 64 };
const PROGRAM: &str = "fn main() {\n    let value = 1;\n}";
const STATEMENT: &str = "let value = 1;";
const VALUE: Range<usize> = 4..9;

fn store() -> EditorStore {
    EditorStore::new(EditorLimits {
        max_documents: DOCUMENT_COUNT,
        max_views: VIEW_COUNT,
        max_undo_groups: HISTORY_COUNT,
        max_document_bytes: LARGE_FILE_BYTES as usize,
    })
    .unwrap()
}

fn open(store: &mut EditorStore, content: &str) -> DocumentId {
    store
        .open_file(
            PathBuf::from(SYNTHETIC_PATH),
            OpenedFile {
                path: SYNTHETIC_PATH.into(),
                content: content.into(),
                language_id: "rust".into(),
                byte_size: content.len().try_into().unwrap(),
                line_count: content.lines().count().try_into().unwrap(),
                tier: FileSizeTier::Normal,
                read_only: false,
                encoding_lossy: false,
                modified_ms: 1.0,
                editor_config: EditorConfigOptions::default(),
            },
        )
        .unwrap()
}

fn decoded(content: &str, data: &[u32], legend: &[Option<Target>]) -> Result<Layer, Failure> {
    let mut store = store();
    let document = open(&mut store, content);
    decode(
        data,
        legend,
        &store.documents().snapshot(document).unwrap(),
        LIMITS,
    )
}

fn ranges(layer: &Layer) -> Vec<Range<usize>> {
    layer
        .tokens()
        .iter()
        .map(|token| token.bytes.clone())
        .collect()
}

fn single_token(bytes: Range<usize>) -> [Range<usize>; 1] {
    [bytes]
}

fn edited(edits: Vec<(Range<usize>, &str)>) -> (Vec<Range<usize>>, String) {
    let mut store = store();
    let document = open(&mut store, STATEMENT);
    let snapshot = store.documents().snapshot(document).unwrap();
    let layer = Layer::new(
        document,
        snapshot.revision,
        vec![Token {
            bytes: VALUE,
            target: Target::Variable,
        }],
    );
    store
        .apply_separate(
            document,
            Transaction {
                revision: snapshot.revision,
                edits: edits
                    .into_iter()
                    .map(|(bytes, text)| Edit {
                        bytes,
                        text: text.into(),
                    })
                    .collect(),
                group: UndoGroup(0),
                origin: None,
                selection_after: None,
            },
        )
        .unwrap();
    let current = store.documents().snapshot(document).unwrap();
    let tracked = layer
        .tracking(
            store.changes_since(document, snapshot.revision).unwrap(),
            &current.rope,
        )
        .unwrap();
    assert_eq!(tracked.revision(), current.revision);
    (ranges(&tracked), current.rope.to_string())
}

#[test]
fn 상대_인코딩을_줄과_utf16_열에서_바이트_범위로_복원한다() {
    let layer = decoded(
        PROGRAM,
        &[0, 3, 4, 0, 0, 1, 8, 5, 1, 0],
        &[Some(Target::Function), Some(Target::Variable)],
    )
    .unwrap();
    assert_eq!(ranges(&layer), [3..7, 20..25]);
    assert_eq!(&PROGRAM[20..25], "value");
    assert_eq!(layer.tokens()[1].target, Target::Variable);
    assert_eq!(layer.target_at(4), Some(Target::Function));
    assert_eq!(layer.target_at(8), None);
    assert!(decoded(PROGRAM, &[], &[]).unwrap().tokens().is_empty());
}

#[test]
fn 대응_없는_타입은_버리되_다음_토큰의_위치는_서버_스트림_기준을_유지한다() {
    let layer = decoded(
        PROGRAM,
        &[0, 0, 2, 0, 0, 0, 3, 4, 1, 0],
        &[None, Some(Target::Function)],
    )
    .unwrap();
    assert_eq!(ranges(&layer), single_token(3..7));
}

#[test]
fn 서버_타입_이름은_정확히_일치할_때만_대응하고_prototype_이름은_버린다() {
    assert_eq!(target("struct"), Some(Target::Class));
    assert_eq!(target("builtinType"), Some(Target::Type));
    assert_eq!(target("lifetime"), Some(Target::Storage));
    assert_eq!(target("macroBang"), Some(Target::Function));
    assert_eq!(target("enumMember"), Some(Target::Constant));
    assert_eq!(target("invalidEscapeSequence"), Some(Target::Invalid));
    for name in [
        "constructor",
        "toString",
        "unresolvedReference",
        "unknown",
        "Function",
    ] {
        assert_eq!(target(name), None, "{name}");
    }
    assert_eq!(Target::ALL.len(), 21);
    assert_eq!(Target::ALL[20].name(), "punctuation");
    assert!(
        Target::ALL
            .iter()
            .enumerate()
            .all(|(index, target)| target.index() == index)
    );
}

#[test]
fn 길이_0과_같은_줄의_겹친_토큰은_버리고_줄_끝을_넘는_길이는_자른다() {
    let layer = decoded(
        "abcdefghij\nxy",
        &[
            0, 0, 4, 0, 0, 0, 2, 3, 0, 0, 0, 2, 2, 0, 0, 0, 2, 0, 0, 0, 0, 1, 2, 0, 0, 1, 1, 9, 0,
            0,
        ],
        &[Some(Target::Keyword)],
    )
    .unwrap();
    assert_eq!(ranges(&layer), [0..4, 4..6, 7..9, 12..13]);
}

#[test]
fn 비bmp_문자_뒤의_utf16_위치를_바이트로_바꾼다() {
    let layer = decoded("a\u{1F600}b", &[0, 3, 1, 0, 0], &[Some(Target::String)]).unwrap();
    assert_eq!(ranges(&layer), single_token(5..6));
}

#[test]
fn 토큰_수_상한과_5의_배수가_아닌_데이터는_실패한다() {
    let data = [0; 5 * (LIMITS.max_tokens + 1)];
    assert_eq!(
        decoded(PROGRAM, &data, &[Some(Target::Keyword)]).unwrap_err(),
        Failure::Capacity
    );
    assert_eq!(
        decoded(PROGRAM, &[0, 0, 1], &[Some(Target::Keyword)]).unwrap_err(),
        Failure::Malformed
    );
}

#[test]
fn delta_편집은_원래_배열_기준_위치로_역순_적용하고_범위_밖은_실패한다() {
    let base = [0, 0, 1, 0, 0, 1, 0, 1, 0, 0];
    let first = [9, 9, 9, 9, 9];
    let second = [7, 7, 7, 7, 7];
    assert_eq!(
        apply_delta(
            &base,
            &[
                DeltaEdit {
                    start: 0,
                    delete_count: 5,
                    data: &first,
                },
                DeltaEdit {
                    start: 5,
                    delete_count: 0,
                    data: &second,
                },
            ],
        )
        .unwrap(),
        [9, 9, 9, 9, 9, 7, 7, 7, 7, 7, 1, 0, 1, 0, 0]
    );
    assert_eq!(
        apply_delta(
            &base,
            &[DeltaEdit {
                start: 5,
                delete_count: 5,
                data: &[],
            }],
        )
        .unwrap(),
        [0, 0, 1, 0, 0]
    );
    assert_eq!(
        apply_delta(
            &base,
            &[DeltaEdit {
                start: 8,
                delete_count: 5,
                data: &[],
            }],
        )
        .unwrap_err(),
        Failure::InvalidEdit
    );
    assert_eq!(
        apply_delta(
            &base,
            &[DeltaEdit {
                start: 0,
                delete_count: 1,
                data: &[],
            }],
        )
        .unwrap_err(),
        Failure::InvalidEdit
    );
}

#[test]
fn 입력은_토큰_앞이면_밀고_안이면_늘리며_줄바꿈이면_자른다() {
    assert_eq!(edited(vec![(0..0, "x")]).0, single_token(5..10));
    assert_eq!(edited(vec![(6..6, "ZZ")]).0, single_token(4..11));
    assert_eq!(edited(vec![(6..6, "\n")]).0, single_token(4..6));
    assert_eq!(edited(vec![(10..10, "x")]).0, [VALUE]);
}

#[test]
fn 토큰_끝에_단어_문자_하나를_넣으면_늘고_시작에_넣으면_그대로다() {
    assert_eq!(edited(vec![(9..9, "s")]).0, single_token(4..10));
    assert_eq!(edited(vec![(9..9, "!")]).0, [VALUE]);
    assert_eq!(edited(vec![(9..9, "st")]).0, [VALUE]);
    assert_eq!(edited(vec![(4..4, "x")]).0, [VALUE]);
    assert_eq!(edited(vec![(4..4, " ")]).0, single_token(5..10));
}

#[test]
fn 삭제는_겹친_만큼_줄이고_토큰을_덮으면_지운다() {
    let (tokens, text) = edited(vec![(2..6, "")]);
    assert_eq!(tokens, single_token(2..5));
    assert_eq!(&text[2..5], "lue");
    assert_eq!(edited(vec![(6..12, "")]).0, single_token(4..6));
    assert_eq!(edited(vec![(5..7, "")]).0, single_token(4..7));
    assert_eq!(edited(vec![(4..6, "")]).0, single_token(4..7));
    assert!(edited(vec![(3..10, "")]).0.is_empty());
    assert_eq!(edited(vec![(0..2, "")]).0, single_token(2..7));
    assert_eq!(edited(vec![(5..7, "AB")]).0, single_token(4..9));
}

#[test]
fn 한_transaction의_여러_편집은_원래_위치_기준으로_옮긴다() {
    let (tokens, text) = edited(vec![(0..0, "pub "), (13..13, " ")]);
    assert_eq!(tokens, single_token(8..13));
    assert_eq!(&text[8..13], "value");
}

#[test]
fn 다른_revision에서_시작했거나_저널이_뒤처진_층은_따라가지_못한다() {
    let mut store = store();
    let document = open(&mut store, STATEMENT);
    let snapshot = store.documents().snapshot(document).unwrap();
    store
        .apply_separate(
            document,
            Transaction {
                revision: snapshot.revision,
                edits: vec![Edit {
                    bytes: 0..0,
                    text: "x".into(),
                }],
                group: UndoGroup(0),
                origin: None,
                selection_after: None,
            },
        )
        .unwrap();
    let current = store.documents().snapshot(document).unwrap();
    let mismatched = Layer::new(document, current.revision + 1, Vec::new());
    assert!(
        mismatched
            .tracking(
                store.changes_since(document, snapshot.revision).unwrap(),
                &current.rope,
            )
            .is_none()
    );
    let lagged = Layer::new(document, current.revision + 1, Vec::new());
    assert!(
        lagged
            .tracking(
                store.changes_since(document, current.revision + 1).unwrap(),
                &current.rope,
            )
            .is_none()
    );
    let fresh = Layer::new(document, current.revision, Vec::new());
    assert_ne!(fresh.generation(), lagged.generation());
}
