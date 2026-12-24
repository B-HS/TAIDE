use std::collections::{BTreeMap, VecDeque};
use std::convert::Infallible;
use std::ops::{Range, RangeInclusive};
use std::sync::Arc;

use egui::{
    Align2, Color32, CursorIcon, FontId, Id, Rect, Sense, Shape, Stroke, Ui, UiBuilder, Vec2, pos2,
    vec2,
};
use taide_native_editor::decoration::{
    Decoration, DecorationKind, DecorationLayer, InlineStyle, LaneMark, Stickiness,
};
use taide_native_editor::diff_moves::{LineChange, MovedText};
use taide_native_editor::diff_refine::{self, LineRange, RangeMapping, TextPosition, TextRange};
use taide_native_editor::document::{DocumentId, DocumentSnapshot, EditorError};
use taide_native_editor::document_symbols::{DocumentSymbols, SymbolKind};
use taide_native_editor::language_configuration::{
    Language, LanguageRules, LineSyntax, UntokenizedLines,
};
use taide_native_editor::sticky_model::StickyModel;
use taide_native_editor::store::EditorStore;
use taide_native_editor::view::{ScrollPosition, SelectionSet, ViewId};

use crate::editor_geometry::EditorGeometry;
use crate::editor_message::{Messages, READ_ONLY_EDITOR};
use crate::editor_row_text::{RowColumns, RowText, RowTokens};
use crate::editor_surface::{
    EditorAdditions, EditorOutput, EditorPresentation, EditorRequest, EditorTokens, ExtraZone,
    JoinedBoundary, NativeEditor, SurfaceExtras,
};
use crate::error_boundary::Region;
use crate::{sash, ui_menu};

#[path = "diff-find.rs"]
mod find;

#[cfg(any(test, feature = "inspection"))]
pub use find::FIND_PAINT_POINT;
pub use find::{Find, FindKey};
use find::{Finding, Place};

/// Widths at or below this render inline (monaco `renderSideBySideInlineBreakpoint`).
pub const INLINE_BREAKPOINT: f32 = 900.0;
/// Initial original-side share of the width (monaco `splitViewDefaultRatio`).
pub const DEFAULT_SPLIT: f32 = 0.5;
/// The narrowest a dragged split leaves either side (monaco `DiffEditorSash`).
pub const MIN_SIDE_WIDTH: f32 = 100.0;
const BORDER_WIDTH: f32 = 1.0;
const DIAGONAL_FILL_PERIOD: f32 = 8.0;
const DIAGONAL_FILL_STROKE: f32 = std::f32::consts::SQRT_2;
const CENTER_DIVISOR: f32 = 2.0;
const DECORATION_Z_ORDER: u8 = 0;
const SIDE_SALT: [&str; 2] = ["taide-diff-original", "taide-diff-modified"];
const MEMORY_KEY: &str = "taide-diff-view";
/// The named paint points of [`show_bounded`]'s parts, for
/// [`crate::error_boundary::inject_paint_panic_at`]: the layout and overview column, each side
/// editor's paint stage and the chrome over the sides.
#[cfg(any(test, feature = "inspection"))]
pub const LAYOUT_PAINT_POINT: &str = "taide-diff-layout";
#[cfg(any(test, feature = "inspection"))]
pub const ORIGINAL_PAINT_POINT: &str = SIDE_SALT[0];
#[cfg(any(test, feature = "inspection"))]
pub const MODIFIED_PAINT_POINT: &str = SIDE_SALT[1];
#[cfg(any(test, feature = "inspection"))]
pub const CHROME_PAINT_POINT: &str = "taide-diff-chrome";
/// Unchanged lines kept next to every change (monaco `hideUnchangedRegions.contextLineCount`).
pub const UNCHANGED_CONTEXT_LINES: u32 = 3;
/// The fewest lines a collapsed region hides (monaco `hideUnchangedRegions.minimumLineCount`).
pub const UNCHANGED_MINIMUM_LINES: u32 = 3;
/// Lines one press on a collapsed region edge reveals (monaco `hideUnchangedRegions.revealLineCount`).
pub const UNCHANGED_REVEAL_LINES: u32 = 20;
/// Height of the collapsed region bar (monaco `PlaceholderViewZone(.., 24)`).
pub const UNCHANGED_BAR_HEIGHT: f32 = 24.0;
const UNCHANGED_FONT_SIZE: f32 = 13.0;
const CODICON_SIZE: f32 = 16.0;
const UNFOLD_CODICON: char = '\u{eb73}';
const HIDDEN_LINES_LABEL: &str = "hidden lines";
const EDGE_STRIP_ABOVE: f32 = 6.0;
const EDGE_STRIP_BELOW: f32 = 4.0;
const FIRST_HIDEABLE_LINE: u32 = 2;
const EMPTY_CHANGE_WIDTH: f32 = 3.0;
const EMPTY_DELETE_SHIFT: f32 = 1.0;
const INDICATOR_SIZE: f32 = 11.0;
const INDICATOR_OPACITY: f32 = 0.7;
const INSERT_CODICON: char = '\u{ea60}';
const REMOVE_CODICON: char = '\u{eb3b}';
const ORIGINAL_GUTTER_MIN: f32 = 5.0;
const LINE_NUMBERS_MIN_CHARS: usize = 5;
/// Width of the revert gutter column (monaco `gutterFeature.js` `width`).
pub const REVERT_GUTTER_WIDTH: f32 = 35.0;
const REVERT_ITEM_WIDTH: f32 = 34.0;
const REVERT_BUTTON_SIZE: f32 = 16.0;
const REVERT_SEPARATOR_WIDTH: f32 = 2.0;
const REVERT_FADE_IN: f32 = 0.1;
const REVERT_FADE_OUT: f32 = 0.7;
const CLIP_PIXEL: f32 = 1.0;
const REVERT_SIDE_BY_SIDE_CODICON: char = '\u{ea9c}';
const REVERT_INLINE_CODICON: char = '\u{eae2}';
/// monaco `diffEditor.contribution.js` menu titles, shown in English like the original.
pub const REVERT_BLOCK_LABEL: &str = "Revert Block";
pub const REVERT_SELECTION_LABEL: &str = "Revert Selection";
/// monaco `InlineDiffDeletedCodeMargin` menu items, shown in English like the original; the line
/// items add ` ({line})`.
pub const COPY_DELETED_LINES_LABEL: &str = "Copy deleted lines";
pub const COPY_DELETED_LINE_LABEL: &str = "Copy deleted line";
pub const COPY_CHANGED_LINES_LABEL: &str = "Copy changed lines";
pub const COPY_CHANGED_LINE_LABEL: &str = "Copy changed line";
pub const REVERT_CHANGE_LABEL: &str = "Revert this change";
/// Codicon `lightBulb`, drawn at the gutter's right edge on the hovered removed line.
pub const LIGHTBULB_CODICON: char = '\u{ea61}';
const LIGHTBULB_MENU_GAP_DIVISOR: f32 = 3.0;
const LIGHTBULB_MENU_SALT: &str = "lightbulb-menu";
/// How far a side-by-side editor's shadow reaches over its neighbor (monaco `style.css` 296-304,
/// `box-shadow: ∓6px 0 5px -5px`).
pub const EDITOR_SHADOW_WIDTH: f32 = 6.0;
const EDITOR_SHADOW_EDGE_OPACITY: f32 = 0.66;
/// Height of the zone above both sides of a moved block (monaco `PlaceholderViewZone(.., 18)`).
pub const MOVED_BLOCK_ZONE_HEIGHT: f32 = 18.0;
/// monaco `diffEditor.move.border` default (TAIDE maps no theme color to it).
pub const MOVE_BORDER: Color32 = Color32::from_rgba_unmultiplied_const(0x8b, 0x8b, 0x8b, 0x9c);
/// monaco `diffEditor.moveActive.border` default.
pub const MOVE_ACTIVE_BORDER: Color32 = Color32::from_rgb(0xff, 0xa5, 0x00);
/// monaco `MovedBlockOverlayWidget` toggle title, shown in English like the original.
pub const COMPARE_LABEL: &str = "Compare";
/// monaco `CollapsedCodeOverlayWidget` titles and the fold glyph hover, in English.
pub const SHOW_MORE_ABOVE_LABEL: &str = "Click or drag to show more above";
pub const SHOW_MORE_BELOW_LABEL: &str = "Click or drag to show more below";
pub const SHOW_UNCHANGED_LABEL: &str = "Show Unchanged Region";
pub const UNFOLD_HINT_LABEL: &str = "Double click to unfold";
pub const FOLD_UNCHANGED_LABEL: &str = "Fold Unchanged Region";
/// Codicon `fold`, drawn on a fully revealed region's first line.
pub const FOLD_CODICON: char = '\u{eaf5}';
const CHEVRON_RIGHT_CODICON: char = '\u{eab6}';
const BREADCRUMB_SEPARATOR: &str = "\u{a0}\u{a0}|\u{a0}\u{a0}";
const BREADCRUMB_GAP: &str = "\u{a0}";
const MOVED_BLOCK_PADDING: f32 = 4.0;
const MOVE_BORDER_WIDTH: f32 = 2.0;
const MOVE_LINE_WIDTH: f32 = 2.0;
const MOVE_TRACK_GAP: f32 = 10.0;
const MOVE_LINE_PADDING: f32 = 10.0;
const MOVE_MAX_TRACKS: usize = 6;
const MOVE_ARROW_SIZE: f32 = 15.0;
const MOVE_ARROW_RECT_HEIGHT: f32 = 18.0;
const MOVE_LABEL_SIZE: f32 = 11.0;
const MOVE_LABEL_PADDING: f32 = 3.0;
const MOVE_LABEL_LIFT: f32 = 4.0;
const MOVE_LABEL_MARGIN: f32 = 4.0;
const DRAG_THRESHOLD: f32 = 2.0;
const EDGE_HIGHLIGHT_INSET: f32 = 4.0;
const EDGE_HIGHLIGHT_HEIGHT: f32 = 4.0;
const SHADOW_DEPTH: f32 = 4.0;
const SHADOW_EDGE_OPACITY: f32 = 0.2;
/// The overview ruler column at the diff's right edge (monaco
/// `OverviewRulerFeature.ENTIRE_DIFF_OVERVIEW_WIDTH`).
pub const OVERVIEW_TOTAL_WIDTH: f32 = 30.0;
/// Each side's ruler inside the column (monaco `OverviewRulerFeature.ONE_OVERVIEW_WIDTH`).
pub const OVERVIEW_WIDTH: f32 = 15.0;
const OVERVIEW_MIN_ZONE_HEIGHT: f32 = 4.0;
const VIEWPORT_MIN_SIZE: f32 = 20.0;
const SYMBOL_PROPERTY_CODICON: char = '\u{eb65}';
/// monaco `SymbolKinds.toIcon`.
const SYMBOL_CODICONS: [(SymbolKind, char); 26] = [
    (SymbolKind::FILE, '\u{eb60}'),
    (SymbolKind::MODULE, '\u{ea8b}'),
    (SymbolKind::NAMESPACE, '\u{ea8b}'),
    (SymbolKind::PACKAGE, '\u{ea8b}'),
    (SymbolKind::CLASS, '\u{eb5b}'),
    (SymbolKind::METHOD, '\u{ea8c}'),
    (SymbolKind::PROPERTY, SYMBOL_PROPERTY_CODICON),
    (SymbolKind::FIELD, '\u{eb5f}'),
    (SymbolKind::CONSTRUCTOR, '\u{ea8c}'),
    (SymbolKind::ENUM, '\u{ea95}'),
    (SymbolKind::INTERFACE, '\u{eb61}'),
    (SymbolKind::FUNCTION, '\u{ea8c}'),
    (SymbolKind::VARIABLE, '\u{ea88}'),
    (SymbolKind::CONSTANT, '\u{eb5d}'),
    (SymbolKind::STRING, '\u{eb8d}'),
    (SymbolKind::NUMBER, '\u{ea90}'),
    (SymbolKind::BOOLEAN, '\u{ea8f}'),
    (SymbolKind::ARRAY, '\u{ea8a}'),
    (SymbolKind::OBJECT, '\u{ea8b}'),
    (SymbolKind::KEY, '\u{ea93}'),
    (SymbolKind::NULL, '\u{ea8f}'),
    (SymbolKind::ENUM_MEMBER, '\u{eb5e}'),
    (SymbolKind::STRUCT, '\u{ea91}'),
    (SymbolKind::EVENT, '\u{ea86}'),
    (SymbolKind::OPERATOR, '\u{eb64}'),
    (SymbolKind::TYPE_PARAMETER, '\u{ea92}'),
];

/// One changed line run in libgit2 hunk header terms (1-based; a side with no lines names the
/// line its counterpart follows).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hunk {
    pub old_start: u32,
    pub old_lines: u32,
    pub new_start: u32,
    pub new_lines: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Colors {
    pub inserted_line: Color32,
    pub removed_line: Color32,
    pub diagonal_fill: Color32,
    pub border: Color32,
    pub stage: Color32,
    pub foreground: Color32,
    pub unchanged_code: Color32,
    pub unchanged_region: Color32,
    pub unchanged_region_foreground: Color32,
    /// Character change backgrounds (monaco `diffEditor.insertedTextBackground`).
    pub inserted_text: Color32,
    /// Character change backgrounds (monaco `diffEditor.removedTextBackground`).
    pub removed_text: Color32,
    /// The revert gutter item's center line (monaco `menu.separatorBackground`).
    pub gutter_separator: Color32,
    /// A hovered revert button (monaco `toolbar.hoverBackground`).
    pub toolbar_hover: Color32,
    /// A hovered or dragged collapsed region edge (monaco `focusBorder`) or split sash (monaco
    /// `sash.hoverBorder`, which defaults to it).
    pub focus_border: Color32,
    /// The collapsed region bar's inner shadows (monaco `diffEditor.unchangedRegionShadow`).
    pub unchanged_region_shadow: Color32,
    /// The moved block caption (monaco `disabledForeground`).
    pub disabled_foreground: Color32,
    /// A toggled Compare button (monaco `actionBar.toggledBackground`, which follows
    /// `inputOption.activeBackground`).
    pub toggled_background: Color32,
    /// Inserted line ranges in the overview ruler (monaco `diffEditorOverview.insertedForeground`,
    /// which falls back to the inserted text background at twice its alpha).
    pub inserted_overview: Color32,
    /// Removed line ranges in the overview ruler (monaco `diffEditorOverview.removedForeground`).
    pub removed_overview: Color32,
    /// The overview ruler column (monaco `.diffOverview` background).
    pub overview_background: Color32,
    /// The modified editor's viewport in the overview ruler (monaco `scrollbarSlider.background`).
    pub viewport: Color32,
    /// A hovered or dragged viewport (monaco `scrollbarSlider.hoverBackground` and
    /// `scrollbarSlider.activeBackground`).
    pub viewport_hover: Color32,
    /// The shadow a side-by-side editor casts over its neighbor's edge (monaco
    /// `scrollbar.shadow`).
    pub editor_shadow: Color32,
    /// The inline message a read-only side shows at its cursor when it refuses an edit (monaco
    /// `MessageController` of each side's code editor).
    pub message: crate::editor_message::Colors,
}

pub struct Request<'a> {
    pub original: ViewId,
    pub modified: ViewId,
    pub hunks: &'a [Hunk],
    /// Character changes inside the hunks that change both sides (monaco `innerChanges`), in
    /// document order like the diff computer returns them.
    pub inner: &'a [RangeMapping],
    pub side_by_side: bool,
    pub stage_lanes: bool,
    /// Collapses long unchanged runs behind a bar (monaco `hideUnchangedRegions.enabled`).
    pub hide_unchanged: bool,
    /// The modified side takes edits (monaco `diffEditorModifiedWritable`): a revert gutter column
    /// then offers Revert Block per hunk, or Revert Selection over selected character changes.
    pub modified_writable: bool,
    /// The diff ignored leading and trailing whitespace (monaco `ignoreTrimWhitespace`).
    pub ignore_trim_whitespace: bool,
    /// Blocks moved across the hunks (monaco `movedTexts`).
    pub moves: &'a [MovedText],
    /// Draws the moves while side by side (monaco `experimental.showMoves`).
    pub show_moves: bool,
    /// The modified document's symbols, for the collapsed region breadcrumbs (monaco
    /// `DiffEditorBreadcrumbsSource`).
    pub outline: Option<&'a DocumentSymbols>,
    /// Each side's sticky scroll model from its document symbols, original then modified (monaco
    /// `stickyScroll.defaultModel: 'outlineModel'`); a side without one falls back to its
    /// indentation. Sticky scroll shows only while unchanged regions stay expanded.
    pub sticky_models: [Option<Arc<StickyModel>>; 2],
    pub presentation: &'a EditorPresentation,
    pub colors: Colors,
    /// The find widget of each side; `None` draws the diff without one.
    pub find: Option<Find<'a>>,
}

/// A pressed revert gutter button: modified-side byte ranges and the original text replacing each,
/// computed against the documents at `revisions` (original, modified).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Revert {
    pub revisions: (u64, u64),
    pub edits: Vec<(Range<usize>, String)>,
}

/// An unchanged run the diff can collapse (monaco `UnchangedRegion`): 1-based first lines on each
/// side and the line count both sides share.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnchangedRegion {
    pub original_start: u32,
    pub modified_start: u32,
    pub line_count: u32,
}

/// Lines shown at the top and the bottom of an [`UnchangedRegion`] (monaco `visibleLineCountTop`
/// and `visibleLineCountBottom`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Reveal {
    pub top: u32,
    pub bottom: u32,
}

/// The lines of an [`UnchangedRegion`] still hidden under a [`Reveal`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hidden {
    pub original_first: u32,
    pub modified_first: u32,
    pub count: u32,
}

impl UnchangedRegion {
    /// The hidden part under `reveal`; the first document line always stays shown because the
    /// editor display never hides it.
    pub fn hidden(&self, reveal: Reveal) -> Hidden {
        let skip = FIRST_HIDEABLE_LINE
            .saturating_sub(self.original_start.min(self.modified_start) + reveal.top);
        let first = reveal.top + skip;
        Hidden {
            original_first: self.original_start + first,
            modified_first: self.modified_start + first,
            count: self.line_count.saturating_sub(first + reveal.bottom),
        }
    }

    /// monaco `showMoreAbove(revealLineCount)`.
    pub fn show_more_above(&self, reveal: Reveal) -> Reveal {
        Reveal {
            top: (reveal.top + UNCHANGED_REVEAL_LINES)
                .min(self.line_count.saturating_sub(reveal.bottom)),
            ..reveal
        }
    }

    /// monaco `showMoreBelow(revealLineCount)`.
    pub fn show_more_below(&self, reveal: Reveal) -> Reveal {
        Reveal {
            bottom: (reveal.bottom + UNCHANGED_REVEAL_LINES)
                .min(self.line_count.saturating_sub(reveal.top)),
            ..reveal
        }
    }

    /// monaco `showAll`.
    pub fn show_all(&self, reveal: Reveal) -> Reveal {
        Reveal {
            bottom: self.line_count.saturating_sub(reveal.top),
            ..reveal
        }
    }

