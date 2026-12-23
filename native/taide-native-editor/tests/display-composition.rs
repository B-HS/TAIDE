use taide_model::ids::TabId;
use taide_native_editor::display_map::{
    ColorSwatch, ComposedText, DisplayMap, JoinedTail, WrapSettings, WrappingIndent, joined_lines,
};
use taide_native_editor::document::{DocumentSnapshot, EditorError};
use taide_native_editor::inlay_hints::{DEFAULT_MAXIMUM_LENGTH, Hint, Kind};
use taide_native_editor::store::{EditorLimits, EditorStore};

const BYTE_LIMIT: usize = 4096;
const HISTORY_LIMIT: usize = 8;
const WRAP_COLUMN: u32 = 6;
const TAB_SIZE: u32 = 4;
const FULL_WIDTH_COLUMNS: f64 = 2.0;

fn document(text: &str) -> DocumentSnapshot {
    let mut store = EditorStore::new(EditorLimits {
        max_documents: 1,
        max_views: 1,
        max_undo_groups: HISTORY_LIMIT,
        max_document_bytes: BYTE_LIMIT,
    })
    .unwrap();
    let id = store
        .open_untitled(TabId::new(), text, "rust".into())
        .unwrap();
    store.documents().snapshot(id).unwrap()
}

fn composed(replace: std::ops::Range<usize>, text: &str) -> ComposedText {
    ComposedText {
        replace,
        text: text.into(),
    }
}

fn compose(document: &DocumentSnapshot, map: &mut DisplayMap, compositions: &[ComposedText]) {
    map.set_hidden_lines(&joined_lines(document, compositions));
    map.set_compositions(document, compositions).unwrap();
}

fn rows(document: &DocumentSnapshot, map: &DisplayMap) -> Vec<String> {
    (0..map.row_count())
        .map(|row| {
            map.row_projection(row).map_or_else(
                || {
                    document
                        .rope
                        .byte_slice(map.segment(document, row).bytes)
                        .to_string()
                },
                |row| row.text.clone(),
            )
        })
        .collect()
}

fn wrap() -> WrapSettings {
    WrapSettings {
        wrap_column: WRAP_COLUMN,
        tab_size: TAB_SIZE,
        full_width_columns: FULL_WIDTH_COLUMNS,
        wrapping_indent: WrappingIndent::Same,
    }
}

#[test]
fn 조합_글자는_문서를_바꾸지_않고_줄_안에_끼어들어_뒤_글자를_밀어낸다() {
    let document = document("ab\ncd");
    let mut map = DisplayMap::build(&document, None);
    compose(
        &document,
        &mut map,
        &[composed(1..1, "한"), composed(4..4, "한")],
    );
    assert_eq!(rows(&document, &map), ["a한b", "c한d"]);
    let row = map.row_projection(0).unwrap();
    assert_eq!(
        row.units
            .iter()
            .map(|unit| (unit.source_byte, unit.composed, unit.injected))
            .collect::<Vec<_>>(),
        [
            (0, false, false),
            (1, true, true),
            (1, false, false),
            (2, false, false)
        ]
    );
    assert_eq!(document.rope.to_string(), "ab\ncd");
    compose(&document, &mut map, &[]);
    assert_eq!(rows(&document, &map), ["ab", "cd"]);
    assert!(map.row_projection(0).is_none());
}

