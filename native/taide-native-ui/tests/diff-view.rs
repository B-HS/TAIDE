#![cfg(all(feature = "native-host", feature = "inspection"))]

use std::sync::Arc;

use egui::{
    Color32, Context, Event, FontId, FullOutput, Modifiers, PointerButton, Pos2, RawInput, Rect,
    Shape, pos2,
};
use taide_model::ids::{PaneId, TabId};
use taide_native_editor::diff_moves::{self, LineMapping, MovedText};
use taide_native_editor::diff_refine::{self, LineRange, RangeMapping};
use taide_native_editor::document::{DocumentId, VirtualKey, VirtualSide};
use taide_native_editor::document_symbols::{DocumentSymbols, Symbol, SymbolKind};
use taide_native_editor::find::{
    FindPattern, FindPatternCompiler, FindPatternError, FindPatternOptions,
};
use taide_native_editor::language_configuration::UntokenizedLines;
use taide_native_editor::sticky_model::StickyModel;
use taide_native_editor::store::{EditorLimits, EditorStore};
use taide_native_editor::view::{ScrollPosition, Selection, SelectionSet, ViewId, ViewKey};
use taide_native_ui::diff_view::{
    self, Colors, Find, FindKey, Hunk, Output, Request, Revert, SideSyntax, Tokens,
};
use taide_native_ui::editor_find::{EditorFind, FindCommand};
use taide_native_ui::editor_find_widget::{FindAppearance, FindHistory, ICON_FAMILY};
use taide_native_ui::editor_sticky_scroll::EditorStickyColors;
use taide_native_ui::editor_surface::{
    EditorAppearance, EditorPresentation, EditorTokens, ExtraZone, NativeEditor,
};

const ORIGINAL: &str = "one\ntwo\nthree\nfour\nfive\n";
const MODIFIED: &str = "zero\none\nTWO\nthree\nfive\n";
const HUNKS: [Hunk; 3] = [
    Hunk {
        old_start: 0,
        old_lines: 0,
        new_start: 1,
        new_lines: 1,
    },
    Hunk {
        old_start: 2,
        old_lines: 1,
        new_start: 3,
        new_lines: 1,
    },
    Hunk {
        old_start: 4,
        old_lines: 1,
        new_start: 4,
        new_lines: 0,
    },
];
const FONT_SIZE: f32 = 14.0;
const LINE_HEIGHT: f32 = 20.0;
const FRAME_STEP: f64 = 0.1;
const BYTE_LIMIT: usize = 4096;
const WIDE: egui::Vec2 = egui::vec2(1200.0, 600.0);
const NARROW: egui::Vec2 = egui::vec2(900.0, 600.0);
const CONTENT_WIDTH: f32 = WIDE.x - diff_view::OVERVIEW_TOTAL_WIDTH;
const SCROLL_TOP: f32 = 40.0;
const SASH_TARGET_X: f32 = 300.0;
const LANE_INSET: f32 = 2.0;
const HALF: f32 = 0.5;
const COLORS: Colors = Colors {
    inserted_line: Color32::from_rgb(1, 200, 1),
    removed_line: Color32::from_rgb(200, 1, 1),
    diagonal_fill: Color32::from_rgb(9, 9, 200),
    border: Color32::from_rgb(7, 7, 7),
    stage: Color32::from_rgb(150, 1, 150),
    foreground: Color32::WHITE,
    unchanged_code: Color32::from_rgb(3, 3, 90),
    unchanged_region: Color32::from_rgb(4, 90, 4),
    unchanged_region_foreground: Color32::from_rgb(250, 250, 5),
    inserted_text: Color32::from_rgb(2, 120, 60),
    removed_text: Color32::from_rgb(120, 2, 60),
    gutter_separator: Color32::from_rgb(6, 160, 160),
    toolbar_hover: Color32::from_rgb(160, 160, 6),
    focus_border: Color32::from_rgb(11, 12, 230),
    unchanged_region_shadow: Color32::from_rgb(13, 14, 15),
    disabled_foreground: Color32::from_rgb(140, 141, 142),
    toggled_background: Color32::from_rgb(16, 17, 210),
    inserted_overview: Color32::from_rgb(18, 220, 19),
    removed_overview: Color32::from_rgb(220, 20, 21),
    overview_background: Color32::from_rgb(22, 23, 24),
    viewport: Color32::from_rgb(25, 26, 180),
    viewport_hover: Color32::from_rgb(27, 28, 190),
    editor_shadow: Color32::from_rgb(29, 30, 31),
    message: taide_native_ui::editor_message::Colors {
        background: Color32::from_rgb(32, 33, 34),
        foreground: Color32::from_rgb(235, 236, 237),
        border: Color32::from_rgb(38, 39, 240),
    },
};
const INSERT_CODICON: &str = "\u{ea60}";
const REMOVE_CODICON: &str = "\u{eb3b}";
const EMPTY_CHANGE_WIDTH: f32 = 3.0;
const LONG_LINES: usize = 40;
const LONG_CHANGED_LINE: usize = 20;

const FIND_HEIGHT: f32 = 33.0;
const FIND_FRAMES: usize = 8;
const FIND: FindAppearance = FindAppearance {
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
    disabled: Color32::GRAY,
    highlight: Color32::from_rgb(41, 42, 243),
    current_match: Color32::from_rgb(44, 245, 46),
    range: Color32::TRANSPARENT,
    scope: Color32::TRANSPARENT,
    shadow: Color32::BLACK,
    quick_input_background: Color32::BLACK,
    quick_input_foreground: Color32::WHITE,
    placeholder: Color32::GRAY,
    error_background: Color32::BLACK,
    error_foreground: Color32::WHITE,
};

struct NoPatterns;

impl FindPatternCompiler for NoPatterns {
    fn compile(
        &self,
        _: &str,
        _: FindPatternOptions,
    ) -> Result<Box<dyn FindPattern>, FindPatternError> {
        Err(FindPatternError("no patterns".into()))
    }
}

struct NoTokens;

impl Tokens for NoTokens {
    fn tokens(&mut self, _: &EditorStore, _: DocumentId) -> Option<EditorTokens<'_>> {
        None
    }

    fn side(&mut self, _: DocumentId) -> Box<dyn SideSyntax + '_> {
        Box::new(UntokenizedLines)
    }
}

struct Fixture {
    context: Context,
    store: EditorStore,
    original: ViewId,
    modified: ViewId,
    editor: NativeEditor,
    presentation: EditorPresentation,
    time: f64,
    screen: egui::Vec2,
    side_by_side: bool,
    hunks: Vec<Hunk>,
    inner: Vec<RangeMapping>,
    hide_unchanged: bool,
    modified_writable: bool,
    moves: Vec<MovedText>,
    show_moves: bool,
    outline: Option<DocumentSymbols>,
    sticky_models: [Option<Arc<StickyModel>>; 2],
    finds: Option<[EditorFind; 2]>,
    find_history: FindHistory,
    find_commands: Vec<FindCommand>,
}

fn inner_changes(original: &str, modified: &str, hunks: &[Hunk]) -> Vec<RangeMapping> {
    let original_lines = diff_refine::split_lines(original);
    let modified_lines = diff_refine::split_lines(modified);
    hunks
        .iter()
        .filter(|hunk| hunk.old_lines > 0 && hunk.new_lines > 0)
        .flat_map(|hunk| {
            diff_refine::refine(
                &original_lines,
                &modified_lines,
                (
                    LineRange::from_hunk_side(hunk.old_start, hunk.old_lines),
                    LineRange::from_hunk_side(hunk.new_start, hunk.new_lines),
                ),
                true,
                &mut || true,
            )
            .mappings
        })
        .collect()
}

impl Fixture {
    fn new(screen: egui::Vec2) -> Self {
        Self::with(screen, ORIGINAL, MODIFIED, HUNKS.to_vec())
    }

    fn with(
        screen: egui::Vec2,
        original_text: &str,
        modified_text: &str,
        hunks: Vec<Hunk>,
    ) -> Self {
        let mut store = EditorStore::new(EditorLimits {
            max_documents: 2,
            max_views: 2,
            max_undo_groups: 4,
            max_document_bytes: BYTE_LIMIT,
        })
        .unwrap();
        let owner = TabId::new();
        let mut attach = |side, text: &str| {
            let document = store
                .open_virtual(
                    VirtualKey {
                        owner: owner.clone(),
                        side,
                    },
                    text,
                    "plaintext".into(),
                    true,
                )
                .unwrap();
            store
                .attach_view(
                    ViewKey {
                        window: "diff-view-fixture".into(),
                        pane: PaneId::new(),
                        tab: TabId::new(),
                    },
                    document,
                )
                .unwrap()
        };
        let original = attach(VirtualSide::Original, original_text);
        let modified = attach(VirtualSide::Modified, modified_text);
        Self {
            context: Context::default(),
            store,
            original,
            modified,
            editor: NativeEditor {
                appearance: EditorAppearance {
                    font: FontId::monospace(FONT_SIZE),
                    line_height: LINE_HEIGHT,
                    horizontal_padding: 0.0,
                    background: Color32::BLACK,
                    foreground: Color32::WHITE,
                    muted: Color32::GRAY,
                    selection: Color32::BLUE,
                    cursor: Color32::WHITE,
                    current_line: Color32::TRANSPARENT,
                    line_numbers: false,
                    indent: "    ".into(),
                },
            },
            presentation: EditorPresentation::default(),
            time: 0.0,
            screen,
            side_by_side: true,
            inner: inner_changes(original_text, modified_text, &hunks),
            hunks,
            hide_unchanged: false,
            modified_writable: false,
            moves: Vec::new(),
            show_moves: false,
            outline: None,
            sticky_models: [None, None],
            finds: None,
            find_history: FindHistory::default(),
            find_commands: Vec::new(),
        }
    }

    fn with_find(screen: egui::Vec2) -> Self {
        let mut fixture = Self::new(screen);
        fixture.finds = Some(Default::default());
        fixture.presentation.options.scroll_beyond_last_line = true;
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert(
            ICON_FAMILY.into(),
            Arc::new(egui::FontData::from_static(include_bytes!(
                "../../taide-native-app/assets/codicons/codicon.ttf"
            ))),
        );
        fonts.families.insert(
            egui::FontFamily::Name(ICON_FAMILY.into()),
            vec![ICON_FAMILY.into()],
        );
        fixture.context.set_fonts(fonts);
        fixture.frame(Vec::new());
        fixture
    }

    fn run_find(&mut self, command: FindCommand) -> (Output, FullOutput) {
        self.find_commands.push(command);
        for _ in 0..FIND_FRAMES {
            self.frame(Vec::new());
        }
        self.frame(Vec::new())
    }

    fn scroll_to(&mut self, view: ViewId, y: f32) {
        let current = self.store.views().get(view).unwrap().clone();
        self.store
            .set_view_state(
                view,
                current.selection,
                ScrollPosition { x: 0.0, y },
                current.folds,
            )
            .unwrap();
    }

    fn frame(&mut self, events: Vec<Event>) -> (Output, FullOutput) {
        let mut keymap = |_: &egui::Ui, _: &Event, _: usize, _: bool| FindKey::Unhandled;
        self.time += FRAME_STEP;
        let mut shown = None;
        let mut output = self.context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.screen)),
                time: Some(self.time),
                events,
                focused: true,
                ..Default::default()
            },
            |ui| {
                shown = Some(
                    diff_view::show(
                        ui,
                        &mut self.store,
                        &self.editor,
                        Request {
                            original: self.original,
                            modified: self.modified,
                            hunks: &self.hunks,
                            inner: &self.inner,
                            side_by_side: self.side_by_side,
                            stage_lanes: true,
                            hide_unchanged: self.hide_unchanged,
                            modified_writable: self.modified_writable,
                            ignore_trim_whitespace: false,
                            moves: &self.moves,
                            show_moves: self.show_moves,
                            outline: self.outline.as_ref(),
                            sticky_models: self.sticky_models.clone(),
                            presentation: &self.presentation,
                            colors: COLORS,
                            find: self.finds.as_mut().map(|[original, modified]| Find {
                                sides: [original, modified],
                                history: &mut self.find_history,
                                appearance: &FIND,
                                compiler: &NoPatterns,
                                keymap_overrides: None,
                                commands: std::mem::take(&mut self.find_commands),
                                keymap: &mut keymap,
                            }),
                        },
                        &mut NoTokens,
                    )
                    .unwrap(),
                );
            },
        );
        output.textures_delta.clear();
        (shown.unwrap(), output)
    }

    fn press(&mut self, position: Pos2) -> Output {
        let button = |pressed| Event::PointerButton {
            pos: position,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let (shown, _) = self.frame(vec![Event::PointerMoved(position), button(true)]);
        self.frame(vec![button(false)]);
        shown
    }
}

fn filled_tops(output: &FullOutput, color: Color32) -> Vec<f32> {
    let mut tops = output
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            Shape::Rect(rect) if rect.fill == color => Some(rect.rect.top()),
            _ => None,
        })
        .collect::<Vec<_>>();
    tops.sort_by(f32::total_cmp);
    tops.dedup();
    tops
}

fn painted_texts(output: &FullOutput) -> Vec<String> {
    output
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            Shape::Text(text) => Some(text.galley.text().to_owned()),
            _ => None,
        })
        .collect()
}

#[test]
fn 채움_띠는_짧은_쪽_hunk_뒤에_줄_수_차만큼_놓이고_맨_위_삽입은_첫_줄_위다() {
    let (original, modified) = diff_view::fillers(&HUNKS, &[], &|_| u32::MAX, LINE_HEIGHT);
    assert_eq!(
        original,
        vec![ExtraZone {
            after_line: None,
            height: LINE_HEIGHT
        }]
    );
    assert_eq!(
        modified,
        vec![ExtraZone {
            after_line: Some(3),
            height: LINE_HEIGHT
        }]
    );
    let inline = diff_view::inline_zones(&HUNKS, LINE_HEIGHT);
    assert_eq!(
        inline,
        vec![
            (
                ExtraZone {
                    after_line: Some(1),
                    height: LINE_HEIGHT
                },
                1..2
            ),
            (
                ExtraZone {
                    after_line: Some(3),
                    height: LINE_HEIGHT
                },
                3..4
            ),
        ]
    );
    assert_eq!(diff_view::stage_ranges(&HUNKS), vec![1..=1, 3..=3, 4..=4]);
    assert!(!diff_view::is_side_by_side(
        true,
        diff_view::INLINE_BREAKPOINT
    ));
    assert!(diff_view::is_side_by_side(
        true,
        diff_view::INLINE_BREAKPOINT + 1.0
    ));
    assert!(!diff_view::is_side_by_side(false, WIDE.x));
}

#[test]
fn 좌우_보기는_채움_띠로_같은_줄을_같은_높이에_두고_줄_배경과_빗금을_그린다() {
    let mut fixture = Fixture::new(WIDE);
    fixture.frame(Vec::new());
    let (shown, painted) = fixture.frame(Vec::new());
    assert!(shown.is_side_by_side);
    let original = shown.original.as_ref().expect("원본 편집기");
    let top = original.geometry.rect.top();
    assert_eq!(
        original.extra_zones,
        vec![Some(Rect::from_min_max(
            pos2(original.geometry.content_rect.left(), top),
            pos2(original.geometry.rect.right(), top + LINE_HEIGHT)
        ))]
    );
    let modified_zone = shown.modified.extra_zones[0].expect("수정 쪽 채움 띠");
    assert_eq!(modified_zone.top(), top + 4.0 * LINE_HEIGHT);
    assert_eq!(modified_zone.height(), LINE_HEIGHT);
    assert_eq!(
        filled_tops(&painted, COLORS.removed_line),
        vec![top + 2.0 * LINE_HEIGHT, top + 4.0 * LINE_HEIGHT]
    );
    assert_eq!(
        filled_tops(&painted, COLORS.inserted_line),
        vec![top, top + 2.0 * LINE_HEIGHT]
    );
    assert!(painted.shapes.iter().any(|shape| matches!(
        &shape.shape,
        Shape::LineSegment { stroke, .. } if stroke.color == COLORS.diagonal_fill
    )));
    let five = painted
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            Shape::Text(text) if text.galley.text() == "five" => Some(text.pos.y),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(five.len(), 2, "두 편집기 모두 five 를 그려야 합니다");
    assert_eq!(
        five[0], five[1],
        "채움 띠 뒤 같은 줄은 같은 높이여야 합니다"
    );
}

