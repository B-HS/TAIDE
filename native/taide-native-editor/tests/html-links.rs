use taide_native_editor::document::EditorError;
use taide_native_editor::html_links::{self, Limits, Link};
use taide_native_editor::json_schema_uri;

include!("fixtures/html-links-oracle.rs");

const URI_LIMITS: json_schema_uri::Limits = json_schema_uri::Limits {
    max_input_units: 1 << 16,
    max_output_units: 1 << 16,
    max_work: 1 << 20,
};
const LIMITS: Limits = Limits {
    max_bytes: 1 << 20,
    max_tokens: 1 << 16,
    uri: URI_LIMITS,
};
const FILE_URI: &str = "file:///project/index.html";

fn utf16(text: &str, byte: usize) -> usize {
    text[..byte].encode_utf16().count()
}

fn rendered(text: &str, links: &[Link]) -> String {
    links
        .iter()
        .map(|link| {
            let span = format!(
                "{}:{}",
                utf16(text, link.bytes.start),
                utf16(text, link.bytes.end)
            );
            match &link.target {
                Some(target) => format!("{span}={target}"),
                None => format!("{span}!"),
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn html_링크는_원본_find_document_links의_범위와_target_정리_결과와_같다() {
    for (index, (uri, text, expected)) in HTML_LINK_CASES.iter().enumerate() {
        let links = html_links::document_links(text, uri, LIMITS).unwrap();
        assert_eq!(rendered(text, &links), *expected, "case {index}: {text:?}");
    }
}

#[test]
fn html_링크는_원본이_예외를_던지는_prototype_이름_태그에서도_다른_링크를_유지한다() {
    let text = "<constructor data=\"x.html\"></constructor><a href=\"y.html\">y</a>";
    let links = html_links::document_links(text, FILE_URI, LIMITS).unwrap();
    assert_eq!(rendered(text, &links), "50:56=y.html");
}

#[test]
fn html_링크는_입력_토큰_uri_상한을_넘으면_거절한다() {
    let text = "<a href=\"https://example.com/x\">x</a>";
    let small = |limits: Limits| html_links::document_links(text, FILE_URI, limits);
    assert_eq!(
        small(Limits {
            max_bytes: text.len() - 1,
            ..LIMITS
        }),
        Err(EditorError::Capacity)
    );
    assert_eq!(
        small(Limits {
            max_tokens: 2,
            ..LIMITS
        }),
        Err(EditorError::Capacity)
    );
    assert_eq!(
        small(Limits {
            uri: json_schema_uri::Limits {
                max_work: 1,
                ..URI_LIMITS
            },
            ..LIMITS
        }),
        Err(EditorError::Capacity)
    );
    assert!(small(LIMITS).is_ok_and(|links| links.len() == 1));
}
