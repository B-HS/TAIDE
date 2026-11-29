use std::ops::Range;

use taide_model::ids::TabId;
use taide_native_editor::document::{DocumentSnapshot, Edit, UndoGroup};
use taide_native_editor::language_configuration::{
    CharacterPairs, CommentTokens, EnterAction, FoldMarker, IndentMetadata, LanguageRules,
};
use taide_native_editor::section_headers::{SectionHeader, find, track};
use taide_native_editor::store::{EditorLimits, EditorStore, Transaction};

const LIMIT: usize = 2;
const BYTE_LIMIT: usize = 64 * 1024;
const REGION: &str = "// #region";
const CHUNK_BOUNDARY_LINES: usize = 102;
const CHUNK_MARK_LINE: usize = 96;
const CHUNK_LAST_LINE: usize = 99;

struct Rules {
    pairs: CharacterPairs,
    comments: Option<CommentTokens>,
    has_markers: bool,
}

impl Rules {
    fn new(has_comments: bool, has_markers: bool) -> Self {
        Self {
            pairs: CharacterPairs::default(),
            comments: has_comments.then(|| CommentTokens {
                line: Some("//".into()),
                block: None,
            }),
            has_markers,
        }
    }
}

impl LanguageRules for Rules {
    fn pairs(&self) -> &CharacterPairs {
        &self.pairs
    }

    fn comments(&self) -> Option<&CommentTokens> {
        self.comments.as_ref()
    }

    fn enter_action(&self, _: &str, _: &str, _: &str) -> Option<EnterAction> {
        None
    }

    fn indent_metadata(&self, _: &str) -> Option<IndentMetadata> {
        None
    }

    fn without_brackets(&self, text: &str) -> String {
        text.into()
    }

    fn bracket_ranges(&self, _: &str) -> Vec<Range<usize>> {
        Vec::new()
    }

    fn last_bracket(&self, _: &str) -> Option<Range<usize>> {
        None
    }

    fn is_off_side(&self) -> bool {
        false
    }

    fn fold_marker(&self, line: &str) -> Option<FoldMarker> {
        line.starts_with(REGION).then_some(FoldMarker::Start)
    }

    fn starts_marker_region(&self, line: &str) -> bool {
        line.starts_with(REGION)
    }

    fn has_region_markers(&self) -> bool {
        self.has_markers
    }

    fn region_marker_length(&self, line: &str) -> Option<usize> {
        (self.has_markers && line.starts_with(REGION)).then_some(REGION.len())
    }
}

fn store() -> EditorStore {
    EditorStore::new(EditorLimits {
        max_documents: LIMIT,
        max_views: LIMIT,
        max_undo_groups: LIMIT,
        max_document_bytes: BYTE_LIMIT,
    })
    .unwrap()
}

fn snapshot(text: &str) -> DocumentSnapshot {
    let mut store = store();
    let document = store
        .open_untitled(TabId::new(), text, "plaintext".into())
        .unwrap();
    store.documents().snapshot(document).unwrap()
}

fn summary(headers: &[SectionHeader]) -> Vec<(usize, usize, &str, bool, bool)> {
    headers
        .iter()
        .map(|header| {
            (
                header.line,
                header.end_line,
                header.text.as_str(),
                header.has_separator,
                header.should_be_in_comments,
            )
        })
        .collect()
}

#[test]
fn region은_줄마다_marker_뒤_글자를_다듬고_mark는_줄넘김_공백을_건너_label을_잡는다() {
    let text = [
        "// #region Foo",
        "// #region -",
        "// #region",
        "// MARK: - Bar",
        "// MARK: Baz",
        "// MARK: - Qux",
        "// MARK:",
        "",
        "fn x()",
        "XMARK: no",
        "// MARK:Tail  ",
        "// MARK: -",
    ]
    .join("\n");
    let document = snapshot(&text);
    let headers = find(&document, &Rules::new(true, true));
    assert_eq!(
        summary(&headers),
        vec![
            (0, 0, "Foo", false, false),
            (1, 1, "", true, false),
            (3, 3, "Bar", true, true),
            (4, 4, "Baz", false, true),
            (5, 5, "Qux", true, true),
            (6, 8, "fn x()", false, true),
            (10, 10, "Tail  ", false, true),
            (11, 11, "", true, true),
        ]
    );
    assert_eq!(headers[0].start_byte, REGION.len());
    assert_eq!(
        headers[2].start_byte,
        document.rope.line_to_byte(3) + "// ".len()
    );
}

