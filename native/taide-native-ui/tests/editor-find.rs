#![cfg(feature = "native-host")]

use std::cell::Cell;

use egui::{
    Color32, Event, FontData, FontDefinitions, FontFamily, FontId, Key, Modifiers, RawInput, Vec2,
};
use taide_model::file::{EditorConfigOptions, FileSizeTier, OpenedFile};
use taide_model::ids::{PaneId, TabId};
use taide_native_editor::editing::{insert_line_break, type_text};
use taide_native_editor::find::{
    FindCaptures, FindOptions, FindPattern, FindPatternCompiler, FindPatternError,
    FindPatternOptions,
};
use taide_native_editor::indent::IndentOptions;
use taide_native_editor::store::{EditorLimits, EditorStore};
use taide_native_editor::view::{Selection, SelectionSet, ViewId, ViewKey};
use taide_native_ui::editor_find::{EditorFind, FindCommand, FindError};
use taide_native_ui::editor_find_widget::{
    FindAppearance, FindHistory, FindLook, FindMatching, FindSession, ICON_FAMILY, make_room, show,
};
use taide_native_ui::editor_surface::{
    EditorAppearance, EditorPresentation, EditorRequest, NativeEditor,
};

const HISTORY_LIMIT: usize = 8;
const BYTE_LIMIT: usize = 1024 * 1024;
const VIEW_WIDTH: f32 = 800.0;
const VIEW_HEIGHT: f32 = 400.0;
const LINE_HEIGHT: f32 = 21.0;
const FONT_SIZE: f32 = 14.0;
const PADDING: f32 = 8.0;
const CLOSE_GLYPH: char = '\u{ea76}';
const NEXT_GLYPH: char = '\u{ea9a}';
const REPLACE_TOGGLE_GLYPH: char = '\u{eab6}';
const MATCH_CASE_GLYPH: char = '\u{eab1}';
const REPLACE_GLYPH: char = '\u{eb3d}';
const REPLACE_ALL_GLYPH: char = '\u{eb3c}';
const PREVIOUS_GLYPH: char = '\u{eaa1}';
const WHOLE_WORD_GLYPH: char = '\u{eb7e}';
const REGEX_GLYPH: char = '\u{eb38}';
const PRESERVE_GLYPH: char = '\u{eb2e}';
const SELECTION_GLYPH: char = '\u{eb85}';
const COLLAPSE_GLYPH: char = '\u{eab4}';
const SETTLE_FRAMES: usize = 20;
const DISABLED: Color32 = Color32::from_rgb(1, 2, 3);
const RANGE: Color32 = Color32::from_rgb(4, 5, 6);
const SASH_INSET: f32 = 0.5;
const UNMATCHED_SEARCH: &str = "fish";
const SASH_DRAG: f32 = 30.0;
const SASH_CLEARANCE: f32 = 4.0;
const INDENT: IndentOptions = IndentOptions {
    tab_size: 4,
    insert_spaces: true,
};

#[derive(Default)]
struct RejectCompiler(Cell<usize>);

impl FindPatternCompiler for RejectCompiler {
    fn compile(
        &self,
        _: &str,
        _: FindPatternOptions,
    ) -> Result<Box<dyn FindPattern>, FindPatternError> {
        self.0.set(self.0.get() + 1);
        Err(FindPatternError("Invalid pattern".into()))
    }
}

fn fixture(text: &str, read_only: bool) -> (EditorStore, ViewId, EditorFind) {
    let mut store = EditorStore::new(EditorLimits {
        max_documents: 1,
        max_views: 2,
        max_undo_groups: HISTORY_LIMIT,
        max_document_bytes: BYTE_LIMIT,
    })
    .unwrap();
    let document = store
        .open_file(
            "/synthetic/find-widget.txt".into(),
            OpenedFile {
                path: "/synthetic/find-widget.txt".into(),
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
                window: "find-test".into(),
                pane: PaneId::new(),
                tab: TabId::new(),
            },
            document,
        )
        .unwrap();
    let mut find = EditorFind::default();
    find.options = FindOptions {
        match_case: true,
        ..Default::default()
    };
    (store, view, find)
}

fn text(store: &EditorStore, view: ViewId) -> String {
    store
        .documents()
        .snapshot(store.views().get(view).unwrap().document)
        .unwrap()
        .rope
        .to_string()
}

#[test]
fn 본문_찾기_장식은_반투명_테마색을_그대로_보존한다() {
    use taide_native_editor::decoration::{DecorationKind, InlineStyle};
    let (store, view, mut find) = fixture("cat dog cat", false);
    find.search = "cat".into();
    find.visible = true;
    find.refresh(&store, view, &RejectCompiler::default())
        .unwrap();
    let color = Color32::from_rgba_unmultiplied(209, 134, 22, 126);
    let layers = find.decorations(
        &store.views().get(view).unwrap().selection,
        &FindAppearance {
            highlight: color,
            ..appearance()
        },
    );
    assert_eq!(
        layers[1].items()[0].kind,
        DecorationKind::Inline(InlineStyle {
            background: Some(color.to_srgba_unmultiplied()),
            ..Default::default()
        })
    );
}

#[test]
fn 찾기_scroll_표식은_반투명색과_편집_anchor_숨김_오류_수명을_보존한다() {
    use taide_native_editor::decoration::{DecorationKind, OverviewLane};
    let (mut store, view, mut find) = fixture("cat dog cat", false);
    find.search = "cat".into();
    find.visible = true;
    find.refresh(&store, view, &RejectCompiler::default())
        .unwrap();
    let color = Color32::from_rgba_unmultiplied(209, 134, 22, 126);
    let minimap = Color32::from_rgba_unmultiplied(100, 200, 150, 90);
    let colors = taide_native_ui::editor_overview::OverviewColors {
        error: Color32::RED,
        warning: Color32::YELLOW,
        information: Color32::BLUE,
        find: color,
        minimap_find: minimap,
        bracket: Color32::GRAY,
        border: Color32::BLACK,
    };
    let layer = find.scroll_decorations(colors).unwrap();
    assert_eq!(layer.items().len(), 2);
    assert_eq!(
        layer.items()[0].kind,
        DecorationKind::Overview {
            lane: OverviewLane::Center,
            color: color.to_srgba_unmultiplied(),
            minimap: Some(minimap.to_srgba_unmultiplied())
        }
    );
    type_text(&mut store, view, "X").unwrap();
    let document = store.views().get(view).unwrap().document;
    assert_eq!(
        layer
            .tracking(store.changes_since(document, layer.revision()).unwrap())
            .unwrap()
            .items()[0]
            .bytes,
        1..4
    );
    find.visible = false;
    assert!(find.scroll_decorations(colors).is_none());
    find.visible = true;
    find.error = Some("invalid pattern".into());
    assert!(find.scroll_decorations(colors).is_none());
}

fn select(store: &mut EditorStore, view: ViewId, anchor: usize, head: usize) {
    let current = store.views().get(view).unwrap().clone();
    store
        .set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections: vec![Selection { anchor, head }],
            },
            current.scroll,
            current.folds,
        )
        .unwrap();
}

fn selected(store: &EditorStore, view: ViewId) -> Selection {
    store.views().get(view).unwrap().selection.selections[0]
}

#[test]
fn 찾기는_입력과_문서_revision이_변할_때만_다시_평가하고_오류를_보존한다() {
    let (mut store, view, mut find) = fixture("cat", false);
    let compiler = RejectCompiler::default();
    find.search = "[".into();
    find.options.is_regex = true;
    assert!(find.refresh(&store, view, &compiler).unwrap());
    assert!(!find.refresh(&store, view, &compiler).unwrap());
    assert_eq!(compiler.0.get(), 1);
    type_text(&mut store, view, "dog").unwrap();
    assert!(find.refresh(&store, view, &compiler).unwrap());
    assert_eq!(compiler.0.get(), 1);
    assert_eq!(find.error.as_deref(), Some("Invalid pattern"));
    find.options.is_regex = false;
    find.search = "cat".into();
    assert!(find.refresh(&store, view, &compiler).unwrap());
    assert!(find.error.is_none());
    assert_eq!(find.results().matches.len(), 1);
}