    /// monaco `showModifiedLine` with `RevealPreference.FromCloserSide`, on either side: when the
    /// 1-based `line` is hidden under `reveal`, the reveal that shows it by opening the region from
    /// its top or from its bottom, whichever needs fewer lines.
    pub fn show_line(&self, reveal: Reveal, line: u32, is_original: bool) -> Option<Reveal> {
        let hidden = self.hidden(reveal);
        let (start, first) = if is_original {
            (self.original_start, hidden.original_first)
        } else {
            (self.modified_start, hidden.modified_first)
        };
        if !(first..first + hidden.count).contains(&line) {
            return None;
        }
        let top = line + 1 - (start + reveal.top);
        let bottom = start + self.line_count - reveal.bottom - line;
        Some(if top < bottom {
            Reveal {
                top: reveal.top + top,
                ..reveal
            }
        } else {
            Reveal {
                bottom: reveal.bottom + bottom,
                ..reveal
            }
        })
    }
}

fn side_lines(start: u32, lines: u32) -> Range<u32> {
    let range = LineRange::from_hunk_side(start, lines);
    range.start..range.end_exclusive
}

/// monaco `hideUnchangedRegionsFeature.js` 89-95: a diff whose only region covers every modified
/// line has nothing to collapse.
pub fn visible_regions(regions: Vec<UnchangedRegion>, modified_lines: u32) -> Vec<UnchangedRegion> {
    if regions.len() == 1
        && regions[0].modified_start == 1
        && regions[0].line_count == modified_lines
    {
        return Vec::new();
    }
    regions
}

/// monaco `UnchangedRegion.fromDiffs`: each unchanged run between hunks that still hides
/// [`UNCHANGED_MINIMUM_LINES`] after keeping [`UNCHANGED_CONTEXT_LINES`] next to every change
/// (a run touching the document start or end keeps context only on its inner side).
pub fn unchanged_regions(
    hunks: &[Hunk],
    original_lines: u32,
    modified_lines: u32,
) -> Vec<UnchangedRegion> {
    let mut runs = Vec::with_capacity(hunks.len() + 1);
    let (mut original, mut modified) = (1, 1);
    for hunk in hunks {
        let old = side_lines(hunk.old_start, hunk.old_lines);
        let new = side_lines(hunk.new_start, hunk.new_lines);
        runs.push((original, modified, old.start.saturating_sub(original)));
        (original, modified) = (old.end, new.end);
    }
    runs.push((
        original,
        modified,
        (original_lines + 1).saturating_sub(original),
    ));
    runs.into_iter()
        .filter_map(|(original_start, modified_start, length)| {
            let at_start = original_start == 1 && modified_start == 1;
            let at_end = original_start + length == original_lines + 1
                && modified_start + length == modified_lines + 1;
            if (at_start || at_end) && length >= UNCHANGED_CONTEXT_LINES + UNCHANGED_MINIMUM_LINES {
                let shift = if at_end && !at_start {
                    UNCHANGED_CONTEXT_LINES
                } else {
                    0
                };
                let trimmed = if at_start == at_end {
                    0
                } else {
                    UNCHANGED_CONTEXT_LINES
                };
                return Some(UnchangedRegion {
                    original_start: original_start + shift,
                    modified_start: modified_start + shift,
                    line_count: length - trimmed,
                });
            }
            (length >= UNCHANGED_CONTEXT_LINES * 2 + UNCHANGED_MINIMUM_LINES).then(|| {
                UnchangedRegion {
                    original_start: original_start + UNCHANGED_CONTEXT_LINES,
                    modified_start: modified_start + UNCHANGED_CONTEXT_LINES,
                    line_count: length - UNCHANGED_CONTEXT_LINES * 2,
                }
            })
        })
        .collect()
}

/// Supplies a document's syntax tokens for the frame, borrowing the caller's token state.
pub trait Tokens {
    fn tokens(&mut self, store: &EditorStore, document: DocumentId) -> Option<EditorTokens<'_>>;

    /// The bracket and typing rules of a language, which color the bracket pairs.
    fn rules(&self, _language_id: &str) -> Option<&'static dyn LanguageRules> {
        None
    }

    /// The syntax of one side while its editor takes input and paints.
    fn side(&mut self, document: DocumentId) -> Box<dyn SideSyntax + '_>;
}

/// The syntax a side editor types with, which gives its tokens once the frame's input is applied.
pub trait SideSyntax: LineSyntax {
    fn shown_tokens(&self, store: &EditorStore) -> Option<EditorTokens<'_>>;
}

impl SideSyntax for UntokenizedLines {
    fn shown_tokens(&self, _: &EditorStore) -> Option<EditorTokens<'_>> {
        None
    }
}

pub struct Output {
    pub is_side_by_side: bool,
    /// The 1-based inclusive modified-side hunk range whose gutter lane was pressed.
    pub lane_press: Option<RangeInclusive<u32>>,
    pub original: Option<EditorOutput>,
    pub modified: EditorOutput,
    /// Whether a side's find widget has the keyboard focus.
    pub is_find_focused: bool,
    pub sash: Option<Rect>,
    /// The revert gutter column when the modified side is writable.
    pub revert_gutter: Option<Rect>,
    pub revert: Option<Revert>,
}

#[derive(Clone)]
struct State {
    split: f32,
    scroll: Option<Vec2>,
    reveals: Vec<(UnchangedRegion, Reveal)>,
    revisions: Option<(u64, u64)>,
    move_lines_width: f32,
    focus_original: bool,
    cursor: Option<(bool, Option<u32>)>,
    compare: Option<usize>,
    dragging: Option<Drag>,
    overview_drag: Option<OverviewDrag>,
    known_selections: [Option<SelectionSet>; 2],
    lightbulb: Option<Lightbulb>,
    messages: Messages,
}

#[derive(Clone, Copy)]
struct Lightbulb {
    band: usize,
    offset: u32,
    anchor: egui::Pos2,
}

#[derive(Clone, Copy)]
enum LightbulbAction {
    CopyLines,
    CopyLine,
    Revert,
}

impl Default for State {
    fn default() -> Self {
        Self {
            split: DEFAULT_SPLIT,
            scroll: None,
            reveals: Vec::new(),
            revisions: None,
            move_lines_width: 0.0,
            focus_original: false,
            cursor: None,
            compare: None,
            dragging: None,
            overview_drag: None,
            known_selections: [None, None],
            lightbulb: None,
            messages: Messages::default(),
        }
    }
}

/// monaco `ScrollbarState` of the modified editor's vertical scrollbar, which has no arrows: the
/// slider's offset and size along the visible height, and the slider-to-scroll ratio.
#[derive(Clone, Copy, PartialEq)]
struct Slider {
    position: f32,
    size: f32,
    ratio: f32,
    maximum: f32,
}

impl Slider {
    fn new(visible: f32, content: f32, scroll: f32) -> Self {
        if !(content > 0.0 && content > visible) {
            return Self {
                position: 0.0,
                size: visible.round(),
                ratio: 0.0,
                maximum: 0.0,
            };
        }
        let size = (visible * visible / content)
            .floor()
            .max(VIEWPORT_MIN_SIZE)
            .round();
        let ratio = (visible - size) / (content - visible);
        Self {
            position: (scroll * ratio).round(),
            size,
            ratio,
            maximum: content - visible,
        }
    }

    /// monaco `getDesiredScrollPositionFromDelta` for a slider placed at `position`.
    fn scroll_at(&self, position: f32) -> f32 {
        if self.ratio > 0.0 {
            (position / self.ratio).round().clamp(0.0, self.maximum)
        } else {
            0.0
        }
    }
}