#[test]
fn 폭_900_이하는_수정_쪽만_그리고_삭제_줄을_띠_안에_보인다() {
    let mut fixture = Fixture::new(NARROW);
    fixture.frame(Vec::new());
    let (shown, painted) = fixture.frame(Vec::new());
    assert!(!shown.is_side_by_side);
    assert!(shown.original.is_none());
    let top = shown.modified.geometry.rect.top();
    let zones = shown
        .modified
        .extra_zones
        .iter()
        .map(|zone| zone.expect("삭제 줄 띠").y_range())
        .collect::<Vec<_>>();
    assert_eq!(zones[0].min, top + 2.0 * LINE_HEIGHT);
    assert_eq!(zones[1].min, top + 5.0 * LINE_HEIGHT);
    let texts = painted_texts(&painted);
    assert!(texts.contains(&"two".to_owned()));
    assert!(texts.contains(&"four".to_owned()));
    assert!(texts.contains(&"TWO".to_owned()));

    fixture.screen = WIDE;
    fixture.side_by_side = false;
    let (shown, _) = fixture.frame(Vec::new());
    assert!(
        !shown.is_side_by_side,
        "요청이 inline 이면 넓어도 inline 입니다"
    );
}

fn word_tops(output: &FullOutput) -> Vec<(String, i32, f32)> {
    let mut tops = output
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            Shape::Text(text)
                if text.galley.job.sections[0].format.font_id.size == FONT_SIZE
                    && format!("{ORIGINAL}{MODIFIED}")
                        .lines()
                        .any(|line| line == text.galley.text()) =>
            {
                Some((
                    text.galley.text().to_owned(),
                    text.pos.x.round() as i32,
                    text.pos.y,
                ))
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    tops.sort_by(|left, right| (&left.0, left.1).cmp(&(&right.0, right.1)));
    tops
}

#[test]
fn 찾기_창은_양쪽에_같은_빈_띠를_두어_줄과_채움_띠와_스테이지_막대가_제자리다() {
    for screen in [WIDE, NARROW] {
        let mut fixture = Fixture::with_find(screen);
        let (closed, painted) = fixture.frame(Vec::new());
        let tops = word_tops(&painted);
        let zones = closed.modified.extra_zones.clone();
        let lane = pos2(
            closed.modified.geometry.gutter_rect.right() - LANE_INSET,
            closed
                .modified
                .geometry
                .caret_rect(MODIFIED.find("TWO").unwrap())
                .unwrap()
                .center()
                .y,
        );
        assert_eq!(fixture.press(lane).lane_press, Some(3..=3));

        let find = &mut fixture.finds.as_mut().unwrap()[1];
        find.search = "five".into();
        find.options.match_case = true;
        let (opened, painted) = fixture.run_find(FindCommand::Next);
        let finds = fixture.finds.as_ref().unwrap();
        assert!(finds[1].visible && !finds[0].visible);
        assert_eq!(finds[1].results().matches.len(), 1);
        assert_eq!(word_tops(&painted), tops, "{screen:?}");
        assert_eq!(opened.modified.extra_zones, zones, "{screen:?}");
        assert_eq!(fixture.press(lane).lane_press, Some(3..=3), "{screen:?}");

        fixture.scroll_to(fixture.modified, 0.0);
        fixture.frame(Vec::new());
        let (_, painted) = fixture.frame(Vec::new());
        assert_eq!(
            word_tops(&painted),
            tops.iter()
                .map(|(word, x, top)| (word.clone(), *x, top + FIND_HEIGHT))
                .collect::<Vec<_>>(),
            "위로 스크롤하면 양쪽 줄이 창 높이만큼 내려옵니다"
        );

        let (closed, painted) = fixture.run_find(FindCommand::Close);
        assert_eq!(word_tops(&painted), tops, "{screen:?}");
        assert_eq!(closed.modified.extra_zones, zones, "{screen:?}");
    }
}

#[test]
fn 찾기_창을_연_채_좁혔다가_넓혀도_보던_줄이_제자리다() {
    for (side, is_closed_while_narrow) in [(0, false), (1, false), (1, true)] {
        let mut fixture = Fixture::with_find(WIDE);
        fixture.scroll_to(fixture.modified, SCROLL_TOP);
        fixture.settle();
        let (_, painted) = fixture.settle();
        let tops = word_tops(&painted);
        fixture.finds.as_mut().unwrap()[side].visible = true;
        for _ in 0..FIND_FRAMES {
            fixture.frame(Vec::new());
        }
        assert_eq!(word_tops(&fixture.settle().1), tops, "연 쪽 {side}");

        fixture.screen = NARROW;
        fixture.settle();
        if is_closed_while_narrow {
            fixture.run_find(FindCommand::Close);
        }
        fixture.screen = WIDE;
        fixture.settle();
        assert_eq!(
            word_tops(&fixture.settle().1),
            tops,
            "연 쪽 {side}, 좁은 동안 닫음 {is_closed_while_narrow}"
        );
    }
}

#[test]
fn 읽기_전용_쪽의_찾기_창은_찾기만_하고_바꾸기를_열지_않는다() {
    let mut fixture = Fixture::with_find(WIDE);
    fixture.run_find(FindCommand::OpenReplace);
    assert!(!fixture.finds.as_ref().unwrap()[1].visible);
    fixture.run_find(FindCommand::Open);
    let find = &fixture.finds.as_ref().unwrap()[1];
    assert!(find.visible && !find.replace_visible);
}

#[test]
fn 한쪽_스크롤은_다음_프레임에_다른_쪽에_같은_값으로_반영된다() {
    let mut fixture = Fixture::new(egui::vec2(WIDE.x, 3.0 * LINE_HEIGHT));
    fixture.frame(Vec::new());
    let view = fixture.store.views().get(fixture.modified).unwrap().clone();
    fixture
        .store
        .set_view_state(
            fixture.modified,
            view.selection,
            ScrollPosition {
                x: 0.0,
                y: SCROLL_TOP,
            },
            view.folds,
        )
        .unwrap();
    fixture.frame(Vec::new());
    let (shown, _) = fixture.frame(Vec::new());
    assert_eq!(shown.modified.geometry.scroll.y, SCROLL_TOP);
    assert_eq!(
        shown.original.as_ref().unwrap().geometry.scroll.y,
        SCROLL_TOP
    );
}

#[test]
fn 가운데_분할선을_끌면_원본_폭이_바뀐다() {
    let mut fixture = Fixture::new(WIDE);
    let (shown, _) = fixture.frame(Vec::new());
    let sash = shown.sash.expect("분할선");
    assert_eq!(
        shown.original.as_ref().unwrap().geometry.rect.width(),
        CONTENT_WIDTH * diff_view::DEFAULT_SPLIT
    );
    let start = sash.center();
    let target = pos2(SASH_TARGET_X, start.y);
    fixture.frame(vec![Event::PointerMoved(start)]);
    fixture.frame(vec![Event::PointerButton {
        pos: start,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    }]);
    fixture.frame(vec![Event::PointerMoved(target)]);
    fixture.frame(vec![
        Event::PointerMoved(target),
        Event::PointerButton {
            pos: target,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        },
    ]);
    let (shown, _) = fixture.frame(Vec::new());
    assert_eq!(
        shown.original.as_ref().unwrap().geometry.rect.width(),
        SASH_TARGET_X
    );
}

#[test]
fn 가운데_분할선은_monaco_sash처럼_mac에서_col_resize_그밖에서_ew_resize_커서를_hover와_끄는_동안_낸다()
 {
    let press = |position: Pos2, pressed| {
        vec![
            Event::PointerMoved(position),
            Event::PointerButton {
                pos: position,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            },
        ]
    };
    for (os, expected) in [
        (
            egui::os::OperatingSystem::Mac,
            egui::CursorIcon::ResizeColumn,
        ),
        (
            egui::os::OperatingSystem::Windows,
            egui::CursorIcon::ResizeHorizontal,
        ),
    ] {
        let mut fixture = Fixture::new(WIDE);
        fixture.context.set_os(os);
        let (shown, _) = fixture.frame(Vec::new());
        let sash = shown.sash.expect("분할선");
        fixture.frame(vec![Event::PointerMoved(sash.center())]);
        let hovered = fixture.frame(Vec::new()).1.platform_output.cursor_icon;
        let leave = pos2(LANE_INSET, sash.center().y);
        fixture.frame(press(sash.center(), true));
        fixture.frame(vec![Event::PointerMoved(leave)]);
        let (held_shown, held) = fixture.frame(Vec::new());
        fixture.frame(press(leave, false));
        let moved = held_shown.sash.expect("분할선");
        assert!(
            moved.center().x < sash.center().x && !moved.contains(leave),
            "{sash:?} -> {moved:?}, pointer {leave:?}"
        );
        assert_eq!(
            (os, [hovered, held.platform_output.cursor_icon]),
            (os, [expected, expected])
        );
    }
}

#[test]
fn 수정_쪽_lane_칸을_누르면_그_줄의_hunk_범위를_돌려주고_범위_밖은_무시한다() {
    let mut fixture = Fixture::new(WIDE);
    let (shown, painted) = fixture.frame(Vec::new());
    assert_eq!(
        filled_tops(&painted, COLORS.stage).len(),
        3,
        "stage 막대는 hunk 마다 하나씩입니다"
    );
    let rect = shown.modified.geometry.rect;
    let at_line = |line: f32| {
        pos2(
            rect.left() + LANE_INSET,
            rect.top() + (line + HALF) * LINE_HEIGHT,
        )
    };
    assert_eq!(fixture.press(at_line(2.0)).lane_press, Some(3..=3));
    assert_eq!(fixture.press(at_line(5.0)).lane_press, None);
    assert_eq!(
        fixture
            .press(pos2(
                rect.center().x,
                rect.top() + (2.0 + HALF) * LINE_HEIGHT
            ))
            .lane_press,
        None
    );
}

#[test]
fn 수정_쪽_stage_lane_칸은_손가락이고_hunk_밖_lane은_화살표다() {
    let mut fixture = Fixture::new(WIDE);
    let (shown, _) = fixture.frame(Vec::new());
    let rect = shown.modified.geometry.rect;
    let at_line = |line: f32| {
        pos2(
            rect.left() + LANE_INSET,
            rect.top() + (line + HALF) * LINE_HEIGHT,
        )
    };
    let mut hover = |position| {
        fixture.frame(vec![Event::PointerMoved(position)]);
        fixture.frame(Vec::new()).1.platform_output.cursor_icon
    };
    assert_eq!(hover(at_line(2.0)), egui::CursorIcon::PointingHand);
    assert_eq!(hover(at_line(5.0)), egui::CursorIcon::Default);
}

fn long_text(changed: Option<&str>) -> String {
    (1..=LONG_LINES)
        .map(|line| match changed {
            Some(text) if line == LONG_CHANGED_LINE => format!("{text}\n"),
            _ => format!("line {line:02}\n"),
        })
        .collect()
}

fn count(texts: &[String], wanted: &str) -> usize {
    texts.iter().filter(|text| *text == wanted).count()
}

#[test]
fn 미변경_영역은_문맥_3줄을_남기고_최소_3줄부터_접고_펼침은_20줄씩이다() {
    let changed = Hunk {
        old_start: 20,
        old_lines: 1,
        new_start: 20,
        new_lines: 1,
    };
    let regions = diff_view::unchanged_regions(&[changed], 41, 41);
    assert_eq!(
        regions,
        vec![
            diff_view::UnchangedRegion {
                original_start: 1,
                modified_start: 1,
                line_count: 16
            },
            diff_view::UnchangedRegion {
                original_start: 24,
                modified_start: 24,
                line_count: 18
            },
        ]
    );
    let between = |second: u32| {
        diff_view::unchanged_regions(
            &[
                Hunk {
                    old_start: 1,
                    old_lines: 1,
                    new_start: 1,
                    new_lines: 1,
                },
                Hunk {
                    old_start: second,
                    old_lines: 1,
                    new_start: second,
                    new_lines: 1,
                },
            ],
            second + 1,
            second + 1,
        )
    };
    assert!(between(10).is_empty(), "사이 8줄은 접지 않습니다");
    assert_eq!(
        between(11),
        vec![diff_view::UnchangedRegion {
            original_start: 5,
            modified_start: 5,
            line_count: 3
        }]
    );
    let inserted = diff_view::unchanged_regions(
        &[Hunk {
            old_start: 0,
            old_lines: 0,
            new_start: 1,
            new_lines: 2,
        }],
        10,
        12,
    );
    assert_eq!(
        inserted,
        vec![diff_view::UnchangedRegion {
            original_start: 4,
            modified_start: 6,
            line_count: 7
        }],
        "맨 위 삽입 뒤 영역은 양쪽 시작이 다르고 끝까지 접습니다"
    );

    let start = regions[0];
    let hidden = start.hidden(diff_view::Reveal::default());
    assert_eq!(
        (hidden.original_first, hidden.count),
        (2, 15),
        "첫 줄은 편집기가 숨기지 않으므로 남깁니다"
    );
    let above = start.show_more_above(diff_view::Reveal::default());
    assert_eq!(above.top, 16, "펼침은 영역 줄 수를 넘지 않습니다");
    assert_eq!(start.hidden(above).count, 0);
    let end = regions[1];
    let below = end.show_more_below(diff_view::Reveal::default());
    assert_eq!(
        (below.bottom, end.hidden(below).count),
        (18, 0),
        "18줄 영역의 아래 20줄 펼침은 18줄에서 멈춥니다"
    );
    let partial = diff_view::UnchangedRegion {
        original_start: 4,
        modified_start: 4,
        line_count: 30,
    };
    let below = partial.show_more_below(diff_view::Reveal::default());
    assert_eq!(
        (below.bottom, partial.hidden(below).count),
        (diff_view::UNCHANGED_REVEAL_LINES, 10)
    );
    let all = end.show_all(diff_view::Reveal { top: 2, bottom: 0 });
    assert_eq!(all.bottom, 16);
}

#[test]
fn 숨김_설정은_양쪽에_막대를_그리고_위_가장자리는_20줄을_아이콘은_전부를_펼친다() {
    const TALL: egui::Vec2 = egui::vec2(1200.0, 1800.0);
    let hunks = vec![Hunk {
        old_start: LONG_CHANGED_LINE as u32,
        old_lines: 1,
        new_start: LONG_CHANGED_LINE as u32,
        new_lines: 1,
    }];
    let mut fixture = Fixture::with(TALL, &long_text(None), &long_text(Some("LINE 20")), hunks);
    fixture.frame(Vec::new());
    let (_, painted) = fixture.frame(Vec::new());
    assert!(
        !painted_texts(&painted)
            .iter()
            .any(|text| text.ends_with("hidden lines")),
        "설정이 꺼져 있으면 접지 않습니다"
    );

    fixture.hide_unchanged = true;
    fixture.frame(Vec::new());
    let (shown, painted) = fixture.frame(Vec::new());
    let texts = painted_texts(&painted);
    assert_eq!(count(&texts, "15 hidden lines"), 2, "양쪽 첫 막대");
    assert_eq!(count(&texts, "18 hidden lines"), 2, "양쪽 끝 막대");
    assert_eq!(count(&texts, "line 01"), 2);
    assert_eq!(count(&texts, "line 05"), 0, "숨긴 줄은 그리지 않습니다");
    assert_eq!(count(&texts, "line 17"), 2, "변경 앞 문맥 3줄");
    assert_eq!(count(&texts, "line 23"), 2, "변경 뒤 문맥 3줄");
    assert_eq!(count(&texts, "line 30"), 0);
    assert!(!filled_tops(&painted, COLORS.unchanged_region).is_empty());
    assert!(!filled_tops(&painted, COLORS.unchanged_code).is_empty());
    let bars = shown
        .modified
        .extra_zones
        .iter()
        .map(|zone| zone.expect("막대 zone"))
        .collect::<Vec<_>>();
    assert_eq!(bars.len(), 2);
    assert_eq!(bars[0].height(), diff_view::UNCHANGED_BAR_HEIGHT);
    let top = shown.modified.geometry.rect.top();
    assert_eq!(bars[0].top(), top + LINE_HEIGHT, "첫 줄 바로 뒤");

    fixture.press(pos2(bars[1].center().x, bars[1].top() - 1.0));
    let (_, painted) = fixture.frame(Vec::new());
    let texts = painted_texts(&painted);
    assert_eq!(
        count(&texts, "18 hidden lines"),
        0,
        "위로 20줄 펼침은 18줄 영역을 모두 엽니다"
    );
    assert_eq!(count(&texts, "line 30"), 2);
    assert_eq!(count(&texts, "15 hidden lines"), 2);

    let geometry = shown.modified.geometry.clone();
    let icon = pos2(
        (geometry.rect.left() + geometry.content_rect.left()) * HALF,
        bars[0].center().y,
    );
    fixture.press(icon);
    let (_, painted) = fixture.frame(Vec::new());
    let texts = painted_texts(&painted);
    assert!(
        !texts.iter().any(|text| text.ends_with("hidden lines")),
        "아이콘은 전부 펼칩니다"
    );
    assert_eq!(count(&texts, "line 05"), 2);
}

#[test]
fn 변경이_없는_diff는_숨김_설정에도_아무것도_숨기지_않는다() {
    let text = long_text(None);
    let mut fixture = Fixture::with(WIDE, &text, &text, Vec::new());
    fixture.hide_unchanged = true;
    fixture.frame(Vec::new());
    let (_, painted) = fixture.frame(Vec::new());
    let texts = painted_texts(&painted);
    assert!(
        !texts.iter().any(|text| text.ends_with("hidden lines")),
        "변경이 없으면 영역을 만들지 않습니다"
    );
    assert_eq!(count(&texts, "line 05"), 2);
    assert_eq!(count(&texts, "line 25"), 2);
}

#[test]
fn 내용이_바뀌면_펼침_상태가_처음으로_돌아간다() {
    const TALL: egui::Vec2 = egui::vec2(1200.0, 1800.0);
    let hunks = vec![Hunk {
        old_start: LONG_CHANGED_LINE as u32,
        old_lines: 1,
        new_start: LONG_CHANGED_LINE as u32,
        new_lines: 1,
    }];
    let mut fixture = Fixture::with(TALL, &long_text(None), &long_text(Some("LINE 20")), hunks);
    fixture.hide_unchanged = true;
    fixture.frame(Vec::new());
    let (shown, painted) = fixture.frame(Vec::new());
    assert_eq!(count(&painted_texts(&painted), "15 hidden lines"), 2);
    let bars = shown
        .modified
        .extra_zones
        .iter()
        .map(|zone| zone.expect("막대 zone"))
        .collect::<Vec<_>>();
    fixture.press(pos2(bars[0].center().x, bars[0].top() - 1.0));
    let (_, painted) = fixture.frame(Vec::new());
    let texts = painted_texts(&painted);
    assert_eq!(
        count(&texts, "15 hidden lines"),
        0,
        "위 영역을 모두 폅니다 {texts:?}"
    );

    let modified_document = fixture
        .store
        .views()
        .get(fixture.modified)
        .unwrap()
        .document;
    let same = long_text(Some("LINE 20"));
    assert!(
        !fixture
            .store
            .replace_virtual(modified_document, &same, "plaintext")
            .unwrap(),
        "같은 내용은 revision 을 올리지 않습니다"
    );
    let (_, painted) = fixture.frame(Vec::new());
    assert_eq!(
        count(&painted_texts(&painted), "15 hidden lines"),
        0,
        "같은 내용을 다시 읽으면 펼침을 유지합니다"
    );

    let changed = long_text(Some("LINE 21"));
    assert!(
        fixture
            .store
            .replace_virtual(modified_document, &changed, "plaintext")
            .unwrap(),
        "다른 내용은 revision 을 올립니다"
    );
    let (_, painted) = fixture.frame(Vec::new());
    let texts = painted_texts(&painted);
    assert_eq!(
        count(&texts, "15 hidden lines"),
        2,
        "내용이 바뀌면 영역이 같아도 처음으로 접습니다"
    );
}

fn filled_rects(output: &FullOutput, color: Color32) -> Vec<Rect> {
    output
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            Shape::Rect(rect) if rect.fill == color => Some(rect.rect),
            _ => None,
        })
        .collect()
}

