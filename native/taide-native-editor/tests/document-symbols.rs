use lsp_types::{
    DocumentSymbol, DocumentSymbolResponse, Location, Position, Range, SymbolInformation,
    SymbolKind, SymbolTag, Uri,
};
use taide_model::ids::TabId;
use taide_native_editor::change_journal::MAX_JOURNAL_ENTRIES;
use taide_native_editor::document::{DocumentId, Edit, EditorError, UndoGroup};
use taide_native_editor::document_symbols::DocumentSymbols;
use taide_native_editor::store::{EditorLimits, EditorStore, Transaction};

const BYTE_LIMIT: usize = 4096;
const URI: &str = "file:///synthetic/symbols.rs";

fn fixture() -> (EditorStore, taide_native_editor::document::DocumentId) {
    let mut store = EditorStore::new(EditorLimits {
        max_documents: 2,
        max_views: 1,
        max_undo_groups: 1,
        max_document_bytes: BYTE_LIMIT,
    })
    .unwrap();
    let document = store
        .open_untitled(
            TabId::new(),
            "class\n  \u{1f600}method\n    value\nend\n",
            "rust".into(),
        )
        .unwrap();
    (store, document)
}

fn node(
    name: &str,
    start: Position,
    end: Position,
    selection: Range,
    children: Vec<DocumentSymbol>,
) -> DocumentSymbol {
    serde_json::from_value(serde_json::json!({
        "name": name,
        "detail": "detail",
        "kind": SymbolKind::METHOD,
        "tags": [SymbolTag::DEPRECATED],
        "range": Range::new(start, end),
        "selectionRange": selection,
        "children": children,
    }))
    .unwrap()
}

fn response() -> DocumentSymbolResponse {
    DocumentSymbolResponse::Nested(vec![node(
        "Class",
        Position::new(0, 0),
        Position::new(3, 3),
        Range::new(Position::new(0, 0), Position::new(0, 5)),
        vec![node(
            "method",
            Position::new(1, 0),
            Position::new(2, 9),
            Range::new(Position::new(1, 4), Position::new(1, 10)),
            vec![node(
                "value",
                Position::new(2, 4),
                Position::new(2, 9),
                Range::new(Position::new(2, 4), Position::new(2, 9)),
                vec![],
            )],
        )],
    )])
}

#[test]
fn 계층과_preorder_breadcrumb은_utf16_선택과_고정줄_범위를_보존한다() {
    let (store, id) = fixture();
    let document = store.documents().snapshot(id).unwrap();
    let model = DocumentSymbols::new(&document, &URI.parse().unwrap(), Some(response())).unwrap();
    let symbols = model.symbols();
    assert_eq!(
        symbols
            .iter()
            .map(|symbol| symbol.name.as_str())
            .collect::<Vec<_>>(),
        ["Class", "method", "value"]
    );
    assert_eq!(symbols[1].parent, Some(0));
    assert_eq!(symbols[2].parent, Some(1));
    assert_eq!(symbols[1].container_label, "Class");
    assert_eq!(symbols[2].container_label, "Class > method");
    assert_eq!(
        document
            .rope
            .byte_slice(symbols[1].selection.clone())
            .to_string(),
        "method"
    );
    assert_eq!(symbols[1].tags, [SymbolTag::DEPRECATED]);
    assert_eq!(symbols[1].detail, "detail");
    let sticky = model.sticky_model().unwrap();
    let candidates = sticky.candidates(1..3, &[]);
    assert_eq!(candidates.len(), 2);
    assert_eq!(candidates[0].scope.start_line, 0);
    assert_eq!(candidates[0].scope.end_line, 4);
    assert_eq!(candidates[1].scope.start_line, 1);
    assert_eq!(candidates[1].level, 1);
}

#[test]
fn flat_결과는_같은_uri만_허용하고_빈결과는_접기_fallback을_보존한다() {
    let (store, id) = fixture();
    let document = store.documents().snapshot(id).unwrap();
    let uri: Uri = URI.parse().unwrap();
    let entries = [uri.clone(), "file:///synthetic/foreign.rs".parse().unwrap()]
        .into_iter()
        .map(|uri| {
            let location = Location {
                uri,
                range: Range::new(Position::new(1, 4), Position::new(1, 10)),
            };
            serde_json::from_value::<SymbolInformation>(serde_json::json!({
                "name": "flat",
                "kind": SymbolKind::FUNCTION,
                "location": location,
                "containerName": "not-a-tree",
            }))
            .unwrap()
        })
        .collect();
    let model =
        DocumentSymbols::new(&document, &uri, Some(DocumentSymbolResponse::Flat(entries))).unwrap();
    assert_eq!(model.symbols().len(), 1);
    assert!(model.symbols()[0].container_label.is_empty());
    assert_eq!(model.symbols()[0].selection, model.symbols()[0].bytes);
    assert!(model.sticky_model().is_some());
    for response in [
        None,
        Some(DocumentSymbolResponse::Nested(vec![])),
        Some(DocumentSymbolResponse::Flat(vec![])),
    ] {
        let empty = DocumentSymbols::new(&document, &uri, response).unwrap();
        assert!(empty.symbols().is_empty());
        assert!(empty.sticky_model().is_none());
    }
}