/// A pointer held down on the overview ruler (monaco `_sliderPointerDown`): its press height and
/// the slider when the drag began.
#[derive(Clone, Copy, PartialEq)]
struct OverviewDrag {
    pointer: f32,
    slider: Slider,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Edge {
    Top,
    Bottom,
}

/// A pressed collapsed region edge (monaco `isDragged`): the strip, the pointer's press height,
/// the revealed count when pressed and whether the pointer went past [`DRAG_THRESHOLD`].
#[derive(Clone, Copy, PartialEq)]
struct Drag {
    strip: Id,
    region: UnchangedRegion,
    edge: Edge,
    start_y: f32,
    start_value: u32,
    moved: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BarPress {
    Above,
    Below,
    All,
    Collapse,
    Start(Edge, Id),
    Reveal(Reveal),
}

/// A collapsed region with its bar zone index on each side.
struct Collapsed {
    index: usize,
    hidden: Hidden,
}

fn after_line(anchor: u32) -> Option<usize> {
    (anchor as usize).checked_sub(1)
}

fn changed_lines(start: u32, count: u32) -> Range<usize> {
    let first = (start as usize).saturating_sub(1);
    first..first + count as usize
}

/// Each hunk's changed lines on one side, leaving out the sides a hunk does not change.
fn changed_ranges(hunks: &[Hunk], is_original: bool) -> Vec<Range<usize>> {
    hunks
        .iter()
        .map(|hunk| {
            if is_original {
                (hunk.old_start, hunk.old_lines)
            } else {
                (hunk.new_start, hunk.new_lines)
            }
        })
        .filter(|(_, lines)| *lines > 0)
        .map(|(start, lines)| changed_lines(start, lines))
        .collect()
}

/// Filler bands that keep both sides aligned (monaco `computeRangeAlignment` with
/// `innerHunkAlignment`): inside a hunk that changes both sides, a character change that starts
/// after unchanged text on both sides, or ends before its original line's end, closes an aligned
/// run at that line; the hunk end always closes one. The shorter side of every run gets the line
/// count difference after its last line. `inner` is in document order and `original_max_column` is
/// the original line's UTF-16 length plus one (monaco `getLineMaxColumn`).
pub fn fillers(
    hunks: &[Hunk],
    inner: &[RangeMapping],
    original_max_column: &dyn Fn(u32) -> u32,
    line_height: f32,
) -> (Vec<ExtraZone>, Vec<ExtraZone>) {
    aligned_fillers(hunks, inner, original_max_column, line_height, [&[], &[]])
}

fn hunk_changes(inner: &[RangeMapping], old: LineRange) -> &[RangeMapping] {
    let first = inner.partition_point(|change| change.original.start.line < old.start);
    let end = inner.partition_point(|change| change.original.start.line <= old.end_exclusive);
    inner.get(first..end).unwrap_or_default()
}

fn push_filler(
    zones: [&mut Vec<ExtraZone>; 2],
    [original_end, modified_end]: [u32; 2],
    [original_height, modified_height]: [f32; 2],
) {
    let [original, modified] = zones;
    if modified_height > original_height {
        original.push(ExtraZone {
            after_line: after_line(original_end - 1),
            height: modified_height - original_height,
        });
    } else if original_height > modified_height {
        modified.push(ExtraZone {
            after_line: after_line(modified_end - 1),
            height: original_height - modified_height,
        });
    }
}

/// [`fillers`] that also aligns the sides around other bands (monaco `getAdditionalLineHeights`):
/// `extra` holds each side's `(after line, height)` bands, sorted; a band outside the hunks gets a
/// filler of its height after the matching line of the other side, and the bands inside an aligned
/// run add to that side's height.
pub fn aligned_fillers(
    hunks: &[Hunk],
    inner: &[RangeMapping],
    original_max_column: &dyn Fn(u32) -> u32,
    line_height: f32,
    extra: [&[(u32, f32)]; 2],
) -> (Vec<ExtraZone>, Vec<ExtraZone>) {
    let mut original = Vec::new();
    let mut modified = Vec::new();
    let mut queues = extra.map(|bands| bands.iter().copied().collect::<VecDeque<_>>());
    let mut previous = [0, 0];
    for hunk in hunks {
        let old = LineRange::from_hunk_side(hunk.old_start, hunk.old_lines);
        let new = LineRange::from_hunk_side(hunk.new_start, hunk.new_lines);
        align_outside(
            &mut queues,
            previous,
            [old.start, new.start],
            [&mut original, &mut modified],
        );
        let mut first = true;
        let (mut last_original, mut last_modified) = (old.start, new.start);
        let mut emit = |original_end: u32, modified_end: u32, force: bool| {
            if original_end < last_original || modified_end < last_modified {
                return;
            }
            if first {
                first = false;
            } else if !force && (original_end == last_original || modified_end == last_modified) {
                return;
            }
            let original_lines = original_end - last_original;
            let modified_lines = modified_end - last_modified;
            if original_lines == 0 && modified_lines == 0 {
                return;
            }
            let [original_extra, modified_extra] =
                [(0, original_end), (1, modified_end)].map(|(side, until)| {
                    let mut height = 0.0;
                    while let Some((_, band)) = queues[side]
                        .front()
                        .copied()
                        .filter(|(line, _)| *line < until)
                    {
                        height += band;
                        queues[side].pop_front();
                    }
                    height
                });
            push_filler(
                [&mut original, &mut modified],
                [original_end, modified_end],
                [
                    original_lines as f32 * line_height + original_extra,
                    modified_lines as f32 * line_height + modified_extra,
                ],
            );
            (last_original, last_modified) = (original_end, modified_end);
        };
        if !old.is_empty() && !new.is_empty() {
            for change in hunk_changes(inner, old) {
                if change.original.start.column > 1 && change.modified.start.column > 1 {
                    emit(
                        change.original.start.line,
                        change.modified.start.line,
                        false,
                    );
                }
                if change.original.end.column < original_max_column(change.original.end.line) {
                    emit(change.original.end.line, change.modified.end.line, false);
                }
            }
        }
        emit(old.end_exclusive, new.end_exclusive, true);
        previous = [old.end_exclusive, new.end_exclusive];
    }
    align_outside(
        &mut queues,
        previous,
        [u32::MAX, u32::MAX],
        [&mut original, &mut modified],
    );
    (original, modified)
}

/// monaco `handleAlignmentsOutsideOfDiffs`: pairs each band before `until` with the matching line
/// of the other side (`previous` holds both sides' first line after the last hunk); the nearer
/// band goes first and bands equally far apart pair with each other.
fn align_outside(
    queues: &mut [VecDeque<(u32, f32)>; 2],
    previous: [u32; 2],
    until: [u32; 2],
    zones: [&mut Vec<ExtraZone>; 2],
) {
    let [original, modified] = zones;
    loop {
        let [original_next, modified_next] = [0, 1].map(|side| {
            queues[side]
                .front()
                .copied()
                .filter(|(line, _)| *line < until[side])
        });
        let distance = |band: Option<(u32, f32)>, side: usize| {
            band.map(|(line, _)| i64::from(line) - i64::from(previous[side]))
        };
        let (take_original, take_modified) =
            match (distance(original_next, 0), distance(modified_next, 1)) {
                (Some(original), Some(modified)) => (original < modified, original > modified),
                (original, modified) => (original.is_some(), modified.is_some()),
            };
        let other = |line: u32, from: usize| {
            let to = 1 - from;
            u32::try_from(i64::from(line) - i64::from(previous[from]) + i64::from(previous[to]))
                .unwrap_or_default()
        };
        let (original_band, modified_band) = match (original_next, modified_next) {
            (Some(band), _) if take_original => {
                queues[0].pop_front();
                (band, (other(band.0, 0), 0.0))
            }
            (_, Some(band)) if take_modified => {
                queues[1].pop_front();
                ((other(band.0, 1), 0.0), band)
            }
            (Some(original_band), Some(modified_band)) => {
                queues[0].pop_front();
                queues[1].pop_front();
                (original_band, modified_band)
            }
            _ => break,
        };
        push_filler(
            [&mut *original, &mut *modified],
            [original_band.0 + 1, modified_band.0 + 1],
            [original_band.1, modified_band.1],
        );
    }
}

fn line_chars(snapshot: &DocumentSnapshot, line: usize) -> Range<usize> {
    let rope = &snapshot.rope;
    let start = rope.line_to_char(line);
    let mut end = if line + 1 < rope.len_lines() {
        rope.line_to_char(line + 1)
    } else {
        rope.len_chars()
    };
    for terminator in ['\n', '\r'] {
        if end > start && rope.char(end - 1) == terminator {
            end -= 1;
        }
    }
    start..end
}

/// monaco `getLineMaxColumn` for a 1-based line; lines past the end have no bound.
fn max_column(snapshot: &DocumentSnapshot, line: u32) -> u32 {
    let Some(index) = (line as usize)
        .checked_sub(1)
        .filter(|index| *index < snapshot.rope.len_lines())
    else {
        return u32::MAX;
    };
    let chars = line_chars(snapshot, index);
    let units =
        snapshot.rope.char_to_utf16_cu(chars.end) - snapshot.rope.char_to_utf16_cu(chars.start);
    units as u32 + 1
}

/// Inline mode's removed-line bands on the modified side, each with the original lines it shows.
pub fn inline_zones(hunks: &[Hunk], line_height: f32) -> Vec<(ExtraZone, Range<usize>)> {
    hunks
        .iter()
        .filter(|hunk| hunk.old_lines > 0)
        .map(|hunk| {
            let anchor = if hunk.new_lines == 0 {
                hunk.new_start
            } else {
                hunk.new_start - 1
            };
            (
                ExtraZone {
                    after_line: after_line(anchor),
                    height: hunk.old_lines as f32 * line_height,
                },
                changed_lines(hunk.old_start, hunk.old_lines),
            )
        })
        .collect()
}

/// Gutter stage ranges on the modified side, the backend `gutter_range` rule (a pure deletion
/// marks `max(new_start, 1)`).
pub fn stage_ranges(hunks: &[Hunk]) -> Vec<RangeInclusive<u32>> {
    hunks
        .iter()
        .map(|hunk| {
            if hunk.new_lines == 0 {
                let marker = hunk.new_start.max(1);
                marker..=marker
            } else {
                hunk.new_start..=hunk.new_start + hunk.new_lines - 1
            }
        })
        .collect()
}

pub fn is_side_by_side(requested: bool, width: f32) -> bool {
    requested && width > INLINE_BREAKPOINT
}

fn layer(
    store: &EditorStore,
    document: DocumentId,
    items: Vec<(Range<usize>, DecorationKind)>,
) -> Result<DecorationLayer, EditorError> {
    let snapshot = store.documents().snapshot(document)?;
    let count = snapshot.rope.len_lines();
    Ok(DecorationLayer::new(
        snapshot.revision,
        DECORATION_Z_ORDER,
        items
            .into_iter()
            .filter(|(lines, _)| !lines.is_empty() && lines.start < count)
            .map(|(lines, kind)| Decoration {
                bytes: snapshot.rope.line_to_byte(lines.start)
                    ..snapshot.rope.line_to_byte((lines.end - 1).min(count - 1)),
                kind,
                stickiness: Stickiness::NeverGrowsWhenTypingAtEdges,
            })
            .collect(),
    ))
}

fn rgba(color: Color32) -> [u8; 4] {
    color.to_srgba_unmultiplied()
}

/// The document byte of a 1-based line and UTF-16 column, clamped to the line's text end.
fn text_byte(snapshot: &DocumentSnapshot, position: TextPosition) -> Option<usize> {
    let rope = &snapshot.rope;
    let line = (position.line as usize)
        .checked_sub(1)
        .filter(|line| *line < rope.len_lines())?;
    let chars = line_chars(snapshot, line);
    let unit = rope.char_to_utf16_cu(chars.start) + (position.column as usize).saturating_sub(1);
    let unit = unit.min(rope.char_to_utf16_cu(chars.end));
    Some(rope.char_to_byte(rope.utf16_cu_to_char(unit)))
}

/// One side's character change marks (monaco `diffEditorDecorations.js` 31-72).
#[derive(Default)]
struct TextChanges {
    whole_lines: Vec<(Range<usize>, DecorationKind)>,
    decorations: Vec<Decoration>,
    empty: Vec<usize>,
    fills: Vec<(usize, Color32)>,
}

fn text_changes(
    snapshot: &DocumentSnapshot,
    hunks: &[Hunk],
    inner: &[RangeMapping],
    is_original: bool,
    color: Color32,
) -> TextChanges {
    let sides = |hunk: &Hunk| {
        let old = LineRange::from_hunk_side(hunk.old_start, hunk.old_lines);
        let new = LineRange::from_hunk_side(hunk.new_start, hunk.new_lines);
        if is_original { (old, new) } else { (new, old) }
    };
    let mut changes = TextChanges {
        whole_lines: hunks
            .iter()
            .map(sides)
            .filter(|(this, other)| !this.is_empty() && other.is_empty())
            .map(|(this, _)| {
                (
                    this.start as usize - 1..this.end_exclusive as usize - 1,
                    DecorationKind::LineBackground(rgba(color)),
                )
            })
            .collect(),
        ..TextChanges::default()
    };
    let refined = hunks
        .iter()
        .map(sides)
        .filter(|(this, other)| !this.is_empty() && !other.is_empty())
        .map(|(this, _)| this.start..this.end_exclusive)
        .collect::<Vec<_>>();
    for mapping in inner {
        let range = if is_original {
            mapping.original
        } else {
            mapping.modified
        };
        let hunk = refined.partition_point(|lines| lines.end <= range.start.line);
        if refined
            .get(hunk)
            .is_some_and(|lines| lines.contains(&range.start.line))
        {
            push_text_change(&mut changes, snapshot, range, color);
        }
    }
    changes
}

fn push_text_change(
    changes: &mut TextChanges,
    snapshot: &DocumentSnapshot,
    range: TextRange,
    color: Color32,
) {
    let (Some(start), Some(end)) = (
        text_byte(snapshot, range.start),
        text_byte(snapshot, range.end),
    ) else {
        return;
    };
    if range.is_empty() {
        changes.empty.push(start);
        return;
    }
    if start < end {
        changes.decorations.push(Decoration {
            bytes: start..end,
            kind: DecorationKind::Inline(InlineStyle {
                background: Some(rgba(color)),
                ..InlineStyle::default()
            }),
            stickiness: Stickiness::NeverGrowsWhenTypingAtEdges,
        });
    }
    changes.fills.extend(
        (range.start.line..range.end.line)
            .filter_map(|line| {
                text_byte(
                    snapshot,
                    TextPosition {
                        line,
                        column: u32::MAX,
                    },
                )
            })
            .map(|line_end| (line_end, color)),
    );
}

/// The compared move's character changes (monaco `diffEditorDecorations.js` 75-90): every inner
/// change of every line change, without the whole-line marks.
fn compare_changes(
    snapshot: &DocumentSnapshot,
    changes: &[LineChange],
    is_original: bool,
    color: Color32,
) -> TextChanges {
    let mut result = TextChanges::default();
    for mapping in changes.iter().flat_map(|change| &change.inner) {
        let range = if is_original {
            mapping.original
        } else {
            mapping.modified
        };
        push_text_change(&mut result, snapshot, range, color);
    }
    result
}

fn compare_lines(changes: &[LineChange], is_original: bool) -> Vec<Range<usize>> {
    changes
        .iter()
        .map(|change| {
            if is_original {
                change.original
            } else {
                change.modified
            }
        })
        .filter(|lines| !lines.is_empty())
        .map(|lines| lines.start as usize - 1..lines.end_exclusive as usize - 1)
        .collect()
}

/// Monaco `diff-range-empty`: a 3px left border over the element's own background of the same color
/// where a character change is empty.
fn paint_empty_changes(
    ui: &Ui,
    output: &EditorOutput,
    bytes: &[usize],
    color: Color32,
    shift: f32,
) {
    let geometry = &output.geometry;
    let painter = ui
        .painter()
        .with_clip_rect(geometry.content_rect.intersect(ui.clip_rect()));
    for byte in bytes {
        if let Some(caret) = geometry.caret_rect(*byte) {
            let mark = Rect::from_min_size(
                pos2(caret.left() - shift, caret.top()),
                vec2(EMPTY_CHANGE_WIDTH, geometry.line_height),
            );
            painter.rect_filled(mark, 0.0, color);
            painter.rect_filled(mark, 0.0, color);
        }
    }
}

/// Monaco `insert-sign`/`delete-sign`: the codicon in the line decorations column of every row
/// of a changed line.
fn paint_indicators(
    ui: &Ui,
    output: &EditorOutput,
    lines: &[Range<usize>],
    icon: char,
    colors: Colors,
    has_folding: bool,
) {
    let geometry = &output.geometry;
    let column = crate::editor_gutter::lane_column(geometry.gutter_rect, has_folding);
    let painter = ui
        .painter()
        .with_clip_rect(geometry.gutter_rect.intersect(ui.clip_rect()));
    let font = FontId::new(INDICATOR_SIZE, crate::font_families::codicons(ui));
    let color = colors.foreground.gamma_multiply(INDICATOR_OPACITY);
    for row in geometry
        .rows
        .iter()
        .filter(|row| lines.iter().any(|lines| lines.contains(&row.segment.line)))
    {
        painter.text(
            pos2(
                column.min,
                row.origin.y + geometry.line_height / CENTER_DIVISOR,
            ),
            Align2::LEFT_CENTER,
            icon,
            font.clone(),
            color,
        );
    }
}

fn paint_diagonal_fill(ui: &Ui, clip: Rect, zone: Rect, color: Color32) {
    let painter = ui.painter().with_clip_rect(zone.intersect(clip));
    let stroke = Stroke::new(DIAGONAL_FILL_STROKE, color);
    let mut x = zone.left() - zone.height();
    while x < zone.right() {
        painter.line_segment(
            [pos2(x, zone.bottom()), pos2(x + zone.height(), zone.top())],
            stroke,
        );
        x += DIAGONAL_FILL_PERIOD;
    }
}

struct Side {
    view: ViewId,
    rect: Rect,
    zones: Vec<ExtraZone>,
    hidden_lines: Vec<Range<usize>>,
    decorations: Vec<(Range<usize>, DecorationKind)>,
    text_decorations: Vec<Decoration>,
    line_end_fills: Vec<(usize, Color32)>,
    overview_lines: Vec<Range<usize>>,
    presentation: EditorPresentation,
    salt: &'static str,
}

/// The error boundary every part of a diff's paint stage joins, with what a part that did not
/// finish gives back; `None` paints without a boundary.
type Joined<Skipped> = Option<((Region, Id), Skipped)>;

/// Runs one part of a diff's paint stage, inside the joined boundary when there is one.
fn part<Skipped, T>(
    ui: &Ui,
    joined: Joined<Skipped>,
    #[cfg(any(test, feature = "inspection"))] point: &'static str,
    paint: impl FnOnce() -> T,
) -> Result<T, Skipped> {
    let Some((boundary, skipped)) = joined else {
        return Ok(paint());
    };
    crate::error_boundary::catch_outside(ui.ctx(), boundary, || {
        let value = paint();
        #[cfg(any(test, feature = "inspection"))]
        crate::error_boundary::paint_point_at(ui.ctx(), point);
        value
    })
    .ok_or(skipped)
}

/// The child `Ui` a side editor draws in; its id holds the editor's widget state.
fn side_ui(ui: &mut Ui, salt: &'static str, rect: Rect) -> Ui {
    ui.new_child(UiBuilder::new().id_salt(salt).max_rect(rect))
}

fn show_side<Skipped>(
    ui: &mut Ui,
    store: &mut EditorStore,
    editor: &NativeEditor,
    side: Side,
    tokens: &mut dyn Tokens,
    joined: Joined<Skipped>,
    (messages, mut finding): (&mut Messages, Option<&mut Finding<'_>>),
) -> Result<Result<EditorOutput, Skipped>, EditorError> {
    let document = store
        .views()
        .get(side.view)
        .ok_or(EditorError::NotFound)?
        .document;
    let decorations = layer(store, document, side.decorations)?;
    let text_decorations = DecorationLayer::new(
        store.documents().snapshot(document)?.revision,
        DECORATION_Z_ORDER,
        side.text_decorations,
    );
    let rules = tokens.rules(&store.documents().snapshot(document)?.metadata.language_id);
    let syntax = tokens.side(document);
    let language = rules.map(|rules| Language {
        rules,
        syntax: &*syntax,
    });
    let mut child = side_ui(ui, side.salt, side.rect);
    child.set_clip_rect(side.rect.intersect(ui.clip_rect()));
    let mut presentation = side.presentation;
    let mut find_layers = Vec::new();
    let mut band = None;
    let mut request_focus = false;
    if let Some(finding) = &finding {
        finding.cover(side.view, &mut presentation.options);
        find_layers = finding.layers(store, side.view, &presentation.options)?;
        band = finding.band;
        request_focus = finding.requests_editor_focus(side.view);
    }
    let layers = [&decorations, &text_decorations]
        .into_iter()
        .chain(&find_layers)
        .collect::<Vec<_>>();
    let mut next = 0;
    let request = EditorRequest {
        request_focus,
        keymap: |ui: &Ui, event: &egui::Event, composing: bool| {
            finding
                .as_deref_mut()
                .is_some_and(|finding| finding.key(side.view, ui, event, &mut next, composing))
        },
        route: |_: &egui::Response| None,
        presentation: &presentation,
        tokens: |store: &EditorStore| syntax.shown_tokens(store),
        language,
        decorations: &layers,
        fold_commands: &[],
        fold_controls: None,
        problems: None,
        locations: None,
        documentation: None,
        documentation_commands: &[],
        completion: None,
        completion_commands: &[],
        syntax_folds: None,
    };
    let extras = SurfaceExtras {
        zones: band.into_iter().chain(side.zones).collect(),
        hidden_lines: side.hidden_lines,
        line_end_fills: side.line_end_fills,
        overview_lines: side.overview_lines,
        ..SurfaceExtras::default()
    };
    let body = child.make_persistent_id(("native-code-editor", side.view));
    messages.close_on_escape(&child, side.view, Some(body));
    let mut shown = match joined {
        None => Ok(editor.show_request_with_extras(
            &mut child,
            store,
            side.view,
            request,
            |_, _, _, _, _| false,
            &extras,
        )?),
        Some((boundary, skipped)) => editor
            .show_request_part(
                &mut child,
                store,
                side.view,
                request,
                EditorAdditions {
                    extras: &extras,
                    ..EditorAdditions::new(|_, _, _, _, _| false)
                },
                JoinedBoundary::new(
                    boundary,
                    #[cfg(any(test, feature = "inspection"))]
                    side.salt,
                ),
            )?
            .ok_or(skipped),
    };
    if let Ok(output) = &mut shown {
        output.extra_zones.drain(..usize::from(band.is_some()));
    }
    if shown.as_ref().is_ok_and(|output| output.read_only_attempt) {
        messages.open(store, side.view, READ_ONLY_EDITOR.to_owned())?;
    }
    Ok(shown)
}

fn show_messages(
    ui: &Ui,
    store: &EditorStore,
    messages: &mut Messages,
    sides: [Option<(ViewId, &EditorOutput)>; 2],
    colors: crate::editor_message::Colors,
) {
    for (view, output) in sides.into_iter().flatten() {
        messages.show(
            ui,
            store,
            view,
            &output.geometry,
            output.response.has_focus(),
            colors,
        );
    }
}

fn side_selection<'a>(
    store: &'a EditorStore,
    output: Option<&'a EditorOutput>,
    view: ViewId,
) -> Result<(&'a SelectionSet, DocumentId), EditorError> {
    let current = store.views().get(view).ok_or(EditorError::NotFound)?;
    let painted = output
        .and_then(|output| output.pending_writes.as_ref())
        .and_then(|pending| pending.selection());
    Ok((painted.unwrap_or(&current.selection), current.document))
}

fn apply_side_writes(
    ui: &Ui,
    store: &mut EditorStore,
    outputs: [Option<&mut EditorOutput>; 2],
) -> Result<(), EditorError> {
    for output in outputs.into_iter().flatten() {
        if let Some(pending) = output.pending_writes.take() {
            pending.apply(ui, store)?;
        }
    }
    Ok(())
}

/// What a diff's chrome changes outside its paint, applied in order once every part finished.
#[derive(Default)]
struct Effects {
    store: Vec<Effect>,
    copied: Option<String>,
}

enum Effect {
    Reveal {
        view: ViewId,
        byte: usize,
    },
    ScrollBy {
        view: ViewId,
        delta: f32,
    },
    ScrollTo {
        view: ViewId,
        scroll: ScrollPosition,
    },
}

impl Effects {
    fn apply(self, ui: &Ui, store: &mut EditorStore) -> Result<(), EditorError> {
        for effect in self.store {
            match effect {
                Effect::Reveal { view, byte } => {
                    store.request_selection_reveal(view, byte..byte, false)?
                }
                Effect::ScrollBy { view, delta } => scroll_by(store, view, delta)?,
                Effect::ScrollTo { view, scroll } => {
                    let current = store.views().get(view).ok_or(EditorError::NotFound)?;
                    let (selection, folds) = (current.selection.clone(), current.folds.clone());
                    store.set_view_state(view, selection, scroll, folds)?;
                }
            }
        }
        if let Some(text) = self.copied {
            ui.ctx().copy_text(text);
        }
        Ok(())
    }
}

/// Forgets what a diff over `ui` and its (original, modified) views keeps between passes, its
/// collapsed regions, compare, lightbulb menu and drags and both side editors' widget state, as a
/// remounted `DiffEditor` starts without them. [`show_bounded`] does this when it does not finish;
/// a host calls it when its own part of the same boundary failed before the diff drew.
pub fn forget(ui: &mut Ui, [original, modified]: [ViewId; 2]) {
    let memory = memory_id(modified);
    ui.ctx().data_mut(|data| data.remove_temp::<State>(memory));
    egui::Popup::close_id(
        ui.ctx(),
        memory.with(SIDE_SALT[1]).with(LIGHTBULB_MENU_SALT),
    );
    let rect = ui.max_rect();
    for (view, salt) in [(original, SIDE_SALT[0]), (modified, SIDE_SALT[1])] {
        NativeEditor::forget_widget_state(&side_ui(ui, salt, rect), view);
    }
}

fn memory_id(modified: ViewId) -> Id {
    Id::new((MEMORY_KEY, modified))
}

/// Paints a collapsed region bar over `zone` (monaco `CollapsedCodeOverlayWidget`): the unfold
/// icon over the gutter, the hidden line count over the text, and press strips on both edges.
fn unchanged_bar(ui: &Ui, bar: Bar<'_>) -> Option<BarPress> {
    let (geometry, colors, reveal) = (&bar.output.geometry, bar.colors, bar.reveal);
    let rect = Rect::from_x_y_ranges(geometry.rect.x_range(), bar.zone.y_range());
    let painter = ui
        .painter()
        .with_clip_rect(geometry.rect.intersect(ui.clip_rect()));
    painter.rect_filled(rect, 0.0, colors.unchanged_region);
    paint_shadows(&painter, rect, colors.unchanged_region_shadow);
    let icon_cell = Rect::from_x_y_ranges(
        geometry.rect.left()..=geometry.content_rect.left(),
        rect.y_range(),
    );
    let label_cell = Rect::from_x_y_ranges(
        geometry.content_rect.left()..=geometry.rect.right(),
        rect.y_range(),
    );
    painter.text(
        icon_cell.center(),
        Align2::CENTER_CENTER,
        UNFOLD_CODICON,
        FontId::new(CODICON_SIZE, crate::font_families::codicons(ui)),
        colors.unchanged_region_foreground,
    );
    let mut pressed = None;
    let label = paint_bar_label(ui, &painter, &bar, label_cell, &mut pressed);
    let icon = ui
        .interact(icon_cell, bar.id.with("icon"), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(SHOW_UNCHANGED_LABEL);
    let is_fully_revealed = reveal.top + reveal.bottom == bar.region.line_count;
    let strips = [
        (Edge::Top, rect.top(), SHOW_MORE_ABOVE_LABEL, "above"),
        (Edge::Bottom, rect.bottom(), SHOW_MORE_BELOW_LABEL, "below"),
    ]
    .map(|(edge, y, title, salt)| (edge, y, title, bar.id.with(salt)));
    let is_bar_dragged = bar
        .dragging
        .is_some_and(|drag| strips.iter().any(|(.., id)| *id == drag.strip));
    for (edge, y, title, id) in strips {
        let strip =
            Rect::from_x_y_ranges(rect.x_range(), y - EDGE_STRIP_ABOVE..=y + EDGE_STRIP_BELOW);
        let (can_move_top, can_move_bottom) = match edge {
            Edge::Top => (reveal.top > 0, !is_fully_revealed),
            Edge::Bottom => (!is_fully_revealed, reveal.bottom > 0),
        };
        let response = ui
            .interact(strip, id, Sense::click_and_drag())
            .on_hover_cursor(edge_cursor(can_move_top, can_move_bottom));
        let is_dragged = bar.dragging.is_some_and(|drag| drag.strip == id);
        if is_dragged || (!is_bar_dragged && response.hovered()) {
            painter.rect_filled(
                Rect::from_x_y_ranges(
                    strip.x_range(),
                    strip.top() + EDGE_HIGHLIGHT_INSET
                        ..=strip.top() + EDGE_HIGHLIGHT_INSET + EDGE_HIGHLIGHT_HEIGHT,
                ),
                0.0,
                colors.focus_border,
            );
        }
        if bar.dragging.is_none() && response.on_hover_text(title).is_pointer_button_down_on() {
            pressed = Some(BarPress::Start(edge, id));
        }
    }
    if icon.clicked() || label.double_clicked() {
        pressed = Some(BarPress::All);
    }
    pressed
}

/// monaco `edgeCursor` rules of the collapsed region strips (`style.css` 34-50).
fn edge_cursor(can_move_top: bool, can_move_bottom: bool) -> CursorIcon {
    match (can_move_top, can_move_bottom) {
        (true, true) => CursorIcon::ResizeVertical,
        (true, false) => CursorIcon::ResizeNorth,
        (false, true) => CursorIcon::ResizeSouth,
        (false, false) => CursorIcon::Default,
    }
}

/// The bar's inner shadows (monaco `.center` `box-shadow: inset 0 ±5px 5px -7px`), as a gradient
/// from each long edge.
fn paint_shadows(painter: &egui::Painter, rect: Rect, color: Color32) {
    let edge = color.gamma_multiply(SHADOW_EDGE_OPACITY);
    let mut mesh = egui::Mesh::default();
    for (outer, inner) in [
        (rect.top(), rect.top() + SHADOW_DEPTH),
        (rect.bottom(), rect.bottom() - SHADOW_DEPTH),
    ] {
        let base = mesh.vertices.len() as u32;
        mesh.colored_vertex(pos2(rect.left(), outer), edge);
        mesh.colored_vertex(pos2(rect.right(), outer), edge);
        mesh.colored_vertex(pos2(rect.right(), inner), Color32::TRANSPARENT);
        mesh.colored_vertex(pos2(rect.left(), inner), Color32::TRANSPARENT);
        mesh.add_triangle(base, base + 1, base + 2);
        mesh.add_triangle(base, base + 2, base + 3);
    }
    painter.add(Shape::mesh(mesh));
}

/// The hidden line count and the breadcrumbs after it, from the left of the text area; a
/// breadcrumb press reveals its symbol's first line from the region bottom (monaco
/// `ensureModifiedLineIsVisible(.., FromBottom)`). Returns the count label's response.
fn paint_bar_label(
    ui: &Ui,
    painter: &egui::Painter,
    bar: &Bar<'_>,
    cell: Rect,
    pressed: &mut Option<BarPress>,
) -> egui::Response {
    let text_font = FontId::proportional(UNCHANGED_FONT_SIZE);
    let icon_font = FontId::new(CODICON_SIZE, crate::font_families::codicons(ui));
    let color = bar.colors.unchanged_region_foreground;
    let layout = |text: String, font: &FontId| painter.layout_no_wrap(text, font.clone(), color);
    let label = layout(
        format!("{} {HIDDEN_LINES_LABEL}", bar.hidden.count),
        &text_font,
    );
    let mut pieces = vec![(label, None)];
    if !bar.breadcrumbs.is_empty() {
        pieces.push((layout(BREADCRUMB_SEPARATOR.into(), &text_font), None));
    }
    for (index, item) in bar.breadcrumbs.iter().enumerate() {
        pieces.push((
            layout(symbol_codicon(item.kind).into(), &icon_font),
            Some(index),
        ));
        pieces.push((
            layout(format!("{BREADCRUMB_GAP}{}", item.name), &text_font),
            Some(index),
        ));
        if index + 1 < bar.breadcrumbs.len() {
            pieces.push((
                layout(CHEVRON_RIGHT_CODICON.into(), &icon_font),
                Some(index),
            ));
        }
    }
    let mut x = cell.left();
    let mut label_rect = Rect::NOTHING;
    let mut items = vec![Rect::NOTHING; bar.breadcrumbs.len()];
    for (galley, item) in pieces {
        let size = galley.size();
        let piece = Rect::from_min_size(pos2(x, cell.center().y - size.y / CENTER_DIVISOR), size);
        match item {
            Some(index) => items[index] = items[index].union(piece),
            None if label_rect == Rect::NOTHING => label_rect = piece,
            None => {}
        }
        painter.galley(piece.min, galley, color);
        x += size.x;
    }
    for (index, item) in bar.breadcrumbs.iter().enumerate() {
        if ui
            .interact(
                items[index],
                bar.id.with(("breadcrumb", index)),
                Sense::click(),
            )
            .on_hover_cursor(CursorIcon::PointingHand)
            .clicked()
        {
            *pressed = Some(BarPress::Reveal(Reveal {
                bottom: (bar.region.modified_start + bar.region.line_count)
                    .saturating_sub(item.line),
                ..bar.reveal
            }));
        }
    }
    ui.interact(label_rect, bar.id.with("label"), Sense::click())
        .on_hover_text(UNFOLD_HINT_LABEL)
}

fn symbol_codicon(kind: SymbolKind) -> char {
    SYMBOL_CODICONS
        .iter()
        .find(|(known, _)| *known == kind)
        .map_or(SYMBOL_PROPERTY_CODICON, |(_, icon)| *icon)
}

/// A symbol shown after a collapsed region's hidden line count.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Breadcrumb {
    name: String,
    kind: SymbolKind,
    line: u32,
}

/// monaco `DiffEditorBreadcrumbsSource.getBreadcrumbItems`: the symbols that start inside the
/// hidden modified lines and end after them, largest first.
fn breadcrumbs(
    outline: Option<&DocumentSymbols>,
    snapshot: &DocumentSnapshot,
    hidden: Hidden,
) -> Vec<Breadcrumb> {
    let Some(outline) = outline.filter(|outline| outline.describes(snapshot)) else {
        return Vec::new();
    };
    let lines = hidden.modified_first..hidden.modified_first + hidden.count;
    let line_of = |byte: usize| {
        snapshot
            .rope
            .try_byte_to_line(byte.min(snapshot.rope.len_bytes()))
            .map_or(0, |line| line as u32 + 1)
    };
    let mut items = outline
        .symbols()
        .iter()
        .map(|symbol| {
            (
                line_of(symbol.bytes.start),
                line_of(symbol.bytes.end),
                symbol,
            )
        })
        .filter(|(start, end, _)| lines.contains(start) && !lines.contains(end))
        .collect::<Vec<_>>();
    items.sort_by_key(|(start, end, _)| std::cmp::Reverse(end.saturating_sub(*start)));
    items
        .into_iter()
        .map(|(line, _, symbol)| Breadcrumb {
            name: symbol.name.clone(),
            kind: symbol.kind,
            line,
        })
        .collect()
}

/// A collapsed region bar to draw over `zone`.
struct Bar<'a> {
    id: Id,
    output: &'a EditorOutput,
    zone: Rect,
    region: UnchangedRegion,
    hidden: Hidden,
    reveal: Reveal,
    dragging: Option<Drag>,
    breadcrumbs: &'a [Breadcrumb],
    colors: Colors,
}

struct Collapse {
    bars: Vec<ExtraZone>,
    hidden_lines: Vec<Range<usize>>,
    backgrounds: Vec<(Range<usize>, DecorationKind)>,
}

/// One side's collapsed region bars, hidden lines and unchanged code backgrounds.
fn collapse(
    regions: &[UnchangedRegion],
    collapsed: &[Collapsed],
    is_original: bool,
    colors: Colors,
) -> Collapse {
    let first = |hidden: &Hidden| {
        if is_original {
            hidden.original_first
        } else {
            hidden.modified_first
        }
    };
    Collapse {
        bars: collapsed
            .iter()
            .map(|item| ExtraZone {
                after_line: after_line(first(&item.hidden) - 1),
                height: UNCHANGED_BAR_HEIGHT,
            })
            .collect(),
        hidden_lines: collapsed
            .iter()
            .map(|item| changed_lines(first(&item.hidden), item.hidden.count))
            .collect(),
        backgrounds: regions
            .iter()
            .map(|region| {
                let start = if is_original {
                    region.original_start
                } else {
                    region.modified_start
                };
                (
                    changed_lines(start, region.line_count),
                    DecorationKind::LineBackground(rgba(colors.unchanged_code)),
                )
            })
            .collect(),
    }
}

/// What every bar of the frame shares.
struct Bars<'a> {
    regions: &'a [UnchangedRegion],
    collapsed: &'a [Collapsed],
    reveals: &'a [Reveal],
    breadcrumbs: &'a [Vec<Breadcrumb>],
    dragging: Option<Drag>,
    colors: Colors,
}