#[test]
fn 탐색은_순환하고_치환은_먼저_일치를_선택한_뒤_한_단계로_적용한다() {
    let (mut store, view, mut find) = fixture("cat dog cat", false);
    let compiler = RejectCompiler::default();
    find.search = "cat".into();
    find.replacement = "fish".into();
    find.refresh(&store, view, &compiler).unwrap();
    assert!(
        !find
            .execute(FindCommand::ReplaceOne, &mut store, view, &compiler, None)
            .unwrap()
    );
    assert_eq!(selected(&store, view), Selection { anchor: 0, head: 3 });
    assert_eq!(text(&store, view), "cat dog cat");
    assert!(
        find.execute(FindCommand::ReplaceOne, &mut store, view, &compiler, None)
            .unwrap()
    );
    assert_eq!(text(&store, view), "fish dog cat");
    assert_eq!(
        selected(&store, view),
        Selection {
            anchor: 9,
            head: 12
        }
    );
    find.execute(FindCommand::Next, &mut store, view, &compiler, None)
        .unwrap();
    assert_eq!(
        selected(&store, view),
        Selection {
            anchor: 9,
            head: 12
        }
    );
    let document = store.views().get(view).unwrap().document;
    assert!(store.undo(document).unwrap());
    assert_eq!(text(&store, view), "cat dog cat");
}

#[test]
fn 닫힌_찾기_창은_원본처럼_다음과_이전_일치로_가면_바꾸기_줄_없이_다시_보이고_초점을_가져가지_않는다()
 {
    for (command, search, target, count) in [
        (FindCommand::Next, "cat", 8..11, "2 of 2"),
        (FindCommand::Previous, "cat", 8..11, "2 of 2"),
        (FindCommand::Next, "missing", 0..3, "No results"),
        (FindCommand::NextSelection, "dog", 8..11, "2 of 2"),
    ] {
        let mut scene = Scene::new("cat dog cat", FindCommand::OpenReplace);
        scene.find.search = search.into();
        scene.execute(FindCommand::Close);
        for _ in 0..SETTLE_FRAMES {
            scene.frame(Vec::new());
        }
        assert_eq!(scene.frame(Vec::new()).0, None);
        select(&mut scene.store, scene.view, 0, "cat".len());
        scene.execute(command);
        assert!(scene.find.visible, "{command:?} {search}");
        assert!(!scene.find.replace_visible, "{command:?} {search}");
        let (_, output) = scene.settle();
        assert_eq!(
            selected(&scene.store, scene.view),
            Selection {
                anchor: target.start,
                head: target.end,
            },
            "{command:?} {search}"
        );
        text_shape(&output, count);
        let shown = scene.find.search.clone();
        scene.frame(vec![Event::Text("typed".into())]);
        assert_eq!(scene.find.search, shown, "{command:?} {search}");
    }
}

#[test]
fn 하나_바꾸기는_다른_줄의_자동_들여쓰기를_비워도_바로_다음_일치를_고른다() {
    for (content, replaced) in [
        ("    alpha\nfoo foo foo", "    alpha\n\nx foo foo"),
        ("    alpha\nfoo한글 foo", "    alpha\n\nx한글 foo"),
        ("    foo foo", "    x foo\n"),
    ] {
        let (mut store, view, mut find) = fixture(content, false);
        let compiler = RejectCompiler::default();
        let line_end = content.find('\n').unwrap_or(content.len());
        select(&mut store, view, line_end, line_end);
        insert_line_break(&mut store, view, INDENT).unwrap();
        let first = text(&store, view).find("foo").unwrap();
        select(&mut store, view, first, first + "foo".len());
        find.search = "foo".into();
        find.replacement = "x".into();
        find.refresh(&store, view, &compiler).unwrap();
        let outcome = find.execute(FindCommand::ReplaceOne, &mut store, view, &compiler, None);
        assert!(outcome.unwrap(), "{content:?}");
        assert_eq!(text(&store, view), replaced);
        let next = replaced.find("foo").unwrap();
        assert_eq!(
            selected(&store, view),
            Selection {
                anchor: next,
                head: next + "foo".len()
            },
            "{content:?}"
        );
    }
}

#[test]
fn 선택_범위는_여러_줄에서_줄_경계를_맞추고_치환과_undo를_따라간다() {
    const FIRST_TWO_LINES: std::ops::Range<usize> = 0..15;
    const REPLACED_FIRST_TWO_LINES: std::ops::Range<usize> = 0..17;
    let (mut store, view, mut find) = fixture("cat one\ncat two\ncat three", false);
    let compiler = RejectCompiler::default();
    find.search = "cat".into();
    find.replacement = "fish".into();
    select(&mut store, view, 2, 16);
    find.execute(FindCommand::ToggleScope, &mut store, view, &compiler, None)
        .unwrap();
    assert_eq!(find.scopes(), [FIRST_TWO_LINES]);
    assert_eq!(find.results().matches.len(), 2);
    find.execute(FindCommand::ReplaceAll, &mut store, view, &compiler, None)
        .unwrap();
    assert_eq!(text(&store, view), "fish one\nfish two\ncat three");
    assert_eq!(find.scopes(), [REPLACED_FIRST_TWO_LINES]);
    let document = store.views().get(view).unwrap().document;
    store.undo(document).unwrap();
    find.refresh(&store, view, &compiler).unwrap();
    assert_eq!(find.scopes(), [FIRST_TWO_LINES]);
    assert_eq!(find.results().matches.len(), 2);
    find.execute(FindCommand::Close, &mut store, view, &compiler, None)
        .unwrap();
    assert!(find.scopes().is_empty());
    assert!(!find.visible);
}

#[test]
fn 수집_상한_뒤의_일치도_탐색하고_전체_치환은_옵션을_유지한다() {
    const MATCHES: usize = 20_000;
    let before = "cat cats\n".repeat(MATCHES);
    let (mut store, view, mut find) = fixture(&before, false);
    let compiler = RejectCompiler::default();
    find.search = "cat".into();
    find.replacement = "dog".into();
    find.options.whole_word = true;
    find.refresh(&store, view, &compiler).unwrap();
    assert!(find.results().limit_reached);
    let last = before.len() - "cat cats\n".len();
    select(&mut store, view, last, last);
    find.navigate(&mut store, view, true, true).unwrap();
    assert_eq!(
        selected(&store, view),
        Selection {
            anchor: last,
            head: last + 3
        }
    );
    find.execute(FindCommand::ReplaceAll, &mut store, view, &compiler, None)
        .unwrap();
    assert_eq!(text(&store, view), "dog cats\n".repeat(MATCHES));
}

#[test]
fn 읽기_전용_문서는_탐색할_수_있고_치환은_문서를_수정하지_않는다() {
    let (mut store, view, mut find) = fixture("cat cat", true);
    let compiler = RejectCompiler::default();
    find.execute(FindCommand::Open, &mut store, view, &compiler, None)
        .unwrap();
    assert_eq!(find.search, "cat");
    find.execute(FindCommand::Next, &mut store, view, &compiler, None)
        .unwrap();
    for command in [
        FindCommand::OpenReplace,
        FindCommand::ReplaceOne,
        FindCommand::ReplaceAll,
    ] {
        assert!(matches!(
            find.execute(command, &mut store, view, &compiler, None),
            Err(FindError::Editor(
                taide_native_editor::document::EditorError::ReadOnly
            ))
        ));
    }
    assert_eq!(text(&store, view), "cat cat");
}

