use taide_model::file::{EditorConfigOptions, FileSizeTier, OpenedFile};
use taide_model::ids::{PaneId, TabId};
use taide_native_editor::document::EditorError;
use taide_native_editor::editing::{drag_and_drop, type_text};
use taide_native_editor::store::{EditorLimits, EditorStore};
use taide_native_editor::view::{Selection, SelectionSet, ViewId, ViewKey};

include!("fixtures/drag-and-drop-oracle.rs");

const DOCUMENT_LIMIT: usize = 1;
const VIEW_LIMIT: usize = 1;
const HISTORY_LIMIT: usize = 8;
const BYTE_LIMIT: usize = 64 * 1024;
const TEXT: &str = "abc def\nghi jkl\nmno pqr";
const DEF: std::ops::Range<usize> = 4..7;
const JKL: std::ops::Range<usize> = 12..15;
const NEXT_LINE: usize = 20;
const TYPED_AT: usize = 0;

fn fixture(text: &str, read_only: bool) -> (EditorStore, ViewId) {
    let mut store = EditorStore::new(EditorLimits {
        max_documents: DOCUMENT_LIMIT,
        max_views: VIEW_LIMIT,
        max_undo_groups: HISTORY_LIMIT,
        max_document_bytes: BYTE_LIMIT,
    })
    .unwrap();
    let document = store
        .open_file(
            "/synthetic/drag.txt".into(),
            OpenedFile {
                path: "/synthetic/drag.txt".into(),
                content: text.into(),
                language_id: "plaintext".into(),
                byte_size: text.len().try_into().unwrap(),
                line_count: text.lines().count().try_into().unwrap(),
                tier: FileSizeTier::Normal,
                read_only,
                encoding_lossy: false,
                modified_ms: 1.0,
                editor_config: EditorConfigOptions::default(),
            },
        )
        .unwrap();
    let view = store
        .attach_view(
            ViewKey {
                window: "main".into(),
                pane: PaneId::new(),
                tab: TabId::new(),
            },
            document,
        )
        .unwrap();
    (store, view)
}

fn select(store: &mut EditorStore, view: ViewId, primary: usize, ranges: &[(usize, usize)]) {
    let current = store.views().get(view).unwrap().clone();
    store
        .set_view_state(
            view,
            SelectionSet {
                primary,
                selections: ranges
                    .iter()
                    .map(|(anchor, head)| Selection {
                        anchor: *anchor,
                        head: *head,
                    })
                    .collect(),
            },
            current.scroll,
            current.folds,
        )
        .unwrap();
}

fn content(store: &EditorStore, view: ViewId) -> String {
    store
        .documents()
        .snapshot(store.views().get(view).unwrap().document)
        .unwrap()
        .rope
        .to_string()
}

fn selections(store: &EditorStore, view: ViewId) -> Vec<(usize, usize)> {
    store
        .views()
        .get(view)
        .unwrap()
        .selection
        .selections
        .iter()
        .map(|selection| (selection.anchor, selection.head))
        .collect()
}

#[test]
fn 끌어_놓기는_monaco_drag_and_drop_command와_같은_본문과_선택을_만든다() {
    for (text, (anchor, head), target, copy, expected, (after_anchor, after_head)) in
        DRAG_AND_DROP_CASES
    {
        let (mut store, view) = fixture(text, false);
        select(&mut store, view, 0, &[(*anchor, *head)]);
        let range = *anchor.min(head)..*anchor.max(head);
        assert!(drag_and_drop(&mut store, view, range, *target, *copy).unwrap());
        let case = format!("{text:?} {anchor}..{head} -> {target} copy={copy}");
        assert_eq!(content(&store, view), *expected, "{case}");
        assert_eq!(
            selections(&store, view),
            vec![(*after_anchor, *after_head)],
            "{case}"
        );
    }
}

#[test]
fn 끌어_놓기는_앞뒤_편집과_합치지_않는_undo_단위_하나이고_되돌리면_주_선택만_남는다() {
    let (mut store, view) = fixture(TEXT, false);
    let document = store.views().get(view).unwrap().document;
    select(&mut store, view, 0, &[(TYPED_AT, TYPED_AT)]);
    type_text(&mut store, view, "x").unwrap();
    let typed = content(&store, view);
    let shift = "x".len();
    select(
        &mut store,
        view,
        1,
        &[
            (DEF.start + shift, DEF.end + shift),
            (JKL.start + shift, JKL.end + shift),
        ],
    );
    let primary = (JKL.start + shift, JKL.end + shift);
    assert!(
        drag_and_drop(
            &mut store,
            view,
            primary.0..primary.1,
            NEXT_LINE + shift,
            false
        )
        .unwrap()
    );
    assert_eq!(content(&store, view), "xabc def\nghi \nmno jklpqr");
    type_text(&mut store, view, "y").unwrap();
    assert!(store.undo(document).unwrap());
    assert!(store.undo(document).unwrap());
    assert_eq!(content(&store, view), typed);
    assert_eq!(selections(&store, view), vec![primary]);
    assert!(store.redo(document).unwrap());
    assert_eq!(content(&store, view), "xabc def\nghi \nmno jklpqr");
    assert!(store.undo(document).unwrap());
    assert!(store.undo(document).unwrap());
    assert_eq!(content(&store, view), TEXT);
}

#[test]
fn 읽기_전용_문서와_글자_경계가_아닌_대상은_편집하지_않는다() {
    let (mut store, view) = fixture(TEXT, true);
    select(&mut store, view, 0, &[(DEF.start, DEF.end)]);
    assert_eq!(
        drag_and_drop(&mut store, view, DEF, NEXT_LINE, false),
        Err(EditorError::ReadOnly)
    );
    assert_eq!(content(&store, view), TEXT);
    let wide = "가나";
    let (mut store, view) = fixture(wide, false);
    select(&mut store, view, 0, &[(0, "가".len())]);
    assert!(drag_and_drop(&mut store, view, 0.."가".len(), "가".len() + 1, false).is_err());
    assert_eq!(content(&store, view), wide);
    let (mut store, view) = fixture(TEXT, false);
    select(&mut store, view, 0, &[(0, DEF.end)]);
    assert_eq!(
        drag_and_drop(&mut store, view, 0..DEF.end, 1, false),
        Err(EditorError::InvalidBoundary)
    );
    assert_eq!(content(&store, view), TEXT);
}