fn press_bars(
    ui: &Ui,
    id: Id,
    output: &EditorOutput,
    first_bar: usize,
    bars: &Bars<'_>,
) -> Option<(usize, BarPress)> {
    let mut pressed = None;
    for (order, item) in bars.collapsed.iter().enumerate() {
        let Some(Some(zone)) = output.extra_zones.get(first_bar + order) else {
            continue;
        };
        if let Some(press) = unchanged_bar(
            ui,
            Bar {
                id: id.with(("unchanged", item.index)),
                output,
                zone: *zone,
                region: bars.regions[item.index],
                hidden: item.hidden,
                reveal: bars.reveals[item.index],
                dragging: bars.dragging,
                breadcrumbs: &bars.breadcrumbs[item.index],
                colors: bars.colors,
            },
        ) {
            pressed = Some((item.index, press));
        }
    }
    pressed
}

/// The fold glyph in the gutter `column` of a fully revealed region's first line (monaco
/// `fold-unchanged`): a primary press collapses the region again. Returns the pressed region.
fn fold_glyphs(
    ui: &Ui,
    id: Id,
    output: &EditorOutput,
    column: egui::Rangef,
    lines: impl Iterator<Item = (usize, u32)>,
    color: Color32,
) -> Option<usize> {
    let geometry = &output.geometry;
    let painter = ui
        .painter()
        .with_clip_rect(geometry.gutter_rect.intersect(ui.clip_rect()));
    let font = FontId::new(CODICON_SIZE, crate::font_families::codicons(ui));
    let mut pressed = None;
    for (index, line) in lines {
        let Some(row) = geometry
            .rows
            .iter()
            .find(|row| row.segment.line + 1 == line as usize)
        else {
            continue;
        };
        let cell =
            Rect::from_x_y_ranges(column, row.origin.y..=row.origin.y + geometry.line_height);
        painter.text(
            cell.center(),
            Align2::CENTER_CENTER,
            FOLD_CODICON,
            font.clone(),
            color,
        );
        if ui
            .interact(cell, id.with(("fold", index)), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(FOLD_UNCHANGED_LABEL)
            .clicked()
        {
            pressed = Some(index);
        }
    }
    pressed
}

/// Follows a pressed region edge (monaco `CollapsedCodeOverlayWidget` mousedown handlers): the
/// pointer's distance from the press, in whole lines, moves the revealed count (top grows
/// downwards, bottom upwards); a release that never went past [`DRAG_THRESHOLD`] reveals
/// [`UNCHANGED_REVEAL_LINES`] instead. Returns the scroll that keeps the lines below the region in
/// place while the bottom changes.
fn drag_bar(
    ui: &Ui,
    regions: &[UnchangedRegion],
    reveals: &mut [Reveal],
    dragging: &mut Option<Drag>,
    line_height: f32,
) -> f32 {
    let Some(mut drag) = *dragging else {
        return 0.0;
    };
    let Some(index) = regions.iter().position(|region| *region == drag.region) else {
        *dragging = None;
        return 0.0;
    };
    let (region, before) = (regions[index], reveals[index]);
    let (pointer, is_down) =
        ui.input(|input| (input.pointer.latest_pos(), input.pointer.primary_down()));
    let mut after = before;
    if let Some(pointer) = pointer {
        let delta = pointer.y - drag.start_y;
        drag.moved |= delta.abs() > DRAG_THRESHOLD;
        let lines = (delta / line_height).round() as i64;
        let clamp = |value: i64, other: u32| {
            value.clamp(0, i64::from(region.line_count.saturating_sub(other))) as u32
        };
        match drag.edge {
            Edge::Top => after.top = clamp(i64::from(drag.start_value) + lines, after.bottom),
            Edge::Bottom => after.bottom = clamp(i64::from(drag.start_value) - lines, after.top),
        }
    }
    ui.ctx().request_repaint();
    if !is_down {
        *dragging = None;
        if !drag.moved {
            let press = match drag.edge {
                Edge::Top => BarPress::Above,
                Edge::Bottom => BarPress::Below,
            };
            return apply_press(regions, reveals, Some((index, press)), line_height);
        }
    } else {
        *dragging = Some(drag);
        let is_fully_revealed = after.top + after.bottom == region.line_count;
        ui.ctx().set_cursor_icon(match drag.edge {
            Edge::Top => edge_cursor(after.top > 0, !is_fully_revealed),
            Edge::Bottom => edge_cursor(!is_fully_revealed, after.bottom > 0),
        });
    }
    reveals[index] = after;
    match drag.edge {
        Edge::Top => 0.0,
        Edge::Bottom => (after.bottom as f32 - before.bottom as f32) * line_height,
    }
}

/// Starts a drag on a pressed edge, applies any other press, then follows the drag; returns the
/// scroll that keeps the lines below the changed region in place.
fn settle_bars(
    ui: &Ui,
    regions: &[UnchangedRegion],
    reveals: &mut [Reveal],
    pressed: Option<(usize, BarPress)>,
    dragging: &mut Option<Drag>,
    line_height: f32,
) -> f32 {
    let pressed = match pressed {
        Some((index, BarPress::Start(edge, strip))) => {
            let start_y = ui
                .input(|input| input.pointer.press_origin().or(input.pointer.latest_pos()))
                .map_or(0.0, |position| position.y);
            *dragging = Some(Drag {
                strip,
                region: regions[index],
                edge,
                start_y,
                start_value: match edge {
                    Edge::Top => reveals[index].top,
                    Edge::Bottom => reveals[index].bottom,
                },
                moved: false,
            });
            None
        }
        other => other,
    };
    if pressed.is_some() {
        ui.ctx().request_repaint();
    }
    apply_press(regions, reveals, pressed, line_height)
        + drag_bar(ui, regions, reveals, dragging, line_height)
}

/// Applies a bar press and returns the scroll that keeps the lines below a region in place after
/// revealing its bottom (monaco keeps `endLineNumberExclusive` at the same screen top).
fn apply_press(
    regions: &[UnchangedRegion],
    reveals: &mut [Reveal],
    pressed: Option<(usize, BarPress)>,
    line_height: f32,
) -> f32 {
    let Some((index, press)) = pressed else {
        return 0.0;
    };
    let region = regions[index];
    let before = reveals[index];
    let after = match press {
        BarPress::Above => region.show_more_above(before),
        BarPress::Below => region.show_more_below(before),
        BarPress::All => region.show_all(before),
        BarPress::Collapse => Reveal::default(),
        BarPress::Reveal(reveal) => reveal,
        BarPress::Start(..) => before,
    };
    reveals[index] = after;
    if press != BarPress::Below {
        return 0.0;
    }
    let removed_bar = if region.hidden(after).count == 0 {
        UNCHANGED_BAR_HEIGHT
    } else {
        0.0
    };
    (after.bottom - before.bottom) as f32 * line_height - removed_bar
}

fn scroll_by(store: &mut EditorStore, view: ViewId, delta: f32) -> Result<(), EditorError> {
    let current = store.views().get(view).ok_or(EditorError::NotFound)?;
    let scroll = ScrollPosition {
        x: current.scroll.x,
        y: current.scroll.y + delta,
    };
    let (selection, folds) = (current.selection.clone(), current.folds.clone());
    store.set_view_state(view, selection, scroll, folds)
}

/// Inline mode's removed lines inside the modified editor's bands (monaco
/// `diffEditorViewZones.js` 174-201): the original line tokens' colors, the removed character
/// changes (the whole text of a pure deletion) and a `-` in the line decorations column.
struct RemovedLines<'a> {
    original: DocumentId,
    zones: &'a [(ExtraZone, Range<usize>)],
    changes: &'a TextChanges,
    has_folding: bool,
}

fn paint_removed_lines(
    ui: &Ui,
    store: &EditorStore,
    editor: &NativeEditor,
    output: &EditorOutput,
    removed: RemovedLines<'_>,
    colors: Colors,
    source_tokens: Option<&EditorTokens<'_>>,
) -> Result<(), EditorError> {
    let snapshot = store.documents().snapshot(removed.original)?;
    let tab_size = editor.indent_options(&snapshot).tab_size;
    let geometry = &output.geometry;
    let painter = ui
        .painter()
        .with_clip_rect(geometry.rect.intersect(ui.clip_rect()));
    let lane = crate::editor_gutter::lane_column(geometry.gutter_rect, removed.has_folding);
    let sign_font = FontId::new(INDICATOR_SIZE, crate::font_families::codicons(ui));
    let sign_color = colors.foreground.gamma_multiply(INDICATOR_OPACITY);
    let whole_lines = removed
        .changes
        .whole_lines
        .iter()
        .map(|(lines, _)| lines.clone())
        .collect::<Vec<_>>();
    for (zone, (_, lines)) in output.extra_zones.iter().zip(removed.zones) {
        let Some(zone) = zone else {
            continue;
        };
        painter.rect_filled(
            Rect::from_x_y_ranges(
                geometry.content_rect.left()..=geometry.rect.right(),
                zone.y_range(),
            ),
            0.0,
            colors.removed_line,
        );
        for (index, line) in lines.clone().enumerate() {
            if line >= snapshot.rope.len_lines() {
                break;
            }
            let line_start = snapshot.rope.line_to_byte(line);
            let content = snapshot.rope.line(line).to_string();
            let content = content.trim_end_matches(['\n', '\r']);
            let line_end = line_start + content.len();
            let mut text = RowText::expanded(
                content,
                RowColumns {
                    tab_size,
                    start_column: 0.0,
                    indent_columns: 0,
                },
                colors.foreground,
            );
            if let Some(tokens) = source_tokens {
                text.highlight(RowTokens {
                    spans: tokens.lines.spans(line),
                    styles: tokens.styles,
                    row_start_byte: 0,
                });
            }
            let galley = painter.layout_job(text.layout_job(&editor.appearance.font));
            let row_top = zone.top() + index as f32 * geometry.line_height;
            let origin = pos2(
                geometry.content_rect.left() - geometry.scroll.x,
                row_top + (geometry.line_height - galley.size().y) / CENTER_DIVISOR,
            );
            let x_of = |byte: usize| {
                let local = byte.saturating_sub(line_start);
                let column = text
                    .model_bytes
                    .iter()
                    .position(|model| *model as usize >= local)
                    .unwrap_or(text.model_bytes.len() - 1);
                origin.x
                    + galley
                        .pos_from_cursor(egui::text::CCursor::new(column))
                        .min
                        .x
            };
            let extents = removed
                .changes
                .decorations
                .iter()
                .map(|decoration| decoration.bytes.clone())
                .chain(
                    whole_lines
                        .iter()
                        .any(|lines| lines.contains(&line))
                        .then_some(line_start..line_end),
                )
                .filter_map(|bytes| {
                    let (start, end) = (bytes.start.max(line_start), bytes.end.min(line_end));
                    (start < end).then_some((start, end))
                })
                .collect::<Vec<_>>();
            for (start, end) in extents {
                painter.rect_filled(
                    Rect::from_x_y_ranges(
                        x_of(start)..=x_of(end),
                        row_top..=row_top + geometry.line_height,
                    ),
                    0.0,
                    colors.removed_text,
                );
            }
            painter.galley(origin, galley, colors.foreground);
            painter.text(
                pos2(lane.min, row_top + geometry.line_height / CENTER_DIVISOR),
                Align2::LEFT_CENTER,
                REMOVE_CODICON,
                sign_font.clone(),
                sign_color,
            );
        }
    }
    Ok(())
}

struct RemovedBands<'a> {
    id: Id,
    output: &'a EditorOutput,
    count: usize,
}