fn appearance() -> FindAppearance {
    FindAppearance {
        background: Color32::BLACK,
        border: Color32::GRAY,
        foreground: Color32::WHITE,
        input_background: Color32::BLACK,
        input_foreground: Color32::WHITE,
        input_border: Color32::GRAY,
        focus: Color32::BLUE,
        active_background: Color32::BLUE,
        active_foreground: Color32::WHITE,
        active_border: Color32::BLUE,
        hover: Color32::GRAY,
        error: Color32::RED,
        disabled: DISABLED,
        highlight: Color32::YELLOW,
        current_match: Color32::YELLOW,
        range: RANGE,
        scope: Color32::TRANSPARENT,
        shadow: Color32::BLACK,
        quick_input_background: Color32::BLACK,
        quick_input_foreground: Color32::WHITE,
        placeholder: Color32::GRAY,
        error_background: Color32::BLACK,
        error_foreground: Color32::WHITE,
    }
}

fn editor() -> NativeEditor {
    NativeEditor {
        appearance: EditorAppearance {
            font: FontId::monospace(FONT_SIZE),
            line_height: LINE_HEIGHT,
            horizontal_padding: PADDING,
            background: Color32::BLACK,
            foreground: Color32::WHITE,
            muted: Color32::GRAY,
            selection: Color32::BLUE,
            cursor: Color32::WHITE,
            current_line: Color32::TRANSPARENT,
            line_numbers: true,
            indent: "    ".into(),
        },
    }
}

fn context() -> egui::Context {
    let context = egui::Context::default();
    let mut definitions = FontDefinitions::default();
    definitions.font_data.insert(
        ICON_FAMILY.into(),
        std::sync::Arc::new(FontData::from_static(include_bytes!(
            "../../taide-native-app/assets/codicons/codicon.ttf"
        ))),
    );
    definitions.families.insert(
        FontFamily::Name(ICON_FAMILY.into()),
        vec![ICON_FAMILY.into()],
    );
    context.set_fonts(definitions);
    context
}

fn frame(
    context: &egui::Context,
    events: Vec<Event>,
    find: &mut EditorFind,
    history: &mut FindHistory,
    store: &mut EditorStore,
    view: ViewId,
) -> bool {
    frame_with_shapes(context, events, find, history, store, view).0
}

fn frame_with_shapes(
    context: &egui::Context,
    events: Vec<Event>,
    find: &mut EditorFind,
    history: &mut FindHistory,
    store: &mut EditorStore,
    view: ViewId,
) -> (bool, Vec<egui::epaint::ClippedShape>) {
    let (editor_focused, _, output) = frame_output(context, events, find, history, store, view);
    (editor_focused, output.shapes)
}

fn frame_output(
    context: &egui::Context,
    events: Vec<Event>,
    find: &mut EditorFind,
    history: &mut FindHistory,
    store: &mut EditorStore,
    view: ViewId,
) -> (bool, Option<egui::Rect>, egui::FullOutput) {
    let mut editor_focused = false;
    let mut widget_rect = None;
    let mut output = context.run_ui(
        RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                Vec2::new(VIEW_WIDTH, VIEW_HEIGHT),
            )),
            events,
            ..Default::default()
        },
        |ui| {
            let editor = editor();
            let presentation = EditorPresentation::default();
            let widget = show(
                ui,
                FindSession { find, history },
                store,
                view,
                FindMatching {
                    compiler: &RejectCompiler::default(),
                    rules: None,
                },
                FindLook {
                    appearance: &appearance(),
                    editor: &editor,
                    options: &presentation.options,
                    keymap_overrides: None,
                },
                |_, _, _| false,
            )
            .unwrap();
            widget_rect = widget.rect;
            let room = make_room(find, store, view, &widget).unwrap();
            let layers =
                find.decorations(&store.views().get(view).unwrap().selection, &appearance());
            let layers = layers.iter().collect::<Vec<_>>();
            let output = editor
                .show_request_with_extras(
                    ui,
                    store,
                    view,
                    EditorRequest {
                        request_focus: widget.request_editor_focus,
                        keymap: |_: &egui::Ui, _: &Event, _: bool| false,
                        route: |response: &egui::Response| {
                            response.ctx.keyboard_input_route(response.id)
                        },
                        presentation: &presentation,
                        tokens: |_: &EditorStore| None,
                        language: None,
                        decorations: &layers,
                        fold_commands: &[],
                        #[cfg(feature = "native-host")]
                        syntax_folds: None,
                        #[cfg(feature = "native-host")]
                        documentation: None,
                        #[cfg(feature = "native-host")]
                        documentation_commands: &[],
                        #[cfg(feature = "native-host")]
                        completion: None,
                        #[cfg(feature = "native-host")]
                        completion_commands: &[],
                        fold_controls: None,
                        #[cfg(feature = "native-host")]
                        problems: None,
                        #[cfg(feature = "native-host")]
                        locations: None,
                    },
                    |_, _, _, _, _| false,
                    &room,
                )
                .unwrap();
            find.observe_selection(store, view, &output.geometry)
                .unwrap();
            editor_focused = output.response.has_focus();
        },
    );
    output.textures_delta.clear();
    (editor_focused, widget_rect, output)
}

fn hover_cursor(
    context: &egui::Context,
    position: egui::Pos2,
    find: &mut EditorFind,
    history: &mut FindHistory,
    store: &mut EditorStore,
    view: ViewId,
) -> egui::CursorIcon {
    frame(
        context,
        vec![Event::PointerMoved(position)],
        find,
        history,
        store,
        view,
    );
    frame_output(context, Vec::new(), find, history, store, view)
        .2
        .platform_output
        .cursor_icon
}

fn glyph_center(output: &egui::FullOutput, glyph: char) -> egui::Pos2 {
    output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if text.galley.job.text == glyph.to_string() => {
                Some(egui::Rect::from_min_size(text.pos, text.galley.size()).center())
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("{glyph:?} 를 그리지 않았습니다"))
}

fn key(key: Key, modifiers: Modifiers) -> Event {
    Event::Key {
        key,
        physical_key: Some(key),
        pressed: true,
        repeat: false,
        modifiers,
    }
}

#[test]
fn 찾기_입력과_탐색은_문서_타이핑으로_새지_않고_닫으면_문서로_포커스를_돌린다() {
    let (mut store, view, mut find) = fixture("cat dog cat", false);
    let compiler = RejectCompiler::default();
    let context = context();
    let mut history = FindHistory::default();
    find.execute(FindCommand::Open, &mut store, view, &compiler, None)
        .unwrap();
    assert!(!frame(
        &context,
        vec![],
        &mut find,
        &mut history,
        &mut store,
        view
    ));
    frame(
        &context,
        vec![Event::Text("dog".into())],
        &mut find,
        &mut history,
        &mut store,
        view,
    );
    assert_eq!(find.search, "dog");
    assert_eq!(text(&store, view), "cat dog cat");
    assert_eq!(selected(&store, view), Selection { anchor: 4, head: 7 });
    frame(
        &context,
        vec![key(Key::Enter, Modifiers::NONE)],
        &mut find,
        &mut history,
        &mut store,
        view,
    );
    assert_eq!(text(&store, view), "cat dog cat");
    assert!(frame(
        &context,
        vec![key(Key::Escape, Modifiers::NONE)],
        &mut find,
        &mut history,
        &mut store,
        view
    ));
    assert!(!find.visible);
    frame(
        &context,
        vec![Event::Text("fish".into())],
        &mut find,
        &mut history,
        &mut store,
        view,
    );
    assert_eq!(text(&store, view), "cat fish cat");
}

