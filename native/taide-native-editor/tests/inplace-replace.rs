use taide_model::file::{EditorConfigOptions, FileSizeTier, OpenedFile};
use taide_model::ids::{PaneId, TabId};
use taide_native_editor::document::EditorError;
use taide_native_editor::inplace_replace::{Direction, navigate_value_set, run};
use taide_native_editor::store::{EditorLimits, EditorStore};
use taide_native_editor::view::{Selection, SelectionSet, ViewId, ViewKey};

include!("fixtures/inplace-replace-oracle.rs");

const DOCUMENT_LIMIT: usize = 1;
const VIEW_LIMIT: usize = 1;
const HISTORY_LIMIT: usize = 8;
const BYTE_LIMIT: usize = 64 * 1024;

fn fixture(text: &str, selections: &[(usize, usize)], read_only: bool) -> (EditorStore, ViewId) {
    let mut store = EditorStore::new(EditorLimits {
        max_documents: DOCUMENT_LIMIT,
        max_views: VIEW_LIMIT,
        max_undo_groups: HISTORY_LIMIT,
        max_document_bytes: BYTE_LIMIT,
    })
    .unwrap();
    let document = store
        .open_file(
            "/synthetic/inplace-replace.txt".into(),
            OpenedFile {
                path: "/synthetic/inplace-replace.txt".into(),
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
    let current = store.views().get(view).unwrap().clone();
    store
        .set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections: selections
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
    (store, view)
}

fn text(store: &EditorStore, view: ViewId) -> String {
    let document = store.views().get(view).unwrap().document;
    store
        .documents()
        .snapshot(document)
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
fn 값_집합_탐색은_원본_basic_inplace_replace와_같은_값을_돌려준다() {
    for (text, up, expected) in VALUE_SET_CASES {
        let direction = if *up {
            Direction::Next
        } else {
            Direction::Previous
        };
        assert_eq!(
            navigate_value_set(text, direction).as_deref(),
            *expected,
            "{text:?} up={up}"
        );
    }
}

#[test]
fn 커서_뒤_숫자는_한_단위_바뀌고_커서는_그_자리에_남는다() {
    let (mut store, view) = fixture("x = 5;", &[(4, 4)], false);
    assert_eq!(
        run(&mut store, view, Direction::Next, None).unwrap(),
        Some(4..5)
    );
    assert_eq!(text(&store, view), "x = 6;");
    assert_eq!(selections(&store, view), [(4, 4)]);
    assert_eq!(
        run(&mut store, view, Direction::Previous, None).unwrap(),
        Some(4..5)
    );
    assert_eq!(text(&store, view), "x = 5;");
}

#[test]
fn 길어진_값과_선택한_값은_새_값을_선택한다() {
    let (mut store, view) = fixture("flag = true", &[(9, 9)], false);
    assert_eq!(
        run(&mut store, view, Direction::Next, None).unwrap(),
        Some(7..12)
    );
    assert_eq!(text(&store, view), "flag = false");
    assert_eq!(selections(&store, view), [(7, 12)]);
    let (mut store, view) = fixture("n = 9", &[(4, 4)], false);
    assert_eq!(
        run(&mut store, view, Direction::Next, None).unwrap(),
        Some(4..6)
    );
    assert_eq!(selections(&store, view), [(4, 6)]);
    let (mut store, view) = fixture("v = 1.5", &[(7, 4)], false);
    assert_eq!(
        run(&mut store, view, Direction::Next, None).unwrap(),
        Some(4..7)
    );
    assert_eq!(text(&store, view), "v = 2.5");
    assert_eq!(selections(&store, view), [(4, 7)]);
}

#[test]
fn 여러_줄_선택과_값이_없는_단어는_바꾸지_않는다() {
    let (mut store, view) = fixture("1\n2", &[(0, 3)], false);
    assert_eq!(run(&mut store, view, Direction::Next, None).unwrap(), None);
    assert_eq!(text(&store, view), "1\n2");
    let (mut store, view) = fixture("word here", &[(2, 2)], false);
    assert_eq!(run(&mut store, view, Direction::Next, None).unwrap(), None);
    let (mut store, view) = fixture("5   ", &[(2, 2)], false);
    assert_eq!(run(&mut store, view, Direction::Next, None).unwrap(), None);
    assert_eq!(text(&store, view), "5   ");
}

#[test]
fn 읽기전용_문서는_거절하고_되돌리기는_한_단계로_원래_값을_돌린다() {
    let (mut store, view) = fixture("private", &[(0, 0)], true);
    assert!(matches!(
        run(&mut store, view, Direction::Next, None),
        Err(EditorError::ReadOnly)
    ));
    let (mut store, view) = fixture("private", &[(0, 0)], false);
    run(&mut store, view, Direction::Next, None).unwrap();
    assert_eq!(text(&store, view), "public");
    let document = store.views().get(view).unwrap().document;
    store.undo(document).unwrap();
    assert_eq!(text(&store, view), "private");
}

#[test]
fn 여러_커서에서는_원본_execute_command처럼_보조_커서를_지우고_주_커서만_남긴다() {
    let source = "a = 5;\nb = 7;";
    let (first, second) = (source.find('5').unwrap(), source.find('7').unwrap());
    let (mut store, view) = fixture(source, &[(first, first), (second, second)], false);
    let current = store.views().get(view).unwrap().clone();
    store
        .set_view_state(
            view,
            SelectionSet {
                primary: 1,
                ..current.selection
            },
            current.scroll,
            current.folds,
        )
        .unwrap();
    assert_eq!(
        run(&mut store, view, Direction::Next, None).unwrap(),
        Some(second..second + 1)
    );
    assert_eq!(text(&store, view), "a = 5;\nb = 8;");
    assert_eq!(selections(&store, view), [(second, second)]);
    assert_eq!(store.views().get(view).unwrap().selection.primary, 0);
    let document = store.views().get(view).unwrap().document;
    store.undo(document).unwrap();
    assert_eq!(text(&store, view), source);
    assert_eq!(selections(&store, view), [(second, second)]);
    let (mut store, view) = fixture(source, &[(0, 0), (second, second)], false);
    assert_eq!(run(&mut store, view, Direction::Next, None).unwrap(), None);
    assert_eq!(selections(&store, view), [(0, 0), (second, second)]);
}