fn removed_band_menu(
    ui: &Ui,
    store: &EditorStore,
    bands: RemovedBands<'_>,
    open: &mut Option<Lightbulb>,
    request: &Request<'_>,
    documents: [DocumentId; 2],
    effects: &mut Effects,
) -> Result<Option<Revert>, EditorError> {
    let removed = request
        .hunks
        .iter()
        .filter(|hunk| hunk.old_lines > 0)
        .copied()
        .collect::<Vec<_>>();
    let geometry = &bands.output.geometry;
    let clip = geometry.rect.intersect(ui.clip_rect());
    let menu = bands.id.with(LIGHTBULB_MENU_SALT);
    if !egui::Popup::is_id_open(ui.ctx(), menu) {
        *open = None;
    }
    let band_at = |band: usize| bands.output.extra_zones.get(band).copied().flatten();
    let hovered = ui
        .input(|input| input.pointer.hover_pos())
        .and_then(|pointer| {
            (0..removed.len().min(bands.count)).find_map(|band| {
                let zone = band_at(band)?;
                let area =
                    Rect::from_x_y_ranges(geometry.rect.x_range(), zone.y_range()).intersect(clip);
                if !area.contains(pointer) || !ui.rect_contains_pointer(area) {
                    return None;
                }
                let offset = ((pointer.y - zone.top()) / geometry.line_height).floor() as u32;
                Some((band, offset.min(removed[band].old_lines - 1)))
            })
        });
    let Some((band, offset)) = open.map(|shown| (shown.band, shown.offset)).or(hovered) else {
        return Ok(None);
    };
    let (Some(zone), Some(hunk)) = (band_at(band), removed.get(band).copied()) else {
        *open = None;
        return Ok(None);
    };
    let top = zone.top() + offset as f32 * geometry.line_height;
    let glyph = Rect::from_min_max(
        pos2(geometry.gutter_rect.right() - CODICON_SIZE, top),
        pos2(geometry.gutter_rect.right(), top + geometry.line_height),
    );
    ui.painter().with_clip_rect(clip).text(
        glyph.center(),
        Align2::CENTER_CENTER,
        LIGHTBULB_CODICON,
        FontId::new(CODICON_SIZE, crate::font_families::codicons(ui)),
        request.colors.foreground,
    );
    let response = ui
        .interact(
            glyph.intersect(clip),
            bands.id.with(("lightbulb", band)),
            Sense::click(),
        )
        .on_hover_cursor(CursorIcon::PointingHand);
    let is_opening = response.clicked();
    if is_opening {
        let x = response
            .interact_pointer_pos()
            .map_or(glyph.left(), |pointer| pointer.x);
        *open = Some(Lightbulb {
            band,
            offset,
            anchor: pos2(
                x,
                glyph.bottom() + (geometry.line_height / LIGHTBULB_MENU_GAP_DIVISOR).floor(),
            ),
        });
        egui::Popup::open_id(ui.ctx(), menu);
    }
    let Some(shown) = *open else {
        return Ok(None);
    };
    let is_deletion = hunk.new_lines == 0;
    let has_lines = hunk.old_lines > 1;
    let lines_label = match (is_deletion, has_lines) {
        (true, true) => COPY_DELETED_LINES_LABEL,
        (true, false) => COPY_DELETED_LINE_LABEL,
        (false, true) => COPY_CHANGED_LINES_LABEL,
        (false, false) => COPY_CHANGED_LINE_LABEL,
    };
    let line = LineRange::from_hunk_side(hunk.old_start, hunk.old_lines).start + shown.offset;
    let line_label = has_lines.then(|| {
        let label = if is_deletion {
            COPY_DELETED_LINE_LABEL
        } else {
            COPY_CHANGED_LINE_LABEL
        };
        format!("{label} ({line})")
    });
    let mut chosen = None;
    let popup = egui::Popup::new(menu, ui.ctx().clone(), shown.anchor, ui.layer_id())
        .kind(egui::PopupKind::Menu)
        .layout(egui::Layout::top_down_justified(egui::Align::Min))
        .open_memory(None);
    let tokens = crate::ui_tokens::Tokens::resolve(ui.ctx());
    ui_menu::show_monaco_context(ui_menu::popup(popup, &tokens), is_opening, |ui| {
        ui_menu::content_from_first_item(ui, |ui, entries| {
            for (label, action) in [
                (Some(lines_label), LightbulbAction::CopyLines),
                (line_label.as_deref(), LightbulbAction::CopyLine),
                (
                    request.modified_writable.then_some(REVERT_CHANGE_LABEL),
                    LightbulbAction::Revert,
                ),
            ] {
                if let Some(label) = label
                    && entries.item(ui, ui_menu::Item::new(label)).clicked()
                {
                    chosen = Some(action);
                }
            }
        });
    });
    let Some(action) = chosen else {
        return Ok(None);
    };
    *open = None;
    let block = revert_edits(store, documents, &RevertAction::Block(hunk))?;
    let text = match action {
        LightbulbAction::Revert => return Ok(block),
        LightbulbAction::CopyLines => block
            .and_then(|revert| revert.edits.into_iter().next())
            .map(|(_, text)| text),
        LightbulbAction::CopyLine => {
            let original = store.documents().snapshot(documents[0])?;
            let index = changed_lines(hunk.old_start, hunk.old_lines).start + shown.offset as usize;
            (index < original.rope.len_lines()).then(|| {
                let content = original.rope.line(index).to_string();
                let content = content.trim_end_matches(['\n', '\r']);
                if content.is_empty() {
                    original.metadata.line_ending.as_str().to_owned()
                } else {
                    content.to_owned()
                }
            })
        }
    };
    effects.copied = text;
    Ok(None)
}

fn paint_editor_shadow(
    painter: &egui::Painter,
    [edge, far]: [f32; 2],
    rows: egui::Rangef,
    color: Color32,
) {
    let shade = color.gamma_multiply(EDITOR_SHADOW_EDGE_OPACITY);
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(pos2(edge, rows.min), shade);
    mesh.colored_vertex(pos2(edge, rows.max), shade);
    mesh.colored_vertex(pos2(far, rows.max), Color32::TRANSPARENT);
    mesh.colored_vertex(pos2(far, rows.min), Color32::TRANSPARENT);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(Shape::mesh(mesh));
}

/// The original line a modified line shows when no hunk changed it.
fn original_line(hunks: &[Hunk], modified: u32) -> Option<u32> {
    let mut offset = 0_i64;
    for hunk in hunks {
        let new = LineRange::from_hunk_side(hunk.new_start, hunk.new_lines);
        if (new.start..new.end_exclusive).contains(&modified) {
            return None;
        }
        if new.end_exclusive <= modified {
            offset += i64::from(hunk.old_lines) - i64::from(hunk.new_lines);
        }
    }
    u32::try_from(i64::from(modified) + offset)
        .ok()
        .filter(|line| *line > 0)
}

/// Inline mode's original line number column, left of the modified editor (monaco
/// `diffEditorWidget.js` 104-114 narrows the original editor to its line numbers): unchanged rows
/// and removed line bands show their original numbers, collapsed region bars their bar color. The
/// `gutter-delete` and `gutter-insert` backgrounds never show: their `var()` in `style.css` 276 and
/// 293 falls back to two colors, which is no color.
fn paint_original_numbers(
    ui: &Ui,
    editor: &NativeEditor,
    column: Rect,
    output: &EditorOutput,
    zones: &[(ExtraZone, Range<usize>)],
    hunks: &[Hunk],
    colors: Colors,
) {
    let geometry = &output.geometry;
    let appearance = &editor.appearance;
    let painter = ui
        .painter()
        .with_clip_rect(column.intersect(ui.clip_rect()));
    let number = |line: usize, top: f32| {
        if appearance.line_numbers {
            painter.text(
                pos2(column.right(), top),
                Align2::RIGHT_TOP,
                (line + 1).to_string(),
                appearance.font.clone(),
                appearance.muted,
            );
        }
    };
    let leading = geometry
        .rows
        .first()
        .map_or(0.0, |row| row.text_origin().y - row.origin.y);
    for row in geometry.rows.iter() {
        if let Some(line) = original_line(hunks, row.segment.line as u32 + 1)
            && !row.segment.is_continuation
        {
            number(line as usize - 1, row.text_origin().y);
        }
    }
    for (order, zone) in output.extra_zones.iter().enumerate() {
        let Some(zone) = zone else {
            continue;
        };
        let Some((_, lines)) = zones.get(order) else {
            painter.rect_filled(
                Rect::from_x_y_ranges(column.x_range(), zone.y_range()),
                0.0,
                colors.unchanged_region,
            );
            continue;
        };
        for (index, line) in lines.clone().enumerate() {
            number(
                line,
                zone.top() + index as f32 * geometry.line_height + leading,
            );
        }
    }
}

/// One revert gutter item over the modified side (monaco `DiffGutterItem`): Revert Block for a
/// hunk, or a single Revert Selection over the selected character changes.
struct RevertItem {
    lines: LineRange,
    show_always: bool,
    action: RevertAction,
}

enum RevertAction {
    Block(Hunk),
    Selection(Vec<RangeMapping>),
}

/// The 1-based line and UTF-16 column of a document byte (monaco `Position`).
fn text_position(snapshot: &DocumentSnapshot, byte: usize) -> TextPosition {
    let rope = &snapshot.rope;
    let char = rope.byte_to_char(byte.min(rope.len_bytes()));
    let line = rope.char_to_line(char);
    let column = rope.char_to_utf16_cu(char) - rope.char_to_utf16_cu(rope.line_to_char(line));
    TextPosition {
        line: line as u32 + 1,
        column: column as u32 + 1,
    }
}

/// monaco `Range.areIntersecting`: ranges that only touch do not intersect.
fn ranges_intersect(left: TextRange, right: TextRange) -> bool {
    left.end > right.start && right.end > left.start
}

/// monaco `DiffEditorGutter._selectedDiffs`: with a non-empty modified selection, the character
/// changes of the hunks on selected lines that intersect a selection. A pure insertion or deletion
/// has no computed changes, so it is refined here like the diff computer refines every mapping.
fn selected_changes(
    store: &EditorStore,
    output: &EditorOutput,
    request: &Request<'_>,
    [original, modified]: [DocumentId; 2],
) -> Result<Vec<RangeMapping>, EditorError> {
    let (selection, _) = side_selection(store, Some(output), request.modified)?;
    if selection
        .selections
        .iter()
        .all(|selection| selection.anchor == selection.head)
    {
        return Ok(Vec::new());
    }
    let modified = store.documents().snapshot(modified)?;
    let selections = selection
        .selections
        .iter()
        .map(|selection| TextRange {
            start: text_position(&modified, selection.anchor.min(selection.head)),
            end: text_position(&modified, selection.anchor.max(selection.head)),
        })
        .collect::<Vec<_>>();
    let original = store.documents().snapshot(original)?;
    let mut texts = None;
    let mut changes = Vec::new();
    for hunk in request.hunks {
        let old = LineRange::from_hunk_side(hunk.old_start, hunk.old_lines);
        let new = LineRange::from_hunk_side(hunk.new_start, hunk.new_lines);
        if !selections.iter().any(|selection| {
            selection.start.line < new.end_exclusive && selection.end.line + 1 > new.start
        }) {
            continue;
        }
        let hunk_changes = if old.is_empty() || new.is_empty() {
            let [original_text, modified_text] =
                texts.get_or_insert_with(|| [original.rope.to_string(), modified.rope.to_string()]);
            diff_refine::refine(
                &diff_refine::split_lines(original_text),
                &diff_refine::split_lines(modified_text),
                (old, new),
                !request.ignore_trim_whitespace,
                &mut || true,
            )
            .mappings
        } else {
            hunk_changes(request.inner, old).to_vec()
        };
        changes.extend(hunk_changes.into_iter().filter(|change| {
            selections
                .iter()
                .any(|selection| ranges_intersect(change.modified, *selection))
        }));
    }
    Ok(changes)
}

/// monaco `DiffEditorGutter` items: one Revert Selection when selected changes exist, otherwise a
/// Revert Block per hunk, kept visible while the modified cursor is inside it.
fn revert_items(
    store: &EditorStore,
    output: &EditorOutput,
    request: &Request<'_>,
    documents: [DocumentId; 2],
) -> Result<Vec<RevertItem>, EditorError> {
    let selected = selected_changes(store, output, request, documents)?;
    let first = selected
        .iter()
        .map(|change| change.modified.start.line)
        .min();
    let last = selected.iter().map(|change| change.modified.end.line).max();
    if let (Some(start), Some(last)) = (first, last) {
        return Ok(vec![RevertItem {
            lines: LineRange {
                start,
                end_exclusive: last + 1,
            },
            show_always: true,
            action: RevertAction::Selection(selected),
        }]);
    }
    let modified = store.documents().snapshot(documents[1])?;
    let (selection, _) = side_selection(store, Some(output), request.modified)?;
    let cursor = selection
        .selections
        .get(selection.primary)
        .map(|selection| text_position(&modified, selection.head).line);
    Ok(request
        .hunks
        .iter()
        .map(|hunk| {
            let lines = LineRange::from_hunk_side(hunk.new_start, hunk.new_lines);
            RevertItem {
                lines,
                show_always: cursor
                    .is_some_and(|line| (lines.start..lines.end_exclusive).contains(&line)),
                action: RevertAction::Block(*hunk),
            }
        })
        .collect())
}

/// Screen y of the modified side's line boundaries from its drawn rows and the caller's bands,
/// like monaco `getTopForLineNumber`/`getBottomForLineNumber` with view zones; a line off screen
/// counts as one row and a hidden line as none.
struct Boundaries<'a> {
    rows: &'a [crate::editor_geometry::Row],
    bands: Vec<(Option<usize>, f32)>,
    band_totals: Vec<f64>,
    hidden: Vec<Range<usize>>,
    hidden_totals: Vec<usize>,
    line_height: f32,
}

impl<'a> Boundaries<'a> {
    fn new(output: &'a EditorOutput, zones: &[ExtraZone], hidden: &[Range<usize>]) -> Self {
        let mut bands = BTreeMap::new();
        for zone in zones {
            *bands.entry(zone.after_line).or_insert(0.0) += zone.height;
        }
        let bands = bands.into_iter().collect::<Vec<_>>();
        let mut sorted = hidden
            .iter()
            .filter(|range| !range.is_empty())
            .cloned()
            .collect::<Vec<_>>();
        sorted.sort_by_key(|range| range.start);
        let mut merged = Vec::<Range<usize>>::with_capacity(sorted.len());
        for range in sorted {
            match merged.last_mut() {
                Some(last) if range.start <= last.end => last.end = last.end.max(range.end),
                _ => merged.push(range),
            }
        }
        Self {
            rows: &output.geometry.rows,
            band_totals: std::iter::once(0.0)
                .chain(bands.iter().scan(0.0, |total, (_, height)| {
                    *total += f64::from(*height);
                    Some(*total)
                }))
                .collect(),
            bands,
            hidden_totals: std::iter::once(0)
                .chain(merged.iter().scan(0, |total, range| {
                    *total += range.len();
                    Some(*total)
                }))
                .collect(),
            hidden: merged,
            line_height: output.geometry.line_height,
        }
    }

    fn bands_after(&self, line: Option<usize>) -> f32 {
        self.bands
            .binary_search_by_key(&line, |(after, _)| *after)
            .map_or(0.0, |index| self.bands[index].1)
    }

    fn is_hidden(&self, line: usize) -> bool {
        let index = self.hidden.partition_point(|range| range.end <= line);
        self.hidden
            .get(index)
            .is_some_and(|range| range.start <= line)
    }

    fn hidden_before(&self, line: usize) -> usize {
        let index = self.hidden.partition_point(|range| range.end <= line);
        self.hidden_totals[index]
            + self
                .hidden
                .get(index)
                .map_or(0, |range| line.saturating_sub(range.start))
    }

    /// The height of 0-based `lines` with the bands after each.
    fn span(&self, lines: Range<usize>) -> f32 {
        let (start, end) = (lines.start, lines.end.max(lines.start));
        let shown = end - start - (self.hidden_before(end) - self.hidden_before(start));
        let [first, last] =
            [start, end].map(|line| self.bands.partition_point(|(after, _)| *after < Some(line)));
        shown as f32 * self.line_height + (self.band_totals[last] - self.band_totals[first]) as f32
    }

    fn text_top(&self, line: usize) -> Option<f32> {
        let first = self.rows.first()?;
        if let Some(row) = self.rows.iter().find(|row| row.segment.line == line) {
            return Some(row.origin.y);
        }
        if line < first.segment.line {
            return Some(first.origin.y - self.span(line..first.segment.line));
        }
        let previous = self
            .rows
            .iter()
            .rev()
            .find(|row| row.segment.line < line)?
            .segment
            .line;
        Some(
            self.text_bottom(previous)?
                + self.bands_after(Some(previous))
                + self.span(previous + 1..line),
        )
    }

    fn text_bottom(&self, line: usize) -> Option<f32> {
        if let Some(row) = self.rows.iter().rev().find(|row| row.segment.line == line) {
            return Some(row.origin.y + self.line_height);
        }
        let height = if self.is_hidden(line) {
            0.0
        } else {
            self.line_height
        };
        Some(self.text_top(line)? + height)
    }

    /// monaco `getTopForLineNumber(line, true)`: above the bands before a 1-based line.
    fn top_before(&self, line: u32) -> Option<f32> {
        match (line as usize).checked_sub(2) {
            Some(before) => self.text_bottom(before),
            None => Some(self.text_top(0)? - self.bands_after(None)),
        }
    }

    /// monaco `EditorGutter.render`: from above the bands before a modified line range to below
    /// the bands after it.
    fn item(&self, lines: LineRange) -> Option<egui::Rangef> {
        let top = self.top_before(lines.start)?;
        let bottom = match (lines.end_exclusive as usize).checked_sub(2) {
            Some(last) => self.text_bottom(last)? + self.bands_after(Some(last)),
            None => self.text_top(0)?,
        };
        Some(egui::Rangef::new(top, bottom.max(top)))
    }
}

/// monaco `DiffToolBar.layout`: the button top, centered on the item and, when the item is tall
/// enough, kept a button height inside the column and inside the item (`OffsetRange.clip` keeps a
/// value below the exclusive end by one pixel).
fn revert_button_top(item: egui::Rangef, column: egui::Rangef) -> f32 {
    let (start, end) = (item.min - column.min, item.max - column.min);
    let margin = REVERT_BUTTON_SIZE;
    let mut top = start + (end - start) / CENTER_DIVISOR - REVERT_BUTTON_SIZE / CENTER_DIVISOR;
    let viewport = margin..column.span() - margin - REVERT_BUTTON_SIZE;
    let parent = start + margin..end - REVERT_BUTTON_SIZE - margin;
    let clip = |range: &Range<f32>, value: f32| value.min(range.end - CLIP_PIXEL).max(range.start);
    if viewport.start <= viewport.end && parent.start < parent.end {
        if !viewport.is_empty() {
            top = clip(&viewport, top);
        }
        top = clip(&parent, top);
    }
    column.min + top
}

/// The edits a revert press applies (monaco `revertRangeMappings`): a block takes the original
/// lines whole, line start to line start (past the last line: the document end), and a selection
/// takes each character change's original text.
fn revert_edits(
    store: &EditorStore,
    [original, modified]: [DocumentId; 2],
    action: &RevertAction,
) -> Result<Option<Revert>, EditorError> {
    let original = store.documents().snapshot(original)?;
    let modified = store.documents().snapshot(modified)?;
    let original_text = |bytes: Range<usize>| {
        let rope = &original.rope;
        rope.slice(rope.byte_to_char(bytes.start)..rope.byte_to_char(bytes.end))
            .to_string()
    };
    let edits = match action {
        RevertAction::Block(hunk) => {
            let line_start = |snapshot: &DocumentSnapshot, line: u32| {
                let index = (line as usize).saturating_sub(1);
                if index < snapshot.rope.len_lines() {
                    snapshot.rope.line_to_byte(index)
                } else {
                    snapshot.rope.len_bytes()
                }
            };
            let old = LineRange::from_hunk_side(hunk.old_start, hunk.old_lines);
            let new = LineRange::from_hunk_side(hunk.new_start, hunk.new_lines);
            vec![(
                line_start(&modified, new.start)..line_start(&modified, new.end_exclusive),
                original_text(
                    line_start(&original, old.start)..line_start(&original, old.end_exclusive),
                ),
            )]
        }
        RevertAction::Selection(changes) => {
            let mut edits = Vec::with_capacity(changes.len());
            for change in changes {
                let (Some(start), Some(end), Some(from), Some(to)) = (
                    text_byte(&modified, change.modified.start),
                    text_byte(&modified, change.modified.end),
                    text_byte(&original, change.original.start),
                    text_byte(&original, change.original.end),
                ) else {
                    return Ok(None);
                };
                edits.push((start..end, original_text(from..to)));
            }
            edits
        }
    };
    Ok(Some(Revert {
        revisions: (original.revision, modified.revision),
        edits,
    }))
}