#[test]
fn crlf_줄끝과_주석_marker가_없는_언어를_원본처럼_다룬다() {
    let document = snapshot("// MARK: A\r\n// MARK: B\r\n// #region C");
    assert_eq!(
        summary(&find(&document, &Rules::new(true, false))),
        vec![(0, 0, "A", false, true), (1, 1, "B", false, true)]
    );
    assert_eq!(
        summary(&find(&document, &Rules::new(false, true))),
        vec![
            (2, 2, "C", false, false),
            (0, 0, "A", false, true),
            (1, 1, "B", false, true),
        ]
    );
    assert!(find(&document, &Rules::new(false, false)).is_empty());
}

#[test]
fn 편집_사이에는_장식처럼_header_시작을_옮기고_시작에서_입력하면_뒤로_밀리며_journal이_끊기면_없다()
{
    const TEXT: &str = "a\n// MARK: Foo\n// #region Bar\nb";
    const INSERTED_LINES: &str = "x\n\n";
    const TYPED: &str = "y";
    let mut store = store();
    let document = store
        .open_untitled(TabId::new(), TEXT, "plaintext".into())
        .unwrap();
    let original = store.documents().snapshot(document).unwrap();
    let headers = find(&original, &Rules::new(true, true));
    let mark = headers.iter().find(|header| header.text == "Foo").unwrap();
    let mark_start = mark.start_byte;
    for (at, text) in [
        (0, INSERTED_LINES),
        (mark_start + INSERTED_LINES.len(), TYPED),
    ] {
        let revision = store.documents().snapshot(document).unwrap().revision;
        store
            .apply_separate(
                document,
                Transaction {
                    revision,
                    edits: vec![Edit {
                        bytes: at..at,
                        text: text.into(),
                    }],
                    group: UndoGroup(0),
                    origin: None,
                    selection_after: None,
                },
            )
            .unwrap();
    }
    let current = store.documents().snapshot(document).unwrap();
    let tracked = track(
        &headers,
        store.changes_since(document, original.revision).unwrap(),
        &current,
    )
    .unwrap();
    assert_eq!(
        summary(&tracked),
        vec![(4, 4, "Bar", false, false), (3, 3, "Foo", false, true)]
    );
    let moved = tracked.iter().find(|header| header.text == "Foo").unwrap();
    assert_eq!(
        moved.start_byte,
        mark_start + INSERTED_LINES.len() + TYPED.len()
    );
    assert!(&current.rope.to_string()[moved.start_byte..].starts_with("MARK: Foo"));
    assert!(
        track(
            &headers,
            store.changes_since(document, current.revision + 1).unwrap(),
            &current,
        )
        .is_none()
    );
}

#[test]
fn 백줄_묶음의_겹침에서_같은_mark는_한번만_나오고_묶음_끝_mark는_다음_묶음의_label을_쓴다() {
    let lines = (0..CHUNK_BOUNDARY_LINES)
        .map(|line| match line {
            CHUNK_MARK_LINE => "// MARK: A",
            CHUNK_LAST_LINE => "// MARK:",
            _ if line == CHUNK_LAST_LINE + 1 => "Label",
            _ => "x",
        })
        .collect::<Vec<_>>();
    let document = snapshot(&lines.join("\n"));
    assert_eq!(
        summary(&find(&document, &Rules::new(true, false))),
        vec![
            (CHUNK_MARK_LINE, CHUNK_MARK_LINE, "A", false, true),
            (CHUNK_LAST_LINE, CHUNK_LAST_LINE + 1, "Label", false, true),
        ]
    );
}