#[test]
fn 선택을_덮어쓰는_조합은_선택한_글자를_감추고_여러_줄이면_앞뒤_줄을_한_줄로_잇는다() {
    let document = document("abcd\nmid\nefgh\ntail");
    let mut map = DisplayMap::build(&document, None);
    compose(&document, &mut map, &[composed(1..3, "한")]);
    assert_eq!(rows(&document, &map), ["a한d", "mid", "efgh", "tail"]);
    compose(&document, &mut map, &[composed(2..11, "한")]);
    assert_eq!(rows(&document, &map), ["ab한gh", "tail"]);
    assert_eq!(map.segment(&document, 0).line, 0);
    assert_eq!(map.segment(&document, 0).bytes, 0..13);
    assert!(!map.segment(&document, 0).ends_folded);
    assert_eq!(
        map.joined_tails(0),
        [JoinedTail {
            line: 2,
            start_byte: 11
        }]
    );
    assert_eq!(
        [0, 1, 3].map(|line| map.joined_lines_before(line)),
        [0, 2, 2]
    );
    assert_eq!(
        [2, 6, 12, 14].map(|byte| map.row_of_byte(&document, byte)),
        [0, 0, 0, 1]
    );
    compose(
        &document,
        &mut map,
        &[composed(3..6, "가"), composed(7..10, "나")],
    );
    assert_eq!(rows(&document, &map), ["abc가i나fgh", "tail"]);
    compose(&document, &mut map, &[composed(2..11, "")]);
    assert_eq!(rows(&document, &map), ["abgh", "tail"]);
}

#[test]
fn 접힌_줄을_머리로_둔_줄의_조합은_접힘을_유지하고_이어진_줄은_접힌_것으로_보지_않는다() {
    let document = document("ab\ncd\nhidden\ntail");
    let folded = 2..3;
    let mut map = DisplayMap::build(&document, None);
    map.set_hidden_lines(std::slice::from_ref(&folded));
    map.set_compositions(&document, &[composed(4..4, "한")])
        .unwrap();
    assert_eq!(rows(&document, &map), ["ab", "c한d", "tail"]);
    assert!(map.segment(&document, 1).ends_folded);
    assert!(!map.segment(&document, 0).ends_folded);
    let compositions = [composed(1..4, "한")];
    let mut hidden = joined_lines(&document, &compositions);
    hidden.push(folded);
    map.set_hidden_lines(&hidden);
    map.set_compositions(&document, &compositions).unwrap();
    assert_eq!(rows(&document, &map), ["a한d", "tail"]);
    assert!(map.segment(&document, 0).ends_folded);
}

#[test]
fn 감긴_줄의_조합은_글자가_놓인_행을_캐럿의_행으로_돌려주고_줄을_다시_나눈다() {
    let document = document("abcdefghij");
    let mut map = DisplayMap::build(&document, Some(wrap()));
    assert_eq!(rows(&document, &map), ["abcdef", "ghij"]);
    compose(&document, &mut map, &[composed(6..6, "한")]);
    assert_eq!(rows(&document, &map), ["abcdef", "한ghij"]);
    assert_eq!(map.row_of_byte(&document, 6), 1);
    compose(&document, &mut map, &[composed(5..5, "한")]);
    assert_eq!(rows(&document, &map), ["abcde", "한fghi", "j"]);
    assert_eq!(map.row_of_byte(&document, 5), 1);
    assert_eq!(map.row_count(), 3);
}

#[test]
fn 조합은_같은_자리의_힌트_뒤에_오고_감춘_범위의_힌트와_색_견본은_보이지_않는다() {
    let document = document("abcd");
    let hint = |byte: usize| Hint {
        byte,
        label: "h".into(),
        kind: Some(Kind::Type),
        tooltip: None,
        padding_left: false,
        padding_right: false,
    };
    let mut map = DisplayMap::build(&document, None);
    map.set_inlay_hints(&document, &[hint(1), hint(2)], DEFAULT_MAXIMUM_LENGTH)
        .unwrap();
    map.set_color_swatches(
        &document,
        &[ColorSwatch {
            byte: 1,
            color: [1, 2, 3, 4],
        }],
    )
    .unwrap();
    map.set_compositions(&document, &[composed(1..3, "한")])
        .unwrap();
    assert_eq!(rows(&document, &map), ["ah한d"]);
}

#[test]
fn 겹치거나_글자_중간에서_시작하는_조합은_거절한다() {
    let document = document("a한b");
    let mut map = DisplayMap::build(&document, None);
    for compositions in [
        vec![composed(2..2, "x")],
        vec![composed(0..4, "x"), composed(1..1, "y")],
    ] {
        assert_eq!(
            map.set_compositions(&document, &compositions),
            Err(EditorError::InvalidBoundary)
        );
    }
}