struct RevertGutter<'a> {
    id: Id,
    rect: Rect,
    output: &'a EditorOutput,
    zones: &'a [ExtraZone],
    hidden: &'a [Range<usize>],
    icon: char,
    background: Color32,
}

/// The revert gutter column (monaco `DiffEditorGutter` with `DiffToolBar` items): a center line
/// and a button per item, shown while the column is hovered and always for the item holding the
/// cursor or the selection; a wheel over it scrolls the modified side, a press anywhere focuses
/// it, and a button press returns that item's edits.
fn revert_gutter(
    ui: &Ui,
    store: &EditorStore,
    gutter: RevertGutter<'_>,
    request: &Request<'_>,
    documents: [DocumentId; 2],
    effects: &mut Effects,
) -> Result<Option<Revert>, EditorError> {
    let painter = ui
        .painter()
        .with_clip_rect(gutter.rect.intersect(ui.clip_rect()));
    painter.rect_filled(gutter.rect, 0.0, gutter.background);
    let column = ui.interact(gutter.rect, gutter.id, Sense::click());
    let hovered = ui.rect_contains_pointer(gutter.rect);
    if hovered {
        let wheel = ui.input_mut(|input| input.take_scroll_delta_immediate());
        if wheel.y != 0.0 {
            effects.store.push(Effect::ScrollBy {
                view: request.modified,
                delta: -wheel.y,
            });
            ui.ctx().request_repaint();
        }
    }
    let hover_opacity = ui.ctx().animate_bool_with_time(
        gutter.id.with("hover"),
        hovered,
        if hovered {
            REVERT_FADE_IN
        } else {
            REVERT_FADE_OUT
        },
    );
    let items = revert_items(store, gutter.output, request, documents)?;
    let boundaries = Boundaries::new(gutter.output, gutter.zones, gutter.hidden);
    let font = FontId::new(CODICON_SIZE, crate::font_families::codicons(ui));
    let center = gutter.rect.left() + REVERT_ITEM_WIDTH / CENTER_DIVISOR;
    let mut pressed = None;
    for (index, item) in items.iter().enumerate() {
        let opacity = if item.show_always { 1.0 } else { hover_opacity };
        let Some(range) = boundaries.item(item.lines) else {
            continue;
        };
        if opacity <= 0.0 || range.max < gutter.rect.top() || range.min > gutter.rect.bottom() {
            continue;
        }
        painter.rect_filled(
            Rect::from_x_y_ranges(center..=center + REVERT_SEPARATOR_WIDTH, range),
            0.0,
            request.colors.gutter_separator.gamma_multiply(opacity),
        );
        let button = Rect::from_min_size(
            pos2(
                center - REVERT_BUTTON_SIZE / CENTER_DIVISOR,
                revert_button_top(range, gutter.rect.y_range()),
            ),
            Vec2::splat(REVERT_BUTTON_SIZE),
        );
        let label = match item.action {
            RevertAction::Block(_) => REVERT_BLOCK_LABEL,
            RevertAction::Selection(_) => REVERT_SELECTION_LABEL,
        };
        let response = ui
            .interact(button, gutter.id.with(("item", index)), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
        if response.hovered() {
            painter.rect_filled(
                button,
                0.0,
                request.colors.toolbar_hover.gamma_multiply(opacity),
            );
        }
        painter.text(
            button.center(),
            Align2::CENTER_CENTER,
            gutter.icon,
            font.clone(),
            request.colors.foreground.gamma_multiply(opacity),
        );
        if response.on_hover_text(label).clicked() {
            pressed = Some(index);
        }
    }
    if column.clicked() || pressed.is_some() {
        gutter.output.response.request_focus();
    }
    let Some(index) = pressed else {
        return Ok(None);
    };
    revert_edits(store, documents, &items[index].action)
}

fn lane_press(
    ui: &Ui,
    output: &EditorOutput,
    ranges: &[RangeInclusive<u32>],
    has_folding: bool,
) -> Option<RangeInclusive<u32>> {
    let range_of = |line: u32| ranges.iter().find(|range| range.contains(&line)).cloned();
    let line = lane_line(
        ui,
        (&output.geometry, &output.response),
        has_folding,
        true,
        |line| range_of(line).is_some(),
    )?;
    range_of(line)
}

/// The 1-based document line whose gutter lane (line decorations column) the primary pointer
/// pressed this frame, among the lines `accepts` takes; with `pointer` the hovered lane of such a
/// line shows the pointing hand.
pub fn lane_line(
    ui: &Ui,
    (geometry, response): (&EditorGeometry, &egui::Response),
    has_folding: bool,
    pointer: bool,
    accepts: impl Fn(u32) -> bool,
) -> Option<u32> {
    let column = crate::editor_gutter::lane_column(geometry.gutter_rect, has_folding);
    let line_at = |position: egui::Pos2| {
        if !column.contains(position.x) || !geometry.gutter_rect.contains(position) {
            return None;
        }
        let row = geometry.rows.iter().find(|row| {
            (row.origin.y..row.origin.y + geometry.line_height).contains(&position.y)
        })?;
        let line = row.segment.line as u32 + 1;
        accepts(line).then_some(line)
    };
    if pointer
        && response.hovered()
        && let Some(position) = ui.input(|input| input.pointer.hover_pos())
        && line_at(position).is_some()
    {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let pressed = ui.input(|input| {
        input.events.iter().find_map(|event| match event {
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                ..
            } => Some(*pos),
            _ => None,
        })
    })?;
    if !response.hovered() {
        return None;
    }
    line_at(pressed)
}

/// Draws a two-sided diff over the original and modified views: side by side with filler bands
/// above `INLINE_BREAKPOINT` when asked, otherwise the modified side with the removed lines in
/// bands; both sides scroll together, the modified gutter can offer hunk stage lanes, and long
/// unchanged regions can collapse behind bars.
pub fn show(
    ui: &mut Ui,
    store: &mut EditorStore,
    editor: &NativeEditor,
    request: Request<'_>,
    tokens: &mut dyn Tokens,
) -> Result<Output, EditorError> {
    let Ok(output) = show_staged::<Infallible>(ui, store, editor, request, tokens, None)?;
    Ok(output)
}

/// Draws like [`show`] with each part of its paint stage, the layout and overview column, each
/// side editor's paint stage and the chrome over the sides, joined to the error boundary
/// `boundary` of the host's region instance as [`crate::error_boundary::catch_outside`] runs it.
/// Each side editor's input edits `store` before its paint, and the chrome's reveals, scrolls and
/// clipboard apply only once every part finished. `None` means the boundary shows its fallback or
/// failed in this pass: the host draws the fallback and drops the pass's output, and the diff
/// forgets its collapsed regions, compare, lightbulb, drags and both side editors' widget state,
/// so a retry mounts it anew over documents that keep their texts and edits.
pub fn show_bounded(
    ui: &mut Ui,
    store: &mut EditorStore,
    editor: &NativeEditor,
    request: Request<'_>,
    tokens: &mut dyn Tokens,
    boundary: (Region, Id),
) -> Result<Option<Output>, EditorError> {
    let views = [request.original, request.modified];
    if !crate::error_boundary::is_fallback_shown(ui.ctx(), boundary)
        && let Ok(output) = show_staged(ui, store, editor, request, tokens, Some((boundary, ())))?
    {
        return Ok(Some(output));
    }
    forget(ui, views);
    Ok(None)
}

/// What a diff's layout part computes for its side editors and its chrome.
struct Prepared<'r> {
    is_side_by_side: bool,
    overview: Rect,
    rect: Rect,
    line_height: f32,
    presentation: EditorPresentation,
    original_presentation: EditorPresentation,
    modified_presentation: EditorPresentation,
    state: State,
    overview_response: egui::Response,
    removed_ranges: Vec<Range<usize>>,
    inserted_ranges: Vec<Range<usize>>,
    moves: &'r [MovedText],
    ranges: Vec<RangeInclusive<u32>>,
    original_document: DocumentId,
    modified_document: DocumentId,
    regions: Vec<UnchangedRegion>,
    is_flushed: bool,
    reveals: Vec<Reveal>,
    collapsed: Vec<Collapsed>,
    folded_back: Vec<(usize, UnchangedRegion)>,
    original_collapse: Collapse,
    modified_collapse: Collapse,
    original_snapshot: DocumentSnapshot,
    breadcrumbs: Vec<Vec<Breadcrumb>>,
    original_changes: TextChanges,
    modified_changes: TextChanges,
    removed_lines: Vec<Range<usize>>,
    inserted_lines: Vec<Range<usize>>,
    modified_items: Vec<(Range<usize>, DecorationKind)>,
    revert_width: f32,
    modified_hidden: Vec<Range<usize>>,
}

