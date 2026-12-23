use std::path::{Path, PathBuf};

use taide_model::file::{EditorConfigOptions, FileSizeTier, OpenedFile};
use taide_model::ids::{PaneId, TabId};
use taide_native_editor::document::{DiskChoice, DocumentId, EditorError, draft_file_text};
use taide_native_editor::editing::{line_content_range, replace_selections};
use taide_native_editor::store::{EditorLimits, EditorStore};
use taide_native_editor::view::{
    Composition, ScrollPosition, Selection, SelectionSet, ViewId, ViewKey,
};

const PATH: &str = "/synthetic/observed.rs";
const OTHER_PATH: &str = "/synthetic/other.rs";
const DOCUMENT_LIMIT: usize = 4;
const VIEW_LIMIT: usize = 8;
const HISTORY_LIMIT: usize = 4;
const BYTE_LIMIT: usize = 64;

fn store() -> EditorStore {
    EditorStore::new(EditorLimits {
        max_documents: DOCUMENT_LIMIT,
        max_views: VIEW_LIMIT,
        max_undo_groups: HISTORY_LIMIT,
        max_document_bytes: BYTE_LIMIT,
    })
    .unwrap()
}

fn file(content: &str) -> OpenedFile {
    OpenedFile {
        path: PATH.into(),
        content: content.into(),
        language_id: "rust".into(),
        byte_size: content.len().try_into().unwrap(),
        line_count: content.lines().count().try_into().unwrap(),
        tier: FileSizeTier::Normal,
        read_only: false,
        encoding_lossy: false,
        modified_ms: 1.0,
        editor_config: EditorConfigOptions::default(),
    }
}

fn view_key(window: &str) -> ViewKey {
    ViewKey {
        window: window.into(),
        pane: PaneId::new(),
        tab: TabId::new(),
    }
}

#[test]
fn dirty_파일_관찰과_keep_mine은_초안_revision_undo를_보존한다() {
    let mut store = store();
    let document = store.open_file(PathBuf::from(PATH), file("disk")).unwrap();
    let view = store.attach_view(view_key("main"), document).unwrap();
    replace_selections(&mut store, view, "draft ", None).unwrap();
    let before = store.documents().snapshot(document).unwrap();
    assert!(
        store
            .observe_file(document, Path::new(PATH), file("external"))
            .unwrap()
    );
    let observed = store.documents().snapshot(document).unwrap();
    assert_eq!(observed.revision, before.revision);
    assert_eq!(observed.rope, before.rope);
    assert!(observed.dirty);
    assert!(
        store
            .choose_disk(
                document,
                before.revision,
                Path::new(PATH),
                file("draft disk"),
                DiskChoice::KeepMine
            )
            .unwrap()
    );
    assert!(!store.has_disk_conflict(document).unwrap());
    assert!(store.documents().snapshot(document).unwrap().dirty);
    assert_eq!(
        store.documents().snapshot(document).unwrap().rope,
        before.rope
    );
    assert!(store.undo(document).unwrap());
    assert_eq!(
        store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string(),
        "disk"
    );
    assert!(store.documents().snapshot(document).unwrap().dirty);
    assert!(store.redo(document).unwrap());
    assert_eq!(
        store.documents().snapshot(document).unwrap().rope,
        before.rope
    );
}