#[test]
fn 문자_변경은_양쪽_글자_배경을_그리고_순수_삽입_삭제_줄은_줄_전체_글자_배경을_더한다() {
    let mut fixture = Fixture::new(WIDE);
    assert_eq!(fixture.inner.len(), 1, "two → TWO 한 곳만 바뀝니다");
    fixture.frame(Vec::new());
    let (shown, painted) = fixture.frame(Vec::new());
    let original = shown.original.as_ref().expect("원본 편집기");
    let top = original.geometry.rect.top();
    assert_eq!(
        filled_tops(&painted, COLORS.inserted_text),
        vec![top, top + 2.0 * LINE_HEIGHT],
        "맨 위 삽입 줄 전체와 TWO 글자 범위"
    );
    assert_eq!(
        filled_tops(&painted, COLORS.removed_text),
        vec![top + 2.0 * LINE_HEIGHT, top + 4.0 * LINE_HEIGHT],
        "two 글자 범위와 삭제된 four 줄 전체"
    );
    let text_width = shown.modified.geometry.content_rect.width();
    let inserted = filled_rects(&painted, COLORS.inserted_text);
    assert!(
        inserted
            .iter()
            .any(|rect| rect.top() == top && rect.width() == text_width),
        "순수 삽입 줄은 줄 폭 전체입니다"
    );
    assert!(
        inserted
            .iter()
            .any(|rect| rect.top() == top + 2.0 * LINE_HEIGHT
                && rect.left() == shown.modified.geometry.content_rect.left()
                && rect.width() < text_width / 2.0),
        "바뀐 글자 범위만 칠합니다"
    );
}

#[test]
fn 줄바꿈을_넘는_문자_변경은_줄_끝까지_채우고_빈_범위는_3px_막대로_그린다() {
    let mut fixture = Fixture::with(
        WIDE,
        "x\nend\n",
        "y\nmore\nend\n",
        vec![Hunk {
            old_start: 1,
            old_lines: 1,
            new_start: 1,
            new_lines: 2,
        }],
    );
    assert_eq!(fixture.inner.len(), 1);
    assert_eq!(fixture.inner[0].modified.start.line, 1);
    assert_eq!(fixture.inner[0].modified.end.line, 2);
    fixture.frame(Vec::new());
    let (shown, painted) = fixture.frame(Vec::new());
    let content = shown.modified.geometry.content_rect;
    assert!(
        filled_rects(&painted, COLORS.inserted_text)
            .iter()
            .any(|rect| rect.top() == content.top()
                && rect.left() > content.left()
                && rect.right() == content.right()),
        "y 뒤에서 줄 오른쪽 끝까지 채웁니다"
    );

    let mut fixture = Fixture::with(
        WIDE,
        "abc\n",
        "abXc\n",
        vec![Hunk {
            old_start: 1,
            old_lines: 1,
            new_start: 1,
            new_lines: 1,
        }],
    );
    assert!(fixture.inner[0].original.start == fixture.inner[0].original.end);
    fixture.frame(Vec::new());
    let (shown, painted) = fixture.frame(Vec::new());
    let original = shown.original.as_ref().expect("원본 편집기");
    let marks = filled_rects(&painted, COLORS.removed_text);
    assert_eq!(marks.len(), 2, "테두리와 그 아래 배경이 겹칩니다");
    assert_eq!(marks[0], marks[1]);
    assert_eq!(marks[0].width(), EMPTY_CHANGE_WIDTH);
    assert!(original.geometry.content_rect.contains(marks[0].center()));
}

#[test]
fn 바뀐_줄은_lane_칸에_더하기_빼기_표시를_양쪽_모드에서_그리고_gutter는_원본_캡처처럼_칠하지_않는다()
 {
    let mut fixture = Fixture::new(WIDE);
    fixture.frame(Vec::new());
    let (shown, painted) = fixture.frame(Vec::new());
    let texts = painted_texts(&painted);
    assert_eq!(count(&texts, INSERT_CODICON), 2);
    assert_eq!(count(&texts, REMOVE_CODICON), 2);
    let no_gutter_fill = |shown: &Output, painted: &FullOutput| {
        for side in shown.original.iter().chain([&shown.modified]) {
            let gutter = side.geometry.gutter_rect;
            assert!(gutter.width() > 0.0);
            for color in [COLORS.inserted_line, COLORS.removed_line] {
                assert!(
                    filled_rects(painted, color)
                        .iter()
                        .all(|rect| !rect.intersect(gutter).is_positive()),
                    "gutter 를 줄 배경색으로 칠하지 않습니다"
                );
            }
        }
    };
    no_gutter_fill(&shown, &painted);

    fixture.screen = NARROW;
    fixture.frame(Vec::new());
    let (shown, painted) = fixture.frame(Vec::new());
    assert_eq!(count(&painted_texts(&painted), INSERT_CODICON), 2);
    no_gutter_fill(&shown, &painted);
}

#[test]
fn hunk_안_문자_변경_경계에서_정렬을_끊어_같은_줄을_같은_높이에_둔다() {
    let (original_text, modified_text) = ("foo(a)\nbar(b)\n", "foo(A)\nnew line\nbar(B)\n");
    let hunks = vec![Hunk {
        old_start: 1,
        old_lines: 2,
        new_start: 1,
        new_lines: 3,
    }];
    let mut fixture = Fixture::with(WIDE, original_text, modified_text, hunks.clone());
    let lines = diff_refine::split_lines(original_text);
    let max_column = |line: u32| {
        lines
            .get(line as usize - 1)
            .map_or(u32::MAX, |text| text.encode_utf16().count() as u32 + 1)
    };
    let (original, modified) = diff_view::fillers(&hunks, &fixture.inner, &max_column, LINE_HEIGHT);
    assert_eq!(
        original,
        vec![ExtraZone {
            after_line: Some(0),
            height: LINE_HEIGHT
        }],
        "삽입 줄 높이만큼 foo(a) 뒤에 채움 띠를 둡니다"
    );
    assert!(modified.is_empty());
    let (unaligned, _) = diff_view::fillers(&hunks, &[], &max_column, LINE_HEIGHT);
    assert_eq!(
        unaligned[0].after_line,
        Some(1),
        "내부 변경이 없으면 hunk 끝"
    );

    fixture.frame(Vec::new());
    let (_, painted) = fixture.frame(Vec::new());
    let bar = text_positions(&painted, "bar(b)");
    let bar_modified = text_positions(&painted, "bar(B)");
    assert_eq!(bar.len(), 1);
    assert_eq!(bar_modified.len(), 1);
    assert_eq!(bar[0].y, bar_modified[0].y, "bar 줄이 같은 높이입니다");
}

fn text_positions(output: &FullOutput, wanted: &str) -> Vec<Pos2> {
    output
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            Shape::Text(text) if text.galley.text() == wanted => Some(text.pos),
            _ => None,
        })
        .collect()
}

#[test]
fn inline_보기는_원본_줄_번호_열과_삭제_줄의_빼기_표시와_문자_삭제_배경을_그린다() {
    let mut fixture = Fixture::new(NARROW);
    fixture.editor.appearance.line_numbers = true;
    fixture.frame(Vec::new());
    let (shown, painted) = fixture.frame(Vec::new());
    assert!(!shown.is_side_by_side);
    let geometry = &shown.modified.geometry;
    let column_right = geometry.rect.left();
    assert!(
        column_right > 0.0,
        "원본 줄 번호 열이 수정 편집기 왼쪽에 있습니다"
    );
    let bands = shown
        .modified
        .extra_zones
        .iter()
        .map(|zone| zone.expect("삭제 줄 띠"))
        .collect::<Vec<_>>();
    for (number, band) in [("2", bands[0]), ("4", bands[1])] {
        assert!(
            text_positions(&painted, number)
                .iter()
                .any(|position| position.x < column_right
                    && band.y_range().contains(position.y + LINE_HEIGHT / 2.0)),
            "원본 {number}번 줄 번호를 삭제 띠 높이에 그립니다"
        );
    }
    assert!(
        text_positions(&painted, "3")
            .iter()
            .any(|position| position.x < column_right
                && (position.y - (geometry.rect.top() + 4.0 * LINE_HEIGHT)).abs() < LINE_HEIGHT),
        "바뀌지 않은 three 행은 원본 3번입니다"
    );
    assert!(
        filled_rects(&painted, COLORS.removed_line)
            .iter()
            .all(|rect| rect.left() >= geometry.content_rect.left()),
        "원본 번호 열과 gutter 는 칠하지 않습니다"
    );
    assert_eq!(count(&painted_texts(&painted), REMOVE_CODICON), 2);
    let mut deleted = filled_rects(&painted, COLORS.removed_text)
        .into_iter()
        .filter(|rect| rect.left() >= column_right)
        .collect::<Vec<_>>();
    deleted.sort_by(|left, right| left.top().total_cmp(&right.top()));
    assert_eq!(deleted.len(), 2, "two 의 문자 삭제와 four 의 전체 삭제");
    assert_eq!(deleted[0].top(), bands[0].top());
    assert_eq!(deleted[1].top(), bands[1].top());
    assert!(
        deleted
            .iter()
            .all(|rect| rect.width() < geometry.content_rect.width() / 2.0)
    );
}

const REVERT_BUTTON_SIZE: f32 = 16.0;
const REVERT_BUTTON_INSET: f32 = 9.0;
const REVERT_SEPARATOR_INSET: f32 = 17.0;
const REVERT_SEPARATOR_WIDTH: f32 = 2.0;
const REVERT_SIDE_BY_SIDE_CODICON: &str = "\u{ea9c}";
const REVERT_INLINE_CODICON: &str = "\u{eae2}";
const FADE_OUT_FRAMES: usize = 8;
const BUTTON_TOP_INSET: f32 = 2.0;

fn writable(screen: egui::Vec2) -> Fixture {
    let mut fixture = Fixture::new(screen);
    fixture.modified_writable = true;
    fixture.context.enable_accesskit();
    fixture
}

fn revert_buttons(output: &FullOutput, label: &str) -> Vec<Rect> {
    let mut buttons = output
        .platform_output
        .accesskit_update
        .iter()
        .flat_map(|update| update.nodes.iter())
        .filter(|(_, node)| {
            matches!(
                node.role(),
                egui::accesskit::Role::Button | egui::accesskit::Role::MenuItem
            ) && node.label() == Some(label)
        })
        .filter_map(|(_, node)| node.bounds())
        .map(|bounds| {
            Rect::from_min_max(
                pos2(bounds.x0 as f32, bounds.y0 as f32),
                pos2(bounds.x1 as f32, bounds.y1 as f32),
            )
        })
        .collect::<Vec<_>>();
    buttons.sort_by(|left, right| left.top().total_cmp(&right.top()));
    buttons
}

fn tops(rects: &[Rect]) -> Vec<f32> {
    rects.iter().map(Rect::top).collect()
}

impl Fixture {
    fn click(&mut self, position: Pos2) -> Output {
        let button = |pressed| Event::PointerButton {
            pos: position,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![Event::PointerMoved(position), button(true)]);
        self.frame(vec![button(false)]).0
    }

    fn revisions(&self) -> (u64, u64) {
        let revision = |view| {
            let document = self.store.views().get(view).unwrap().document;
            self.store.documents().snapshot(document).unwrap().revision
        };
        (revision(self.original), revision(self.modified))
    }