#[test]
fn 치환_입력의_enter는_문서에_줄바꿈을_넣지_않고_치환한다() {
    let (mut store, view, mut find) = fixture("cat cat", false);
    let compiler = RejectCompiler::default();
    let context = context();
    let mut history = FindHistory::default();
    select(&mut store, view, 0, 3);
    find.execute(FindCommand::OpenReplace, &mut store, view, &compiler, None)
        .unwrap();
    frame(&context, vec![], &mut find, &mut history, &mut store, view);
    frame(
        &context,
        vec![Event::Text("dog".into())],
        &mut find,
        &mut history,
        &mut store,
        view,
    );
    assert_eq!(find.replacement, "dog");
    frame(
        &context,
        vec![key(Key::Enter, Modifiers::NONE)],
        &mut find,
        &mut history,
        &mut store,
        view,
    );
    assert_eq!(text(&store, view), "dog cat");
    assert_eq!(selected(&store, view), Selection { anchor: 4, head: 7 });
    assert_eq!(history.replacement(), ["dog"]);
}

#[test]
fn 찾기_입력의_ctrl_enter는_검색어에만_줄바꿈을_넣고_tab_enter는_옵션을_전환한다() {
    let (mut store, view, mut find) = fixture("cat\ncat", false);
    let compiler = RejectCompiler::default();
    let context = context();
    let mut history = FindHistory::default();
    find.execute(FindCommand::Open, &mut store, view, &compiler, None)
        .unwrap();
    frame(&context, vec![], &mut find, &mut history, &mut store, view);
    let input_focus = context.memory(|memory| memory.focused()).unwrap();
    frame(
        &context,
        vec![key(Key::ArrowRight, Modifiers::NONE)],
        &mut find,
        &mut history,
        &mut store,
        view,
    );
    frame(
        &context,
        vec![key(Key::Enter, Modifiers::CTRL)],
        &mut find,
        &mut history,
        &mut store,
        view,
    );
    assert_eq!(context.memory(|memory| memory.focused()), Some(input_focus));
    assert_eq!(find.search, "cat\n");
    assert_eq!(text(&store, view), "cat\ncat");
    frame(
        &context,
        vec![key(Key::Tab, Modifiers::NONE)],
        &mut find,
        &mut history,
        &mut store,
        view,
    );
    frame(
        &context,
        vec![key(Key::Enter, Modifiers::NONE)],
        &mut find,
        &mut history,
        &mut store,
        view,
    );
    assert!(!find.options.match_case);
    assert_eq!(find.search, "cat\n");
    assert_eq!(text(&store, view), "cat\ncat");
}

#[test]
fn 일치_번호_입력은_음수_순번을_미리_선택하고_enter로_확정한다() {
    let (mut store, view, mut find) = fixture("cat cat cat", false);
    let compiler = RejectCompiler::default();
    let context = context();
    let mut history = FindHistory::default();
    find.execute(FindCommand::Open, &mut store, view, &compiler, None)
        .unwrap();
    frame(&context, vec![], &mut find, &mut history, &mut store, view);
    find.execute(FindCommand::GoToMatch, &mut store, view, &compiler, None)
        .unwrap();
    frame(&context, vec![], &mut find, &mut history, &mut store, view);
    frame(
        &context,
        vec![Event::Text("-1".into())],
        &mut find,
        &mut history,
        &mut store,
        view,
    );
    assert_eq!(find.match_number.as_deref(), Some("-1"));
    assert_eq!(
        selected(&store, view),
        Selection {
            anchor: 8,
            head: 11
        }
    );
    frame(
        &context,
        vec![key(Key::Enter, Modifiers::NONE)],
        &mut find,
        &mut history,
        &mut store,
        view,
    );
    assert!(find.match_number.is_none());
    assert_eq!(text(&store, view), "cat cat cat");
}

#[test]
fn 찾기_입력에서_치환을_열면_검색어를_유지하고_치환_입력에_포커스를_준다() {
    let (mut store, view, mut find) = fixture("cat dog", false);
    let compiler = RejectCompiler::default();
    let context = context();
    let mut history = FindHistory::default();
    find.execute(FindCommand::Open, &mut store, view, &compiler, None)
        .unwrap();
    frame(&context, vec![], &mut find, &mut history, &mut store, view);
    select(&mut store, view, 4, 7);
    find.execute(FindCommand::OpenReplace, &mut store, view, &compiler, None)
        .unwrap();
    frame(&context, vec![], &mut find, &mut history, &mut store, view);
    frame(
        &context,
        vec![Event::Text("fish".into())],
        &mut find,
        &mut history,
        &mut store,
        view,
    );
    assert_eq!(find.search, "cat");
    assert_eq!(find.replacement, "fish");
    assert_eq!(text(&store, view), "cat dog");
}

#[test]
fn 본문에서_치환을_열면_원본처럼_선택이_한_줄_안일_때만_치환_입력에_포커스를_준다() {
    for (range, search, replacement) in [
        ((0, 0), "fish", ""),
        ((0, 3), "cat", "fish"),
        ((3, 0), "cat", "fish"),
        ((0, 8), "fish", ""),
        ((11, 4), "fish", ""),
    ] {
        let (mut store, view, mut find) = fixture("cat dog\ncat dog\n", false);
        let compiler = RejectCompiler::default();
        let context = context();
        let mut history = FindHistory::default();
        frame(&context, vec![], &mut find, &mut history, &mut store, view);
        select(&mut store, view, range.0, range.1);
        find.execute(FindCommand::OpenReplace, &mut store, view, &compiler, None)
            .unwrap();
        frame(&context, vec![], &mut find, &mut history, &mut store, view);
        frame(
            &context,
            vec![Event::Text("fish".into())],
            &mut find,
            &mut history,
            &mut store,
            view,
        );
        assert_eq!(
            (find.search.as_str(), find.replacement.as_str()),
            (search, replacement),
            "{range:?}"
        );
    }
}

#[test]
fn 비활성_찾기창은_이전_포커스가_남아도_키를_라우팅하거나_문서를_치환하지_않는다() {
    let (mut store, view, mut find) = fixture("cat cat", false);
    let compiler = RejectCompiler::default();
    let context = context();
    let mut history = FindHistory::default();
    select(&mut store, view, 0, 3);
    find.replacement = "dog".into();
    find.execute(FindCommand::OpenReplace, &mut store, view, &compiler, None)
        .unwrap();
    frame(&context, vec![], &mut find, &mut history, &mut store, view);
    let mut routed = 0;
    let mut output = context.run_ui(
        RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                Vec2::new(VIEW_WIDTH, VIEW_HEIGHT),
            )),
            events: vec![key(Key::Enter, Modifiers::NONE)],
            ..Default::default()
        },
        |ui| {
            ui.disable();
            show(
                ui,
                FindSession {
                    find: &mut find,
                    history: &mut history,
                },
                &mut store,
                view,
                FindMatching {
                    compiler: &compiler,
                    rules: None,
                },
                FindLook {
                    appearance: &appearance(),
                    editor: &editor(),
                    options: &EditorPresentation::default().options,
                    keymap_overrides: None,
                },
                |_, _, _| {
                    routed += 1;
                    false
                },
            )
            .unwrap();
        },
    );
    output.textures_delta.clear();
    assert_eq!(routed, 0);
    assert_eq!(text(&store, view), "cat cat");
}

#[test]
fn 대화상자_뒤의_찾기_창은_초점을_기다리며_매_프레임_다시_그리지_않는다() {
    const FADED_FRAMES: usize = 120;
    let mut scene = Scene::new("cat dog cat", FindCommand::Close);
    let modal = egui::LayerId::new(egui::Order::Foreground, egui::Id::new("modal"));
    let wait_after = |scene: &mut Scene, frames: usize| {
        let mut delay = None;
        for _ in 0..frames {
            scene
                .context
                .memory_mut(|memory| memory.set_modal_layer(modal));
            let (_, output) = scene.frame(Vec::new());
            delay = Some(output.viewport_output[&egui::ViewportId::ROOT].repaint_delay);
        }
        delay.unwrap()
    };
    wait_after(&mut scene, SETTLE_FRAMES);
    scene.execute(FindCommand::Open);
    for frames in [SETTLE_FRAMES, FADED_FRAMES] {
        assert!(!wait_after(&mut scene, frames).is_zero(), "{frames}");
    }
}

