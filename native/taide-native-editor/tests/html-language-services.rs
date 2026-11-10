use lsp_types::CompletionItemKind;
use taide_native_editor::document::EditorError;
use taide_native_editor::html_completion::{self, Documentation, Item};
use taide_native_editor::html_highlighting;
use taide_native_editor::html_hover::{self, Hover};
use taide_native_editor::html_parser;
use taide_native_editor::html_rename;

include!("fixtures/html-services-oracle.rs");

const PARSER_LIMITS: html_parser::Limits = html_parser::Limits {
    max_bytes: 1 << 20,
    max_tokens: 1 << 20,
    max_nodes: 1 << 20,
};
const COMPLETION_LIMITS: html_completion::Limits = html_completion::Limits {
    parser: PARSER_LIMITS,
    max_items: 1 << 16,
};
const FNV_OFFSET: u32 = 0x811c_9dc5;
const FNV_PRIME: u32 = 0x0100_0193;
const FIELD: &str = "\u{1}";
const ITEM: &str = "\u{2}";
const READ_HIGHLIGHT: u32 = 2;
const RENAME_NAME: &str = "section";
const KINDS: [(CompletionItemKind, u32); 5] = [
    (CompletionItemKind::FUNCTION, 3),
    (CompletionItemKind::PROPERTY, 10),
    (CompletionItemKind::UNIT, 11),
    (CompletionItemKind::VALUE, 12),
    (CompletionItemKind::KEYWORD, 14),
];

struct Fnv(u32);

impl Fnv {
    fn write(&mut self, text: &str) {
        for unit in text.encode_utf16() {
            self.0 = (self.0 ^ u32::from(unit)).wrapping_mul(FNV_PRIME);
        }
    }
}

fn hash(text: &str) -> String {
    let mut fnv = Fnv(FNV_OFFSET);
    fnv.write(text);
    format!("{:08x}", fnv.0)
}

fn fields(item: &Item) -> Vec<String> {
    let kind = KINDS
        .iter()
        .find(|(kind, _)| *kind == item.kind)
        .map(|(_, number)| *number)
        .unwrap();
    let documentation = match &item.documentation {
        None => "~".to_owned(),
        Some(Documentation::Plain(text)) => format!("P{text}"),
        Some(Documentation::Markdown(text)) => format!("M{text}"),
    };
    vec![
        item.label.clone(),
        kind.to_string(),
        documentation,
        item.filter_text.clone().unwrap_or_else(|| "~".to_owned()),
        item.insert_text.clone(),
        format!("{}..{}", item.range.start, item.range.end),
        if item.snippet { "1" } else { "0" }.to_owned(),
        item.command
            .as_ref()
            .map_or_else(|| "~".to_owned(), |command| command.command.clone()),
    ]
}

fn completion_line(input: &str, offset: usize) -> (String, Vec<Item>) {
    match html_completion::complete(input, offset, COMPLETION_LIMITS) {
        Err(EditorError::Refused) => (format!("{offset}:!"), Vec::new()),
        Err(error) => panic!("{error:?} at {offset} of {input:?}"),
        Ok(items) => {
            let mut fnv = Fnv(FNV_OFFSET);
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    fnv.write(ITEM);
                }
                fnv.write(&fields(item).join(FIELD));
            }
            (format!("{offset}:{}:{:08x}", items.len(), fnv.0), items)
        }
    }
}

fn boundaries(input: &str) -> impl Iterator<Item = usize> + '_ {
    (0..=input.len()).filter(|offset| input.is_char_boundary(*offset))
}

fn collapsed(input: &str, text: impl Fn(usize) -> String, hashed: bool) -> String {
    let mut lines = Vec::new();
    let mut previous = None::<String>;
    for offset in boundaries(input) {
        let value = text(offset);
        if previous.as_ref() != Some(&value) {
            let shown = if hashed && value != "-" {
                hash(&value)
            } else {
                value.clone()
            };
            lines.push(format!("{offset}:{shown}"));
        }
        previous = Some(value);
    }
    lines.join("\n")
}