    fn select_modified(&mut self, bytes: std::ops::Range<usize>) {
        let view = self.store.views().get(self.modified).unwrap().clone();
        self.store
            .set_view_state(
                self.modified,
                SelectionSet {
                    primary: 0,
                    selections: vec![Selection {
                        anchor: bytes.start,
                        head: bytes.end,
                    }],
                },
                view.scroll,
                view.folds,
            )
            .unwrap();
    }
}

#[test]
fn 쓰기_가능한_수정_쪽은_분할선_왼쪽_35px_열에_hunk마다_revert_block을_두고_커서_hunk만_항상_보인다()
 {
    let mut fixture = writable(WIDE);
    fixture.frame(Vec::new());
    let (shown, painted) = fixture.frame(Vec::new());
    let gutter = shown.revert_gutter.expect("revert 열");
    let split = CONTENT_WIDTH * diff_view::DEFAULT_SPLIT;
    assert_eq!(gutter.left(), split - diff_view::REVERT_GUTTER_WIDTH);
    assert_eq!(gutter.right(), split);
    assert_eq!(
        shown.original.as_ref().unwrap().geometry.rect.right(),
        gutter.left(),
        "원본 편집기는 열 왼쪽에서 끝납니다"
    );
    let always = revert_buttons(&painted, diff_view::REVERT_BLOCK_LABEL);
    assert_eq!(
        always,
        vec![Rect::from_min_size(
            pos2(gutter.left() + REVERT_BUTTON_INSET, BUTTON_TOP_INSET),
            egui::Vec2::splat(REVERT_BUTTON_SIZE),
        )],
        "커서가 있는 첫 hunk 만 열 밖에서도 보입니다"
    );
    assert_eq!(
        count(&painted_texts(&painted), REVERT_SIDE_BY_SIDE_CODICON),
        1
    );

    fixture.frame(vec![Event::PointerMoved(gutter.center())]);
    let (_, painted) = fixture.frame(Vec::new());
    let buttons = revert_buttons(&painted, diff_view::REVERT_BLOCK_LABEL);
    assert_eq!(
        tops(&buttons),
        vec![
            BUTTON_TOP_INSET,
            2.0 * LINE_HEIGHT + BUTTON_TOP_INSET,
            4.0 * LINE_HEIGHT + BUTTON_TOP_INSET,
        ],
        "삽입·문자 변경·삭제 채움 띠 hunk 마다 가운데에 버튼이 있습니다"
    );
    let separators = filled_rects(&painted, COLORS.gutter_separator);
    let mut spans = separators
        .iter()
        .map(|rect| (rect.top(), rect.bottom()))
        .collect::<Vec<_>>();
    spans.sort_by(|left, right| left.0.total_cmp(&right.0));
    assert_eq!(
        spans,
        vec![
            (0.0, LINE_HEIGHT),
            (2.0 * LINE_HEIGHT, 3.0 * LINE_HEIGHT),
            (4.0 * LINE_HEIGHT, 5.0 * LINE_HEIGHT),
        ],
        "가운데 선은 hunk 줄과 그 뒤 채움 띠를 덮습니다"
    );
    assert!(
        separators
            .iter()
            .all(|rect| rect.left() == gutter.left() + REVERT_SEPARATOR_INSET
                && rect.width() == REVERT_SEPARATOR_WIDTH)
    );

    fixture.frame(vec![Event::PointerMoved(pos2(
        WIDE.x - LINE_HEIGHT,
        WIDE.y / 2.0,
    ))]);
    for _ in 0..FADE_OUT_FRAMES {
        fixture.frame(Vec::new());
    }
    let (_, painted) = fixture.frame(Vec::new());
    assert_eq!(
        revert_buttons(&painted, diff_view::REVERT_BLOCK_LABEL).len(),
        1,
        "열을 벗어나면 커서 hunk 만 남습니다"
    );

    fixture.modified_writable = false;
    let (shown, painted) = fixture.frame(Vec::new());
    assert!(shown.revert_gutter.is_none());
    assert!(revert_buttons(&painted, diff_view::REVERT_BLOCK_LABEL).is_empty());
    assert_eq!(
        shown.original.as_ref().unwrap().geometry.rect.right(),
        split,
        "읽기 전용 수정 쪽에는 열이 없습니다"
    );
}

#[test]
fn revert_block을_누르면_hunk의_수정_줄을_원본_줄로_바꾸는_편집을_돌려준다() {
    let mut fixture = writable(WIDE);
    fixture.frame(Vec::new());
    let (shown, _) = fixture.frame(Vec::new());
    let gutter = shown.revert_gutter.unwrap();
    fixture.frame(vec![Event::PointerMoved(gutter.center())]);
    let (_, painted) = fixture.frame(Vec::new());
    let buttons = revert_buttons(&painted, diff_view::REVERT_BLOCK_LABEL);
    let revisions = fixture.revisions();
    let expected = [(0..5, ""), (9..13, "two\n"), (19..19, "four\n")];
    for (button, (bytes, text)) in buttons.iter().zip(expected) {
        assert_eq!(
            fixture.click(button.center()).revert,
            Some(Revert {
                revisions,
                edits: vec![(bytes, text.to_owned())],
            })
        );
    }
    assert_eq!(
        fixture.revisions(),
        revisions,
        "편집은 호출 측이 적용합니다"
    );
    let (shown, _) = fixture.frame(vec![Event::PointerMoved(gutter.center())]);
    assert_eq!(shown.revert, None);
}

#[test]
fn 좁은_폭은_맨_왼쪽_열에_discard_아이콘을_두고_삭제_띠를_항목_범위에_넣는다() {
    let mut fixture = writable(NARROW);
    fixture.frame(Vec::new());
    let (shown, _) = fixture.frame(vec![Event::PointerMoved(pos2(
        diff_view::REVERT_GUTTER_WIDTH / 2.0,
        NARROW.y / 2.0,
    ))]);
    assert!(!shown.is_side_by_side);
    let gutter = shown.revert_gutter.expect("revert 열");
    assert_eq!(
        (gutter.left(), gutter.right()),
        (0.0, diff_view::REVERT_GUTTER_WIDTH)
    );
    assert!(shown.modified.geometry.rect.left() > gutter.right());
    let (_, painted) = fixture.frame(Vec::new());
    let buttons = revert_buttons(&painted, diff_view::REVERT_BLOCK_LABEL);
    assert_eq!(
        tops(&buttons),
        vec![
            BUTTON_TOP_INSET,
            2.0 * LINE_HEIGHT + LINE_HEIGHT - REVERT_BUTTON_SIZE / 2.0,
            5.0 * LINE_HEIGHT + BUTTON_TOP_INSET,
        ],
        "문자 변경 hunk 는 위 삭제 띠까지, 순수 삭제는 삭제 띠만 덮습니다"
    );
    assert_eq!(count(&painted_texts(&painted), REVERT_INLINE_CODICON), 3);
    let revisions = fixture.revisions();
    assert_eq!(
        fixture.click(buttons[2].center()).revert,
        Some(Revert {
            revisions,
            edits: vec![(19..19, "four\n".to_owned())],
        })
    );
}

#[test]
fn 수정_쪽_선택이_문자_변경과_겹치면_revert_selection_하나만_두고_겹친_변경만_되돌린다() {
    let mut fixture = writable(WIDE);
    fixture.select_modified(0..12);
    fixture.frame(Vec::new());
    let (_, painted) = fixture.frame(Vec::new());
    assert!(revert_buttons(&painted, diff_view::REVERT_BLOCK_LABEL).is_empty());
    let selection = revert_buttons(&painted, diff_view::REVERT_SELECTION_LABEL);
    assert_eq!(selection.len(), 1, "선택 항목은 열 밖에서도 보입니다");
    assert_eq!(
        selection[0].top(),
        3.0 * LINE_HEIGHT / 2.0 - REVERT_BUTTON_SIZE / 2.0,
        "zero 부터 TWO 까지 세 줄 가운데"
    );
    let revisions = fixture.revisions();
    assert_eq!(
        fixture.click(selection[0].center()).revert,
        Some(Revert {
            revisions,
            edits: vec![(0..5, String::new()), (9..12, "two".to_owned())],
        })
    );

    fixture.select_modified(14..17);
    fixture.frame(Vec::new());
    let (_, painted) = fixture.frame(Vec::new());
    assert!(
        revert_buttons(&painted, diff_view::REVERT_SELECTION_LABEL).is_empty(),
        "바뀌지 않은 줄 선택은 hunk 항목으로 돌아갑니다"
    );
}

#[test]
fn revert_열_위의_휠은_수정_쪽을_스크롤하고_원본이_따라온다() {
    let mut fixture = writable(egui::vec2(WIDE.x, 3.0 * LINE_HEIGHT));
    let (shown, _) = fixture.frame(Vec::new());
    let gutter = shown.revert_gutter.unwrap();
    fixture.frame(vec![
        Event::PointerMoved(gutter.center()),
        Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -SCROLL_TOP),
            phase: egui::TouchPhase::Move,
            modifiers: Modifiers::NONE,
        },
    ]);
    fixture.frame(Vec::new());
    let (shown, _) = fixture.frame(Vec::new());
    assert!(shown.modified.geometry.scroll.y > 0.0);
    assert_eq!(
        shown.original.as_ref().unwrap().geometry.scroll.y,
        shown.modified.geometry.scroll.y
    );
}

const MOVE_ORIGINAL: &str = "start\nfunction moved() {\n  const total = compute(1, 2);\n  return total * 2;\n}\nmiddle1\nmiddle2\nmiddle3\nmiddle4\nmiddle5\nmiddle6\nend\n";
const MOVE_MODIFIED: &str = "start\nmiddle1\nmiddle2\nmiddle3\nmiddle4\nmiddle5\nmiddle6\nfunction moved() {\n  const total = compute(1, 2);\n  return total * 3;\n}\nend\n";
const MOVE_HUNKS: [Hunk; 2] = [
    Hunk {
        old_start: 2,
        old_lines: 4,
        new_start: 1,
        new_lines: 0,
    },
    Hunk {
        old_start: 11,
        old_lines: 0,
        new_start: 8,
        new_lines: 4,
    },
];
const MOVED_TO: &str = "Code moved with changes to line 8-11";
const MOVED_FROM: &str = "Code moved with changes from line 2-5";
const ONE_TRACK_WIDTH: f32 = 20.0;
const SETTLE_FRAMES: usize = 3;
const LABEL_INSET: f32 = 2.0;

fn moved_fixture(screen: egui::Vec2) -> Fixture {
    let mut fixture = Fixture::with(screen, MOVE_ORIGINAL, MOVE_MODIFIED, MOVE_HUNKS.to_vec());
    let changes = MOVE_HUNKS
        .iter()
        .map(|hunk| LineMapping {
            original: LineRange::from_hunk_side(hunk.old_start, hunk.old_lines),
            modified: LineRange::from_hunk_side(hunk.new_start, hunk.new_lines),
        })
        .collect::<Vec<_>>();
    fixture.moves = diff_moves::moved_texts(
        &diff_refine::split_lines(MOVE_ORIGINAL),
        &diff_refine::split_lines(MOVE_MODIFIED),
        &changes,
        true,
        &mut || true,
    );
    fixture.show_moves = true;
    fixture
}

impl Fixture {
    fn settle(&mut self) -> (Output, FullOutput) {
        for _ in 0..SETTLE_FRAMES {
            self.frame(Vec::new());
        }
        self.frame(Vec::new())
    }
}

fn border_count(output: &FullOutput, color: Color32) -> usize {
    output
        .shapes
        .iter()
        .filter(|shape| matches!(&shape.shape, Shape::Rect(rect) if rect.stroke.color == color))
        .count()
}

#[test]
fn 이동_표시는_좌우_보기에서_양쪽_zone에_문구와_compare를_그리고_테두리와_연결선으로_잇는다() {
    let mut fixture = moved_fixture(WIDE);
    assert_eq!(fixture.moves.len(), 1);
    assert_eq!(fixture.moves[0].changes.len(), 1, "한 줄이 바뀐 이동");
    let (shown, painted) = fixture.settle();
    let texts = painted_texts(&painted);
    assert_eq!(count(&texts, MOVED_TO), 1);
    assert_eq!(count(&texts, MOVED_FROM), 1);
    assert_eq!(count(&texts, diff_view::COMPARE_LABEL), 2);
    let original = shown.original.as_ref().unwrap();
    assert!(
        original
            .extra_zones
            .iter()
            .flatten()
            .any(|zone| zone.height() == diff_view::MOVED_BLOCK_ZONE_HEIGHT)
    );
    let ends = text_positions(&painted, "end");
    assert_eq!(ends.len(), 2);
    assert!(
        (ends[0].y - ends[1].y).abs() < HALF,
        "이동 zone을 다른 쪽 채움으로 맞춰 같은 줄이 같은 높이입니다: {ends:?}"
    );
    assert_eq!(border_count(&painted, diff_view::MOVE_BORDER), 2);
    assert!(painted.shapes.iter().any(|shape| matches!(
        &shape.shape,
        Shape::Path(path) if path.fill == diff_view::MOVE_BORDER && path.closed
    )));
    assert!(painted.shapes.iter().any(|shape| matches!(
        &shape.shape,
        Shape::Path(path) if !path.closed && path.points.len() == 4
    )));
    assert_eq!(
        original.geometry.rect.right(),
        CONTENT_WIDTH * diff_view::DEFAULT_SPLIT - ONE_TRACK_WIDTH,
        "연결선 열 폭만큼 원본이 좁아집니다"
    );

    fixture.show_moves = false;
    let (_, painted) = fixture.settle();
    assert_eq!(count(&painted_texts(&painted), MOVED_TO), 0);

    fixture.show_moves = true;
    fixture.screen = NARROW;
    let (shown, painted) = fixture.settle();
    assert!(shown.original.is_none());
    assert_eq!(
        count(&painted_texts(&painted), MOVED_FROM),
        0,
        "inline에는 이동이 없습니다"
    );
}

#[test]
fn compare를_누르면_이동_안의_변경만_칠하고_다시_누르면_원래_장식으로_돌아간다() {
    let mut fixture = moved_fixture(WIDE);
    let (_, painted) = fixture.settle();
    assert_eq!(
        filled_tops(&painted, COLORS.removed_line).len(),
        4,
        "삭제 hunk 네 줄"
    );
    let compare = text_positions(&painted, diff_view::COMPARE_LABEL)[1];
    fixture.click(compare + egui::vec2(LABEL_INSET, LABEL_INSET));
    let (_, painted) = fixture.settle();
    assert_eq!(
        filled_tops(&painted, COLORS.removed_line).len(),
        1,
        "이동 안에서 바뀐 줄 하나만"
    );
    assert!(!filled_rects(&painted, COLORS.removed_text).is_empty());
    assert!(!filled_rects(&painted, COLORS.inserted_text).is_empty());
    assert_eq!(
        filled_rects(&painted, COLORS.toggled_background).len(),
        2,
        "양쪽 zone의 켜진 Compare 배경"
    );
    let compare = text_positions(&painted, diff_view::COMPARE_LABEL)[1];
    fixture.click(compare + egui::vec2(LABEL_INSET, LABEL_INSET));
    let (_, painted) = fixture.settle();
    assert_eq!(filled_tops(&painted, COLORS.removed_line).len(), 4);
    assert!(filled_rects(&painted, COLORS.toggled_background).is_empty());
}

#[test]
fn 커서가_이동_블록_안에_있으면_그_이동을_활성_색으로_그린다() {
    let mut fixture = moved_fixture(WIDE);
    let (_, painted) = fixture.settle();
    assert_eq!(border_count(&painted, diff_view::MOVE_ACTIVE_BORDER), 0);
    let inside = MOVE_MODIFIED.find("const total").unwrap();
    fixture.select_modified(inside..inside);
    let (_, painted) = fixture.settle();
    assert_eq!(border_count(&painted, diff_view::MOVE_ACTIVE_BORDER), 2);
    assert!(painted.shapes.iter().any(|shape| matches!(
        &shape.shape,
        Shape::Path(path) if path.fill == diff_view::MOVE_ACTIVE_BORDER
    )));
}

