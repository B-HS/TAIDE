use std::ops::Range;

use taide_model::file::{EditorConfigOptions, FileSizeTier, OpenedFile};
use taide_model::ids::{PaneId, TabId};
use taide_native_editor::document::{DocumentId, EditorError};
use taide_native_editor::editing::{insert_line_break, type_text};
use taide_native_editor::indent::IndentOptions;
use taide_native_editor::inplace_replace::{self, Direction};
use taide_native_editor::lsp::{Position, TextEdit, apply_text_edits};
use taide_native_editor::snippet_expansion::expand;
use taide_native_editor::snippet_insertion::{PreparedSnippet, insert};
use taide_native_editor::snippet_session::Session;
use taide_native_editor::snippet_syntax::{FinalTabstopOptions, ParseLimits, parse_complete};
use taide_native_editor::store::{EditorLimits, EditorStore};
use taide_native_editor::view::{Selection, SelectionSet, ViewId, ViewKey};

const BYTE_LIMIT: usize = 1024;
const VIEW_LIMIT: usize = 2;
const HISTORY_LIMIT: usize = 8;
const INDENT: IndentOptions = IndentOptions {
    tab_size: 4,
    insert_spaces: true,
};
const LIMITS: ParseLimits = ParseLimits {
    max_bytes: BYTE_LIMIT,
    max_nesting: 8,
    max_markers: 32,
};
const INDENTED_LINE_END: usize = "    abc".len();

struct Editor {
    store: EditorStore,
    document: DocumentId,
    view: ViewId,
}

impl Editor {
    fn new(content: &str) -> Self {
        let mut store = EditorStore::new(EditorLimits {
            max_documents: 1,
            max_views: VIEW_LIMIT,
            max_undo_groups: HISTORY_LIMIT,
            max_document_bytes: BYTE_LIMIT,
        })
        .unwrap();
        let document = store
            .open_file(
                "/synthetic/auto-whitespace.txt".into(),
                OpenedFile {
                    path: "/synthetic/auto-whitespace.txt".into(),
                    content: content.into(),
                    language_id: "plaintext".into(),
                    byte_size: content.len().try_into().unwrap(),
                    line_count: 1,
                    tier: FileSizeTier::Normal,
                    read_only: false,
                    encoding_lossy: false,
                    modified_ms: 1.0,
                    editor_config: EditorConfigOptions::default(),
                },
            )
            .unwrap();
        let view = attach(&mut store, document);
        Self {
            store,
            document,
            view,
        }
    }

    fn with_line_break(content: &str) -> Self {
        let mut editor = Self::new(content);
        editor.place(editor.view, INDENTED_LINE_END);
        insert_line_break(&mut editor.store, editor.view, INDENT).unwrap();
        editor
    }

    fn place(&mut self, view: ViewId, caret: usize) {
        let current = self.store.views().get(view).unwrap().clone();
        let caret = Selection {
            anchor: caret,
            head: caret,
        };
        self.store
            .set_view_state(
                view,
                SelectionSet {
                    primary: 0,
                    selections: vec![caret],
                },
                current.scroll,
                current.folds,
            )
            .unwrap();
    }

    fn text(&self) -> String {
        self.store
            .documents()
            .snapshot(self.document)
            .unwrap()
            .rope
            .to_string()
    }

    fn selected(&self, view: ViewId) -> Range<usize> {
        let selection = &self.store.views().get(view).unwrap().selection;
        let primary = selection.selections[selection.primary];
        primary.anchor..primary.head
    }

    fn replace_line(&mut self, view: Option<ViewId>, line: u32, text: &str) {
        let snapshot = self.store.documents().snapshot(self.document).unwrap();
        let content = snapshot.rope.line(line as usize).to_string();
        let edit = TextEdit::new(
            lsp_types::Range::new(
                Position::new(line, 0),
                Position::new(line, content.trim_end().len() as u32),
            ),
            text.into(),
        );
        apply_text_edits(&mut self.store, &snapshot, view, vec![edit]).unwrap();
    }

    fn insert_snippet(&mut self, template: &str) -> Session {
        let markers = parse_complete(
            template,
            LIMITS,
            FinalTabstopOptions {
                insert: true,
                enforce: false,
            },
            |_, _| None,
        )
        .unwrap();
        let expansion = expand(
            &markers,
            LIMITS,
            |_| Ok(None),
            |_, _| Err(EditorError::Refused),
        )
        .unwrap();
        let view = self.store.views().get(self.view).unwrap().clone();
        let replace = self.selected(self.view);
        let revision = self
            .store
            .documents()
            .snapshot(self.document)
            .unwrap()
            .revision;
        let insertion = insert(
            &mut self.store,
            &view,
            revision,
            vec![PreparedSnippet { replace, expansion }],
            LIMITS,
        )
        .unwrap();
        Session::new(&self.store, insertion, INDENT, LIMITS).unwrap()
    }

