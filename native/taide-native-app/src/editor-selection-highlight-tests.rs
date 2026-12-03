use super::*;
use taide_model::ids::{PaneId, TabId};
use taide_model::theme::ResolvedTheme;
use taide_native_editor::cursor_commands::{CursorCommand, run_cursor_command};
use taide_native_editor::indent::IndentOptions;
use taide_native_editor::language_configuration::UntokenizedLines;
use taide_native_editor::line_commands::LineCommandContext;
use taide_native_editor::store::EditorLimits;
use taide_native_editor::view::ViewKey;

const LIMIT: usize = 4;
const BYTE_LIMIT: usize = 4096;
const TAB_SIZE: u32 = 4;
const CURSOR_CONTEXT: LineCommandContext<'static> = LineCommandContext {
    indent: IndentOptions {
        tab_size: TAB_SIZE,
        insert_spaces: true,
    },
    language: None,
    syntax: &UntokenizedLines,
    compare: None,
    transforms: None,
    word_rules: None,
};
const TEXT: &str = "foo bar foo bar\nFOO BAR foo barx";
const HALF_SELECTION_HIGHLIGHT: [u8; 4] = [0x12, 0x34, 0x56, 0x80];
const MINIMAP: [u8; 4] = [0xfe, 0xdc, 0xba, u8::MAX];

fn fixture(text: &str) -> (EditorStore, ViewId) {
    let mut store = EditorStore::new(EditorLimits {
        max_documents: LIMIT,
        max_views: LIMIT,
        max_undo_groups: LIMIT,
        max_document_bytes: BYTE_LIMIT,
    })
    .unwrap();
    let document = store
        .open_untitled(TabId::new(), text, "plaintext".into())
        .unwrap();
    let view = store
        .attach_view(
            ViewKey {
                window: "synthetic".into(),
                pane: PaneId::new(),
                tab: TabId::new(),
            },
            document,
        )
        .unwrap();
    (store, view)
}

fn select(store: &mut EditorStore, view: ViewId, ranges: &[Range<usize>]) {
    store
        .set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections: ranges
                    .iter()
                    .map(|range| Selection {
                        anchor: range.start,
                        head: range.end,
                    })
                    .collect(),
            },
            Default::default(),
            Vec::new(),
        )
        .unwrap();
}

fn colors() -> crate::editor_highlights::Colors {
    let theme = serde_json::from_value::<ResolvedTheme>(serde_json::json!({
        "id":"synthetic", "name":"synthetic", "type":"dark",
        "colors": {
            "editor.selectionHighlightBackground":"#123456",
            "minimap.selectionOccurrenceHighlight":"#fedcba",
        }, "syntax":{}, "terminal":{},
    }))
    .unwrap();
    crate::editor_highlights::Colors::from_theme(&theme).unwrap()
}

fn closed_find(options: &FindOptions) -> Find<'_> {
    Find {
        search: "",
        options,
        visible: false,
        focused: false,
    }
}

fn layer_kinds(layer: &DecorationLayer) -> Vec<(Range<usize>, DecorationKind)> {
    layer
        .items()
        .iter()
        .map(|item| (item.bytes.clone(), item.kind))
        .collect()
}

#[test]
fn 한줄_선택은_겹치지_않는_다른_발생만_반투명_배경과_공급자가_없을때_minimap_표시로_강조한다() {
    let (mut store, view) = fixture(TEXT);
    let mut state = State::default();
    let options = FindOptions::default();
    let foo_b = 0..5;
    select(&mut store, view, &[foo_b]);
    let layer = state
        .display(&store, view, closed_find(&options), false, colors())
        .unwrap();
    assert_eq!(
        state.ranges(view).unwrap(),
        &[8..13, 16..21, 24..29][..],
        "찾기 위젯의 대소문자 무시가 기본이므로 FOO BAR도 같은 발생입니다"
    );
    let kinds = layer_kinds(&layer);
    assert!(kinds.contains(&(
        8..13,
        DecorationKind::Inline(InlineStyle {
            background: Some(HALF_SELECTION_HIGHLIGHT),
            ..Default::default()
        })
    )));
    assert!(kinds.iter().any(|(bytes, kind)| {
        *bytes == (8..13)
            && matches!(kind, DecorationKind::Overview { lane: OverviewLane::Center, minimap: Some(color), .. } if *color == MINIMAP)
    }));
    let with_provider = state
        .display(&store, view, closed_find(&options), true, colors())
        .unwrap();
    assert!(
        layer_kinds(&with_provider)
            .iter()
            .all(|(_, kind)| matches!(kind, DecorationKind::Inline(_)))
    );
}

#[test]
fn 여러줄_빈선택_공백만_200자_초과_선택은_강조하지_않는다() {
    let long = format!("{} {}", "a".repeat(201), "a".repeat(201));
    let (mut store, view) = fixture(&format!("{TEXT}\n  \t x  \t\n{long}"));
    let mut state = State::default();
    let options = FindOptions::default();
    let whitespace_start = TEXT.len() + 1;
    let long_start = whitespace_start + "  \t x  \t\n".len();
    for selection in [
        0..20,
        4..4,
        whitespace_start..whitespace_start + 3,
        long_start..long_start + 201,
    ] {
        select(&mut store, view, std::slice::from_ref(&selection));
        assert!(
            state
                .display(&store, view, closed_find(&options), false, colors())
                .is_none(),
            "{selection:?}"
        );
    }
    let longest_highlighted = long_start..long_start + 200;
    select(&mut store, view, &[longest_highlighted]);
    assert_eq!(
        state
            .display(&store, view, closed_find(&options), false, colors())
            .map(|layer| layer.items().len()),
        Some(2)
    );
}