const TALL: egui::Vec2 = egui::vec2(1200.0, 1800.0);
const DRAG_LINES: f32 = 3.0;
const SMALL_MOVE: f32 = 1.0;
const SHADOW_EDGE_OPACITY: f32 = 0.2;
const FOLD_CODICON: &str = "\u{eaf5}";
const EDGE_BAND_HEIGHT: f32 = 4.0;

fn hidden_fixture() -> Fixture {
    let hunks = vec![Hunk {
        old_start: LONG_CHANGED_LINE as u32,
        old_lines: 1,
        new_start: LONG_CHANGED_LINE as u32,
        new_lines: 1,
    }];
    let mut fixture = Fixture::with(TALL, &long_text(None), &long_text(Some("LINE 20")), hunks);
    fixture.hide_unchanged = true;
    fixture
}

impl Fixture {
    fn drag(&mut self, from: Pos2, to: Pos2) -> FullOutput {
        let button = |pressed, pos| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![Event::PointerMoved(from), button(true, from)]);
        let (_, during) = self.frame(vec![Event::PointerMoved(to)]);
        self.frame(vec![button(false, to)]);
        during
    }
}

#[test]
fn 숨김_막대_가장자리를_끌면_줄_단위로_펼치고_2px_이하로_떼면_20줄을_펼친다() {
    let mut fixture = hidden_fixture();
    let (shown, _) = fixture.settle();
    let bars = shown
        .modified
        .extra_zones
        .iter()
        .map(|zone| zone.unwrap())
        .collect::<Vec<_>>();
    let edge = pos2(bars[1].center().x, bars[1].top() - 1.0);
    let during = fixture.drag(edge, edge + egui::vec2(0.0, DRAG_LINES * LINE_HEIGHT));
    assert!(
        filled_rects(&during, COLORS.focus_border)
            .iter()
            .any(|rect| (rect.center().y - bars[1].top()).abs() < HALF),
        "끄는 띠는 focusBorder로 칠합니다"
    );
    let (_, painted) = fixture.settle();
    let texts = painted_texts(&painted);
    assert_eq!(count(&texts, "18 hidden lines"), 0);
    assert_eq!(
        count(&texts, "15 hidden lines"),
        4,
        "첫 영역 15 + 끝 영역 18 - 3"
    );
    assert_eq!(count(&texts, "line 26"), 2);
    assert_eq!(count(&texts, "line 27"), 0);

    let (shown, _) = fixture.settle();
    let bar = shown.modified.extra_zones[1].unwrap();
    let edge = pos2(bar.center().x, bar.top() - 1.0);
    fixture.drag(edge, edge + egui::vec2(0.0, SMALL_MOVE));
    let (_, painted) = fixture.settle();
    let texts = painted_texts(&painted);
    assert_eq!(
        count(&texts, "15 hidden lines"),
        2,
        "2px 이하는 위로 20줄 펼침"
    );
    assert_eq!(count(&texts, "line 35"), 2);
}

#[test]
fn 숨김_막대는_가장자리_hover를_칠하고_안쪽_그림자를_그리며_전부_펼치면_접기_glyph로_다시_접는다() {
    let mut fixture = hidden_fixture();
    let (shown, painted) = fixture.settle();
    let shadow = COLORS
        .unchanged_region_shadow
        .gamma_multiply(SHADOW_EDGE_OPACITY);
    assert!(painted.shapes.iter().any(|shape| matches!(
        &shape.shape,
        Shape::Mesh(mesh) if mesh.vertices.iter().any(|vertex| vertex.color == shadow)
    )));
    let bar = shown.modified.extra_zones[0].unwrap();
    fixture.frame(vec![Event::PointerMoved(pos2(
        bar.center().x,
        bar.bottom(),
    ))]);
    let (_, painted) = fixture.frame(Vec::new());
    let bands = filled_rects(&painted, COLORS.focus_border);
    assert_eq!(bands.len(), 1, "hover한 아래 띠만");
    assert_eq!(bands[0].height(), EDGE_BAND_HEIGHT);
    assert!((bands[0].center().y - bar.bottom()).abs() < HALF);

    let geometry = shown.modified.geometry.clone();
    let icon = pos2(
        (geometry.rect.left() + geometry.content_rect.left()) * HALF,
        bar.center().y,
    );
    fixture.press(icon);
    let (_, painted) = fixture.settle();
    assert_eq!(count(&painted_texts(&painted), "15 hidden lines"), 0);
    assert_eq!(
        text_positions(&painted, FOLD_CODICON).len(),
        1,
        "glyph margin 이 있는 원본 쪽 영역 첫 줄의 접기 glyph"
    );
    let original = shown.original.as_ref().unwrap().geometry.rect;
    fixture.press(pos2(
        original.left() + HALF * LINE_HEIGHT,
        original.top() + HALF * LINE_HEIGHT,
    ));
    let (_, painted) = fixture.settle();
    assert_eq!(count(&painted_texts(&painted), "15 hidden lines"), 2);
    assert!(text_positions(&painted, FOLD_CODICON).is_empty());
}

const LINE_BYTES: usize = 8;

fn symbol(name: &str, lines: std::ops::RangeInclusive<usize>) -> Symbol {
    let start = (lines.start() - 1) * LINE_BYTES;
    let end = lines.end() * LINE_BYTES - 1;
    Symbol {
        name: name.into(),
        detail: String::new(),
        kind: SymbolKind::FUNCTION,
        tags: Vec::new(),
        parent: None,
        container_label: String::new(),
        bytes: start..end,
        selection: start..start + 1,
    }
}

#[test]
fn 숨김_막대는_숨긴_줄에서_시작해_밖에서_끝나는_심볼을_큰_것부터_잇고_누르면_그_줄까지_펼친다() {
    let mut fixture = hidden_fixture();
    let document = fixture
        .store
        .views()
        .get(fixture.modified)
        .unwrap()
        .document;
    let snapshot = fixture.store.documents().snapshot(document).unwrap();
    fixture.outline = Some(
        DocumentSymbols::from_symbols(
            &snapshot,
            vec![
                symbol("outer", 5..=30),
                symbol("inner", 6..=10),
                symbol("late", 12..=25),
            ],
        )
        .unwrap(),
    );
    let (_, painted) = fixture.settle();
    let texts = painted_texts(&painted);
    assert_eq!(count(&texts, "\u{a0}outer"), 2);
    assert_eq!(count(&texts, "\u{a0}late"), 2);
    assert_eq!(
        count(&texts, "\u{a0}inner"),
        0,
        "숨긴 줄 안에서 끝나는 심볼은 빼고"
    );
    let outer = text_positions(&painted, "\u{a0}outer")[1];
    let late = text_positions(&painted, "\u{a0}late")[1];
    assert!(outer.x < late.x, "큰 심볼부터");
    fixture.press(late + egui::vec2(LABEL_INSET, LABEL_INSET));
    let (_, painted) = fixture.settle();
    let texts = painted_texts(&painted);
    assert_eq!(
        count(&texts, "10 hidden lines"),
        2,
        "12번째 줄부터 아래를 펼칩니다"
    );
    assert_eq!(count(&texts, "line 12"), 2);
    assert_eq!(count(&texts, "\u{a0}late"), 0);
    assert_eq!(count(&texts, "\u{a0}outer"), 2);
}

const RULER_LEFT: f32 = WIDE.x - diff_view::OVERVIEW_TOTAL_WIDTH;
const PROJECTION_TOLERANCE: f32 = 0.01;
const SLIDER_ROUNDING: f32 = 1.0;
const SHORT_HEIGHT: f32 = 10.0 * LINE_HEIGHT;
const RULER_PRESS_Y: f32 = 6.0 * LINE_HEIGHT;
const RULER_DRAG: f32 = 1.5 * LINE_HEIGHT;

fn lane_tops(output: &FullOutput, color: Color32, left: f32) -> Vec<f32> {
    let mut tops = filled_rects(output, color)
        .into_iter()
        .filter(|rect| rect.left() == left && rect.width() == diff_view::OVERVIEW_WIDTH)
        .map(|rect| rect.top())
        .collect::<Vec<_>>();
    tops.sort_by(f32::total_cmp);
    tops
}

fn projected(height: f32, content_height: f32, offset: f32) -> f32 {
    height * offset / content_height.max(height)
}

fn assert_close(actual: &[f32], expected: &[f32], tolerance: f32) {
    assert_eq!(actual.len(), expected.len(), "{actual:?} != {expected:?}");
    assert!(
        actual
            .iter()
            .zip(expected)
            .all(|(actual, expected)| (actual - expected).abs() <= tolerance),
        "{actual:?} != {expected:?}"
    );
}

fn viewport(output: &FullOutput) -> Rect {
    filled_rects(output, COLORS.viewport)
        .into_iter()
        .chain(filled_rects(output, COLORS.viewport_hover))
        .find(|rect| rect.left() == RULER_LEFT && rect.right() == WIDE.x)
        .expect("viewport")
}

#[test]
fn overview_ruler는_오른쪽_30px_열의_두_칸에_원본_삭제와_수정_삽입_위치를_그리고_viewport를_덮는다()
{
    let mut fixture = Fixture::new(WIDE);
    let (shown, painted) = fixture.settle();
    let original = shown.original.as_ref().unwrap();
    assert_eq!(
        shown.modified.geometry.rect.right(),
        RULER_LEFT,
        "수정 편집기는 ruler 열 왼쪽에서 끝납니다"
    );
    assert!(
        filled_rects(&painted, COLORS.overview_background).contains(&Rect::from_min_max(
            pos2(RULER_LEFT, 0.0),
            pos2(WIDE.x, WIDE.y)
        ))
    );
    assert_eq!(
        original.overview_offsets,
        vec![
            2.0 * LINE_HEIGHT..3.0 * LINE_HEIGHT,
            4.0 * LINE_HEIGHT..5.0 * LINE_HEIGHT
        ],
        "원본은 맨 위 채움 띠 아래 2·4번째 줄입니다"
    );
    assert_eq!(
        shown.modified.overview_offsets,
        vec![0.0..LINE_HEIGHT, 2.0 * LINE_HEIGHT..3.0 * LINE_HEIGHT]
    );
    assert_close(
        &lane_tops(&painted, COLORS.removed_overview, RULER_LEFT),
        &[2.0, 4.0].map(|line| projected(WIDE.y, original.content_height, line * LINE_HEIGHT)),
        PROJECTION_TOLERANCE,
    );
    assert_close(
        &lane_tops(
            &painted,
            COLORS.inserted_overview,
            RULER_LEFT + diff_view::OVERVIEW_WIDTH,
        ),
        &[0.0, 2.0]
            .map(|line| projected(WIDE.y, shown.modified.content_height, line * LINE_HEIGHT)),
        PROJECTION_TOLERANCE,
    );
    let slider = viewport(&painted);
    assert_eq!(slider.top(), 0.0);
    let content = shown.modified.content_height;
    assert_eq!(
        slider.height(),
        if content > WIDE.y {
            (WIDE.y * WIDE.y / content).floor()
        } else {
            WIDE.y
        }
    );

    fixture.screen = NARROW;
    let (shown, painted) = fixture.settle();
    assert!(!shown.is_side_by_side);
    let ruler_left = NARROW.x - diff_view::OVERVIEW_TOTAL_WIDTH;
    assert_eq!(shown.modified.geometry.rect.right(), ruler_left);
    let content = shown.modified.content_height;
    assert_close(
        &lane_tops(&painted, COLORS.removed_overview, ruler_left),
        &[2.0, 5.0].map(|line| projected(NARROW.y, content, line * LINE_HEIGHT)),
        PROJECTION_TOLERANCE,
    );
    assert_close(
        &lane_tops(
            &painted,
            COLORS.inserted_overview,
            ruler_left + diff_view::OVERVIEW_WIDTH,
        ),
        &[0.0, 3.0].map(|line| projected(NARROW.y, content, line * LINE_HEIGHT)),
        PROJECTION_TOLERANCE,
    );
}

#[test]
fn overview_ruler를_누르면_viewport_가운데를_그_높이에_두고_끌면_따라오며_휠은_수정_쪽을_스크롤한다()
 {
    let hunks = vec![Hunk {
        old_start: LONG_CHANGED_LINE as u32,
        old_lines: 1,
        new_start: LONG_CHANGED_LINE as u32,
        new_lines: 1,
    }];
    let mut fixture = Fixture::with(
        egui::vec2(WIDE.x, SHORT_HEIGHT),
        &long_text(None),
        &long_text(Some("LINE 20")),
        hunks,
    );
    let (_, painted) = fixture.settle();
    let before = viewport(&painted);
    assert_eq!(before.top(), 0.0);
    let ruler_x = RULER_LEFT + diff_view::OVERVIEW_TOTAL_WIDTH * HALF;

    fixture.press(pos2(ruler_x, RULER_PRESS_Y));
    let (shown, painted) = fixture.settle();
    let pressed = viewport(&painted);
    assert!(
        (pressed.center().y - RULER_PRESS_Y).abs() <= SLIDER_ROUNDING,
        "누른 높이가 viewport 가운데입니다: {pressed:?}"
    );
    assert!(shown.modified.geometry.scroll.y > 0.0);
    assert_eq!(
        shown.original.as_ref().unwrap().geometry.scroll.y,
        shown.modified.geometry.scroll.y,
        "원본이 따라옵니다"
    );

    let from = pos2(ruler_x, pressed.center().y);
    fixture.drag(from, from + egui::vec2(0.0, RULER_DRAG));
    let (_, painted) = fixture.settle();
    let dragged = viewport(&painted);
    assert!(
        (dragged.top() - (pressed.top() + RULER_DRAG)).abs() <= SLIDER_ROUNDING,
        "끈 만큼 viewport 가 내려갑니다: {pressed:?} → {dragged:?}"
    );

    let (shown, _) = fixture.settle();
    let scroll = shown.modified.geometry.scroll.y;
    fixture.frame(vec![
        Event::PointerMoved(pos2(ruler_x, LINE_HEIGHT)),
        Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -SCROLL_TOP),
            phase: egui::TouchPhase::Move,
            modifiers: Modifiers::NONE,
        },
    ]);
    let (shown, _) = fixture.settle();
    assert_eq!(shown.modified.geometry.scroll.y, scroll + SCROLL_TOP);
    assert_eq!(
        shown.original.as_ref().unwrap().geometry.scroll.y,
        scroll + SCROLL_TOP
    );

    let clicked = pos2(ruler_x, 2.0 * LINE_HEIGHT);
    let button = |pressed| Event::PointerButton {
        pos: clicked,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    fixture.frame(vec![
        Event::PointerMoved(clicked),
        button(true),
        button(false),
    ]);
    let (_, painted) = fixture.settle();
    assert!(
        (viewport(&painted).center().y - clicked.y).abs() <= SLIDER_ROUNDING,
        "한 프레임 안의 누름·뗌도 그 높이로 옮깁니다"
    );
}

impl Fixture {
    fn select_line(&mut self, view: ViewId, line: usize) {
        let state = self.store.views().get(view).unwrap().clone();
        let snapshot = self.store.documents().snapshot(state.document).unwrap();
        let byte = snapshot.rope.line_to_byte(line - 1);
        self.store
            .set_view_state(
                view,
                SelectionSet {
                    primary: 0,
                    selections: vec![Selection {
                        anchor: byte,
                        head: byte,
                    }],
                },
                state.scroll,
                state.folds,
            )
            .unwrap();
    }
}

