use taide_native_editor::diff_moves::{
    LineChange, LineMapping, MovedText, moved_lines, moved_texts,
};
use taide_native_editor::diff_refine::{LineRange, TextRange};

const REFERENCE: &str = include_str!("fixtures/diff-moves-reference.tsv");
const FIELDS: usize = 6;
const MOVED_CASE_MINIMUM: usize = 100;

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

fn line_range(text: &str) -> LineRange {
    let (start, end) = text.split_once(',').unwrap();
    LineRange {
        start: start.parse().unwrap(),
        end_exclusive: end.parse().unwrap(),
    }
}

fn mapping(text: &str) -> LineMapping {
    let (original, modified) = text.split_once(':').unwrap();
    LineMapping {
        original: line_range(original),
        modified: line_range(modified),
    }
}

fn format_range(range: LineRange) -> String {
    format!("{},{}", range.start, range.end_exclusive)
}

fn format_span(range: TextRange) -> String {
    format!(
        "{}:{}-{}:{}",
        range.start.line, range.start.column, range.end.line, range.end.column
    )
}

fn format_change(change: &LineChange) -> String {
    let inner = change
        .inner
        .iter()
        .map(|item| {
            format!(
                "{}>{}",
                format_span(item.original),
                format_span(item.modified)
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{}:{}={inner}",
        format_range(change.original),
        format_range(change.modified)
    )
}

fn format_move(moved: &MovedText) -> String {
    let changes = moved
        .changes
        .iter()
        .map(format_change)
        .collect::<Vec<_>>()
        .join(";");
    format!(
        "{}:{}|{changes}",
        format_range(moved.original),
        format_range(moved.modified)
    )
}

#[test]
fn moved_texts는_monaco_compute_moves_기준_자료와_같은_이동_블록과_내부_변경을_낸다() {
    let mut failures = Vec::new();
    let mut moved_cases = 0;
    for row in REFERENCE.lines() {
        let fields = row.split('\t').collect::<Vec<_>>();
        assert_eq!(fields.len(), FIELDS, "{row}");
        let original = unescape(fields[2]);
        let modified = unescape(fields[3]);
        let original_lines = original.split('\n').collect::<Vec<_>>();
        let modified_lines = modified.split('\n').collect::<Vec<_>>();
        let changes = fields[4]
            .split(' ')
            .filter(|item| !item.is_empty())
            .map(mapping)
            .collect::<Vec<_>>();
        let moves = moved_texts(
            &original_lines,
            &modified_lines,
            &changes,
            fields[1] == "1",
            &mut || true,
        );
        let actual = moves.iter().map(format_move).collect::<Vec<_>>().join(" ");
        if !fields[5].is_empty() {
            moved_cases += 1;
        }
        if actual != fields[5] {
            failures.push(format!(
                "{}\n  expected {}\n  actual   {actual}",
                fields[0], fields[5]
            ));
        }
    }
    assert!(
        moved_cases >= MOVED_CASE_MINIMUM,
        "only {moved_cases} cases move"
    );
    assert!(
        failures.is_empty(),
        "{} mismatches:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn 예산이_바닥나면_이동을_계산하지_않는다() {
    let original = [
        "one();",
        "function alpha() {",
        "  return 1 + 2 + 3;",
        "}",
        "two();",
    ];
    let modified = [
        "one();",
        "two();",
        "function alpha() {",
        "  return 1 + 2 + 3;",
        "}",
    ];
    let changes = [mapping("2,5:2,2"), mapping("6,6:3,6")];
    assert_eq!(
        moved_lines(&original, &modified, &changes, &mut || true).len(),
        1
    );
    assert!(moved_lines(&original, &modified, &changes, &mut || false).is_empty());
}

#[test]
fn 변경이_하나뿐이면_그_안에서_옮긴_블록도_같은_diff_안_이동이라_이동이_없다() {
    let original = [
        "start();",
        "function alpha(value) {",
        "    const total = value * 2;",
        "    return total + 1;",
        "middle_one();",
        "middle_two();",
        "end();",
    ];
    let modified = [
        "start();",
        "middle_one();",
        "middle_two();",
        "function alpha(value) {",
        "    const total = value * 2;",
        "    return total + 1;",
        "end();",
    ];
    let split = [mapping("2,5:2,2"), mapping("7,7:4,7")];
    assert_eq!(
        moved_texts(&original, &modified, &split, true, &mut || true).len(),
        1,
        "서로 다른 변경 사이의 이동"
    );
    let single = [mapping("2,7:2,7")];
    assert!(moved_lines(&original, &modified, &single, &mut || true).is_empty());
    assert!(moved_texts(&original, &modified, &single, true, &mut || true).is_empty());
}
