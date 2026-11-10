use std::collections::BTreeSet;
use std::ops::Range;

use ropey::Rope;
use taide_native_editor::unicode_highlight::{
    Highlighter, MAX_RESULT_LENGTH, Options, Reason, ambiguous_locales,
    might_contain_non_basic_ascii,
};

struct UnicodeCase {
    name: &'static str,
    text: &'static str,
    non_basic_ascii: bool,
    ambiguous_characters: bool,
    invisible_characters: bool,
    allowed_code_points: &'static [u32],
    allowed_locales: &'static [&'static str],
    ranges: &'static [(usize, usize, usize)],
    has_more: bool,
    ambiguous_count: usize,
    invisible_count: usize,
    non_basic_ascii_count: usize,
}

include!("fixtures/unicode-highlight-oracle.rs");

const OS_LOCALE: &str = "ko-KR";

fn default_word(text: &str, byte: usize) -> Option<Range<usize>> {
    let is_separator = |character: char| {
        character.is_whitespace() || "`~!@#$%^&*()-=+[{]}\\|;:'\",.<>/?".contains(character)
    };
    let start = text[..byte]
        .char_indices()
        .rev()
        .take_while(|(_, character)| !is_separator(*character))
        .last()
        .map_or(byte, |(index, _)| index);
    let end = text[byte..]
        .char_indices()
        .find(|(_, character)| is_separator(*character))
        .map_or(text.len(), |(index, _)| byte + index);
    (start < end).then_some(start..end)
}

fn utf16_ranges(rope: &Rope, ranges: &[Range<usize>]) -> Vec<(usize, usize, usize)> {
    ranges
        .iter()
        .map(|range| {
            let line = rope.byte_to_line(range.start);
            let line_start = rope.line_to_byte(line);
            let column = |byte: usize| {
                rope.byte_slice(line_start..byte)
                    .chars()
                    .map(char::len_utf16)
                    .sum::<usize>()
            };
            (line, column(range.start), column(range.end))
        })
        .collect()
}

fn options(case: &UnicodeCase) -> Options {
    Options {
        non_basic_ascii: case.non_basic_ascii,
        ambiguous_characters: case.ambiguous_characters,
        invisible_characters: case.invisible_characters,
        allowed_code_points: case.allowed_code_points.iter().copied().collect(),
        allowed_locales: case
            .allowed_locales
            .iter()
            .map(|locale| (*locale).to_owned())
            .collect(),
        ..Options::standalone(OS_LOCALE)
    }
}

#[test]
fn 원본_계산과_같은_범위_개수_상한을_돌려준다() {
    for case in UNICODE_CASES {
        let rope = Rope::from_str(case.text);
        let highlights = Highlighter::new(options(case)).compute(&rope, &default_word);
        assert_eq!(
            utf16_ranges(&rope, &highlights.ranges),
            case.ranges,
            "{}",
            case.name
        );
        assert_eq!(highlights.has_more, case.has_more, "{}", case.name);
        assert_eq!(
            (
                highlights.ambiguous_count,
                highlights.invisible_count,
                highlights.non_basic_ascii_count
            ),
            (
                case.ambiguous_count,
                case.invisible_count,
                case.non_basic_ascii_count
            ),
            "{}",
            case.name
        );
    }
}

#[test]
fn 상한을_넘으면_천개에서_멈추고_더있음을_표시한다() {
    let limit = UNICODE_CASES
        .iter()
        .find(|case| case.name == "limit")
        .unwrap();
    let highlights =
        Highlighter::new(options(limit)).compute(&Rope::from_str(limit.text), &default_word);
    assert_eq!(highlights.ranges.len(), MAX_RESULT_LENGTH);
    assert!(highlights.has_more);
}

#[test]
fn 원본_hover_이유와_혼동_문자와_허용_locale을_돌려준다() {
    for (character, non_basic_ascii, kind, confusable, locales) in REASON_CASES {
        let character = character.chars().next().unwrap();
        let highlighter = Highlighter::new(Options {
            non_basic_ascii: *non_basic_ascii,
            ..Options::standalone(OS_LOCALE)
        });
        let actual = highlighter.reason(character);
        match (*kind, actual) {
            (
                "Ambiguous",
                Some(Reason::Ambiguous {
                    confusable_with,
                    not_ambiguous_in_locales,
                }),
            ) => {
                assert_eq!(u32::from(confusable_with), *confusable, "{character}");
                assert_eq!(not_ambiguous_in_locales, *locales, "{character}");
            }
            ("Invisible", Some(Reason::Invisible))
            | ("NonBasicAscii", Some(Reason::NonBasicAscii)) => {}
            (expected, actual) => panic!("{character}: {expected} != {actual:?}"),
        }
    }
    assert_eq!(ambiguous_locales().collect::<Vec<_>>(), AMBIGUOUS_LOCALES);
}

#[test]
fn ko_kr_locale은_표에_없어_default로_가고_ru는_키릴_문자를_허용한다() {
    let cyrillic = 'а';
    let korean = Highlighter::new(Options::standalone(OS_LOCALE));
    assert!(matches!(
        korean.reason(cyrillic),
        Some(Reason::Ambiguous { .. })
    ));
    let russian = Highlighter::new(Options {
        allowed_locales: vec!["ru".into()],
        ..Options::standalone(OS_LOCALE)
    });
    assert_eq!(russian.reason(cyrillic), None);
}

#[test]
fn 보조_평면_문자는_한_범위로_강조하고_허용_문자는_제외한다() {
    let text = "x\u{e0041}y";
    let rope = Rope::from_str(text);
    let highlighter = Highlighter::new(Options::standalone(OS_LOCALE));
    let highlights = highlighter.compute(&rope, &default_word);
    assert_eq!(highlights.ranges, vec![1..5]);
    let allowed = Highlighter::new(Options {
        allowed_code_points: BTreeSet::from([0xe0041]),
        ..Options::standalone(OS_LOCALE)
    });
    assert!(allowed.compute(&rope, &default_word).ranges.is_empty());
}

#[test]
fn 비기본_ascii가_없는_문서만_계산을_건너뛴다() {
    assert!(!might_contain_non_basic_ascii(&Rope::from_str(
        "a\tb\r\nc ~"
    )));
    assert!(might_contain_non_basic_ascii(&Rope::from_str("a\u{200b}")));
}