#[test]
fn 범위_추적이_유실되면_전체_문서로_넓혀_치환하지_않고_범위를_다시_선택하게_한다() {
    let (mut store, view, mut find) = fixture("cat\ncat", false);
    let compiler = RejectCompiler::default();
    find.search = "cat".into();
    find.replacement = "dog".into();
    select(&mut store, view, 0, 3);
    find.execute(FindCommand::ToggleScope, &mut store, view, &compiler, None)
        .unwrap();
    for _ in 0..=taide_native_editor::change_journal::MAX_JOURNAL_ENTRIES {
        type_text(&mut store, view, "x").unwrap();
    }
    let before = text(&store, view);
    assert!(
        find.execute(FindCommand::ReplaceAll, &mut store, view, &compiler, None)
            .is_err()
    );
    assert_eq!(text(&store, view), before);
    assert!(!find.scopes().is_empty());
    assert!(
        find.error
            .as_deref()
            .unwrap()
            .contains("Select the range again")
    );
    find.execute(FindCommand::ToggleScope, &mut store, view, &compiler, None)
        .unwrap();
    assert!(find.error.is_none());
    assert!(find.scopes().is_empty());
    assert_eq!(find.results().matches.len(), 1);
}

#[test]
fn 찾기_위젯_버튼과_옵션은_손가락이고_비활성_탐색은_화살표이며_크기_조절_띠는_os별_크기_조절_커서다()
 {
    for (os, resize) in [
        (
            egui::os::OperatingSystem::Mac,
            egui::CursorIcon::ResizeColumn,
        ),
        (
            egui::os::OperatingSystem::Windows,
            egui::CursorIcon::ResizeHorizontal,
        ),
    ] {
        let (mut store, view, mut find) = fixture("cat dog cat", false);
        let compiler = RejectCompiler::default();
        let context = context();
        context.set_os(os);
        let mut history = FindHistory::default();
        find.execute(FindCommand::Open, &mut store, view, &compiler, None)
            .unwrap();
        frame(
            &context,
            vec![Event::Text(UNMATCHED_SEARCH.into())],
            &mut find,
            &mut history,
            &mut store,
            view,
        );
        assert!(find.results().matches.is_empty());
        let (_, rect, painted) = frame_output(
            &context,
            Vec::new(),
            &mut find,
            &mut history,
            &mut store,
            view,
        );
        let rect = rect.expect("visible find widget");
        for glyph in [CLOSE_GLYPH, REPLACE_TOGGLE_GLYPH, MATCH_CASE_GLYPH] {
            assert_eq!(
                hover_cursor(
                    &context,
                    glyph_center(&painted, glyph),
                    &mut find,
                    &mut history,
                    &mut store,
                    view
                ),
                egui::CursorIcon::PointingHand,
                "{glyph:?}"
            );
        }
        assert_eq!(
            hover_cursor(
                &context,
                glyph_center(&painted, NEXT_GLYPH),
                &mut find,
                &mut history,
                &mut store,
                view
            ),
            egui::CursorIcon::Default
        );
        let sash = egui::pos2(rect.left() + SASH_INSET, rect.center().y);
        assert_eq!(
            hover_cursor(&context, sash, &mut find, &mut history, &mut store, view),
            resize,
            "{os:?}"
        );
        let button = |pressed| Event::PointerButton {
            pos: sash,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        frame(
            &context,
            vec![button(true)],
            &mut find,
            &mut history,
            &mut store,
            view,
        );
        frame(
            &context,
            vec![Event::PointerMoved(sash - Vec2::new(SASH_DRAG, 0.0))],
            &mut find,
            &mut history,
            &mut store,
            view,
        );
        let (_, _, dragged) = frame_output(
            &context,
            Vec::new(),
            &mut find,
            &mut history,
            &mut store,
            view,
        );
        assert_eq!(dragged.platform_output.cursor_icon, resize, "{os:?}");
        frame(
            &context,
            vec![button(false)],
            &mut find,
            &mut history,
            &mut store,
            view,
        );
    }
}

#[test]
fn 바꾸기와_모두_바꾸기는_원본처럼_검색어만_있으면_일치가_없어도_활성이고_누르면_문서와_오류를_바꾸지_않는다()
 {
    let (mut store, view, mut find) = fixture("cat dog cat", false);
    let compiler = RejectCompiler::default();
    let context = context();
    let mut history = FindHistory::default();
    find.replacement = "bird".into();
    find.execute(FindCommand::OpenReplace, &mut store, view, &compiler, None)
        .unwrap();
    assert!(find.search.is_empty());
    let (_, _, empty) = frame_output(
        &context,
        Vec::new(),
        &mut find,
        &mut history,
        &mut store,
        view,
    );
    let mut failures = Vec::new();
    for glyph in [REPLACE_GLYPH, REPLACE_ALL_GLYPH] {
        let cursor = hover_cursor(
            &context,
            glyph_center(&empty, glyph),
            &mut find,
            &mut history,
            &mut store,
            view,
        );
        if cursor != egui::CursorIcon::Default {
            failures.push(format!(
                "{glyph:?} with an empty search shows {cursor:?}, expected the disabled arrow"
            ));
        }
    }
    find.search = UNMATCHED_SEARCH.into();
    let (_, _, unmatched) = frame_output(
        &context,
        Vec::new(),
        &mut find,
        &mut history,
        &mut store,
        view,
    );
    assert!(find.results().matches.is_empty());
    for glyph in [REPLACE_GLYPH, REPLACE_ALL_GLYPH] {
        let position = glyph_center(&unmatched, glyph);
        let cursor = hover_cursor(
            &context,
            position,
            &mut find,
            &mut history,
            &mut store,
            view,
        );
        if cursor != egui::CursorIcon::PointingHand {
            failures.push(format!(
                "{glyph:?} with an unmatched search shows {cursor:?}, expected the enabled pointer"
            ));
        }
        for pressed in [true, false] {
            frame(
                &context,
                vec![Event::PointerButton {
                    pos: position,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                }],
                &mut find,
                &mut history,
                &mut store,
                view,
            );
        }
        if text(&store, view) != "cat dog cat" || find.error.is_some() {
            failures.push(format!(
                "pressing {glyph:?} without a match left {:?} and error {:?}",
                text(&store, view),
                find.error
            ));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn ime_조합_중인_입력은_다음_프레임의_enter를_탐색_명령으로_소비하지_않는다() {
    let (mut store, view, mut find) = fixture("cat cat", false);
    let compiler = RejectCompiler::default();
    let context = context();
    let mut history = FindHistory::default();
    find.execute(FindCommand::Open, &mut store, view, &compiler, None)
        .unwrap();
    frame(&context, vec![], &mut find, &mut history, &mut store, view);
    frame(
        &context,
        vec![Event::Ime(egui::ImeEvent::Preedit {
            text: "cat".into(),
            active_range_chars: None,
        })],
        &mut find,
        &mut history,
        &mut store,
        view,
    );
    let before = selected(&store, view);
    frame(
        &context,
        vec![key(Key::Enter, Modifiers::NONE)],
        &mut find,
        &mut history,
        &mut store,
        view,
    );
    assert_eq!(selected(&store, view), before);
    assert_eq!(text(&store, view), "cat cat");
}

struct LineStartCompiler;
struct LineStart;

impl FindPatternCompiler for LineStartCompiler {
    fn compile(
        &self,
        _: &str,
        _: FindPatternOptions,
    ) -> Result<Box<dyn FindPattern>, FindPatternError> {
        Ok(Box::new(LineStart))
    }
}
impl FindPattern for LineStart {
    fn captures_at(&self, _: &str, start: usize) -> Result<Option<FindCaptures>, FindPatternError> {
        Ok((start == 0).then_some(FindCaptures {
            groups: vec![Some(0..0)],
        }))
    }
}

#[test]
fn 길이가_없는_정규식_일치도_입력창에_포커스가_있을_때_문서에_보인다() {
    let (mut store, view, mut find) = fixture("cat", false);
    find.search = "^".into();
    find.options.is_regex = true;
    find.visible = true;
    find.refresh(&store, view, &LineStartCompiler).unwrap();
    let context = context();
    let mut history = FindHistory::default();
    let (_, shapes) =
        frame_with_shapes(&context, vec![], &mut find, &mut history, &mut store, view);
    assert!(shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Rect(rect) if rect.fill == Color32::YELLOW && rect.rect.width() > 0.0)));
}

fn sash_layers(output: &egui::FullOutput, widget: egui::Rect) -> Vec<(f32, f32, u8)> {
    let focus = appearance().focus;
    output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect)
                if rect.fill.b() > 0
                    && [rect.fill.r(), rect.fill.g()] == [focus.r(), focus.g()] =>
            {
                Some((clipped.clip_rect.intersect(rect.rect), rect.fill.a()))
            }
            _ => None,
        })
        .filter(|(rect, _)| rect.height() > widget.height() - SASH_CLEARANCE)
        .map(|(rect, alpha)| {
            (
                rect.left() - widget.left(),
                rect.right() - widget.left(),
                alpha,
            )
        })
        .collect()
}