#[test]
fn 잘못된_선택과_surrogate_중간은_거절하고_편집_언어_신원_교체는_만료한다() {
    let (mut store, id) = fixture();
    let document = store.documents().snapshot(id).unwrap();
    let uri = URI.parse().unwrap();
    let malformed = node(
        "bad",
        Position::new(0, 0),
        Position::new(0, 5),
        Range::new(Position::new(1, 4), Position::new(1, 10)),
        vec![],
    );
    assert_eq!(
        DocumentSymbols::new(
            &document,
            &uri,
            Some(DocumentSymbolResponse::Nested(vec![malformed]))
        ),
        Err(EditorError::InvalidBoundary)
    );
    let surrogate = node(
        "bad",
        Position::new(1, 0),
        Position::new(1, 10),
        Range::new(Position::new(1, 3), Position::new(1, 4)),
        vec![],
    );
    assert_eq!(
        DocumentSymbols::new(
            &document,
            &uri,
            Some(DocumentSymbolResponse::Nested(vec![surrogate]))
        ),
        Err(EditorError::InvalidBoundary)
    );
    let model = DocumentSymbols::new(&document, &uri, Some(response())).unwrap();
    assert!(model.describes(&document));
    let mut different_language = document.clone();
    different_language.metadata.language_id = "python".into();
    assert!(!model.describes(&different_language));
    let other = store
        .open_untitled(TabId::new(), &document.rope.to_string(), "rust".into())
        .unwrap();
    assert!(!model.describes(&store.documents().snapshot(other).unwrap()));
    store
        .apply(
            id,
            Transaction {
                revision: document.revision,
                edits: vec![Edit {
                    bytes: 0..0,
                    text: "new\n".into(),
                }],
                group: UndoGroup(0),
                origin: None,
                selection_after: None,
            },
        )
        .unwrap();
    assert!(!model.describes(&store.documents().snapshot(id).unwrap()));
}

fn edit(store: &mut EditorStore, document: DocumentId, edits: &[(std::ops::Range<usize>, &str)]) {
    let revision = store.documents().snapshot(document).unwrap().revision;
    store
        .apply(
            document,
            Transaction {
                revision,
                edits: edits
                    .iter()
                    .map(|(bytes, text)| Edit {
                        bytes: bytes.clone(),
                        text: (*text).into(),
                    })
                    .collect(),
                group: UndoGroup(revision),
                origin: None,
                selection_after: None,
            },
        )
        .unwrap();
}

#[test]
fn 편집을_따라간_심볼은_그_편집만큼_옮겨지고_가장자리에_친_글은_품지_않는다() {
    type Edits = &'static [(std::ops::Range<usize>, &'static str)];
    let cases: [(&[Edits], &str, usize); 9] = [
        (&[&[(0..0, "// note\n")]], "method", 20),
        (&[&[(14..14, "x")]], "mexthod", 12),
        (&[&[(12..12, "y")]], "method", 13),
        (&[&[(18..18, "z")]], "method", 12),
        (&[&[(13..20, "")]], "m", 12),
        (&[&[(6..20, "")]], "", 6),
        (
            &[&[(0..5, "impl"), (12..13, "M"), (19..19, "    ")]],
            "Method",
            11,
        ),
        (
            &[&[(0..0, "a")], &[(0..0, "b\n")], &[(15..15, "c")]],
            "method",
            16,
        ),
        (&[&[(0..33, "\u{ac00}\u{b098}\u{b2e4}")]], "", 9),
    ];
    for (steps, name, start) in cases {
        let (mut store, id) = fixture();
        let before = store.documents().snapshot(id).unwrap();
        let mut model =
            DocumentSymbols::new(&before, &URI.parse::<Uri>().unwrap(), Some(response())).unwrap();
        for edits in steps {
            edit(&mut store, id, edits);
        }
        let after = store.documents().snapshot(id).unwrap();
        assert!(!model.locates(&after) && model.belongs_to(&after));
        model.follow(
            store.changes_since(id, model.located_revision()).unwrap(),
            &after,
        );
        assert!(model.locates(&after), "{steps:?}");
        assert!(!model.locates(&before) && !model.describes(&after));
        let selection = model.symbols()[1].selection.clone();
        assert_eq!(selection.start, start, "{steps:?}");
        assert_eq!(after.rope.byte_slice(selection).to_string(), name);
        for symbol in model.symbols() {
            assert!(
                symbol.bytes.start <= symbol.selection.start
                    && symbol.selection.end <= symbol.bytes.end
                    && symbol.bytes.end <= after.rope.len_bytes(),
                "{steps:?}: {symbol:?}"
            );
            after.rope.byte_slice(symbol.bytes.clone());
        }
    }
}

#[test]
fn 기록에_남지_않은_편집은_따라가지_않고_이전_위치를_둔다() {
    let (mut store, id) = fixture();
    let before = store.documents().snapshot(id).unwrap();
    let mut model =
        DocumentSymbols::new(&before, &URI.parse::<Uri>().unwrap(), Some(response())).unwrap();
    let answered = model.clone();
    for _ in 0..=MAX_JOURNAL_ENTRIES {
        edit(&mut store, id, &[(0..0, "x")]);
    }
    let after = store.documents().snapshot(id).unwrap();
    model.follow(
        store.changes_since(id, model.located_revision()).unwrap(),
        &after,
    );
    assert_eq!(model, answered);
    assert!(!model.locates(&after) && model.belongs_to(&after));
}