#[test]
fn view_disk는_stale_선택을_거절하고_공유_view를_정리하며_이전_save를_거절한다() {
    let mut store = store();
    let document = store
        .open_file(PathBuf::from(PATH), file("original"))
        .unwrap();
    let main = store.attach_view(view_key("main"), document).unwrap();
    let auxiliary = store.attach_view(view_key("auxiliary"), document).unwrap();
    replace_selections(&mut store, main, "draft ", None).unwrap();
    let before = store.documents().snapshot(document).unwrap();
    let saved = store.save_snapshot(document).unwrap();
    let end = before.rope.len_bytes();
    for view in [main, auxiliary] {
        store
            .set_view_state(
                view,
                SelectionSet {
                    primary: 0,
                    selections: vec![Selection {
                        anchor: end,
                        head: end,
                    }],
                },
                ScrollPosition::default(),
                std::iter::once(0..end).collect(),
            )
            .unwrap();
        store
            .set_composition(
                view,
                Some(Composition {
                    revision: before.revision,
                    replace: end..end,
                    preedit: "한".into(),
                }),
            )
            .unwrap();
    }
    assert_eq!(
        store.choose_disk(
            document,
            0,
            Path::new(PATH),
            file("x"),
            DiskChoice::ViewDisk
        ),
        Err(EditorError::StaleRevision)
    );
    assert_eq!(
        store.choose_disk(
            document,
            before.revision,
            Path::new(OTHER_PATH),
            file("x"),
            DiskChoice::ViewDisk
        ),
        Err(EditorError::InvalidIdentity)
    );
    assert_eq!(
        store.choose_disk(
            document,
            before.revision,
            Path::new(PATH),
            file(&"x".repeat(BYTE_LIMIT + 1)),
            DiskChoice::ViewDisk
        ),
        Err(EditorError::Capacity)
    );
    let mut refused = file("x");
    refused.tier = FileSizeTier::Refused;
    assert_eq!(
        store.choose_disk(
            document,
            before.revision,
            Path::new(PATH),
            refused,
            DiskChoice::ViewDisk
        ),
        Err(EditorError::Refused)
    );
    assert_eq!(
        store.documents().snapshot(document).unwrap().rope,
        before.rope
    );
    assert!(store.views().get(auxiliary).unwrap().composition.is_some());
    let mut disk = file("한");
    disk.encoding_lossy = true;
    assert!(
        !store
            .choose_disk(
                document,
                before.revision,
                Path::new(PATH),
                disk,
                DiskChoice::ViewDisk
            )
            .unwrap()
    );
    let after = store.documents().snapshot(document).unwrap();
    assert_eq!(after.rope.to_string(), "한");
    assert!(after.metadata.read_only);
    assert!(!after.dirty);
    for view in [main, auxiliary] {
        let view = store.views().get(view).unwrap();
        assert_eq!(view.selection.selections[0].head, after.rope.len_bytes());
        assert!(view.composition.is_none());
        assert!(view.folds.is_empty());
    }
    assert_eq!(store.mark_saved(saved, None), Err(EditorError::StaleSave));
    assert_eq!(store.undo(document), Err(EditorError::ReadOnly));
    assert!(!store.has_disk_conflict(document).unwrap());
}

#[test]
fn 동일_저장_관찰은_undo를_유지하고_실제_교체만_초기화하며_동일_mirror도_dirty다() {
    let mut store = store();
    let document = store.open_file(PathBuf::from(PATH), file("disk")).unwrap();
    let view = store.attach_view(view_key("main"), document).unwrap();
    replace_selections(&mut store, view, "saved ", None).unwrap();
    let snapshot = store.save_snapshot(document).unwrap();
    assert!(store.mark_saved(snapshot, None).unwrap());
    let revision = store.documents().snapshot(document).unwrap().revision;
    assert!(
        !store
            .observe_file(document, Path::new(PATH), file("saved disk"))
            .unwrap()
    );
    assert_eq!(
        store.documents().snapshot(document).unwrap().revision,
        revision
    );
    assert!(store.undo(document).unwrap());
    assert!(store.documents().snapshot(document).unwrap().dirty);
    assert!(store.redo(document).unwrap());
    let settled = store.save_snapshot(document).unwrap();
    assert!(store.mark_saved(settled, None).unwrap());
    assert!(
        !store
            .observe_file(document, Path::new(PATH), file("replacement"))
            .unwrap()
    );
    assert_eq!(
        store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string(),
        "replacement"
    );
    assert!(!store.undo(document).unwrap());
    let mut restored = self::store();
    let document = restored
        .open_file_with_draft(PathBuf::from(PATH), file("same"), Some("same"))
        .unwrap();
    assert!(restored.documents().snapshot(document).unwrap().dirty);
    assert!(!restored.has_disk_conflict(document).unwrap());
    assert_eq!(
        restored.release_document(document),
        Err(EditorError::UnsavedChanges)
    );
}

const KEPT_SCROLL: f32 = 40.0;
const FOLDED: &str = "fn a() {\n    b\n}\n한글 끝\n";
const FOLD_FIRST_LINE: usize = 1;
const FOLD_LAST_LINE: usize = 2;
const CARET_LINE: usize = 3;
const CARET_COLUMN: usize = 2;