fn hover_text(input: &str, offset: usize) -> String {
    match html_hover::hover(input, offset, PARSER_LIMITS).unwrap() {
        None => "-".to_owned(),
        Some(Hover { contents, range }) => format!("{}..{}|{contents}", range.start, range.end),
    }
}

fn highlight_text(input: &str, offset: usize) -> String {
    html_highlighting::document_highlights(input, offset, PARSER_LIMITS)
        .unwrap()
        .into_iter()
        .map(|range| format!("{}..{}/{READ_HIGHLIGHT}", range.start, range.end))
        .collect::<Vec<_>>()
        .join(",")
}

fn rename_text(input: &str, offset: usize) -> String {
    let edits = html_rename::rename_edits(input, offset, RENAME_NAME, PARSER_LIMITS).unwrap();
    if edits.is_empty() {
        return "-".to_owned();
    }
    edits
        .into_iter()
        .map(|edit| format!("{}..{}={}", edit.bytes.start, edit.bytes.end, edit.text))
        .collect::<Vec<_>>()
        .join(",")
}

#[test]
fn html_완성은_원본_language_service의_모든_위치_결과와_같다() {
    for (case, (input, expected, _, _, _)) in HTML_SERVICE_CASES.iter().enumerate() {
        let expected = expected.lines().collect::<Vec<_>>();
        let offsets = boundaries(input).collect::<Vec<_>>();
        assert_eq!(offsets.len(), expected.len(), "case {case} {input:?}");
        for (offset, expected) in offsets.into_iter().zip(expected) {
            let (actual, items) = completion_line(input, offset);
            assert!(
                actual == expected,
                "case {case} {input:?} at {offset}: {actual} != {expected}\n{}",
                items
                    .iter()
                    .map(|item| fields(item).join(" | "))
                    .collect::<Vec<_>>()
                    .join("\n")
            );
        }
    }
}

#[test]
fn html_hover는_원본_language_service의_모든_위치_결과와_같다() {
    for (case, (input, _, expected, _, _)) in HTML_SERVICE_CASES.iter().enumerate() {
        let actual = collapsed(input, |offset| hover_text(input, offset), true);
        if actual != *expected {
            let detail = boundaries(input)
                .map(|offset| format!("{offset}: {}", hover_text(input, offset)))
                .collect::<Vec<_>>()
                .join("\n");
            panic!("case {case} {input:?}\n{actual}\n!=\n{expected}\n{detail}");
        }
    }
}

#[test]
fn html_하이라이트와_rename은_원본_language_service의_모든_위치_결과와_같다() {
    for (case, (input, _, _, highlights, renames)) in HTML_SERVICE_CASES.iter().enumerate() {
        assert_eq!(
            collapsed(input, |offset| highlight_text(input, offset), false),
            *highlights,
            "highlights of case {case} {input:?}"
        );
        assert_eq!(
            collapsed(input, |offset| rename_text(input, offset), false),
            *renames,
            "renames of case {case} {input:?}"
        );
    }
}

#[test]
fn html_언어서비스는_문자_경계가_아닌_위치와_상한_초과를_거절한다() {
    let input = "<p>한</p>";
    let inside = input.find('한').unwrap() + 1;
    assert_eq!(
        html_completion::complete(input, inside, COMPLETION_LIMITS),
        Err(EditorError::InvalidBoundary)
    );
    assert_eq!(
        html_hover::hover(input, inside, PARSER_LIMITS),
        Err(EditorError::InvalidBoundary)
    );
    assert_eq!(
        html_highlighting::document_highlights(input, inside, PARSER_LIMITS),
        Err(EditorError::InvalidBoundary)
    );
    assert!(matches!(
        html_rename::rename_edits(input, inside, RENAME_NAME, PARSER_LIMITS),
        Err(EditorError::InvalidBoundary)
    ));
    let small = html_parser::Limits {
        max_bytes: input.len() - 1,
        ..PARSER_LIMITS
    };
    assert_eq!(
        html_hover::hover(input, 1, small),
        Err(EditorError::Capacity)
    );
    assert_eq!(
        html_completion::complete(
            "<",
            1,
            html_completion::Limits {
                parser: PARSER_LIMITS,
                max_items: 1,
            }
        ),
        Err(EditorError::Capacity)
    );
}
