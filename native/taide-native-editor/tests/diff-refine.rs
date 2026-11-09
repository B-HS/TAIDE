use taide_native_editor::diff_refine::{
    LineRange, RangeMapping, TextPosition, TextRange, refine, split_lines,
};

const REFERENCE: &str = include_str!("fixtures/diff-refine-reference.tsv");
const FIELDS: usize = 9;

fn unescape(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut characters = text.chars();
    while let Some(character) = characters.next() {
        if character != '\\' {
            result.push(character);
            continue;
        }
        match characters.next() {
            Some('n') => result.push('\n'),
            Some('t') => result.push('\t'),
            Some('r') => result.push('\r'),
            Some(other) => result.push(other),
            None => result.push('\\'),
        }
    }
    result
}

fn number(text: &str) -> u32 {
    text.parse().unwrap()
}

fn position(text: &str) -> TextPosition {
    let (line, column) = text.split_once(':').unwrap();
    TextPosition {
        line: number(line),
        column: number(column),
    }
}

fn span(text: &str) -> TextRange {
    let (start, end) = text.split_once('-').unwrap();
    TextRange {
        start: position(start),
        end: position(end),
    }
}

fn mapping(text: &str) -> RangeMapping {
    let (original, modified) = text.split_once('>').unwrap();
    RangeMapping {
        original: span(original),
        modified: span(modified),
    }
}

#[test]
fn refine는_monaco_refine_diff_기준_자료와_같은_문자_범위를_낸다() {
    let mut failures = Vec::new();
    let mut cases = 0;
    for row in REFERENCE.lines() {
        let fields = row.split('\t').collect::<Vec<_>>();
        assert_eq!(fields.len(), FIELDS, "{row}");
        let original = unescape(fields[2]);
        let modified = unescape(fields[3]);
        let original_lines = original.split('\n').collect::<Vec<_>>();
        let modified_lines = modified.split('\n').collect::<Vec<_>>();
        let ranges = (
            LineRange {
                start: number(fields[4]),
                end_exclusive: number(fields[5]),
            },
            LineRange {
                start: number(fields[6]),
                end_exclusive: number(fields[7]),
            },
        );
        let refined = refine(
            &original_lines,
            &modified_lines,
            ranges,
            fields[1] == "1",
            &mut || true,
        );
        let expected = fields[8]
            .split(' ')
            .filter(|item| !item.is_empty())
            .map(mapping)
            .collect::<Vec<_>>();
        assert!(!refined.hit_timeout, "{}", fields[0]);
        if refined.mappings != expected {
            failures.push(format!(
                "{}: expected {expected:?}, got {:?}",
                fields[0], refined.mappings
            ));
        }
        cases += 1;
    }
    assert!(cases > 0);
    assert!(
        failures.is_empty(),
        "{} of {cases} cases differ:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn 계산_예산이_끝나면_범위_전체를_한_변경으로_보고_시간_초과를_알린다() {
    let refined = refine(
        &["const value = 1;"],
        &["const total = 2;"],
        (
            LineRange {
                start: 1,
                end_exclusive: 2,
            },
            LineRange {
                start: 1,
                end_exclusive: 2,
            },
        ),
        true,
        &mut || false,
    );
    assert!(refined.hit_timeout);
    assert_eq!(
        refined.mappings,
        vec![RangeMapping {
            original: span("1:1-1:17"),
            modified: span("1:1-1:17"),
        }]
    );
}

#[test]
fn 줄_나누기는_monaco_모델처럼_crlf_cr_lf를_모두_줄_끝으로_본다() {
    assert_eq!(split_lines("a\r\nb\rc\nd"), vec!["a", "b", "c", "d"]);
    assert_eq!(split_lines("a\n"), vec!["a", ""]);
    assert_eq!(split_lines(""), vec![""]);
}

#[test]
fn hunk_쪽_범위는_줄이_없으면_그_줄_뒤의_빈_범위다() {
    assert_eq!(
        LineRange::from_hunk_side(4, 0),
        LineRange {
            start: 5,
            end_exclusive: 5,
        }
    );
    assert_eq!(
        LineRange::from_hunk_side(4, 2),
        LineRange {
            start: 4,
            end_exclusive: 6,
        }
    );
}