    fn step(&mut self, session: &mut Session) -> Range<usize> {
        session
            .step(&mut self.store, true, |_| Err(EditorError::Refused))
            .unwrap();
        self.selected(self.view)
    }
}

fn attach(store: &mut EditorStore, document: DocumentId) -> ViewId {
    store
        .attach_view(
            ViewKey {
                window: "auto-whitespace".into(),
                pane: PaneId::new(),
                tab: TabId::new(),
            },
            document,
        )
        .unwrap()
}

#[test]
fn 커서에서_떨어진_편집은_자동_들여쓰기를_남기고_그_뒤로도_지우지_않는다() {
    let mut editor = Editor::with_line_break("    abc\nxyz\n");
    editor.replace_line(Some(editor.view), 2, "uvw");
    assert_eq!(editor.text(), "    abc\n    \nuvw\n");
    editor.place(editor.view, editor.text().len() - 1);
    type_text(&mut editor.store, editor.view, "1").unwrap();
    assert_eq!(editor.text(), "    abc\n    \nuvw1\n");
}

#[test]
fn 보기가_없는_편집은_자동_들여쓰기를_비우고_모든_보기의_커서를_옮기며_실행_취소_한_번으로_돌아온다()
 {
    let mut editor = Editor::with_line_break("    abc\nxyz\n");
    let other = attach(&mut editor.store, editor.document);
    editor.place(other, editor.text().len());
    editor.replace_line(None, 2, "uvw");
    assert_eq!(editor.text(), "    abc\n\nuvw\n");
    assert_eq!(editor.selected(editor.view), 8..8);
    assert_eq!(editor.selected(other), 13..13);
    editor.store.undo(editor.document).unwrap();
    assert_eq!(editor.text(), "    abc\n    \nxyz\n");
    assert_eq!(editor.selected(editor.view), 12..12);
    assert_eq!(editor.selected(other), 17..17);
}

#[test]
fn 스니펫은_위쪽의_자동_들여쓰기를_비워도_자리마다_제_글자를_고른다() {
    let mut editor = Editor::with_line_break("    abc\n\nend\n");
    editor.place(editor.view, "    abc\n    \n".len());
    let mut session = editor.insert_snippet("${1:one} ${2:two}$0");
    assert_eq!(editor.text(), "    abc\n\none two\nend\n");
    let first = editor.selected(editor.view);
    assert_eq!(&editor.text()[first], "one");
    session.replace(&mut editor.store, "1", None).unwrap();
    let second = editor.step(&mut session);
    assert_eq!(&editor.text()[second], "two");
    let last = editor.step(&mut session);
    assert_eq!(last.start, editor.text().find("\nend").unwrap());
}

#[test]
fn 스니펫의_앞_자리에_남은_자동_들여쓰기를_비워도_스니펫은_끝나지_않는다() {
    let mut editor = Editor::new("    ");
    editor.place(editor.view, "    ".len());
    let mut session = editor.insert_snippet("${1:one}\n${2:two}\n${3:three}$0");
    type_text(&mut editor.store, editor.view, "1").unwrap();
    insert_line_break(&mut editor.store, editor.view, INDENT).unwrap();
    assert!(session.synchronize(&editor.store));
    assert_eq!(editor.text(), "    1\n    \ntwo\nthree");
    editor.step(&mut session);
    type_text(&mut editor.store, editor.view, "2").unwrap();
    assert_eq!(editor.text(), "    1\n\n2\nthree");
    assert!(session.synchronize(&editor.store));
    let third = editor.step(&mut session);
    assert_eq!(&editor.text()[third], "three");
}

#[test]
fn 스니펫의_치환도_앞_자리에_남은_자동_들여쓰기를_비우고_다음_자리를_지킨다() {
    let mut editor = Editor::new("    ");
    editor.place(editor.view, "    ".len());
    let mut session = editor.insert_snippet("${1:one}\n${2:two}\n${3:three}$0");
    type_text(&mut editor.store, editor.view, "1").unwrap();
    insert_line_break(&mut editor.store, editor.view, INDENT).unwrap();
    assert!(session.synchronize(&editor.store));
    editor.step(&mut session);
    session.replace(&mut editor.store, "2", None).unwrap();
    assert_eq!(editor.text(), "    1\n\n2\nthree");
    let third = editor.step(&mut session);
    assert_eq!(&editor.text()[third], "three");
}

#[test]
fn 값_바꾸기는_위쪽의_자동_들여쓰기를_비워도_새_값의_자리를_돌려준다() {
    let mut editor = Editor::with_line_break("    abc\n9 true\n");
    editor.place(editor.view, "    abc\n    \n".len());
    let replaced = inplace_replace::run(&mut editor.store, editor.view, Direction::Next, None)
        .unwrap()
        .unwrap();
    assert_eq!(editor.text(), "    abc\n\n10 true\n");
    assert_eq!(&editor.text()[replaced], "10");
}