fn text(store: &EditorStore, document: DocumentId) -> String {
    store
        .documents()
        .snapshot(document)
        .unwrap()
        .rope
        .to_string()
}

fn byte_at(store: &EditorStore, document: DocumentId, line: usize, column: usize) -> usize {
    let rope = store.documents().snapshot(document).unwrap().rope;
    rope.char_to_byte(rope.line_to_char(line) + column)
}

fn caret_at(byte: usize) -> SelectionSet {
    SelectionSet {
        primary: 0,
        selections: vec![Selection {
            anchor: byte,
            head: byte,
        }],
    }
}

fn folded(store: &EditorStore, document: DocumentId) -> std::ops::Range<usize> {
    let snapshot = store.documents().snapshot(document).unwrap();
    snapshot.rope.line_to_byte(FOLD_FIRST_LINE)..line_content_range(&snapshot, FOLD_LAST_LINE).end
}

fn placed(content: &str) -> (EditorStore, DocumentId, ViewId) {
    let mut store = store();
    let document = store.open_file(PathBuf::from(PATH), file(content)).unwrap();
    let view = store.attach_view(view_key("main"), document).unwrap();
    let caret = byte_at(&store, document, CARET_LINE, CARET_COLUMN);
    let fold = folded(&store, document);
    store
        .set_view_state(
            view,
            caret_at(caret),
            ScrollPosition {
                x: 0.0,
                y: KEPT_SCROLL,
            },
            vec![fold.clone()],
        )
        .unwrap();
    store.set_manual_folds(view, vec![fold]).unwrap();
    (store, document, view)
}

#[test]
fn 디스크를_다시_읽으면_커서와_스크롤과_내용이_같은_접힘이_같은_줄과_열에_남는다() {
    let reloaded = FOLDED.replacen("fn a()", "fn longer_name()", 1);
    for is_choice in [false, true] {
        let (mut store, document, view) = placed(FOLDED);
        if is_choice {
            let revision = store.documents().snapshot(document).unwrap().revision;
            store
                .choose_disk(
                    document,
                    revision,
                    Path::new(PATH),
                    file(&reloaded),
                    DiskChoice::ViewDisk,
                )
                .unwrap();
        } else {
            store
                .observe_file(document, Path::new(PATH), file(&reloaded))
                .unwrap();
        }
        assert_eq!(text(&store, document), reloaded);
        let kept = store.views().get(view).unwrap();
        assert_eq!(
            kept.selection,
            caret_at(byte_at(&store, document, CARET_LINE, CARET_COLUMN))
        );
        assert_eq!(kept.scroll.y, KEPT_SCROLL);
        assert_eq!(kept.folds, vec![folded(&store, document)]);
        assert_eq!(kept.manual_folds, vec![folded(&store, document)]);
    }
}

#[test]
fn 디스크를_다시_읽어_짧아지면_커서는_줄과_파일의_끝으로_가고_바뀐_접힘은_펴진다() {
    let (mut store, document, view) = placed(FOLDED);
    store
        .observe_file(document, Path::new(PATH), file("fn a() {\n    c\n}\nx\n"))
        .unwrap();
    let kept = store.views().get(view).unwrap();
    assert_eq!(
        kept.selection,
        caret_at(byte_at(&store, document, CARET_LINE, 1))
    );
    assert!(kept.folds.is_empty());
    assert!(kept.manual_folds.is_empty());

    store
        .observe_file(document, Path::new(PATH), file("a\nlast"))
        .unwrap();
    assert_eq!(
        store.views().get(view).unwrap().selection,
        caret_at("a\nlast".len())
    );
}

