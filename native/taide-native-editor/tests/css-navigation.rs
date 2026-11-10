use taide_native_editor::css_navigation::{self, HighlightKind, Navigation};
use taide_native_editor::css_parser;
use taide_native_editor::css_scanner::Dialect;
use taide_native_editor::document::EditorError;

include!("fixtures/css-navigation-oracle.rs");

const LIMITS: css_navigation::Limits = css_navigation::Limits {
    parser: css_parser::Limits {
        max_bytes: 1 << 20,
        max_scans: 1 << 20,
        max_nodes: 1 << 20,
        max_depth: 128,
    },
    max_results: 1 << 20,
};

fn describe(input: &str, navigation: &Navigation, offset: usize) -> Option<String> {
    let definition = navigation.definition(offset).unwrap();
    let highlights = navigation.highlights(offset).unwrap();
    if definition.is_none() && highlights.is_empty() {
        return None;
    }
    let definition = definition.map_or_else(
        || "-".to_owned(),
        |range| format!("{}..{}", range.start, range.end),
    );
    let highlights = highlights
        .iter()
        .map(|highlight| {
            let kind = match highlight.kind {
                HighlightKind::Read => "R",
                HighlightKind::Write => "W",
            };
            format!("{}..{}{kind}", highlight.bytes.start, highlight.bytes.end)
        })
        .collect::<Vec<_>>()
        .join(",");
    assert!(input.is_char_boundary(offset));
    Some(format!("{offset}:{definition}|{highlights}"))
}

#[test]
fn css_정의와_문서_하이라이트는_원본_language_service의_모든_위치_결과와_같다() {
    for (dialect, input, expected) in NAVIGATION_CASES {
        let navigation = Navigation::new(input, *dialect, LIMITS).unwrap();
        let actual = (0..=input.len())
            .filter(|offset| input.is_char_boundary(*offset))
            .filter_map(|offset| describe(input, &navigation, offset))
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(actual, *expected, "{dialect:?} {input:?}");
    }
}

#[test]
fn css_탐색은_문자_경계가_아닌_위치와_결과_상한을_거절한다() {
    let input = ".é { } .é:hover { }";
    let navigation = Navigation::new(input, Dialect::Css, LIMITS).unwrap();
    assert_eq!(
        navigation.highlights(2).err(),
        Some(EditorError::InvalidBoundary)
    );
    assert_eq!(
        navigation.definition(input.len() + 1).err(),
        Some(EditorError::InvalidBoundary)
    );
    assert_eq!(navigation.highlights(1).unwrap().len(), 2);
    let limited = Navigation::new(
        input,
        Dialect::Css,
        css_navigation::Limits {
            max_results: 1,
            ..LIMITS
        },
    )
    .unwrap();
    assert_eq!(limited.highlights(1).err(), Some(EditorError::Capacity));
}
