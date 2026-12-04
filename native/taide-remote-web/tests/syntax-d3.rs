use serde_json::json;
use taide_model::ids::TabId;
use taide_model::theme::ResolvedTheme;
use taide_native_editor::store::{EditorLimits, EditorStore};
use taide_remote_web::remote_editor::HighlightedDocument;

fn limits() -> EditorLimits {
    EditorLimits {
        max_documents: 2,
        max_views: 2,
        max_undo_groups: 4,
        max_document_bytes: 4096,
    }
}

fn theme() -> ResolvedTheme {
    serde_json::from_value(json!({
        "id": "d3-test",
        "name": "d3-test",
        "type": "dark",
        "colors": { "editor.foreground": "#d4d4d4", "editor.background": "#1e1e1e" },
        "syntax": {},
        "terminal": {},
        "tokenColors": [
            { "scope": ["keyword", "storage"], "settings": { "foreground": "#569cd6" } },
            { "scope": ["string"], "settings": { "foreground": "#ce9178" } }
        ]
    }))
    .unwrap()
}

#[test]
fn syntax_highlighter는_데스크톱_테마의_키워드_색으로_토큰을_만든다() {
    let mut store = EditorStore::new(limits()).unwrap();
    let document = store
        .open_untitled(TabId::new(), "fn main() {}", "rust".into())
        .unwrap();
    let snapshot = store.documents().snapshot(document).unwrap();
    let highlighted = HighlightedDocument::build(&snapshot, &theme()).expect("rust tokens");
    let frame = highlighted.frame();
    assert_eq!(frame.revision, snapshot.revision);
    let spans = frame.lines.spans(0);
    assert!(!spans.is_empty());
    let keyword = [0x56, 0x9c, 0xd6, 0xff];
    assert!(
        spans
            .chunks(2)
            .any(|span| frame.styles.style(span[1]).foreground == keyword)
    );
}

#[test]
fn syntax_highlighter는_모르는_언어를_토큰화하지_않는다() {
    let mut store = EditorStore::new(limits()).unwrap();
    let document = store
        .open_untitled(TabId::new(), "text", "not-a-language".into())
        .unwrap();
    let snapshot = store.documents().snapshot(document).unwrap();
    assert!(HighlightedDocument::build(&snapshot, &theme()).is_none());
}