fn show_staged<'r, Skipped: Copy>(
    ui: &mut Ui,
    store: &mut EditorStore,
    editor: &NativeEditor,
    mut request: Request<'r>,
    tokens: &mut dyn Tokens,
    joined: Joined<Skipped>,
) -> Result<Result<Output, Skipped>, EditorError> {
    let find = request.find.take();
    let rect = ui.available_rect_before_wrap();
    ui.allocate_rect(rect, Sense::hover());
    let memory = memory_id(request.modified);
    let prepared = part(
        ui,
        joined,
        #[cfg(any(test, feature = "inspection"))]
        LAYOUT_PAINT_POINT,
        || -> Result<Prepared<'r>, EditorError> {
            let is_side_by_side = is_side_by_side(request.side_by_side, rect.width());
            let overview = Rect::from_min_max(
                pos2(
                    (rect.right() - OVERVIEW_TOTAL_WIDTH).max(rect.left()),
                    rect.top(),
                ),
                rect.max,
            );
            let rect = Rect::from_min_max(rect.min, pos2(overview.left(), rect.bottom()));
            let line_height = editor.appearance.line_height;
            let mut presentation = request.presentation.clone();
            presentation.options.folding = false;
            presentation.options.minimap = false;
            presentation.options.gutter.line_numbers_min_chars = LINE_NUMBERS_MIN_CHARS;
            presentation.options.sticky_scroll = !request.hide_unchanged;
            let [mut original_presentation, modified_presentation] =
                request.sticky_models.clone().map(|model| {
                    let mut side = presentation.clone();
                    side.options.sticky_model = model;
                    side
                });
            original_presentation.options.gutter.glyph_margin = true;
            let mut state = ui
                .ctx()
                .data(|data| data.get_temp::<State>(memory))
                .unwrap_or_default();
            ui.painter()
                .rect_filled(overview, 0.0, request.colors.overview_background);
            let overview_response =
                ui.interact(overview, memory.with("overview"), Sense::click_and_drag());
            let [removed_ranges, inserted_ranges] =
                [true, false].map(|is_original| changed_ranges(request.hunks, is_original));
            let moves = if request.show_moves && is_side_by_side {
                request.moves
            } else {
                &[]
            };
            let ranges = if request.stage_lanes {
                stage_ranges(request.hunks)
            } else {
                Vec::new()
            };
            let stage_items = ranges.iter().map(|range| {
                (
                    *range.start() as usize - 1..*range.end() as usize,
                    DecorationKind::Lane {
                        mark: LaneMark::Bar,
                        color: rgba(request.colors.stage),
                    },
                )
            });
            let original_document = store
                .views()
                .get(request.original)
                .ok_or(EditorError::NotFound)?
                .document;
            let modified_document = store
                .views()
                .get(request.modified)
                .ok_or(EditorError::NotFound)?
                .document;
            let regions = if request.hide_unchanged {
                let original_lines = store
                    .documents()
                    .snapshot(original_document)?
                    .rope
                    .len_lines() as u32;
                let modified_lines = store
                    .documents()
                    .snapshot(modified_document)?
                    .rope
                    .len_lines() as u32;
                visible_regions(
                    unchanged_regions(request.hunks, original_lines, modified_lines),
                    modified_lines,
                )
            } else {
                Vec::new()
            };
            let revisions = (
                store.documents().snapshot(original_document)?.revision,
                store.documents().snapshot(modified_document)?.revision,
            );
            let is_flushed = state.revisions != Some(revisions);
            if is_flushed {
                state.reveals.clear();
                state.revisions = Some(revisions);
                state.compare = None;
                state.lightbulb = None;
            }
            state.compare = state.compare.filter(|index| *index < moves.len());
            let reveals = regions
                .iter()
                .map(|region| {
                    state
                        .reveals
                        .iter()
                        .find(|(known, _)| known == region)
                        .map_or_else(Reveal::default, |(_, reveal)| *reveal)
                })
                .collect::<Vec<_>>();
            let dragged = state.dragging.map(|drag| drag.region);
            let collapsed = regions
                .iter()
                .zip(&reveals)
                .enumerate()
                .filter_map(|(index, (region, reveal))| {
                    let hidden = region.hidden(*reveal);
                    (hidden.count > 0 || dragged == Some(*region))
                        .then_some(Collapsed { index, hidden })
                })
                .collect::<Vec<_>>();
            let folded_back = regions
                .iter()
                .zip(&reveals)
                .enumerate()
                .filter(|(_, (region, reveal))| {
                    reveal.top + reveal.bottom == region.line_count && dragged != Some(**region)
                })
                .map(|(index, (region, _))| (index, *region))
                .collect::<Vec<_>>();
            let [original_collapse, mut modified_collapse] = [true, false]
                .map(|is_original| collapse(&regions, &collapsed, is_original, request.colors));
            let original_snapshot = store.documents().snapshot(original_document)?;
            let modified_snapshot = store.documents().snapshot(modified_document)?;
            let breadcrumbs = regions
                .iter()
                .zip(&reveals)
                .map(|(region, reveal)| {
                    breadcrumbs(request.outline, &modified_snapshot, region.hidden(*reveal))
                })
                .collect::<Vec<_>>();
            let compared = state.compare.and_then(|index| moves.get(index));
            let (original_changes, mut modified_changes, removed_lines, inserted_lines) =
                match compared {
                    Some(moved) => (
                        compare_changes(
                            &original_snapshot,
                            &moved.changes,
                            true,
                            request.colors.removed_text,
                        ),
                        compare_changes(
                            &modified_snapshot,
                            &moved.changes,
                            false,
                            request.colors.inserted_text,
                        ),
                        compare_lines(&moved.changes, true),
                        compare_lines(&moved.changes, false),
                    ),
                    None => (
                        text_changes(
                            &original_snapshot,
                            request.hunks,
                            request.inner,
                            true,
                            request.colors.removed_text,
                        ),
                        text_changes(
                            &modified_snapshot,
                            request.hunks,
                            request.inner,
                            false,
                            request.colors.inserted_text,
                        ),
                        removed_ranges.clone(),
                        inserted_ranges.clone(),
                    ),
                };
            let inserted_items = inserted_lines.iter().map(|lines| {
                (
                    lines.clone(),
                    DecorationKind::LineBackground(rgba(request.colors.inserted_line)),
                )
            });
            let modified_items = inserted_items
                .chain(std::mem::take(&mut modified_changes.whole_lines))
                .chain(stage_items)
                .chain(std::mem::take(&mut modified_collapse.backgrounds))
                .collect::<Vec<_>>();
            let revert_width = if request.modified_writable {
                REVERT_GUTTER_WIDTH
            } else {
                0.0
            };
            let modified_hidden = modified_collapse.hidden_lines.clone();
            Ok(Prepared {
                is_side_by_side,
                overview,
                rect,
                line_height,
                presentation,
                original_presentation,
                modified_presentation,
                state,
                overview_response,
                removed_ranges,
                inserted_ranges,
                moves,
                ranges,
                original_document,
                modified_document,
                regions,
                is_flushed,
                reveals,
                collapsed,
                folded_back,
                original_collapse,
                modified_collapse,
                original_snapshot,
                breadcrumbs,
                original_changes,
                modified_changes,
                removed_lines,
                inserted_lines,
                modified_items,
                revert_width,
                modified_hidden,
            })
        },
    );
    let Prepared {
        is_side_by_side,
        overview,
        rect,
        line_height,
        presentation,
        original_presentation,
        modified_presentation,
        mut state,
        overview_response,
        removed_ranges,
        inserted_ranges,
        moves,
        ranges,
        original_document,
        modified_document,
        regions,
        is_flushed,
        mut reveals,
        collapsed,
        folded_back,
        original_collapse,
        modified_collapse,
        original_snapshot,
        breadcrumbs,
        original_changes,
        modified_changes,
        removed_lines,
        inserted_lines,
        modified_items,
        revert_width,
        modified_hidden,
    } = match prepared {
        Ok(prepared) => prepared?,
        Err(skipped) => return Ok(Err(skipped)),
    };
    let mut pressed = None;
    if !is_side_by_side {
        let layout = part(
            ui,
            joined,
            #[cfg(any(test, feature = "inspection"))]
            LAYOUT_PAINT_POINT,
            || -> Result<_, EditorError> {
                let zones = inline_zones(request.hunks, line_height);
                let modified_zones = zones
                    .iter()
                    .map(|(zone, _)| *zone)
                    .chain(modified_collapse.bars)
                    .collect::<Vec<_>>();
                let original_lines = store
                    .documents()
                    .snapshot(original_document)?
                    .rope
                    .len_lines();
                let numbers_width = crate::editor_gutter::Gutter::measure(
                    ui.painter(),
                    original_lines,
                    &editor.appearance,
                    false,
                    presentation.options.gutter,
                )
                .line_numbers_width()
                .max(ORIGINAL_GUTTER_MIN);
                let revert_gutter_rect =
                    Rect::from_min_max(rect.min, pos2(rect.left() + revert_width, rect.bottom()));
                let column = Rect::from_min_max(
                    pos2(revert_gutter_rect.right(), rect.top()),
                    pos2(revert_gutter_rect.right() + numbers_width, rect.bottom()),
                );
                Ok((zones, modified_zones, revert_gutter_rect, column))
            },
        );
        let (zones, mut modified_zones, revert_gutter_rect, column) = match layout {
            Ok(layout) => layout?,
            Err(skipped) => return Ok(Err(skipped)),
        };
        let modified_rect = Rect::from_min_max(pos2(column.right(), rect.top()), rect.max);
        let finding = find.map(|find| {
            let place = Place {
                view: request.modified,
                rect: modified_rect,
                salt: SIDE_SALT[1],
                options: &modified_presentation.options,
                is_active: true,
            };
            Finding::begin(ui, store, editor, find, [None, Some(place)], tokens, joined)
        });
        let mut finding = match finding.transpose()?.transpose() {
            Ok(finding) => finding,
            Err(skipped) => return Ok(Err(skipped)),
        };
        let shown = show_side(
            ui,
            store,
            editor,
            Side {
                view: request.modified,
                rect: modified_rect,
                zones: modified_zones.clone(),
                hidden_lines: modified_collapse.hidden_lines,
                decorations: modified_items,
                text_decorations: modified_changes.decorations,
                line_end_fills: modified_changes.fills,
                overview_lines: inserted_ranges,
                presentation: modified_presentation,
                salt: SIDE_SALT[1],
            },
            tokens,
            joined,
            (&mut state.messages, finding.as_mut()),
        )?;
        let mut modified = match shown {
            Ok(modified) => modified,
            Err(skipped) => return Ok(Err(skipped)),
        };
        modified_zones.extend(finding.as_ref().and_then(|finding| finding.band));
        let original_tokens = tokens.tokens(store, original_document);
        let chrome = part(
            ui,
            joined,
            #[cfg(any(test, feature = "inspection"))]
            CHROME_PAINT_POINT,
            || -> Result<_, EditorError> {
                let mut effects = Effects::default();
                paint_empty_changes(
                    ui,
                    &modified,
                    &modified_changes.empty,
                    request.colors.inserted_text,
                    0.0,
                );
                paint_indicators(
                    ui,
                    &modified,
                    &inserted_lines,
                    INSERT_CODICON,
                    request.colors,
                    presentation.options.folding,
                );
                paint_removed_lines(
                    ui,
                    store,
                    editor,
                    &modified,
                    RemovedLines {
                        original: original_document,
                        zones: &zones,
                        changes: &original_changes,
                        has_folding: presentation.options.folding,
                    },
                    request.colors,
                    original_tokens.as_ref(),
                )?;
                paint_original_numbers(
                    ui,
                    editor,
                    column,
                    &modified,
                    &zones,
                    request.hunks,
                    request.colors,
                );
                let band_revert = removed_band_menu(
                    ui,
                    store,
                    RemovedBands {
                        id: memory.with(SIDE_SALT[1]),
                        output: &modified,
                        count: zones.len(),
                    },
                    &mut state.lightbulb,
                    &request,
                    [original_document, modified_document],
                    &mut effects,
                )?;
                pressed = pressed.or(press_bars(
                    ui,
                    memory.with(SIDE_SALT[1]),
                    &modified,
                    zones.len(),
                    &Bars {
                        regions: &regions,
                        collapsed: &collapsed,
                        reveals: &reveals,
                        breadcrumbs: &breadcrumbs,
                        dragging: state.dragging,
                        colors: request.colors,
                    },
                ));
                if let Some(index) = fold_glyphs(
                    ui,
                    memory.with(SIDE_SALT[1]),
                    &modified,
                    crate::editor_gutter::lane_column(
                        modified.geometry.gutter_rect,
                        presentation.options.folding,
                    ),
                    folded_back
                        .iter()
                        .map(|(index, region)| (*index, region.modified_start)),
                    request.colors.foreground,
                ) {
                    pressed = Some((index, BarPress::Collapse));
                }
                let scroll_delta = settle_bars(
                    ui,
                    &regions,
                    &mut reveals,
                    pressed,
                    &mut state.dragging,
                    line_height,
                );
                state.known_selections[0] = None;
                reveal_selections(
                    store,
                    Selections {
                        view: request.modified,
                        output: Some(&modified),
                        is_original: false,
                        is_flushed,
                        regions: &regions,
                    },
                    &mut state.known_selections[1],
                    &mut reveals,
                    &mut effects,
                )?;
                let removed_offsets = modified
                    .extra_zones
                    .iter()
                    .take(zones.len())
                    .flatten()
                    .map(|zone| {
                        let top =
                            zone.top() - modified.geometry.rect.top() + modified.geometry.scroll.y;
                        top..top + zone.height()
                    })
                    .collect::<Vec<_>>();
                let overview_scroll = overview_ruler(
                    ui,
                    Ruler {
                        column: overview,
                        response: &overview_response,
                        original: &removed_offsets,
                        original_height: modified.content_height,
                        modified: &modified,
                    },
                    &mut state.overview_drag,
                    request.colors,
                );
                let scroll_delta = scroll_delta
                    + overview_scroll.map_or(0.0, |scroll| scroll - modified.geometry.scroll.y);
                if scroll_delta != 0.0 {
                    effects.store.push(Effect::ScrollBy {
                        view: request.modified,
                        delta: scroll_delta,
                    });
                }
                let revert = if request.modified_writable {
                    revert_gutter(
                        ui,
                        store,
                        RevertGutter {
                            id: memory.with("revert"),
                            rect: revert_gutter_rect,
                            output: &modified,
                            zones: &modified_zones,
                            hidden: &modified_hidden,
                            icon: REVERT_INLINE_CODICON,
                            background: editor.appearance.background,
                        },
                        &request,
                        [original_document, modified_document],
                        &mut effects,
                    )?
                } else {
                    None
                }
                .or(band_revert);
                state.reveals = regions.into_iter().zip(reveals).collect();
                let lane_press = lane_press(ui, &modified, &ranges, presentation.options.folding);
                show_messages(
                    ui,
                    store,
                    &mut state.messages,
                    [None, Some((request.modified, &modified))],
                    request.colors.message,
                );
                Ok((effects, revert, lane_press))
            },
        );
        let (effects, revert, lane_press) = match chrome {
            Ok(chrome) => chrome?,
            Err(skipped) => return Ok(Err(skipped)),
        };
        apply_side_writes(ui, store, [None, Some(&mut modified)])?;
        effects.apply(ui, store)?;
        let is_find_focused = finding
            .as_ref()
            .is_some_and(|finding| finding.is_focused(request.modified));
        if let Some(finding) = finding {
            finding.finish(store, [None, Some((request.modified, &modified))])?;
        }
        state.scroll = None;
        ui.ctx().data_mut(|data| data.insert_temp(memory, state));
        return Ok(Ok(Output {
            is_side_by_side,
            lane_press,
            original: None,
            modified,
            is_find_focused,
            sash: None,
            revert_gutter: request.modified_writable.then_some(revert_gutter_rect),
            revert,
        }));
    }
    let layout = part(
        ui,
        joined,
        #[cfg(any(test, feature = "inspection"))]
        LAYOUT_PAINT_POINT,
        || {
            let split_x = rect.left() + original_width(state.split, rect.width());
            let revert_gutter_rect = Rect::from_min_max(
                pos2(split_x - revert_width, rect.top()),
                pos2(split_x, rect.bottom()),
            );
            let move_lines_width = if moves.is_empty() {
                0.0
            } else {
                state.move_lines_width
            };
            let original_rect = Rect::from_min_max(
                rect.min,
                pos2(revert_gutter_rect.left() - move_lines_width, rect.bottom()),
            );
            let modified_rect =
                Rect::from_min_max(pos2(split_x + BORDER_WIDTH, rect.top()), rect.max);
            let (original_fillers, modified_fillers) = aligned_fillers(
                request.hunks,
                request.inner,
                &|line| max_column(&original_snapshot, line),
                line_height,
                [&move_bands(moves, true), &move_bands(moves, false)],
            );
            let removed_items = removed_lines
                .iter()
                .map(|lines| {
                    (
                        lines.clone(),
                        DecorationKind::LineBackground(rgba(request.colors.removed_line)),
                    )
                })
                .chain(original_changes.whole_lines)
                .chain(original_collapse.backgrounds)
                .collect::<Vec<_>>();
            let filler_counts = [original_fillers.len(), modified_fillers.len()];
            let first_move_zones = filler_counts.map(|fillers| fillers + collapsed.len());
            let modified_zones = modified_fillers
                .into_iter()
                .chain(modified_collapse.bars)
                .chain(move_zones(moves, false))
                .collect::<Vec<_>>();
            let original_zones = original_fillers
                .into_iter()
                .chain(original_collapse.bars)
                .chain(move_zones(moves, true))
                .collect::<Vec<_>>();
            let original_hidden = original_collapse.hidden_lines.clone();
            (
                revert_gutter_rect,
                split_x,
                [original_rect, modified_rect],
                filler_counts,
                first_move_zones,
                [original_zones, modified_zones],
                original_hidden,
                removed_items,
            )
        },
    );
    let (
        revert_gutter_rect,
        split_x,
        [original_rect, modified_rect],
        filler_counts,
        first_move_zones,
        [mut original_zones, mut modified_zones],
        original_hidden,
        removed_items,
    ) = match layout {
        Ok(layout) => layout,
        Err(skipped) => return Ok(Err(skipped)),
    };
    let finding = find.map(|find| {
        let places = [
            Place {
                view: request.original,
                rect: original_rect,
                salt: SIDE_SALT[0],
                options: &original_presentation.options,
                is_active: state.focus_original,
            },
            Place {
                view: request.modified,
                rect: modified_rect,
                salt: SIDE_SALT[1],
                options: &modified_presentation.options,
                is_active: !state.focus_original,
            },
        ];
        Finding::begin(ui, store, editor, find, places.map(Some), tokens, joined)
    });
    let mut finding = match finding.transpose()?.transpose() {
        Ok(finding) => finding,
        Err(skipped) => return Ok(Err(skipped)),
    };
    let shown = show_side(
        ui,
        store,
        editor,
        Side {
            view: request.original,
            rect: original_rect,
            zones: original_zones.clone(),
            hidden_lines: original_collapse.hidden_lines,
            decorations: removed_items,
            text_decorations: original_changes.decorations,
            line_end_fills: original_changes.fills,
            overview_lines: removed_ranges,
            presentation: original_presentation,
            salt: SIDE_SALT[0],
        },
        tokens,
        joined,
        (&mut state.messages, finding.as_mut()),
    )?;
    let mut original = match shown {
        Ok(original) => original,
        Err(skipped) => return Ok(Err(skipped)),
    };
    let shown = show_side(
        ui,
        store,
        editor,
        Side {
            view: request.modified,
            rect: modified_rect,
            zones: modified_zones.clone(),
            hidden_lines: modified_collapse.hidden_lines,
            decorations: modified_items,
            text_decorations: modified_changes.decorations,
            line_end_fills: modified_changes.fills,
            overview_lines: inserted_ranges,
            presentation: modified_presentation,
            salt: SIDE_SALT[1],
        },
        tokens,
        joined,
        (&mut state.messages, finding.as_mut()),
    )?;
    let mut modified = match shown {
        Ok(modified) => modified,
        Err(skipped) => return Ok(Err(skipped)),
    };
    if let Some(band) = finding.as_ref().and_then(|finding| finding.band) {
        original_zones.push(band);
        modified_zones.push(band);
    }
    let [is_original_find_focused, is_modified_find_focused] = [request.original, request.modified]
        .map(|view| {
            finding
                .as_ref()
                .is_some_and(|finding| finding.is_focused(view))
        });
    let chrome = part(
        ui,
        joined,
        #[cfg(any(test, feature = "inspection"))]
        CHROME_PAINT_POINT,
        || -> Result<_, EditorError> {
            let mut effects = Effects::default();
            for (output, empty, color, shift, lines, icon) in [
                (
                    &original,
                    &original_changes.empty,
                    request.colors.removed_text,
                    EMPTY_DELETE_SHIFT,
                    &removed_lines,
                    REMOVE_CODICON,
                ),
                (
                    &modified,
                    &modified_changes.empty,
                    request.colors.inserted_text,
                    0.0,
                    &inserted_lines,
                    INSERT_CODICON,
                ),
            ] {
                paint_empty_changes(ui, output, empty, color, shift);
                paint_indicators(
                    ui,
                    output,
                    lines,
                    icon,
                    request.colors,
                    presentation.options.folding,
                );
            }
            for ((output, side_rect), fillers) in
                [(&original, original_rect), (&modified, modified_rect)]
                    .into_iter()
                    .zip(filler_counts)
            {
                for zone in output.extra_zones.iter().take(fillers).flatten() {
                    paint_diagonal_fill(ui, side_rect, *zone, request.colors.diagonal_fill);
                }
            }
            for ((output, salt), fillers) in [(&original, SIDE_SALT[0]), (&modified, SIDE_SALT[1])]
                .into_iter()
                .zip(filler_counts)
            {
                pressed = pressed.or(press_bars(
                    ui,
                    memory.with(salt),
                    output,
                    fillers,
                    &Bars {
                        regions: &regions,
                        collapsed: &collapsed,
                        reveals: &reveals,
                        breadcrumbs: &breadcrumbs,
                        dragging: state.dragging,
                        colors: request.colors,
                    },
                ));
            }
            let glyph_margin = egui::Rangef::new(
                original.geometry.gutter_rect.left(),
                original.geometry.gutter_rect.left() + line_height,
            );
            if let Some(index) = fold_glyphs(
                ui,
                memory.with(SIDE_SALT[0]),
                &original,
                glyph_margin,
                folded_back
                    .iter()
                    .map(|(index, region)| (*index, region.original_start)),
                request.colors.foreground,
            ) {
                pressed = Some((index, BarPress::Collapse));
            }
            let scroll_delta = settle_bars(
                ui,
                &regions,
                &mut reveals,
                pressed,
                &mut state.dragging,
                line_height,
            );
            for (index, (view, output, is_original)) in [
                (request.original, &original, true),
                (request.modified, &modified, false),
            ]
            .into_iter()
            .enumerate()
            {
                reveal_selections(
                    store,
                    Selections {
                        view,
                        output: Some(output),
                        is_original,
                        is_flushed,
                        regions: &regions,
                    },
                    &mut state.known_selections[index],
                    &mut reveals,
                    &mut effects,
                )?;
            }
            state.reveals = regions.into_iter().zip(reveals).collect();
            let overview_scroll = overview_ruler(
                ui,
                Ruler {
                    column: overview,
                    response: &overview_response,
                    original: &original.overview_offsets,
                    original_height: original.content_height,
                    modified: &modified,
                },
                &mut state.overview_drag,
                request.colors,
            );
            if original.response.has_focus() || is_original_find_focused {
                state.focus_original = true;
            } else if modified.response.has_focus() || is_modified_find_focused {
                state.focus_original = false;
            }
            let focused_view = |focus_original: bool| {
                if focus_original {
                    (&original, request.original)
                } else {
                    (&modified, request.modified)
                }
            };
            let focused_line = |focus_original: bool| {
                let (output, view) = focused_view(focus_original);
                cursor_line(store, output, view)
            };
            let cursor = (state.focus_original, focused_line(state.focus_original)?);
            let active = active_move(moves, cursor);
            if state.cursor != Some(cursor) {
                if state.compare != active {
                    state.compare = None;
                    ui.ctx().request_repaint();
                }
                state.cursor = Some(cursor);
            }
            let move_sides = [
                MoveSide {
                    output: &original,
                    zones: &original_zones,
                    hidden: &original_hidden,
                    first_zone: first_move_zones[0],
                    is_original: true,
                },
                MoveSide {
                    output: &modified,
                    zones: &modified_zones,
                    hidden: &modified_hidden,
                    first_zone: first_move_zones[1],
                    is_original: false,
                },
            ];
            for side in &move_sides {
                let salt = SIDE_SALT[usize::from(!side.is_original)];
                if let Some(index) = paint_move_side(
                    ui,
                    memory.with(salt),
                    side,
                    moves,
                    [active, state.compare],
                    request.colors,
                ) {
                    state.compare = (state.compare != Some(index)).then_some(index);
                    side.output.response.request_focus();
                    state.focus_original = side.is_original;
                    state.cursor = Some((side.is_original, focused_line(side.is_original)?));
                    ui.ctx().request_repaint();
                }
            }
            let lines_width = paint_move_lines(
                ui,
                [&move_sides[0], &move_sides[1]],
                moves,
                active,
                editor.appearance.background,
            );
            if lines_width != state.move_lines_width {
                state.move_lines_width = lines_width;
                ui.ctx().request_repaint();
            }
            let revert = if request.modified_writable {
                revert_gutter(
                    ui,
                    store,
                    RevertGutter {
                        id: memory.with("revert"),
                        rect: revert_gutter_rect,
                        output: &modified,
                        zones: &modified_zones,
                        hidden: &modified_hidden,
                        icon: REVERT_SIDE_BY_SIDE_CODICON,
                        background: editor.appearance.background,
                    },
                    &request,
                    [original_document, modified_document],
                    &mut effects,
                )?
            } else {
                None
            };
            let shadow_painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
            paint_editor_shadow(
                &shadow_painter,
                [split_x, split_x - EDITOR_SHADOW_WIDTH],
                rect.y_range(),
                request.colors.editor_shadow,
            );
            if original_rect.right() < split_x {
                paint_editor_shadow(
                    &shadow_painter,
                    [
                        original_rect.right(),
                        (original_rect.right() + EDITOR_SHADOW_WIDTH).min(split_x),
                    ],
                    rect.y_range(),
                    request.colors.editor_shadow,
                );
            }
            ui.painter().rect_filled(
                Rect::from_min_max(
                    pos2(split_x, rect.top()),
                    pos2(split_x + BORDER_WIDTH, rect.bottom()),
                ),
                0.0,
                request.colors.border,
            );
            let sash = Rect::from_center_size(
                pos2(split_x, rect.center().y),
                vec2(sash::SIZE, rect.height()),
            );
            let sash_color = request.colors.focus_border;
            drag_split(
                ui,
                memory.with("sash"),
                sash,
                rect,
                0.0,
                &mut state.split,
                sash_color,
            );
            if request.modified_writable {
                let revert_sash = Rect::from_center_size(
                    pos2(revert_gutter_rect.left(), rect.center().y),
                    vec2(sash::SIZE, rect.height()),
                );
                drag_split(
                    ui,
                    memory.with("revert-sash"),
                    revert_sash,
                    rect,
                    revert_width,
                    &mut state.split,
                    sash_color,
                );
            }
            let [original_scroll, modified_scroll] =
                [&original, &modified].map(|output| output.geometry.scroll);
            let synced = match state.scroll {
                Some(last) if modified_scroll != last => modified_scroll,
                Some(last) if original_scroll != last => original_scroll,
                _ => modified_scroll,
            };
            let target = vec2(synced.x, overview_scroll.unwrap_or(synced.y) + scroll_delta);
            for (view, scroll) in [
                (request.original, original_scroll),
                (request.modified, modified_scroll),
            ] {
                if scroll != target {
                    effects.store.push(Effect::ScrollTo {
                        view,
                        scroll: ScrollPosition {
                            x: target.x,
                            y: target.y,
                        },
                    });
                    ui.ctx().request_repaint();
                }
            }
            state.scroll = Some(target);
            let lane_press = lane_press(ui, &modified, &ranges, presentation.options.folding);
            show_messages(
                ui,
                store,
                &mut state.messages,
                [
                    Some((request.original, &original)),
                    Some((request.modified, &modified)),
                ],
                request.colors.message,
            );
            Ok((effects, revert, lane_press, sash))
        },
    );
    let (effects, revert, lane_press, sash) = match chrome {
        Ok(chrome) => chrome?,
        Err(skipped) => return Ok(Err(skipped)),
    };
    apply_side_writes(ui, store, [Some(&mut original), Some(&mut modified)])?;
    effects.apply(ui, store)?;
    if let Some(finding) = finding {
        finding.finish(
            store,
            [
                Some((request.original, &original)),
                Some((request.modified, &modified)),
            ],
        )?;
    }
    ui.ctx().data_mut(|data| data.insert_temp(memory, state));
    Ok(Ok(Output {
        is_side_by_side,
        lane_press,
        original: Some(original),
        modified,
        is_find_focused: is_original_find_focused || is_modified_find_focused,
        sash: Some(sash),
        revert_gutter: request.modified_writable.then_some(revert_gutter_rect),
        revert,
    }))
}