#[test]
fn 커서가_숨긴_줄로_가면_가까운_쪽부터_그_줄까지_펼친다() {
    let start = diff_view::UnchangedRegion {
        original_start: 1,
        modified_start: 1,
        line_count: 16,
    };
    let none = diff_view::Reveal::default();
    assert_eq!(start.show_line(none, 1, false), None, "보이는 줄");
    assert_eq!(
        start.show_line(none, 5, false),
        Some(diff_view::Reveal { top: 5, bottom: 0 })
    );
    assert_eq!(
        start.show_line(none, 14, false),
        Some(diff_view::Reveal { top: 0, bottom: 3 })
    );
    let shifted = diff_view::UnchangedRegion {
        original_start: 24,
        modified_start: 26,
        line_count: 18,
    };
    assert_eq!(
        shifted.show_line(none, 37, true),
        Some(diff_view::Reveal { top: 0, bottom: 5 })
    );
    assert_eq!(
        shifted.show_line(none, 30, false),
        Some(diff_view::Reveal { top: 5, bottom: 0 })
    );

    let mut fixture = hidden_fixture();
    let (_, painted) = fixture.settle();
    let texts = painted_texts(&painted);
    assert_eq!(count(&texts, "15 hidden lines"), 2);
    assert_eq!(count(&texts, "18 hidden lines"), 2);

    fixture.select_line(fixture.modified, 5);
    let (_, painted) = fixture.settle();
    let texts = painted_texts(&painted);
    assert_eq!(
        count(&texts, "11 hidden lines"),
        2,
        "수정 쪽 5번째 줄은 위가 가까워 위에서 5줄을 펼칩니다"
    );
    assert_eq!(count(&texts, "line 05"), 2);
    assert_eq!(count(&texts, "line 06"), 0);

    fixture.select_line(fixture.original, 37);
    let (_, painted) = fixture.settle();
    let texts = painted_texts(&painted);
    assert_eq!(
        count(&texts, "13 hidden lines"),
        2,
        "원본 쪽 37번째 줄은 아래가 가까워 아래에서 5줄을 펼칩니다"
    );
    assert_eq!(count(&texts, "line 37"), 2);
    assert_eq!(count(&texts, "line 36"), 0);
    assert_eq!(
        count(&texts, "11 hidden lines"),
        2,
        "다른 영역은 그대로입니다"
    );

    fixture.select_line(fixture.modified, 2);
    let (_, painted) = fixture.settle();
    assert_eq!(
        count(&painted_texts(&painted), "11 hidden lines"),
        2,
        "보이는 줄로 옮기면 더 펼치지 않습니다"
    );
}

const SAME_LINE_COLUMN: usize = 2;

#[test]
fn 숨긴_줄의_커서가_같은_줄_안에서만_움직여도_그_줄까지_펼친다() {
    let mut fixture = hidden_fixture();
    let line = long_text(Some("LINE 20")).find("line 05").unwrap();
    fixture.select_modified(line..line);
    let (_, painted) = fixture.settle();
    assert_eq!(
        count(&painted_texts(&painted), "15 hidden lines"),
        2,
        "처음 본 selection은 기록만 합니다"
    );
    assert_eq!(
        fixture
            .store
            .views()
            .get(fixture.modified)
            .unwrap()
            .selection
            .selections[0]
            .head,
        line
    );

    let moved = line + SAME_LINE_COLUMN;
    fixture.select_modified(moved..moved);
    let (_, painted) = fixture.settle();
    let texts = painted_texts(&painted);
    assert_eq!(
        count(&texts, "11 hidden lines"),
        2,
        "줄 번호가 같아도 커서 상태가 바뀌면 숨긴 줄을 다시 확인해 위에서 5줄을 펼칩니다"
    );
    assert_eq!(count(&texts, "line 05"), 2);
}

const LIGHTBULB: &str = "\u{ea61}";
const BAND_ORIGINAL: &str = "keep\nold one\n\nold three\nkeep2\n";
const BAND_MODIFIED: &str = "keep\nnew\nkeep2\n";
const BAND_HUNKS: [Hunk; 1] = [Hunk {
    old_start: 2,
    old_lines: 3,
    new_start: 2,
    new_lines: 1,
}];
const BAND_LINES: &str = "old one\n\nold three\n";
const BAND_MODIFIED_LINE: std::ops::Range<usize> = 5..9;
const FIRST_BAND_ROW: f32 = 0.5;
const EMPTY_BAND_ROW: f32 = 1.5;
const CODICON_WIDTH: f32 = 16.0;
const POSITION_TOLERANCE: f32 = 1.0;

fn band_fixture() -> Fixture {
    let mut fixture = Fixture::with(NARROW, BAND_ORIGINAL, BAND_MODIFIED, BAND_HUNKS.to_vec());
    fixture.editor.appearance.line_numbers = true;
    fixture.context.enable_accesskit();
    fixture
}

fn text_rects(output: &FullOutput, wanted: &str) -> Vec<Rect> {
    output
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            Shape::Text(text) if text.galley.text() == wanted => {
                Some(Rect::from_min_size(text.pos, text.galley.size()))
            }
            _ => None,
        })
        .collect()
}

fn copied(output: &FullOutput) -> Vec<String> {
    output
        .platform_output
        .commands
        .iter()
        .filter_map(|command| match command {
            egui::OutputCommand::CopyText(text) => Some(text.clone()),
            _ => None,
        })
        .collect()
}

fn focused_label(output: &FullOutput) -> Option<String> {
    let update = output.platform_output.accesskit_update.as_ref()?;
    update
        .nodes
        .iter()
        .find(|(id, _)| *id == update.focus)
        .and_then(|(_, node)| node.label().map(|label| label.to_string()))
}

impl Fixture {
    fn release_on(&mut self, position: Pos2) -> (Output, FullOutput) {
        let button = |pressed| Event::PointerButton {
            pos: position,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![Event::PointerMoved(position), button(true)]);
        self.frame(vec![button(false)])
    }

    fn hover_band(&mut self, band: usize, row: f32) -> (Rect, FullOutput) {
        let (shown, _) = self.settle();
        let zone = shown.modified.extra_zones[band].expect("삭제 띠");
        self.frame(vec![Event::PointerMoved(pos2(
            shown.modified.geometry.content_rect.center().x,
            zone.top() + row * LINE_HEIGHT,
        ))]);
        let (_, painted) = self.frame(Vec::new());
        (zone, painted)
    }

    fn open_lightbulb(&mut self, band: usize, row: f32) -> (Rect, FullOutput) {
        let (_, painted) = self.hover_band(band, row);
        let glyph = text_rects(&painted, LIGHTBULB)[0];
        self.frame(vec![Event::PointerMoved(glyph.center())]);
        self.release_on(glyph.center());
        let (_, menu) = self.settle();
        (glyph, menu)
    }
}

#[test]
fn inline_삭제_띠에_포인터를_올린_줄의_gutter_오른쪽에만_전구를_그린다() {
    let mut fixture = band_fixture();
    let (shown, painted) = fixture.settle();
    assert!(!shown.is_side_by_side);
    assert!(
        text_rects(&painted, LIGHTBULB).is_empty(),
        "띠 밖에서는 그리지 않습니다"
    );
    let geometry = shown.modified.geometry.clone();
    let (zone, painted) = fixture.hover_band(0, EMPTY_BAND_ROW);
    let glyphs = text_rects(&painted, LIGHTBULB);
    assert_eq!(glyphs.len(), 1);
    assert!(
        (glyphs[0].center().x - (geometry.gutter_rect.right() - CODICON_WIDTH / 2.0)).abs()
            <= POSITION_TOLERANCE,
        "gutter 오른쪽 끝 16px 칸입니다"
    );
    assert!(
        (glyphs[0].center().y - (zone.top() + EMPTY_BAND_ROW * LINE_HEIGHT)).abs()
            <= POSITION_TOLERANCE,
        "올린 둘째 줄 높이입니다"
    );
    fixture.frame(vec![Event::PointerMoved(pos2(
        geometry.content_rect.center().x,
        zone.bottom() + FIRST_BAND_ROW * LINE_HEIGHT,
    ))]);
    let (_, painted) = fixture.frame(Vec::new());
    assert!(
        text_rects(&painted, LIGHTBULB).is_empty(),
        "띠를 벗어나면 지웁니다"
    );
}

#[test]
fn 전구를_누르면_여러_줄_바뀐_hunk의_메뉴를_첫_항목에_focus해_열고_줄_복사는_빈_줄이면_줄바꿈을_복사한다()
 {
    let mut fixture = band_fixture();
    let (glyph, menu) = fixture.open_lightbulb(0, EMPTY_BAND_ROW);
    let lines = revert_buttons(&menu, diff_view::COPY_CHANGED_LINES_LABEL);
    let line_label = format!("{} (3)", diff_view::COPY_CHANGED_LINE_LABEL);
    let line = revert_buttons(&menu, &line_label);
    assert_eq!((lines.len(), line.len()), (1, 1));
    assert!(
        revert_buttons(&menu, diff_view::REVERT_CHANGE_LABEL).is_empty(),
        "읽기 전용 수정 쪽에는 되돌리기가 없습니다"
    );
    assert!(lines[0].top() > glyph.bottom() && lines[0].top() < line[0].top());
    assert!(lines[0].left() >= glyph.center().x - POSITION_TOLERANCE);
    assert_eq!(
        focused_label(&menu).as_deref(),
        Some(diff_view::COPY_CHANGED_LINES_LABEL)
    );

    let (_, released) = fixture.release_on(line[0].center());
    assert_eq!(copied(&released), vec!["\n".to_owned()]);
    let (_, closed) = fixture.settle();
    assert!(
        revert_buttons(&closed, diff_view::COPY_CHANGED_LINES_LABEL).is_empty(),
        "항목을 누르면 닫힙니다"
    );

    let (_, menu) = fixture.open_lightbulb(0, FIRST_BAND_ROW);
    let line_label = format!("{} (2)", diff_view::COPY_CHANGED_LINE_LABEL);
    assert_eq!(revert_buttons(&menu, &line_label).len(), 1);
    let lines = revert_buttons(&menu, diff_view::COPY_CHANGED_LINES_LABEL);
    let (_, released) = fixture.release_on(lines[0].center());
    assert_eq!(copied(&released), vec![BAND_LINES.to_owned()]);
}

#[test]
fn 쓰기_가능한_수정_쪽의_전구_메뉴는_hunk를_되돌리는_편집을_돌려주고_한_줄_삭제는_줄_항목_없이_그_줄을_복사한다()
 {
    let mut fixture = band_fixture();
    fixture.modified_writable = true;
    let (_, menu) = fixture.open_lightbulb(0, FIRST_BAND_ROW);
    let revert = revert_buttons(&menu, diff_view::REVERT_CHANGE_LABEL);
    assert_eq!(revert.len(), 1);
    let revisions = fixture.revisions();
    let (shown, _) = fixture.release_on(revert[0].center());
    assert_eq!(
        shown.revert,
        Some(Revert {
            revisions,
            edits: vec![(BAND_MODIFIED_LINE, BAND_LINES.to_owned())],
        })
    );
    assert_eq!(
        fixture.revisions(),
        revisions,
        "편집은 호출 측이 적용합니다"
    );

    let mut fixture = writable(NARROW);
    fixture.editor.appearance.line_numbers = true;
    let (_, menu) = fixture.open_lightbulb(1, FIRST_BAND_ROW);
    let deleted = revert_buttons(&menu, diff_view::COPY_DELETED_LINE_LABEL);
    assert_eq!(deleted.len(), 1);
    assert!(
        revert_buttons(
            &menu,
            &format!("{} (4)", diff_view::COPY_DELETED_LINE_LABEL)
        )
        .is_empty(),
        "한 줄 삭제는 줄 항목이 없습니다"
    );
    assert_eq!(
        revert_buttons(&menu, diff_view::REVERT_CHANGE_LABEL).len(),
        1
    );
    let (_, released) = fixture.release_on(deleted[0].center());
    assert_eq!(copied(&released), vec!["four\n".to_owned()]);
}

const EDITOR_SHADOW_EDGE_OPACITY: f32 = 0.66;

fn shadow_spans(output: &FullOutput) -> Vec<(f32, f32)> {
    let shade = COLORS
        .editor_shadow
        .gamma_multiply(EDITOR_SHADOW_EDGE_OPACITY);
    let mut spans = output
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            Shape::Mesh(mesh) => {
                let edge = mesh.vertices.iter().find(|vertex| vertex.color == shade)?;
                let far = mesh
                    .vertices
                    .iter()
                    .find(|vertex| vertex.color == Color32::TRANSPARENT)?;
                Some((edge.pos.x, far.pos.x))
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    spans.sort_by(|left, right| left.0.total_cmp(&right.0));
    spans
}

#[test]
fn 좌우_보기는_수정_편집기가_원본_쪽으로_그림자를_드리우고_revert_열이_있으면_원본도_열_위로_드리운다()
 {
    let mut fixture = Fixture::new(WIDE);
    let (_, painted) = fixture.settle();
    let split = CONTENT_WIDTH * diff_view::DEFAULT_SPLIT;
    assert_eq!(
        shadow_spans(&painted),
        vec![(split, split - diff_view::EDITOR_SHADOW_WIDTH)]
    );

    let mut fixture = writable(WIDE);
    let (shown, painted) = fixture.settle();
    let gutter = shown.revert_gutter.expect("revert 열");
    assert_eq!(
        shadow_spans(&painted),
        vec![
            (
                gutter.left(),
                gutter.left() + diff_view::EDITOR_SHADOW_WIDTH
            ),
            (split, split - diff_view::EDITOR_SHADOW_WIDTH),
        ]
    );

    fixture.screen = NARROW;
    let (_, painted) = fixture.settle();
    assert!(
        shadow_spans(&painted).is_empty(),
        "inline에는 그림자가 없습니다"
    );
}

const STICKY_BACKGROUND: Color32 = Color32::from_rgb(32, 33, 34);
const STICKY_ROWS: usize = 30;
const STICKY_CHANGED_ROW: usize = 25;
const STICKY_SCROLL: f32 = 5.0 * LINE_HEIGHT;

fn sticky_text(head: &str, indent: &str, changed: bool) -> String {
    std::iter::once(format!("{head}\n"))
        .chain((2..=STICKY_ROWS).map(|row| {
            if changed && row == STICKY_CHANGED_ROW {
                format!("{indent}ROW{row:02}\n")
            } else {
                format!("{indent}row{row:02}\n")
            }
        }))
        .collect()
}

fn sticky_fixture(head: &str, indent: &str) -> Fixture {
    let hunks = vec![Hunk {
        old_start: STICKY_CHANGED_ROW as u32,
        old_lines: 1,
        new_start: STICKY_CHANGED_ROW as u32,
        new_lines: 1,
    }];
    let mut fixture = Fixture::with(
        WIDE,
        &sticky_text(head, indent, false),
        &sticky_text(head, indent, true),
        hunks,
    );
    fixture.presentation.options.sticky_colors = Some(EditorStickyColors {
        background: STICKY_BACKGROUND,
        border: Color32::from_rgb(35, 36, 37),
        hover: Color32::from_rgb(38, 39, 40),
        shadow: Color32::TRANSPARENT,
    });
    fixture
}

impl Fixture {
    fn scroll_modified(&mut self, top: f32) {
        let view = self.store.views().get(self.modified).unwrap().clone();
        self.store
            .set_view_state(
                self.modified,
                view.selection,
                ScrollPosition { x: 0.0, y: top },
                view.folds,
            )
            .unwrap();
    }
}

#[test]
fn 숨김_설정이_꺼진_diff는_양쪽_편집기에_sticky_scroll을_그리고_켜면_그리지_않는다() {
    let mut fixture = sticky_fixture("outer", "    ");
    let (_, painted) = fixture.settle();
    assert!(
        filled_rects(&painted, STICKY_BACKGROUND).is_empty(),
        "맨 위에서는 고정 줄이 없습니다"
    );
    fixture.scroll_modified(STICKY_SCROLL);
    let (_, painted) = fixture.settle();
    let split = CONTENT_WIDTH * diff_view::DEFAULT_SPLIT;
    let backgrounds = filled_rects(&painted, STICKY_BACKGROUND);
    assert_eq!(
        backgrounds.len(),
        2,
        "원본·수정 쪽 모두 들여쓰기 모델로 outer를 고정합니다"
    );
    assert!(backgrounds.iter().any(|rect| rect.left() < split));
    assert!(backgrounds.iter().any(|rect| rect.left() > split));
    assert_eq!(count(&painted_texts(&painted), "outer"), 2);

    fixture.hide_unchanged = true;
    let (_, painted) = fixture.settle();
    assert!(
        filled_rects(&painted, STICKY_BACKGROUND).is_empty(),
        "미변경 영역 숨김이 켜지면 sticky scroll을 끕니다"
    );
}

#[test]
fn diff_sticky_scroll은_그_쪽_문서를_설명하는_심볼_모델을_들여쓰기보다_먼저_쓴다() {
    let mut fixture = sticky_fixture("head", "");
    let document = fixture
        .store
        .views()
        .get(fixture.modified)
        .unwrap()
        .document;
    let snapshot = fixture.store.documents().snapshot(document).unwrap();
    let end = snapshot.rope.len_bytes() - 1;
    let model = DocumentSymbols::from_symbols(
        &snapshot,
        vec![Symbol {
            name: "head".into(),
            detail: String::new(),
            kind: SymbolKind::FUNCTION,
            tags: Vec::new(),
            parent: None,
            container_label: String::new(),
            bytes: 0..end,
            selection: 0.."head".len(),
        }],
    )
    .unwrap()
    .sticky_model()
    .cloned();
    fixture.sticky_models = [model.clone(), model];
    fixture.scroll_modified(STICKY_SCROLL);
    let (_, painted) = fixture.settle();
    let split = CONTENT_WIDTH * diff_view::DEFAULT_SPLIT;
    let backgrounds = filled_rects(&painted, STICKY_BACKGROUND);
    assert_eq!(
        backgrounds.len(),
        1,
        "들여쓰기가 없는 원본 쪽은 수정 문서 모델을 쓰지 않습니다"
    );
    assert!(backgrounds[0].left() > split);
    assert_eq!(count(&painted_texts(&painted), "head"), 1);
}

use taide_native_ui::error_boundary::{self, FallbackColors, Region};

const FALLBACK_COLORS: FallbackColors = FallbackColors {
    background: Color32::from_rgb(32, 33, 34),
    foreground: Color32::from_rgb(35, 36, 37),
    muted: Color32::from_rgb(38, 39, 40),
};
const BOUNDARY_PANE: &str = "diff-boundary-pane";
const CHANGED_TEXT: &str = "TWO";
const SCROLLABLE_HEIGHT: f32 = 3.0 * LINE_HEIGHT;

fn boundary() -> (Region, egui::Id) {
    (Region::EditorArea, egui::Id::new(BOUNDARY_PANE))
}

impl Fixture {
    /// A frame whose host draws the diff joined to one pane's editor area boundary and the
    /// fallback over it when the diff did not finish, as the app's diff tab does.
    fn bounded(&mut self, events: Vec<Event>) -> (Option<Output>, FullOutput) {
        self.time += FRAME_STEP;
        let mut shown = None;
        let mut output = self.context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.screen)),
                time: Some(self.time),
                events,
                focused: true,
                ..Default::default()
            },
            |ui| {
                let rect = ui.available_rect_before_wrap();
                let output = diff_view::show_bounded(
                    ui,
                    &mut self.store,
                    &self.editor,
                    Request {
                        original: self.original,
                        modified: self.modified,
                        hunks: &self.hunks,
                        inner: &self.inner,
                        side_by_side: self.side_by_side,
                        stage_lanes: true,
                        hide_unchanged: self.hide_unchanged,
                        modified_writable: self.modified_writable,
                        ignore_trim_whitespace: false,
                        moves: &self.moves,
                        show_moves: self.show_moves,
                        outline: self.outline.as_ref(),
                        sticky_models: self.sticky_models.clone(),
                        presentation: &self.presentation,
                        colors: COLORS,
                        find: None,
                    },
                    &mut NoTokens,
                    boundary(),
                )
                .unwrap();
                if output.is_none() {
                    error_boundary::show_instance(
                        ui,
                        rect,
                        boundary(),
                        FALLBACK_COLORS,
                        &|key| key.to_owned(),
                        |_| (),
                    );
                }
                shown = Some(output);
            },
        );
        output.textures_delta.clear();
        (shown.unwrap(), output)
    }

    fn settle_bounded(&mut self) -> (Option<Output>, FullOutput) {
        for _ in 1..SETTLE_FRAMES {
            self.bounded(Vec::new());
        }
        self.bounded(Vec::new())
    }

    fn arm(&self, point: &'static str) {
        let (region, instance) = boundary();
        error_boundary::inject_paint_panic_at(&self.context, region, instance, point);
    }

    fn retry(&self) {
        error_boundary::reset_viewport(&self.context, egui::ViewportId::ROOT);
    }

    fn scroll_of(&self, view: ViewId) -> f32 {
        self.store.views().get(view).unwrap().scroll.y
    }

    fn texts(&self) -> [String; 2] {
        [self.original, self.modified].map(|view| {
            let document = self.store.views().get(view).unwrap().document;
            self.store
                .documents()
                .snapshot(document)
                .unwrap()
                .rope
                .to_string()
        })
    }
}