#[test]
fn 디스크를_다시_읽으면_여러_커서는_utf16_열을_지키고_겹치면_합쳐진다() {
    let mut store = store();
    let document = store
        .open_file(PathBuf::from(PATH), file("a😀bc\r\nsecond\r\n"))
        .unwrap();
    let view = store.attach_view(view_key("main"), document).unwrap();
    let after_emoji = "a😀".len();
    let second = "a😀bc\r\nseco".len();
    store
        .set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections: vec![
                    Selection {
                        anchor: 1,
                        head: after_emoji,
                    },
                    Selection {
                        anchor: second,
                        head: second,
                    },
                ],
            },
            ScrollPosition::default(),
            Vec::new(),
        )
        .unwrap();
    store
        .observe_file(document, Path::new(PATH), file("한글자리\r\nse\r\n"))
        .unwrap();
    assert_eq!(
        store.views().get(view).unwrap().selection.selections,
        vec![
            Selection {
                anchor: "한".len(),
                head: "한글자".len(),
            },
            Selection {
                anchor: "한글자리\r\nse".len(),
                head: "한글자리\r\nse".len(),
            },
        ]
    );
    store
        .observe_file(document, Path::new(PATH), file(""))
        .unwrap();
    assert_eq!(store.views().get(view).unwrap().selection, caret_at(0));
}

#[test]
fn 파일_맨_앞의_bom은_본문에_넣지_않고_디스크_비교와_초안에서도_뗀다() {
    for line_ending in ["\n", "\r\n"] {
        let body = format!("first{line_ending}second{line_ending}");
        let marked = format!("\u{feff}{body}");
        let mut store = store();
        let document = store.open_file(PathBuf::from(PATH), file(&marked)).unwrap();
        assert_eq!(text(&store, document), body);
        let opened = store.documents().snapshot(document).unwrap();
        assert!(!opened.dirty);
        assert_eq!(opened.metadata.line_ending.as_str(), line_ending);

        store
            .observe_file(document, Path::new(PATH), file(&marked))
            .unwrap();
        let observed = store.documents().snapshot(document).unwrap();
        assert_eq!(observed.revision, opened.revision);

        let changed = format!("\u{feff}{body}third");
        store
            .observe_file(document, Path::new(PATH), file(&changed))
            .unwrap();
        assert_eq!(text(&store, document), format!("{body}third"));

        let mut restored = self::store();
        let document = restored
            .open_file_with_draft(PathBuf::from(PATH), file(&marked), Some(&changed))
            .unwrap();
        assert_eq!(text(&restored, document), format!("{body}third"));
        assert!(!restored.has_disk_conflict(document).unwrap());
        assert_eq!(
            restored.save_snapshot(document).unwrap().file_text(),
            changed
        );
    }
}

#[test]
fn 저장할_내용은_디스크에_있던_bom만_맨_앞에_한_번_되돌린다() {
    let marked = "\u{feff}disk";
    let mut store = store();
    let document = store.open_file(PathBuf::from(PATH), file(marked)).unwrap();
    let view = store.attach_view(view_key("main"), document).unwrap();
    replace_selections(&mut store, view, "new ", None).unwrap();
    let saved = store.save_snapshot(document).unwrap();
    assert_eq!(saved.file_text(), "\u{feff}new disk");
    assert_eq!(
        store.documents().snapshot(document).unwrap().file_text(),
        "\u{feff}new disk"
    );
    store.mark_saved(saved, None).unwrap();
    store
        .observe_file(document, Path::new(PATH), file("new disk"))
        .unwrap();
    assert_eq!(
        store.save_snapshot(document).unwrap().file_text(),
        "new disk"
    );

    let tab = TabId::new();
    let untitled = store.open_untitled(tab, "", "plaintext".into()).unwrap();
    let view = store.attach_view(view_key("main"), untitled).unwrap();
    replace_selections(&mut store, view, "\u{feff}pasted", None).unwrap();
    let saved = store.save_snapshot(untitled).unwrap();
    let written = saved.file_text();
    assert_eq!(written, "\u{feff}pasted");
    store
        .convert_untitled_save(
            saved,
            PathBuf::from(OTHER_PATH),
            file(&written),
            TabId::new(),
        )
        .unwrap();
    assert_eq!(store.save_snapshot(untitled).unwrap().file_text(), written);
}

#[test]
fn bom이_없는_초안도_디스크에_있던_bom을_앞에_두고_쓴다() {
    assert_eq!(draft_file_text("\u{feff}disk", "draft"), "\u{feff}draft");
    assert_eq!(
        draft_file_text("\u{feff}disk", "\u{feff}draft"),
        "\u{feff}draft"
    );
    assert_eq!(draft_file_text("disk", "draft"), "draft");
}
