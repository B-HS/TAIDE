use lsp_types::CompletionItemKind;
use taide_native_editor::css_completion::{self, Completion, Documentation, Item};
use taide_native_editor::css_hover::{self, Content, Hover};
use taide_native_editor::css_parser;
use taide_native_editor::css_scanner::Dialect;
use taide_native_editor::document::EditorError;

include!("fixtures/css-completion-oracle.rs");
include!("fixtures/css-hover-oracle.rs");

const PARSER_LIMITS: css_parser::Limits = css_parser::Limits {
    max_bytes: 1 << 20,
    max_scans: 1 << 20,
    max_nodes: 1 << 20,
    max_depth: 128,
};
const COMPLETION_LIMITS: css_completion::Limits = css_completion::Limits {
    parser: PARSER_LIMITS,
    max_items: 1 << 16,
};
const HOVER_LIMITS: css_hover::Limits = css_hover::Limits {
    parser: PARSER_LIMITS,
};
const FNV_OFFSET: u32 = 0x811c_9dc5;
const FNV_PRIME: u32 = 0x0100_0193;
const FIELD: &str = "\u{1}";
const ITEM: &str = "\u{2}";
const KINDS: [(CompletionItemKind, u32); 8] = [
    (CompletionItemKind::FUNCTION, 3),
    (CompletionItemKind::VARIABLE, 6),
    (CompletionItemKind::MODULE, 9),
    (CompletionItemKind::PROPERTY, 10),
    (CompletionItemKind::UNIT, 11),
    (CompletionItemKind::VALUE, 12),
    (CompletionItemKind::KEYWORD, 14),
    (CompletionItemKind::COLOR, 16),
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
        item.detail.clone().unwrap_or_else(|| "~".to_owned()),
        documentation,
        item.sort_text.clone().unwrap_or_else(|| "~".to_owned()),
        item.insert_text.clone(),
        item.range.as_ref().map_or_else(
            || "~".to_owned(),
            |range| format!("{}..{}", range.start, range.end),
        ),
        if item.snippet { "1" } else { "0" }.to_owned(),
        item.command
            .as_ref()
            .map_or_else(|| "~".to_owned(), |command| command.command.clone()),
    ]
}

fn completion_line(input: &str, dialect: Dialect, offset: usize) -> (String, Option<Completion>) {
    match css_completion::complete(input, dialect, offset, COMPLETION_LIMITS) {
        Err(EditorError::Refused) => (format!("{offset}:!"), None),
        Err(error) => panic!("{error:?} at {offset} of {input:?}"),
        Ok(completion) => {
            let mut fnv = Fnv(FNV_OFFSET);
            for (index, item) in completion.items.iter().enumerate() {
                if index > 0 {
                    fnv.write(ITEM);
                }
                fnv.write(&fields(item).join(FIELD));
            }
            let line = format!(
                "{offset}:{}:{}:{:08x}",
                completion.items.len(),
                u8::from(completion.is_incomplete),
                fnv.0
            );
            (line, Some(completion))
        }
    }
}

fn hover_text(hover: Result<Option<Hover>, EditorError>) -> String {
    match hover {
        Err(EditorError::Refused) => "!".to_owned(),
        Err(error) => panic!("{error:?}"),
        Ok(None) => "-".to_owned(),
        Ok(Some(hover)) => {
            let contents = hover
                .contents
                .iter()
                .map(|content| match content {
                    Content::Html(text) => format!("H:{text}"),
                    Content::Markdown(text) => format!("M:{text}"),
                })
                .collect::<Vec<_>>()
                .join(FIELD);
            format!("{}..{}|{contents}", hover.bytes.start, hover.bytes.end)
        }
    }
}

#[test]
fn css_완성은_원본_language_service의_모든_위치_결과와_같다() {
    for (case, (dialect, input, expected)) in COMPLETION_CASES.iter().enumerate() {
        for (offset, expected) in (0..=input.len())
            .filter(|offset| input.is_char_boundary(*offset))
            .zip(expected.lines())
        {
            let (actual, completion) = completion_line(input, *dialect, offset);
            if actual != expected {
                let detail = completion
                    .map(|completion| {
                        completion
                            .items
                            .iter()
                            .map(|item| fields(item).join(" | "))
                            .collect::<Vec<_>>()
                            .join("\n")
                    })
                    .unwrap_or_default();
                panic!(
                    "case {case} {dialect:?} {input:?} at {offset}: {actual} != {expected}\n{detail}"
                );
            }
        }
    }
}

#[test]
fn css_hover는_원본_language_service의_모든_위치_결과와_같다() {
    for (dialect, input, expected) in HOVER_CASES {
        let mut lines = Vec::new();
        let mut previous = None;
        for offset in (0..=input.len()).filter(|offset| input.is_char_boundary(*offset)) {
            let text = hover_text(css_hover::hover(input, *dialect, offset, HOVER_LIMITS));
            if previous.as_ref() != Some(&text) {
                let shown = if text == "!" || text == "-" {
                    text.clone()
                } else {
                    hash(&text)
                };
                lines.push(format!("{offset}:{shown}"));
                if lines.last().map(String::as_str) != expected.lines().nth(lines.len() - 1) {
                    panic!("{dialect:?} {input:?} at {offset}: {text:?}\n{lines:?}");
                }
            }
            previous = Some(text);
        }
        assert_eq!(lines.join("\n"), *expected, "{dialect:?} {input:?}");
    }
}

#[test]
fn css_완성과_hover는_문자_경계가_아닌_위치와_항목_상한을_거절한다() {
    let input = ".é { color: }";
    assert_eq!(
        css_completion::complete(input, Dialect::Css, 2, COMPLETION_LIMITS),
        Err(EditorError::InvalidBoundary)
    );
    assert_eq!(
        css_hover::hover(input, Dialect::Css, 2, HOVER_LIMITS),
        Err(EditorError::InvalidBoundary)
    );
    let limits = css_completion::Limits {
        max_items: 10,
        ..COMPLETION_LIMITS
    };
    assert_eq!(
        css_completion::complete(".a { }", Dialect::Css, 5, limits),
        Err(EditorError::Capacity)
    );
}

#[test]
fn css_속성_이름과_값_완성은_원본_삽입_문자열과_재요청_명령을_준다() {
    let input = ".a{col}";
    let completion =
        css_completion::complete(input, Dialect::Css, input.len() - 1, COMPLETION_LIMITS).unwrap();
    let color = completion
        .items
        .iter()
        .find(|item| item.label == "color")
        .unwrap();
    assert_eq!(color.insert_text, "color: $0;");
    assert_eq!(color.range, Some(3..6));
    assert!(color.snippet);
    assert_eq!(
        color
            .command
            .as_ref()
            .map(|command| command.command.as_str()),
        Some("editor.action.triggerSuggest")
    );
    let input = ".a { color: r }";
    let completion = css_completion::complete(input, Dialect::Css, 13, COMPLETION_LIMITS).unwrap();
    let red = completion
        .items
        .iter()
        .find(|item| item.label == "red")
        .unwrap();
    assert_eq!(red.kind, CompletionItemKind::COLOR);
    assert_eq!(red.range, Some(12..13));
    assert_eq!(
        red.documentation,
        Some(Documentation::Plain("#ff0000".into()))
    );
}