#[test]
fn 찾기_위젯의_크기_조절_띠는_원본처럼_늘_2px이고_300ms_머문_뒤와_끄는_동안에만_3px로_넓어진다() {
    const REST: (f32, f32, u8) = (1.0, 3.0, u8::MAX);
    const HOVERED: (f32, f32, u8) = (1.0, 4.0, u8::MAX);
    const FRAMES_200_MS: usize = 12;
    const FRAMES_500_MS: usize = 30;
    let (mut store, view, mut find) = fixture("cat dog cat", false);
    let context = context();
    let mut history = FindHistory::default();
    find.execute(
        FindCommand::Open,
        &mut store,
        view,
        &RejectCompiler::default(),
        None,
    )
    .unwrap();
    let mut frames = |events: Vec<Event>, count: usize| {
        let mut shown = frame_output(&context, events, &mut find, &mut history, &mut store, view);
        for _ in 0..count {
            shown = frame_output(
                &context,
                Vec::new(),
                &mut find,
                &mut history,
                &mut store,
                view,
            );
        }
        let widget = shown.1.expect("visible find widget");
        (widget, sash_layers(&shown.2, widget))
    };
    let (widget, rest) = frames(Vec::new(), 1);
    let sash = egui::pos2(widget.left() + REST.0 + 1.0, widget.center().y);
    let away = widget.center_bottom() + Vec2::new(0.0, SASH_DRAG);
    let button = |pos, pressed| Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    let entered = frames(vec![Event::PointerMoved(sash)], FRAMES_200_MS).1;
    let hovered = frames(Vec::new(), FRAMES_500_MS).1;
    let left = frames(vec![Event::PointerMoved(away)], FRAMES_200_MS).1;
    let pressed = frames(
        vec![Event::PointerMoved(sash), button(sash, true)],
        FRAMES_200_MS,
    )
    .1;
    let dragged = frames(vec![Event::PointerMoved(away)], FRAMES_200_MS).1;
    let released = frames(vec![button(away, false)], FRAMES_200_MS).1;
    assert_eq!(
        [rest, entered, hovered, left, pressed, dragged, released],
        [
            vec![REST],
            vec![REST],
            vec![REST, HOVERED],
            vec![REST],
            vec![REST, HOVERED],
            vec![REST, HOVERED],
            vec![REST],
        ]
    );
}

struct Scene {
    store: EditorStore,
    view: ViewId,
    find: EditorFind,
    context: egui::Context,
    history: FindHistory,
}

impl Scene {
    fn new(text: &str, command: FindCommand) -> Self {
        let (store, view, find) = fixture(text, false);
        let mut scene = Self {
            store,
            view,
            find,
            context: context(),
            history: FindHistory::default(),
        };
        scene.execute(command);
        scene
    }

    fn execute(&mut self, command: FindCommand) {
        self.find
            .execute(
                command,
                &mut self.store,
                self.view,
                &RejectCompiler::default(),
                None,
            )
            .unwrap();
    }

    fn frame(&mut self, events: Vec<Event>) -> (Option<egui::Rect>, egui::FullOutput) {
        let (_, rect, output) = frame_output(
            &self.context,
            events,
            &mut self.find,
            &mut self.history,
            &mut self.store,
            self.view,
        );
        (rect, output)
    }

    fn settle(&mut self) -> (egui::Rect, egui::FullOutput) {
        for _ in 0..SETTLE_FRAMES {
            self.frame(Vec::new());
        }
        let (rect, output) = self.frame(Vec::new());
        (rect.expect("visible find widget"), output)
    }
}

fn text_shape<'a>(output: &'a egui::FullOutput, text: &str) -> &'a egui::epaint::TextShape {
    output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(shape) if shape.galley.job.text == text => Some(shape),
            _ => None,
        })
        .unwrap_or_else(|| panic!("{text:?} 를 그리지 않았습니다"))
}

fn rects(output: &egui::FullOutput) -> impl Iterator<Item = &egui::epaint::RectShape> {
    output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect) => Some(rect),
            _ => None,
        })
}

fn relative(rect: egui::Rect, origin: egui::Pos2) -> [f32; 4] {
    let rect = rect.translate(-origin.to_vec2());
    [rect.left(), rect.top(), rect.right(), rect.bottom()]
}

#[test]
fn 찾기_창의_입력_칸과_단추는_원본_css에서_계산한_자리에_놓인다() {
    let mut scene = Scene::new("cat dog cat", FindCommand::OpenReplace);
    let (widget, output) = scene.settle();
    assert_eq!(widget.size(), Vec2::new(419.0, 62.0));
    let centers = [
        COLLAPSE_GLYPH,
        MATCH_CASE_GLYPH,
        WHOLE_WORD_GLYPH,
        REGEX_GLYPH,
        PREVIOUS_GLYPH,
        NEXT_GLYPH,
        SELECTION_GLYPH,
        CLOSE_GLYPH,
        PRESERVE_GLYPH,
        REPLACE_GLYPH,
        REPLACE_ALL_GLYPH,
    ]
    .map(|glyph| {
        let center = glyph_center(&output, glyph) - widget.min;
        (glyph, center.x, center.y)
    });
    assert_eq!(
        centers,
        [
            (COLLAPSE_GLYPH, 15.0, 32.0),
            (MATCH_CASE_GLYPH, 199.0, 17.0),
            (WHOLE_WORD_GLYPH, 221.0, 17.0),
            (REGEX_GLYPH, 243.0, 17.0),
            (PREVIOUS_GLYPH, 338.0, 17.0),
            (NEXT_GLYPH, 357.0, 17.0),
            (SELECTION_GLYPH, 379.0, 18.0),
            (CLOSE_GLYPH, 406.0, 14.0),
            (PRESERVE_GLYPH, 243.0, 45.0),
            (REPLACE_GLYPH, 266.0, 45.0),
            (REPLACE_ALL_GLYPH, 285.0, 45.0),
        ]
    );
    let inputs = rects(&output)
        .filter(|rect| rect.stroke.color == appearance().input_border && rect.rect != widget)
        .map(|rect| relative(rect.rect, widget.min))
        .collect::<Vec<_>>();
    assert_eq!(
        inputs,
        [[27.0, 4.0, 255.0, 29.0], [27.0, 32.0, 255.0, 57.0]]
    );
    let count = text_shape(&output, "No results");
    assert_eq!(count.pos.x - widget.left(), 260.0);
}