#[test]
fn 찾기_위젯이_같은_검색어와_옵션으로_열려있으면_강조하지_않고_정규식이면_강조한다() {
    let (mut store, view) = fixture(TEXT);
    let mut state = State::default();
    let foo_bar = 0..7;
    select(&mut store, view, &[foo_bar]);
    let options = FindOptions::default();
    let open = |search, options| Find {
        search,
        options,
        visible: true,
        focused: false,
    };
    assert!(
        state
            .display(&store, view, open("FOO BAR", &options), false, colors())
            .is_none()
    );
    let regex = FindOptions {
        is_regex: true,
        ..Default::default()
    };
    assert!(
        state
            .display(&store, view, open("foo bar", &regex), false, colors())
            .is_some()
    );
    let match_case = FindOptions {
        match_case: true,
        ..Default::default()
    };
    assert!(
        state
            .display(&store, view, open("foo bar", &match_case), false, colors())
            .is_none()
    );
    assert_eq!(state.ranges(view), Some(&[][..]));
    assert!(
        state
            .display(&store, view, open("FOO BAR", &match_case), false, colors())
            .is_some()
    );
    assert_eq!(state.ranges(view).unwrap(), &[8..15, 24..31][..]);
}

#[test]
fn 다중_선택은_같은_글자일때만_강조하고_선택과_같은_발생은_제외한다() {
    let (mut store, view) = fixture(TEXT);
    let mut state = State::default();
    let options = FindOptions::default();
    select(&mut store, view, &[0..3, 8..11]);
    assert!(
        state
            .display(&store, view, closed_find(&options), false, colors())
            .is_some()
    );
    assert_eq!(state.ranges(view).unwrap(), &[16..19, 24..27][..]);
    select(&mut store, view, &[0..3, 4..7]);
    assert!(
        state
            .display(&store, view, closed_find(&options), false, colors())
            .is_none()
    );
    select(&mut store, view, &[0..3, 12..12]);
    assert!(
        state
            .display(&store, view, closed_find(&options), false, colors())
            .is_none()
    );
}

#[test]
fn 찾기_위젯에_focus가_있으면_검색어가_찾을_글자가_되고_단어_단위_옵션을_따른다() {
    let (mut store, view) = fixture(TEXT);
    let mut state = State::default();
    let whole_word = FindOptions {
        whole_word: true,
        is_regex: true,
        ..Default::default()
    };
    let start_cursor = 0..0;
    select(&mut store, view, &[start_cursor]);
    let focused = Find {
        search: "bar",
        options: &whole_word,
        visible: true,
        focused: true,
    };
    assert!(
        state
            .display(&store, view, focused, false, colors())
            .is_some()
    );
    assert_eq!(state.ranges(view).unwrap(), &[4..7, 12..15, 20..23][..]);
}

#[test]
fn 빈_커서에서_시작한_다음_일치_추가_세션은_세션_글자를_단어_단위_대소문자_구분으로_강조한다() {
    let (mut store, view) = fixture(TEXT);
    let mut state = State::default();
    let options = FindOptions::default();
    let add_next = |store: &mut EditorStore| {
        run_cursor_command(store, view, CursorCommand::AddNextMatch, CURSOR_CONTEXT).unwrap();
    };
    let cursor_in_foo = 1..1;
    let second_line_foo = 24..27;
    select(&mut store, view, &[cursor_in_foo]);
    add_next(&mut store);
    assert!(
        state
            .display(&store, view, closed_find(&options), false, colors())
            .is_some()
    );
    assert_eq!(
        state.ranges(view).unwrap(),
        &[8..11, 24..27][..],
        "세션은 찾기 위젯 옵션과 달리 대소문자를 구분하므로 FOO는 제외합니다"
    );
    add_next(&mut store);
    state.display(&store, view, closed_find(&options), false, colors());
    assert_eq!(
        state.ranges(view).unwrap(),
        std::slice::from_ref(&second_line_foo),
        "두 번째 추가 뒤에도 세션이 남아 선택되지 않은 발생만 강조합니다"
    );
    let open = |search, options, focused| Find {
        search,
        options,
        visible: true,
        focused,
    };
    let session_options = FindOptions {
        match_case: true,
        whole_word: true,
        ..Default::default()
    };
    assert!(
        state
            .display(
                &store,
                view,
                open("foo", &session_options, false),
                false,
                colors()
            )
            .is_none()
    );
    assert!(
        state
            .display(&store, view, open("foo", &options, false), false, colors())
            .is_some()
    );
    assert_eq!(
        state.ranges(view).unwrap(),
        std::slice::from_ref(&second_line_foo)
    );
    let regex = FindOptions {
        is_regex: true,
        ..Default::default()
    };
    state.display(&store, view, open("bar", &regex, true), false, colors());
    assert_eq!(
        state.ranges(view).unwrap(),
        &[4..7, 12..15, 20..23, 28..31][..],
        "찾기 위젯에 focus가 있으면 Monaco처럼 세션 대신 찾기 검색어를 씁니다"
    );
    let cursor_in_bar = 5..5;
    let second_bar = 12..15;
    select(&mut store, view, &[cursor_in_bar]);
    add_next(&mut store);
    state.display(&store, view, closed_find(&options), false, colors());
    assert_eq!(
        state.ranges(view).unwrap(),
        std::slice::from_ref(&second_bar),
        "단어 단위라 barx, 대소문자 구분이라 BAR는 제외합니다"
    );
}