#[test]
fn 경계_diff는_panic이_없으면_경계_없는_diff와_같은_그림과_스크롤_동기화를_낸다() {
    for screen in [WIDE, NARROW] {
        let screen = egui::vec2(screen.x, SCROLLABLE_HEIGHT);
        let [mut direct, mut bounded] = [Fixture::new(screen), Fixture::new(screen)];
        direct.frame(Vec::new());
        bounded.bounded(Vec::new());
        direct.scroll_modified(SCROLL_TOP);
        bounded.scroll_modified(SCROLL_TOP);
        for _ in 0..SETTLE_FRAMES {
            let (expected, expected_painted) = direct.frame(Vec::new());
            let (shown, painted) = bounded.bounded(Vec::new());
            let shown = shown.expect("panic이 없으면 그립니다");
            assert_eq!(
                format!("{:?}", painted.shapes),
                format!("{:?}", expected_painted.shapes),
                "{screen:?}"
            );
            assert_eq!(shown.is_side_by_side, expected.is_side_by_side);
            assert_eq!(
                shown.original.map(|output| output.geometry.scroll),
                expected.original.map(|output| output.geometry.scroll)
            );
            assert_eq!(
                shown.modified.geometry.scroll,
                expected.modified.geometry.scroll
            );
        }
        for (direct_view, bounded_view) in [
            (direct.original, bounded.original),
            (direct.modified, bounded.modified),
        ] {
            assert_eq!(
                bounded.scroll_of(bounded_view),
                direct.scroll_of(direct_view)
            );
        }
    }
}

#[test]
fn 경계_diff는_배치_양쪽_편집기_chrome_조각의_그리기_panic에서_그_pass_그림을_버리고_fallback을_보이며_재시도로_다시_그린다()
 {
    for (screen, points) in [
        (
            WIDE,
            &[
                diff_view::LAYOUT_PAINT_POINT,
                diff_view::ORIGINAL_PAINT_POINT,
                diff_view::MODIFIED_PAINT_POINT,
                diff_view::CHROME_PAINT_POINT,
            ][..],
        ),
        (
            NARROW,
            &[
                diff_view::LAYOUT_PAINT_POINT,
                diff_view::MODIFIED_PAINT_POINT,
                diff_view::CHROME_PAINT_POINT,
            ][..],
        ),
    ] {
        for point in points {
            let mut fixture = Fixture::new(screen);
            let texts = fixture.texts();
            let (shown, painted) = fixture.bounded(Vec::new());
            assert!(shown.is_some());
            assert!(count(&painted_texts(&painted), CHANGED_TEXT) > 0);
            fixture.arm(point);
            let (shown, painted) = fixture.bounded(Vec::new());
            assert!(shown.is_none(), "{point}");
            assert!(error_boundary::is_fallback_shown(
                &fixture.context,
                boundary()
            ));
            let painted = painted_texts(&painted);
            assert_eq!(
                count(&painted, Region::EditorArea.label_key()),
                1,
                "{point}"
            );
            assert_eq!(
                count(&painted, CHANGED_TEXT),
                0,
                "{point}: 그 pass의 diff 그림은 버립니다"
            );
            let (shown, painted) = fixture.bounded(Vec::new());
            assert!(shown.is_none(), "{point}: fallback 동안 그리지 않습니다");
            assert_eq!(count(&painted_texts(&painted), CHANGED_TEXT), 0);
            fixture.retry();
            let (shown, painted) = fixture.bounded(Vec::new());
            assert!(shown.is_some(), "{point}");
            assert!(count(&painted_texts(&painted), CHANGED_TEXT) > 0);
            assert_eq!(fixture.texts(), texts, "{point}: 문서는 그대로입니다");
        }
    }
}

#[test]
fn 경계_diff의_편집기_그리기_panic은_펼친_영역을_잊어_재시도_뒤_처음_접힘으로_새로_mount하고_문서는_그대로_둔다()
 {
    let mut fixture = hidden_fixture();
    let texts = fixture.texts();
    let (shown, _) = fixture.settle();
    let bar = shown.modified.extra_zones[1].unwrap();
    let edge = pos2(bar.center().x, bar.top() - 1.0);
    fixture.drag(edge, edge + egui::vec2(0.0, DRAG_LINES * LINE_HEIGHT));
    let (_, painted) = fixture.settle_bounded();
    let painted = painted_texts(&painted);
    assert_eq!(count(&painted, "18 hidden lines"), 0);
    assert_eq!(count(&painted, "15 hidden lines"), 4);

    fixture.arm(diff_view::MODIFIED_PAINT_POINT);
    let (shown, _) = fixture.bounded(Vec::new());
    assert!(shown.is_none());
    fixture.retry();
    let (_, painted) = fixture.settle_bounded();
    let painted = painted_texts(&painted);
    assert_eq!(
        count(&painted, "18 hidden lines"),
        2,
        "재시도는 펼침을 잊은 새 mount입니다"
    );
    assert_eq!(count(&painted, "15 hidden lines"), 2);
    assert_eq!(fixture.texts(), texts);
}