#[test]
fn 찾기_창의_입력_글과_안내_글은_원본처럼_칸의_왼쪽_7px에서_시작하고_세로_가운데다() {
    let mut scene = Scene::new("cat dog cat", FindCommand::OpenReplace);
    let (widget, output) = scene.settle();
    let middle = |shape: &egui::epaint::TextShape| {
        taide_native_ui::line_text::content_area(shape).center().y - widget.top()
    };
    for (text, center) in [("Find", 16.5), ("Replace", 44.5)] {
        let shape = text_shape(&output, text);
        assert_eq!(shape.pos.x - widget.left(), 34.0, "{text}");
        assert!((middle(shape) - center).abs() <= 1.0, "{text}");
    }
    scene.frame(vec![Event::Text(UNMATCHED_SEARCH.into())]);
    let (_, output) = scene.settle();
    let typed = text_shape(&output, UNMATCHED_SEARCH);
    assert_eq!(typed.pos.x - widget.left(), 34.0);
    assert!((middle(typed) - 16.5).abs() <= 1.0);
}

#[test]
fn 찾기_창은_원본처럼_모서리가_직각이고_그림자가_없으며_입력_칸만_4px로_둥글다() {
    let mut scene = Scene::new("cat dog cat", FindCommand::Open);
    let (widget, output) = scene.settle();
    assert!(rects(&output).all(|rect| rect.blur_width == 0.0));
    let frame = rects(&output)
        .find(|rect| rect.rect == widget)
        .expect("찾기 창의 바탕");
    assert_eq!(frame.corner_radius, egui::CornerRadius::ZERO);
    let bars = rects(&output)
        .filter(|rect| rect.fill == appearance().focus && rect.rect.height() > 25.0)
        .collect::<Vec<_>>();
    assert!(!bars.is_empty());
    assert!(
        bars.iter()
            .all(|rect| rect.corner_radius == egui::CornerRadius::ZERO)
    );
    for stroke in [appearance().input_border, appearance().focus] {
        let input = rects(&output)
            .find(|rect| rect.stroke.color == stroke && rect.rect != widget)
            .expect("입력 칸의 테두리");
        assert_eq!(input.corner_radius, egui::CornerRadius::same(4));
    }
}

#[test]
fn 선택_영역에서_찾기는_원본처럼_선택도_범위도_없으면_비활성이다() {
    let mut scene = Scene::new("cat dog cat", FindCommand::Open);
    let (_, output) = scene.settle();
    let center = glyph_center(&output, SELECTION_GLYPH);
    assert_eq!(
        text_shape(&output, &SELECTION_GLYPH.to_string()).fallback_color,
        appearance().foreground.gamma_multiply(0.4)
    );
    scene.frame(vec![Event::PointerMoved(center)]);
    assert_eq!(
        scene.frame(Vec::new()).1.platform_output.cursor_icon,
        egui::CursorIcon::Default
    );
    select(&mut scene.store, scene.view, 0, "cat".len());
    let (_, output) = scene.frame(Vec::new());
    assert_eq!(
        text_shape(&output, &SELECTION_GLYPH.to_string()).fallback_color,
        appearance().foreground
    );
    assert_eq!(
        scene.frame(Vec::new()).1.platform_output.cursor_icon,
        egui::CursorIcon::PointingHand
    );
    scene.execute(FindCommand::ToggleScope);
    select(&mut scene.store, scene.view, 0, 0);
    let (_, output) = scene.frame(Vec::new());
    assert_eq!(
        text_shape(&output, &SELECTION_GLYPH.to_string()).fallback_color,
        appearance().active_foreground
    );
}

#[test]
fn 찾기_창의_일치_개수는_69px보다_길면_원본처럼_칸이_늘어나_단추와_겹치지_않는다() {
    let mut scene = Scene::new(&"cat ".repeat(12_345), FindCommand::Open);
    scene.frame(vec![Event::Text("cat".into())]);
    scene.execute(FindCommand::Previous);
    scene.execute(FindCommand::Previous);
    let (_, output) = scene.settle();
    let count = output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if text.galley.job.text.contains(" of ") => {
                Some(text.pos.x + text.galley.size().x)
            }
            _ => None,
        })
        .expect("일치 개수");
    assert!(count <= glyph_center(&output, PREVIOUS_GLYPH).x - 8.0);
}

#[test]
fn 찾기_창을_닫은_채_옵션을_바꾸면_원본_크기의_직각_상자가_편집기_위쪽에_붙어_나온다() {
    let mut scene = Scene::new("cat dog cat", FindCommand::ToggleCase);
    scene.frame(Vec::new());
    let (rect, output) = scene.frame(Vec::new());
    let rect = rect.expect("찾기 옵션 상자");
    assert_eq!(rect.size(), Vec2::new(66.0, 20.0));
    assert_eq!(rect.top(), 0.0);
    assert!(rects(&output).all(|rect| rect.blur_width == 0.0));
    let frame = rects(&output)
        .find(|shape| shape.rect == rect)
        .expect("찾기 옵션 상자의 바탕");
    assert_eq!(frame.corner_radius, egui::CornerRadius::ZERO);
    let centers = [MATCH_CASE_GLYPH, WHOLE_WORD_GLYPH, REGEX_GLYPH]
        .map(|glyph| glyph_center(&output, glyph).x - rect.left());
    assert_eq!(centers, [12.0, 34.0, 56.0]);
}

#[test]
fn 대소문자_유지는_찾기_창이_닫혀_있으면_원본처럼_옵션_상자를_띄우지_않는다() {
    let mut scene = Scene::new("cat dog cat", FindCommand::TogglePreserveCase);
    scene.frame(Vec::new());
    assert_eq!(scene.frame(Vec::new()).0, None);
}

#[test]
fn 현재_일치는_원본처럼_찾기_색_한_겹만_칠하고_그_줄_전체에_띠를_깐다() {
    use taide_native_editor::decoration::{DecorationKind, InlineStyle};
    let mut scene = Scene::new("a\ncat\ncat\n", FindCommand::Open);
    let layers = |scene: &Scene, colors: &FindAppearance| {
        scene
            .find
            .decorations(
                &scene.store.views().get(scene.view).unwrap().selection,
                colors,
            )
            .iter()
            .flat_map(|layer| layer.items().to_vec())
            .map(|item| (item.bytes, item.kind))
            .collect::<Vec<_>>()
    };
    let colors = FindAppearance {
        highlight: Color32::from_rgb(7, 7, 7),
        current_match: Color32::from_rgb(8, 8, 8),
        ..appearance()
    };
    let inline = |color: Color32| {
        DecorationKind::Inline(InlineStyle {
            background: Some(color.to_srgba_unmultiplied()),
            ..Default::default()
        })
    };
    let band = DecorationKind::LineBackground(colors.range.to_srgba_unmultiplied());
    let (first, second) = (2..5, 6..9);
    select(&mut scene.store, scene.view, first.start, first.end);
    scene.find.search = "cat".into();
    scene.frame(Vec::new());
    select(&mut scene.store, scene.view, first.start, first.end);
    scene.find.search = "ca".into();
    scene.frame(Vec::new());
    scene.find.search = "cat".into();
    scene.execute(FindCommand::Next);
    assert_eq!(
        layers(&scene, &colors),
        [
            (first.clone(), inline(colors.highlight)),
            (second.clone(), inline(colors.current_match)),
            (second.clone(), band),
        ]
    );
    select(&mut scene.store, scene.view, first.start, first.end);
    assert_eq!(
        layers(&scene, &colors),
        [
            (first, inline(colors.highlight)),
            (second, inline(colors.highlight)),
        ]
    );
}