fn original_width(split: f32, width: f32) -> f32 {
    if width <= 2.0 * MIN_SIDE_WIDTH {
        return (width * DEFAULT_SPLIT).floor();
    }
    (width * split)
        .floor()
        .clamp(MIN_SIDE_WIDTH, width - MIN_SIDE_WIDTH)
}

/// A split sash (monaco `DiffEditorSash`); dragging it puts the split at the pointer plus
/// `offset`, the gutter sash's distance from the split, and a double click puts it back in the
/// middle. Hovered or dragged it shows `color`.
fn drag_split(
    ui: &Ui,
    id: Id,
    rect: Rect,
    bounds: Rect,
    offset: f32,
    split: &mut f32,
    color: Color32,
) {
    let response = ui
        .interact(rect, id, Sense::click_and_drag())
        .on_hover_cursor(if ui.ctx().os().is_mac() {
            CursorIcon::ResizeColumn
        } else {
            CursorIcon::ResizeHorizontal
        });
    let is_moved = ui.input(|input| input.pointer.delta().x != 0.0);
    if response.double_clicked() {
        *split = DEFAULT_SPLIT;
        ui.ctx().request_repaint();
    } else if response.is_pointer_button_down_on()
        && is_moved
        && let Some(position) = response.interact_pointer_pos()
        && bounds.width() > 0.0
    {
        *split = (position.x + offset - bounds.left()) / bounds.width();
        ui.ctx().request_repaint();
    }
    sash::paint(ui.painter(), rect, color, sash::opacity(&response));
}

/// The overview ruler's inputs once both editors are shown.
struct Ruler<'a> {
    column: Rect,
    response: &'a egui::Response,
    original: &'a [Range<f32>],
    original_height: f32,
    modified: &'a EditorOutput,
}

/// monaco `OverviewRulerFeature`: removed ranges in the left ruler and inserted ranges in the right
/// one, each projected on its editor's scroll height, under the modified editor's viewport. A
/// press beside the viewport centers it on the pointer and a drag moves it like the modified
/// editor's scrollbar slider (`delegateVerticalScrollbarPointerDown`), and the wheel scrolls the
/// modified editor (`delegateScrollFromMouseWheelEvent`); returns the modified editor's new
/// scroll top.
fn overview_ruler(
    ui: &Ui,
    ruler: Ruler<'_>,
    drag: &mut Option<OverviewDrag>,
    colors: Colors,
) -> Option<f32> {
    let painter = ui
        .painter()
        .with_clip_rect(ruler.column.intersect(ui.clip_rect()));
    for (index, (offsets, content_height, color)) in [
        (
            ruler.original,
            ruler.original_height,
            colors.removed_overview,
        ),
        (
            ruler.modified.overview_offsets.as_slice(),
            ruler.modified.content_height,
            colors.inserted_overview,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let left = ruler.column.left() + index as f32 * OVERVIEW_WIDTH;
        crate::editor_overview::paint_zones(
            &painter,
            Rect::from_x_y_ranges(left..=left + OVERVIEW_WIDTH, ruler.column.y_range()),
            offsets,
            content_height,
            OVERVIEW_MIN_ZONE_HEIGHT,
            color,
        );
    }
    let geometry = &ruler.modified.geometry;
    let slider = Slider::new(
        geometry.rect.height(),
        ruler.modified.content_height,
        geometry.scroll.y,
    );
    let wheel = if ruler.response.hovered() {
        ui.input_mut(|input| input.take_scroll_delta_immediate()).y
    } else {
        0.0
    };
    let scroll = drag_overview(ui, ruler.response, ruler.column, slider, drag)
        .or_else(|| (wheel != 0.0).then(|| (geometry.scroll.y - wheel).clamp(0.0, slider.maximum)));
    let top = ruler.column.top() + slider.position;
    let viewport = Rect::from_x_y_ranges(ruler.column.x_range(), top..=top + slider.size);
    let engaged = drag.is_some()
        || ruler
            .response
            .hover_pos()
            .is_some_and(|pointer| viewport.contains(pointer));
    painter.rect_filled(
        viewport,
        0.0,
        if engaged {
            colors.viewport_hover
        } else {
            colors.viewport
        },
    );
    scroll
}

fn drag_overview(
    ui: &Ui,
    response: &egui::Response,
    column: Rect,
    slider: Slider,
    drag: &mut Option<OverviewDrag>,
) -> Option<f32> {
    let (pointer, is_down) =
        ui.input(|input| (input.pointer.latest_pos(), input.pointer.primary_down()));
    let Some(current) = *drag else {
        let is_pressed = is_down && response.is_pointer_button_down_on();
        let origin = response
            .interact_pointer_pos()
            .filter(|_| is_pressed || response.clicked())?;
        let offset = origin.y - column.top();
        let scroll = (!(slider.position..=slider.position + slider.size).contains(&offset))
            .then(|| slider.scroll_at(offset - slider.size / CENTER_DIVISOR));
        if is_pressed {
            *drag = Some(OverviewDrag {
                pointer: origin.y,
                slider: Slider {
                    position: scroll
                        .map_or(slider.position, |scroll| (scroll * slider.ratio).round()),
                    ..slider
                },
            });
        }
        ui.ctx().request_repaint();
        return scroll;
    };
    if !is_down {
        *drag = None;
        return None;
    }
    ui.ctx().request_repaint();
    pointer.map(|pointer| {
        current
            .slider
            .scroll_at(current.slider.position + pointer.y - current.pointer)
    })
}

/// The view whose selections reveal collapsed lines, and the regions they may open.
struct Selections<'a> {
    view: ViewId,
    output: Option<&'a EditorOutput>,
    is_original: bool,
    is_flushed: bool,
    regions: &'a [UnchangedRegion],
}

/// monaco `ensureOriginalLineIsVisible`/`ensureModifiedLineIsVisible` on
/// `onDidChangeCursorPosition`: when any anchor or head of the view's selections changed since
/// `last` (monaco fires on every cursor state change, not by a new content,
/// `CursorChangeReason.ContentFlush`), each selection's first and last lines that sit in a
/// collapsed region open it from the closer side, and the caret is revealed again.
fn reveal_selections(
    store: &EditorStore,
    selections: Selections<'_>,
    last: &mut Option<SelectionSet>,
    reveals: &mut [Reveal],
    effects: &mut Effects,
) -> Result<(), EditorError> {
    let (selection, document) = side_selection(store, selections.output, selections.view)?;
    let is_changed = last.as_ref().is_some_and(|known| known != selection);
    *last = Some(selection.clone());
    if !is_changed || selections.is_flushed {
        return Ok(());
    }
    let snapshot = store.documents().snapshot(document)?;
    let lines = selection
        .selections
        .iter()
        .flat_map(|selection| {
            [
                text_position(&snapshot, selection.anchor.min(selection.head)).line,
                text_position(&snapshot, selection.anchor.max(selection.head)).line,
            ]
        })
        .collect::<Vec<_>>();
    let head = selection
        .selections
        .get(selection.primary)
        .map(|selection| selection.head);
    let mut is_revealed = false;
    for line in lines {
        if let Some((index, reveal)) = selections
            .regions
            .iter()
            .zip(reveals.iter())
            .enumerate()
            .find_map(|(index, (region, reveal))| {
                region
                    .show_line(*reveal, line, selections.is_original)
                    .map(|reveal| (index, reveal))
            })
        {
            reveals[index] = reveal;
            is_revealed = true;
        }
    }
    if is_revealed && let Some(head) = head {
        effects.store.push(Effect::Reveal {
            view: selections.view,
            byte: head,
        });
    }
    Ok(())
}

/// Each moved block's zone after its first line's predecessor on one side, as aligned bands.
fn move_bands(moves: &[MovedText], is_original: bool) -> Vec<(u32, f32)> {
    let mut bands = moves
        .iter()
        .map(|moved| {
            let lines = if is_original {
                moved.original
            } else {
                moved.modified
            };
            (lines.start - 1, MOVED_BLOCK_ZONE_HEIGHT)
        })
        .collect::<Vec<_>>();
    bands.sort_by_key(|(line, _)| *line);
    bands
}

fn move_zones(moves: &[MovedText], is_original: bool) -> Vec<ExtraZone> {
    moves
        .iter()
        .map(|moved| {
            let lines = if is_original {
                moved.original
            } else {
                moved.modified
            };
            ExtraZone {
                after_line: after_line(lines.start - 1),
                height: MOVED_BLOCK_ZONE_HEIGHT,
            }
        })
        .collect()
}

/// monaco `MovedBlockOverlayWidget` caption.
fn move_caption(moved: &MovedText, is_original: bool) -> String {
    let (lines, direction) = if is_original {
        (moved.modified, "to")
    } else {
        (moved.original, "from")
    };
    let changes = if moved.changes.is_empty() {
        ""
    } else {
        " with changes"
    };
    format!(
        "Code moved{changes} {direction} line {}-{}",
        lines.start,
        lines.end_exclusive - 1
    )
}

fn scrollbar_width(geometry: &EditorGeometry) -> f32 {
    (geometry.rect.right() - geometry.content_rect.right()).max(0.0)
}

/// One side of the drawn moves.
struct MoveSide<'a> {
    output: &'a EditorOutput,
    zones: &'a [ExtraZone],
    hidden: &'a [Range<usize>],
    first_zone: usize,
    is_original: bool,
}

/// The moves' captions with a Compare toggle in their zones and their block borders on one side
/// (monaco `MovedBlockOverlayWidget`, `movedOriginal`/`movedModified` block decorations). Returns
/// the move whose Compare toggle was pressed.
fn paint_move_side(
    ui: &Ui,
    id: Id,
    side: &MoveSide<'_>,
    moves: &[MovedText],
    [active, compare]: [Option<usize>; 2],
    colors: Colors,
) -> Option<usize> {
    let geometry = &side.output.geometry;
    let painter = ui
        .painter()
        .with_clip_rect(geometry.rect.intersect(ui.clip_rect()));
    let boundaries = Boundaries::new(side.output, side.zones, side.hidden);
    let font = FontId::proportional(MOVE_LABEL_SIZE);
    let right = geometry.rect.right() - scrollbar_width(geometry) - MOVE_LABEL_MARGIN;
    let mut pressed = None;
    for (index, moved) in moves.iter().enumerate() {
        let lines = if side.is_original {
            moved.original
        } else {
            moved.modified
        };
        let color = if active == Some(index) {
            MOVE_ACTIVE_BORDER
        } else {
            MOVE_BORDER
        };
        if let Some(range) = boundaries.item(lines) {
            painter.rect_stroke(
                Rect::from_x_y_ranges(
                    geometry.content_rect.left() - MOVED_BLOCK_PADDING
                        ..=geometry.content_rect.right(),
                    range.min - MOVED_BLOCK_PADDING..=range.max + MOVED_BLOCK_PADDING,
                ),
                0.0,
                Stroke::new(MOVE_BORDER_WIDTH, color),
                egui::StrokeKind::Inside,
            );
        }
        let Some(Some(zone)) = side.output.extra_zones.get(side.first_zone + index) else {
            continue;
        };
        let top = zone.top() - MOVE_LABEL_LIFT;
        let compare_label =
            painter.layout_no_wrap(COMPARE_LABEL.into(), font.clone(), colors.foreground);
        let compare_rect = Rect::from_min_size(
            pos2(
                right - compare_label.size().x - MOVE_LABEL_PADDING * 2.0,
                top,
            ),
            compare_label.size() + Vec2::splat(MOVE_LABEL_PADDING * 2.0),
        );
        let caption = painter.layout_no_wrap(
            move_caption(moved, side.is_original),
            font.clone(),
            colors.disabled_foreground,
        );
        let caption_min = pos2(
            compare_rect.left() - caption.size().x - MOVE_LABEL_PADDING,
            top + MOVE_LABEL_PADDING,
        );
        painter.galley(caption_min, caption, colors.disabled_foreground);
        let is_checked = compare == Some(index);
        if is_checked {
            painter.rect_filled(compare_rect, 0.0, colors.toggled_background);
        }
        painter.galley(
            compare_rect.min + Vec2::splat(MOVE_LABEL_PADDING),
            compare_label,
            colors.foreground,
        );
        let response = ui.interact(compare_rect, id.with(("compare", index)), Sense::click());
        response.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::Button, true, is_checked, COMPARE_LABEL)
        });
        if response.clicked() {
            pressed = Some(index);
        }
    }
    pressed
}

/// A moves column track set (monaco `OffsetRangeSet`).
#[derive(Default)]
struct Track {
    ranges: Vec<(f32, f32)>,
}

impl Track {
    fn add(&mut self, (start, end): (f32, f32)) {
        let first = self.ranges.partition_point(|range| range.1 < start);
        let last = first
            + self.ranges[first..]
                .iter()
                .take_while(|range| range.0 <= end)
                .count();
        if first == last {
            self.ranges.insert(first, (start, end));
            return;
        }
        let joined = (
            start.min(self.ranges[first].0),
            end.max(self.ranges[last - 1].1),
        );
        self.ranges.splice(first..last, [joined]);
    }

    fn intersects_strict(&self, (start, end): (f32, f32)) -> bool {
        self.ranges
            .iter()
            .find(|range| range.1 > start)
            .is_some_and(|range| range.0 < end)
    }

    fn overlap(&self, (start, end): (f32, f32)) -> f32 {
        self.ranges
            .iter()
            .map(|range| (range.1.min(end) - range.0.max(start)).max(0.0))
            .sum()
    }
}

/// monaco `LinesLayout.compute`: the first track the line fits in, a new one up to
/// [`MOVE_MAX_TRACKS`], else the track it overlaps most.
fn move_tracks(ranges: &[(f32, f32)]) -> (usize, Vec<usize>) {
    let mut tracks = Vec::<Track>::new();
    let mut assigned = Vec::with_capacity(ranges.len());
    for range in ranges {
        let index = match tracks
            .iter()
            .position(|track| !track.intersects_strict(*range))
        {
            Some(index) => index,
            None if tracks.len() >= MOVE_MAX_TRACKS => {
                tracks
                    .iter()
                    .enumerate()
                    .fold((0, f32::MIN), |best, (index, track)| {
                        let overlap = track.overlap(*range);
                        if overlap > best.1 {
                            (index, overlap)
                        } else {
                            best
                        }
                    })
                    .0
            }
            None => {
                tracks.push(Track::default());
                tracks.len() - 1
            }
        };
        tracks[index].add(*range);
        assigned.push(index);
    }
    (tracks.len(), assigned)
}

/// The column between the sides linking each moved block's two halves (monaco
/// `MovedBlocksLinesFeature`): from the original block's middle across to its track, down to the
/// modified block's middle and on to an arrow before the modified text. Returns the column width
/// the original side gives up next frame.
fn paint_move_lines(
    ui: &Ui,
    [original, modified]: [&MoveSide<'_>; 2],
    moves: &[MovedText],
    active: Option<usize>,
    background: Color32,
) -> f32 {
    if moves.is_empty() {
        return 0.0;
    }
    let boundaries =
        [original, modified].map(|side| Boundaries::new(side.output, side.zones, side.hidden));
    let middle = |boundaries: &Boundaries<'_>, lines: LineRange| {
        Some(
            (boundaries.top_before(lines.start)? + boundaries.top_before(lines.end_exclusive)?)
                / CENTER_DIVISOR,
        )
    };
    let mut lines = moves
        .iter()
        .enumerate()
        .filter_map(|(index, moved)| {
            Some((
                index,
                middle(&boundaries[0], moved.original)?,
                middle(&boundaries[1], moved.modified)?,
            ))
        })
        .collect::<Vec<_>>();
    lines.sort_by(|(_, from_a, to_a), (_, from_b, to_b)| {
        let key = |from: f32, to: f32| (from > to, if from > to { from } else { -to });
        let (a, b) = (key(*from_a, *to_a), key(*from_b, *to_b));
        a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))
    });
    let (track_count, tracks) = move_tracks(
        &lines
            .iter()
            .map(|(_, from, to)| (from.min(*to), from.max(*to)))
            .collect::<Vec<_>>(),
    );
    let original_geometry = &original.output.geometry;
    let modified_geometry = &modified.output.geometry;
    let start_x = original_geometry.rect.right() - scrollbar_width(original_geometry);
    let right = modified_geometry.content_rect.left() - MOVED_BLOCK_PADDING;
    let numbers_width = crate::editor_gutter::lane_column(modified_geometry.gutter_rect, false).min
        - modified_geometry.gutter_rect.left();
    let painter = ui.painter().with_clip_rect(
        Rect::from_x_y_ranges(start_x..=right, original_geometry.rect.y_range())
            .intersect(ui.clip_rect()),
    );
    for ((index, from, to), track) in lines.into_iter().zip(tracks) {
        let color = if active == Some(index) {
            MOVE_ACTIVE_BORDER
        } else {
            MOVE_BORDER
        };
        let vertical =
            original_geometry.rect.right() + MOVE_LINE_PADDING + track as f32 * MOVE_TRACK_GAP;
        painter.rect_filled(
            Rect::from_x_y_ranges(
                right - numbers_width..=right,
                to - MOVE_ARROW_RECT_HEIGHT / CENTER_DIVISOR
                    ..=to + MOVE_ARROW_RECT_HEIGHT / CENTER_DIVISOR,
            ),
            0.0,
            background,
        );
        painter.add(Shape::line(
            vec![
                pos2(start_x, from),
                pos2(vertical, from),
                pos2(vertical, to),
                pos2(right - MOVE_ARROW_SIZE, to),
            ],
            Stroke::new(MOVE_LINE_WIDTH, color),
        ));
        painter.add(Shape::convex_polygon(
            vec![
                pos2(
                    right - MOVE_ARROW_SIZE,
                    to - MOVE_ARROW_SIZE / CENTER_DIVISOR,
                ),
                pos2(right, to),
                pos2(
                    right - MOVE_ARROW_SIZE,
                    to + MOVE_ARROW_SIZE / CENTER_DIVISOR,
                ),
            ],
            color,
            Stroke::NONE,
        ));
    }
    (track_count.saturating_sub(1)) as f32 * MOVE_TRACK_GAP + MOVE_LINE_PADDING * 2.0
}

/// monaco `MovedBlocksLines.setActiveMovedTextFromCursor`: the move holding the cursor line of
/// the side that last took focus.
fn active_move(
    moves: &[MovedText],
    (focus_original, cursor): (bool, Option<u32>),
) -> Option<usize> {
    let line = cursor?;
    moves.iter().position(|moved| {
        let lines = if focus_original {
            moved.original
        } else {
            moved.modified
        };
        (lines.start..lines.end_exclusive).contains(&line)
    })
}

fn cursor_line(
    store: &EditorStore,
    output: &EditorOutput,
    view: ViewId,
) -> Result<Option<u32>, EditorError> {
    let (selection, document) = side_selection(store, Some(output), view)?;
    let snapshot = store.documents().snapshot(document)?;
    Ok(selection
        .selections
        .get(selection.primary)
        .map(|selection| text_position(&snapshot, selection.head).line))
}