#[test]
fn 경계_diff의_chrome_그리기_panic은_그_pass의_스크롤_동기화와_복사를_적용하지_않고_전구_메뉴를_잊는다()
 {
    let mut fixture = Fixture::new(egui::vec2(WIDE.x, SCROLLABLE_HEIGHT));
    fixture.bounded(Vec::new());
    fixture.scroll_modified(SCROLL_TOP);
    fixture.arm(diff_view::CHROME_PAINT_POINT);
    let (shown, _) = fixture.bounded(Vec::new());
    assert!(shown.is_none());
    assert_eq!(
        fixture.scroll_of(fixture.original),
        0.0,
        "panic pass의 스크롤 동기화는 버립니다"
    );
    assert_eq!(fixture.scroll_of(fixture.modified), SCROLL_TOP);
    fixture.retry();
    fixture.bounded(Vec::new());
    let (shown, _) = fixture.bounded(Vec::new());
    assert_eq!(
        shown.unwrap().original.unwrap().geometry.scroll.y,
        SCROLL_TOP
    );
    assert_eq!(fixture.scroll_of(fixture.original), SCROLL_TOP);

    let mut fixture = band_fixture();
    let (_, menu) = fixture.open_lightbulb(0, FIRST_BAND_ROW);
    let lines = revert_buttons(&menu, diff_view::COPY_CHANGED_LINES_LABEL);
    assert_eq!(lines.len(), 1);
    let button = |pressed| Event::PointerButton {
        pos: lines[0].center(),
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    fixture.bounded(vec![Event::PointerMoved(lines[0].center()), button(true)]);
    fixture.arm(diff_view::CHROME_PAINT_POINT);
    let (shown, released) = fixture.bounded(vec![button(false)]);
    assert!(shown.is_none());
    assert!(copied(&released).is_empty(), "panic pass의 복사는 버립니다");
    fixture.retry();
    let (_, settled) = fixture.settle_bounded();
    assert!(
        revert_buttons(&settled, diff_view::COPY_CHANGED_LINES_LABEL).is_empty(),
        "재시도 뒤 전구 메뉴는 닫혀 있습니다"
    );
}

const CLICKED_ORIGINAL_TEXT: &str = "three";
const CLICK_INSET: f32 = 2.0;

#[test]
fn 경계_diff의_side_편집기_스크롤바_조각_panic은_그_pass_그림을_버리고_fallback을_보이며_재시도로_다시_그린다()
 {
    for screen in [WIDE, NARROW] {
        let mut fixture = Fixture::new(screen);
        let texts = fixture.texts();
        let (shown, _) = fixture.bounded(Vec::new());
        assert!(shown.is_some());
        fixture.arm(taide_native_ui::editor_surface::SCROLLBAR_PAINT_POINT);
        let (shown, painted) = fixture.bounded(Vec::new());
        assert!(shown.is_none(), "{screen:?}");
        assert!(error_boundary::is_fallback_shown(
            &fixture.context,
            boundary()
        ));
        let painted = painted_texts(&painted);
        assert_eq!(count(&painted, Region::EditorArea.label_key()), 1);
        assert_eq!(count(&painted, CHANGED_TEXT), 0, "{screen:?}");
        fixture.retry();
        let (shown, painted) = fixture.bounded(Vec::new());
        assert!(shown.is_some(), "{screen:?}");
        assert!(count(&painted_texts(&painted), CHANGED_TEXT) > 0);
        assert_eq!(fixture.texts(), texts);
    }
}

#[test]
fn 경계_diff의_뒤_조각_panic은_먼저_그린_원본_쪽_편집기의_그_pass_포인터_선택을_적용하지_않는다() {
    let click_original = |fixture: &mut Fixture| {
        let (_, painted) = fixture.bounded(Vec::new());
        let start = text_positions(&painted, CLICKED_ORIGINAL_TEXT)
            .into_iter()
            .min_by(|left, right| left.x.total_cmp(&right.x))
            .unwrap();
        let position = start + egui::vec2(CLICK_INSET, LINE_HEIGHT * HALF);
        let button = |pressed| Event::PointerButton {
            pos: position,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        vec![Event::PointerMoved(position), button(true), button(false)]
    };
    let selection = |fixture: &Fixture| {
        fixture
            .store
            .views()
            .get(fixture.original)
            .unwrap()
            .selection
            .clone()
    };

    let mut control = Fixture::new(WIDE);
    let before = selection(&control);
    let events = click_original(&mut control);
    let (shown, _) = control.bounded(events);
    assert!(shown.is_some());
    assert_ne!(
        selection(&control),
        before,
        "대조군: 원본 쪽 클릭은 그 pass에 선택을 옮깁니다"
    );

    for point in [
        diff_view::MODIFIED_PAINT_POINT,
        diff_view::CHROME_PAINT_POINT,
    ] {
        let mut fixture = Fixture::new(WIDE);
        let before = selection(&fixture);
        let events = click_original(&mut fixture);
        fixture.arm(point);
        let (shown, _) = fixture.bounded(events);
        assert!(shown.is_none(), "{point}");
        assert_eq!(
            selection(&fixture),
            before,
            "{point}: 그 pass의 원본 쪽 포인터 선택은 모든 조각이 끝났을 때만 적용합니다"
        );
    }
}

const READ_ONLY_TYPED: &str = "x";

fn message_alert(output: &FullOutput) -> Option<(String, Rect)> {
    let update = output.platform_output.accesskit_update.as_ref()?;
    update.nodes.iter().find_map(|(_, node)| {
        let label = node.label()?;
        if node.role() != egui::accesskit::Role::Alert
            || label != taide_native_ui::editor_message::READ_ONLY_EDITOR
        {
            return None;
        }
        let bounds = node.bounds()?;
        Some((
            label.to_owned(),
            Rect::from_min_max(
                pos2(bounds.x0 as f32, bounds.y0 as f32),
                pos2(bounds.x1 as f32, bounds.y1 as f32),
            ),
        ))
    })
}

fn escape() -> Event {
    Event::Key {
        key: egui::Key::Escape,
        physical_key: Some(egui::Key::Escape),
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

#[test]
fn 읽기전용_side에_입력하면_그_side_커서에_원본_문구_말풍선과_alert를_띄우고_escape와_새_mount에_닫는다()
 {
    let read_only = taide_native_ui::editor_message::READ_ONLY_EDITOR;
    for (screen, clicked) in [(WIDE, CLICKED_ORIGINAL_TEXT), (NARROW, CHANGED_TEXT)] {
        let mut fixture = Fixture::new(screen);
        fixture.context.enable_accesskit();
        let texts = fixture.texts();
        let (_, painted) = fixture.bounded(Vec::new());
        let start = text_positions(&painted, clicked)
            .into_iter()
            .min_by(|left, right| left.x.total_cmp(&right.x))
            .unwrap();
        let position = start + egui::vec2(CLICK_INSET, LINE_HEIGHT * HALF);
        let button = |pressed| Event::PointerButton {
            pos: position,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        fixture.bounded(vec![
            Event::PointerMoved(position),
            button(true),
            button(false),
        ]);
        let (_, painted) = fixture.bounded(Vec::new());
        assert_eq!(count(&painted_texts(&painted), read_only), 0, "{screen:?}");
        assert!(message_alert(&painted).is_none());

        let (shown, _) = fixture.bounded(vec![Event::Text(READ_ONLY_TYPED.into())]);
        assert!(shown.is_some(), "{screen:?}");
        assert_eq!(
            fixture.texts(),
            texts,
            "읽기 전용 side는 문서를 바꾸지 않습니다"
        );
        let (_, painted) = fixture.settle_bounded();
        assert_eq!(count(&painted_texts(&painted), read_only), 1, "{screen:?}");
        let (label, bounds) = message_alert(&painted).expect("message alert");
        assert_eq!(label, read_only);
        assert!(
            bounds.left() < position.x && position.x < bounds.right(),
            "{bounds:?} {position:?}"
        );

        fixture.bounded(vec![escape()]);
        assert!(message_alert(&fixture.bounded(Vec::new()).1).is_none());
        let (_, painted) = fixture.settle_bounded();
        assert_eq!(count(&painted_texts(&painted), read_only), 0, "{screen:?}");

        fixture.bounded(vec![Event::Text(READ_ONLY_TYPED.into())]);
        let (_, painted) = fixture.settle_bounded();
        assert_eq!(count(&painted_texts(&painted), read_only), 1, "{screen:?}");
        fixture.arm(diff_view::CHROME_PAINT_POINT);
        let (shown, painted) = fixture.bounded(Vec::new());
        assert!(shown.is_none());
        assert_eq!(count(&painted_texts(&painted), read_only), 0);
        assert!(message_alert(&painted).is_none());
        fixture.retry();
        let (shown, painted) = fixture.settle_bounded();
        assert!(shown.is_some());
        assert_eq!(
            count(&painted_texts(&painted), read_only),
            0,
            "새 mount는 말풍선 없이 시작합니다"
        );
        assert_eq!(fixture.texts(), texts);
    }
}

#[test]
fn 가운데_분할선과_되돌리기_칸_분할선은_원본_sash처럼_300ms_머문_뒤와_끄는_동안에만_4px_hover_색이다()
 {
    const SASH_SIZE: f32 = 4.0;
    const NEAR: f32 = 3.5;
    let button = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    let fills = |painted: &FullOutput| {
        painted
            .shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                Shape::Rect(rect) if rect.fill == COLORS.focus_border => Some(rect.rect),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let border = |painted: &FullOutput| {
        painted
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                Shape::Rect(rect) if rect.fill == COLORS.border && rect.rect.width() == 1.0 => {
                    Some(rect.rect)
                }
                _ => None,
            })
            .expect("수정 쪽 왼쪽 테두리")
    };
    let mut failures = Vec::new();
    for name in ["split", "revert gutter"] {
        let mut fixture = Fixture::new(WIDE);
        fixture.modified_writable = true;
        let sash = |shown: &Output, painted: &FullOutput| {
            let border = border(painted);
            let x = if name == "split" {
                border.left()
            } else {
                shown.revert_gutter.expect("되돌리기 칸").left()
            };
            Rect::from_x_y_ranges(x - SASH_SIZE / 2.0..=x + SASH_SIZE / 2.0, border.y_range())
        };
        fixture.frame(Vec::new());
        let (shown, painted) = fixture.frame(Vec::new());
        let start = sash(&shown, &painted);
        let away = pos2(start.center().x - WIDE.x / 4.0, start.center().y);
        let mut check = |phase: &str, (shown, painted): (Output, FullOutput), is_colored: bool| {
            let expected = if is_colored {
                vec![sash(&shown, &painted)]
            } else {
                Vec::new()
            };
            let fills = fills(&painted);
            if fills != expected {
                failures.push(format!("{name} {phase}: {fills:?}, expected {expected:?}"));
            }
        };
        fixture.frame(vec![Event::PointerMoved(
            start.center() - egui::vec2(NEAR, 0.0),
        )]);
        for _ in 0..5 {
            fixture.frame(Vec::new());
        }
        check("beside the sash", fixture.frame(Vec::new()), false);
        fixture.frame(vec![Event::PointerMoved(start.center())]);
        fixture.frame(Vec::new());
        check("200ms after entering", fixture.frame(Vec::new()), false);
        for _ in 0..4 {
            fixture.frame(Vec::new());
        }
        check("hovered", fixture.frame(Vec::new()), true);
        fixture.frame(vec![Event::PointerMoved(away)]);
        fixture.frame(Vec::new());
        check("left", fixture.frame(Vec::new()), false);
        fixture.frame(vec![
            Event::PointerMoved(start.center()),
            button(start.center(), true),
        ]);
        check("pressed for 100ms", fixture.frame(Vec::new()), true);
        let beyond = pos2(-1.0, start.center().y);
        fixture.frame(vec![Event::PointerMoved(beyond)]);
        fixture.frame(Vec::new());
        check("dragged past its limit", fixture.frame(Vec::new()), true);
        fixture.frame(vec![button(beyond, false)]);
        fixture.frame(Vec::new());
        check("released away from it", fixture.frame(Vec::new()), false);
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

const EDITOR_PADDING: f32 = 8.0;
const LINE_NUMBER_DIGITS: f32 = 5.0;
const DECORATIONS_WIDTH: f32 = 10.0;
const MIN_SIDE_WIDTH: f32 = 100.0;
const SPLIT_BORDER: f32 = 1.0;
const SHRUNK: egui::Vec2 = egui::vec2(940.0, 600.0);
fn digits_width(fixture: &Fixture) -> f32 {
    let digit = fixture
        .context
        .fonts_mut(|fonts| fonts.glyph_width(&fixture.editor.appearance.font, '0'));
    (LINE_NUMBER_DIGITS * digit).round()
}

#[test]
fn inline_삭제_줄의_글자와_문자_배경은_원본_view_zone처럼_보통_줄과_같은_x에서_시작한다() {
    let mut fixture = Fixture::new(NARROW);
    fixture.editor.appearance.horizontal_padding = EDITOR_PADDING;
    fixture.editor.appearance.line_numbers = true;
    let (shown, painted) = fixture.settle();
    assert!(!shown.is_side_by_side);
    let left = shown.modified.geometry.content_rect.left();
    for line in ["three", "two", "four"] {
        assert_eq!(text_positions(&painted, line)[0].x, left, "{line}");
    }
    assert!(
        filled_rects(&painted, COLORS.removed_text)
            .iter()
            .any(|rect| rect.left() == left),
        "four 줄 전체의 삭제 배경"
    );
}

#[test]
fn diff의_여백은_원본처럼_다섯_자리_줄_번호와_10px_장식_칸이고_좌우_보기의_원본_쪽에만_줄_높이만큼의_glyph_margin이_더_있다()
 {
    for screen in [WIDE, NARROW] {
        let mut fixture = Fixture::new(screen);
        fixture.editor.appearance.line_numbers = true;
        let (shown, _) = fixture.settle();
        let numbers = digits_width(&fixture);
        for (side, glyph_margin) in shown
            .original
            .iter()
            .map(|side| (side, LINE_HEIGHT))
            .chain([(&shown.modified, 0.0)])
        {
            let geometry = &side.geometry;
            assert_eq!(
                geometry.content_rect.left() - geometry.rect.left(),
                glyph_margin + numbers + DECORATIONS_WIDTH,
                "{screen:?}"
            );
        }
        if !shown.is_side_by_side {
            assert_eq!(shown.modified.geometry.rect.left(), numbers);
        }
    }
}

#[test]
fn 가운데_분할선은_원본_sash처럼_양쪽_100px에서_멈추고_창이_줄어도_지키며_두_번_누르면_가운데로_돌아간다()
 {
    let mut fixture = Fixture::new(WIDE);
    let (shown, _) = fixture.settle();
    let middle = shown.original.as_ref().unwrap().geometry.rect.width();
    let sides = |shown: &Output| {
        (
            shown.original.as_ref().unwrap().geometry.rect.width(),
            shown.modified.geometry.rect.width(),
        )
    };
    for (target, expected) in [
        (
            1.0,
            (
                MIN_SIDE_WIDTH,
                CONTENT_WIDTH - MIN_SIDE_WIDTH - SPLIT_BORDER,
            ),
        ),
        (
            CONTENT_WIDTH - 1.0,
            (
                CONTENT_WIDTH - MIN_SIDE_WIDTH,
                MIN_SIDE_WIDTH - SPLIT_BORDER,
            ),
        ),
    ] {
        let sash = fixture.settle().0.sash.unwrap().center();
        fixture.drag(sash, pos2(target, sash.y));
        assert_eq!(sides(&fixture.settle().0), expected, "{target}");
    }
    fixture.screen = SHRUNK;
    assert_eq!(
        sides(&fixture.settle().0).1,
        MIN_SIDE_WIDTH - SPLIT_BORDER,
        "창이 줄어도 100px 아래로 줄지 않습니다"
    );
    fixture.screen = WIDE;
    let sash = fixture.settle().0.sash.unwrap().center();
    fixture.click(sash);
    fixture.click(sash);
    assert_eq!(sides(&fixture.settle().0).0, middle);
}

#[test]
fn 숨김_막대의_글은_원본처럼_본문_왼쪽_끝에서_시작하고_접기_glyph는_glyph_margin_가운데다() {
    let mut fixture = hidden_fixture();
    fixture.editor.appearance.line_numbers = true;
    let (shown, painted) = fixture.settle();
    let original = shown.original.as_ref().unwrap();
    let labels = painted_texts(&painted)
        .into_iter()
        .filter(|text| text.ends_with("hidden lines"))
        .collect::<std::collections::BTreeSet<_>>();
    assert!(!labels.is_empty());
    for label in &labels {
        let mut lefts = text_rects(&painted, label)
            .iter()
            .map(Rect::left)
            .collect::<Vec<_>>();
        lefts.sort_by(f32::total_cmp);
        assert_eq!(
            lefts,
            [
                original.geometry.content_rect.left(),
                shown.modified.geometry.content_rect.left()
            ],
            "{label}"
        );
    }
    let icon = text_rects(&painted, "\u{eb73}")[0];
    fixture.click(icon.center());
    let (shown, painted) = fixture.settle();
    let original = shown.original.as_ref().unwrap();
    let glyph = text_rects(&painted, FOLD_CODICON)
        .into_iter()
        .map(|rect| rect.center().x)
        .fold(f32::INFINITY, f32::min);
    assert!(
        (glyph - (original.geometry.rect.left() + LINE_HEIGHT / 2.0)).abs() <= HALF,
        "{glyph}"
    );
}

#[test]
fn 전구_메뉴는_앱의_다른_메뉴와_같은_틀과_항목_높이와_popover_글자색을_쓰고_escape로_닫힌다() {
    let mut fixture = band_fixture();
    let (_, menu) = fixture.open_lightbulb(0, 0.0);
    let tokens = taide_native_ui::ui_tokens::Tokens::resolve(&fixture.context);
    let item = menu
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            Shape::Text(text) if text.galley.text() == diff_view::COPY_CHANGED_LINES_LABEL => {
                Some(text.clone())
            }
            _ => None,
        })
        .expect("첫 항목");
    let color = match item.galley.job.sections[0].format.color {
        Color32::PLACEHOLDER => item.fallback_color,
        color => color,
    };
    let screen = Rect::from_min_size(Pos2::ZERO, fixture.screen);
    let rows =
        taide_native_ui::button_audit::controls(&menu, screen, &[egui::accesskit::Role::MenuItem]);
    assert_eq!(color, tokens.foreground);
    assert!(
        rows.iter()
            .any(|row| row.label == diff_view::COPY_CHANGED_LINES_LABEL
                && row.rect.height() == taide_native_ui::ui_menu::HEIGHT),
        "{rows:#?}"
    );
    fixture.frame(vec![escape()]);
    let (_, closed) = fixture.frame(Vec::new());
    assert!(!painted_texts(&closed).contains(&diff_view::COPY_CHANGED_LINES_LABEL.to_owned()));
}

#[test]
fn 숨긴_줄_앞의_줄은_원본_set_hidden_areas처럼_접힌_줄_표시와_바탕을_그리지_않는다() {
    const FOLD_PLACEHOLDER: &str = "\u{22EF}";
    const FOLD_BACKGROUND_OPACITY: f32 = 0.3;
    let mut fixture = hidden_fixture();
    let (_, painted) = fixture.settle();
    assert!(!painted_texts(&painted).contains(&FOLD_PLACEHOLDER.to_owned()));
    let folded = fixture
        .editor
        .appearance
        .selection
        .gamma_multiply(FOLD_BACKGROUND_OPACITY);
    assert!(filled_rects(&painted, folded).is_empty());
}

const SCROLLBAR_SIZE: f32 = 14.0;

fn with_overview(mut fixture: Fixture) -> Fixture {
    let color = Color32::from_rgb(41, 42, 43);
    fixture.presentation.options.overview_colors =
        Some(taide_native_ui::editor_overview::OverviewColors {
            error: color,
            warning: color,
            information: color,
            find: color,
            minimap_find: color,
            bracket: color,
            border: color,
        });
    fixture
}

#[test]
fn 본문과_줄_배경은_원본_content_width처럼_overview_ruler_밑으로_편집기_끝까지_이어진다() {
    let mut fixture = with_overview(Fixture::new(WIDE));
    let (shown, painted) = fixture.settle();
    let original = shown.original.as_ref().unwrap().geometry.rect;
    let modified = shown.modified.geometry.rect;
    for (rect, color, word) in [
        (original, COLORS.removed_line, "four"),
        (modified, COLORS.inserted_line, "zero"),
    ] {
        let ends = filled_rects(&painted, color)
            .into_iter()
            .filter(|fill| fill.height() == LINE_HEIGHT)
            .map(|fill| fill.right())
            .collect::<Vec<_>>();
        assert!(!ends.is_empty());
        assert!(ends.iter().all(|end| *end == rect.right()), "{ends:?}");
        let clip = painted
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                Shape::Text(text) if text.galley.text().contains(word) => Some(shape.clip_rect),
                _ => None,
            })
            .unwrap();
        assert_eq!(clip.right(), rect.right(), "{word}");
    }
}

#[test]
fn 이동_표시의_테두리와_compare는_원본_vertical_scrollbar_width만큼_overview_ruler_왼쪽에서_끝난다()
{
    let compare_right = |painted: &FullOutput, side: Rect| {
        text_positions(painted, diff_view::COMPARE_LABEL)
            .into_iter()
            .find(|position| side.contains(*position))
            .map(|position| side.right() - position.x)
            .unwrap()
    };
    let mut plain = moved_fixture(WIDE);
    let (bare, bare_painted) = plain.settle();
    let mut fixture = with_overview(moved_fixture(WIDE));
    let (shown, painted) = fixture.settle();
    for (side, bare) in [
        (
            shown.original.as_ref().unwrap(),
            bare.original.as_ref().unwrap(),
        ),
        (&shown.modified, &bare.modified),
    ] {
        let (rect, bare) = (side.geometry.rect, bare.geometry.rect);
        assert!(
            painted.shapes.iter().any(|shape| matches!(
                &shape.shape,
                Shape::Rect(border) if border.stroke.color == diff_view::MOVE_BORDER
                    && border.rect.right() == rect.right() - SCROLLBAR_SIZE
            )),
            "{rect:?}"
        );
        let moved = compare_right(&painted, rect) - compare_right(&bare_painted, bare);
        assert!((moved - SCROLLBAR_SIZE).abs() < HALF, "{moved}");
    }
}