#[test]
fn 다음_줄의_처음에서_끝나는_일치는_원본처럼_앞줄까지만_띠를_깐다() {
    use taide_native_editor::decoration::DecorationKind;
    let mut scene = Scene::new("cat\ndog\n", FindCommand::Open);
    scene.find.search = "cat\n".into();
    scene.execute(FindCommand::Next);
    let layers = scene.find.decorations(
        &scene.store.views().get(scene.view).unwrap().selection,
        &appearance(),
    );
    let bands = layers
        .iter()
        .flat_map(|layer| layer.items())
        .filter(|item| matches!(item.kind, DecorationKind::LineBackground(_)))
        .map(|item| (item.bytes.start, item.bytes.end))
        .collect::<Vec<_>>();
    assert_eq!(bands, [(0, 3)]);
}

#[test]
fn 찾기_단추의_단축키는_monaco가_마지막에_등록한_것이고_사용자가_바꾸거나_지우면_따라간다() {
    for (command, mac, other) in [
        (FindCommand::Previous, "⇧Enter", "Shift+Enter"),
        (FindCommand::Next, "Enter", "Enter"),
        (FindCommand::Close, "Escape", "Escape"),
        (FindCommand::ToggleScope, "⌥⌘L", "Alt+L"),
        (FindCommand::ReplaceOne, "Enter", "Enter"),
        (FindCommand::ReplaceAll, "⌘Enter", "Ctrl+Alt+Enter"),
        (FindCommand::TogglePreserveCase, "⌥⌘P", "Alt+P"),
    ] {
        assert_eq!(command.shortcut(None, true).as_deref(), Some(mac));
        assert_eq!(command.shortcut(None, false).as_deref(), Some(other));
    }
    assert_eq!(FindCommand::Open.shortcut(None, true), None);
    let assigned =
        r#"[{"actionId":"monaco.editor.action.nextMatchFindAction","key":"j","mods":["mod"]}]"#;
    assert_eq!(
        FindCommand::Next.shortcut(Some(assigned), true).as_deref(),
        Some("⌘J")
    );
    assert_eq!(
        FindCommand::Previous
            .shortcut(Some(assigned), true)
            .as_deref(),
        Some("⇧Enter")
    );
    let removed = r#"[{"actionId":"monaco.editor.action.nextMatchFindAction","key":"","mods":[]}]"#;
    assert_eq!(FindCommand::Next.shortcut(Some(removed), true), None);
}

#[test]
fn 긴_검색어는_원본처럼_줄을_바꾸지_않고_커서가_보이게_옆으로_밀리며_여러_줄이면_칸이_커진다() {
    const LONG: &str = "a very long query that does not fit in the find input at all";
    let mut scene = Scene::new("cat dog cat", FindCommand::Open);
    scene.frame(Vec::new());
    scene.frame(vec![Event::Text(LONG.into())]);
    let (widget, output) = scene.settle();
    assert_eq!(widget.height(), 33.0);
    let shape = text_shape(&output, LONG);
    assert_eq!(shape.galley.rows.len(), 1);
    let end = shape.pos.x + shape.galley.size().x - widget.left();
    assert!((180.0..=184.0).contains(&end), "{end}");
    scene.frame(vec![key(Key::Enter, Modifiers::CTRL)]);
    scene.frame(vec![Event::Text("second".into())]);
    let (widget, output) = scene.settle();
    assert_eq!(scene.find.search, format!("{LONG}\nsecond"));
    assert_eq!(widget.height(), 52.0);
    assert_eq!(text_shape(&output, &scene.find.search).galley.rows.len(), 2);
}

#[test]
fn 찾기_창의_크기_조절은_원본처럼_기본_폭보다_좁아지지_않는다() {
    let mut scene = Scene::new("cat dog cat", FindCommand::Open);
    let (widget, _) = scene.settle();
    let sash = egui::pos2(widget.left() + 1.0, widget.center().y);
    let button = |pos, pressed| Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    scene.frame(vec![Event::PointerMoved(sash)]);
    scene.frame(vec![button(sash, true)]);
    let right = sash + Vec2::new(100.0, 0.0);
    scene.frame(vec![Event::PointerMoved(right)]);
    assert_eq!(scene.settle().0.width(), 419.0);
    let left = sash - Vec2::new(60.0, 0.0);
    scene.frame(vec![Event::PointerMoved(left)]);
    scene.frame(vec![button(left, false)]);
    assert!(scene.settle().0.width() > 419.0);
}

#[test]
fn 찾기_창의_크기_조절_띠를_두_번_누르면_원본처럼_가장_넓어지고_넓은_창은_기본_폭으로_돌아온다() {
    const WIDEST: f32 = VIEW_WIDTH - 2.0 * 14.0 - 15.0;
    let button = |pos, pressed| Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    let sash = |scene: &mut Scene| {
        let (widget, _) = scene.settle();
        egui::pos2(widget.left() + 1.0, widget.center().y)
    };
    let double_click = |scene: &mut Scene| {
        let sash = sash(scene);
        scene.frame(vec![Event::PointerMoved(sash)]);
        for pressed in [true, false, true, false] {
            scene.frame(vec![button(sash, pressed)]);
        }
        scene.settle().0.width()
    };
    let mut scene = Scene::new("cat dog cat", FindCommand::Open);
    assert_eq!(scene.settle().0.width(), 419.0);
    assert_eq!(double_click(&mut scene), WIDEST);
    assert_eq!(double_click(&mut scene), 419.0);
    let start = sash(&mut scene);
    let left = start - Vec2::new(60.0, 0.0);
    scene.frame(vec![Event::PointerMoved(start)]);
    scene.frame(vec![button(start, true)]);
    scene.frame(vec![Event::PointerMoved(left)]);
    scene.frame(vec![button(left, false)]);
    let width = scene.settle().0.width();
    assert!(419.0 < width && width < WIDEST, "{width}");
    assert_eq!(double_click(&mut scene), 419.0);
    scene.frame(vec![key(Key::Escape, Modifiers::NONE)]);
    assert!(!scene.find.visible);
}

fn preedit(text: &str) -> Event {
    Event::Ime(egui::ImeEvent::Preedit {
        text: text.into(),
        active_range_chars: None,
    })
}

#[test]
fn 조합_중에_찾기_창_단추를_마우스로_누르면_조합하던_글자를_남기고_키가_다시_듣는다() {
    let click = |scene: &mut Scene, position: egui::Pos2| {
        scene.frame(vec![Event::PointerMoved(position)]);
        for pressed in [true, false] {
            scene.frame(vec![Event::PointerButton {
                pos: position,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }]);
        }
        scene.settle();
    };
    for (glyph, search) in [
        (MATCH_CASE_GLYPH, "\u{ac00}\u{b098}"),
        (NEXT_GLYPH, "\u{ac00}"),
    ] {
        let mut scene = Scene::new("\u{ac00} \u{ac00}\u{b098}", FindCommand::Open);
        scene.settle();
        scene.frame(vec![preedit("\u{ac00}")]);
        let (_, output) = scene.settle();
        click(&mut scene, glyph_center(&output, glyph));
        assert_eq!(scene.find.search, "\u{ac00}");
        scene.frame(vec![preedit("\u{b098}")]);
        scene.frame(vec![Event::Ime(egui::ImeEvent::Commit("\u{b098}".into()))]);
        assert_eq!(scene.find.search, search, "{glyph:?}");
        assert_eq!(text(&scene.store, scene.view), "\u{ac00} \u{ac00}\u{b098}");
        scene.frame(vec![key(Key::Escape, Modifiers::NONE)]);
        assert!(!scene.find.visible, "{glyph:?}");
    }
}
