use std::borrow::Cow;
use std::convert::Infallible;
use std::ops::Range;
use std::sync::Arc;
use std::time::Duration;

use egui::os::OperatingSystem;
use egui::{
    Align2, Color32, Event, FontFamily, FontId, Id, ImeEvent, Key, Modifiers, Painter,
    PointerButton, Pos2, Rangef, Rect, Response, Sense, Ui, Vec2, pos2, vec2,
};
use taide_native_editor::auto_closing::AutoClosedPairs;
use taide_native_editor::decoration::DecorationLayer;
use taide_native_editor::display_layout::VerticalLayout;
use taide_native_editor::display_map::{ComposedText, DisplayMap, joined_lines};
use taide_native_editor::document::{DocumentId, DocumentSnapshot, EditorError};
use taide_native_editor::editing::{
    ClipboardText, Motion, clipboard_text, compose_text, cut, delete_forward, delete_to_line_start,
    delete_word, drag_and_drop, move_selection_displayed, paste, reveal_position, select_all,
    tab_with_language,
};
use taide_native_editor::folding::{
    FoldClick, FoldCommand, FoldRegion, FoldToggle, FoldingModel, MAX_FOLDING_REGIONS, click_fold,
    hidden_lines, indent_regions, language_regions, reconcile_folds, reveal_carets,
    run_fold_command, run_language_fold_command,
};
use taide_native_editor::indent::{IndentOptions, resolve};
use taide_native_editor::language_configuration::{Language, LanguageRules};
use taide_native_editor::language_typing::{
    Typing, commit_composition, delete_backward, insert_line_break, split_line, type_text,
};
use taide_native_editor::line_tokens::{LineTokens, TokenStyleTable};
use taide_native_editor::store::EditorStore;
use taide_native_editor::view::{
    Composition, ScrollPosition, Selection, SelectionReveal, SelectionSet, ViewId, ViewState,
    WrapAffinities,
};

use crate::editor_geometry::{
    EditorGeometry, FOLD_PLACEHOLDER, FOLD_PLACEHOLDER_MARGIN_EM, RevealPlace, RevealViewport,
    RevealedRows, Row, RowLayout, full_width, half_leading, half_width, scroll_x_revealing,
    wrap_settings,
};
pub use crate::editor_gutter::GutterOptions;
use crate::editor_gutter::{FoldControlFade, Gutter};
use crate::editor_paint::{Carets, Layers, frame_decorations, selection_bands};
use crate::editor_pointer::{
    Edge, Outside, PointerInput, PointerReveal, PointerSelection, TextDrop, is_text_copy,
    paint_text_marker, zone_positions,
};
use crate::editor_row_text::{RowColumns, RowText, RowTokens};

const ROW_OVERSCAN: usize = 1;
const CENTER_DIVISOR: f32 = 2.0;
const FALLBACK_TAB_SIZE: u32 = 4;
const PAGE_OVERLAP_LINES: isize = 2;
const VERTICAL_SCROLLBAR_SIZE: f32 = 14.0;
const HORIZONTAL_SCROLLBAR_SIZE: f32 = 12.0;
const SCROLLBAR_MIN_SLIDER: f32 = 20.0;
const SCROLL_BEYOND_LAST_COLUMN: usize = 4;
const DRAG_SCROLL_X_RATIO: f32 = 0.5;
const DRAG_SCROLL_EDGE_INSET: f32 = 0.1;
const SCROLLBAR_HIDE_DELAY: f64 = 0.5;
const SCROLLBAR_FADE_IN: f32 = 0.1;
const SCROLLBAR_FADE_OUT: f32 = 0.8;
const CLIPBOARD_MEMORY: &str = "native-code-editor-clipboard";
const TAB_FOCUS_MODE_MEMORY: &str = "native-code-editor-tab-focus-mode";
const SCROLLBAR_FADE: &str = "scrollbar-fade";
const SCROLLBAR_STRIP: &str = "scrollbar-strip";
const OVERLAY_WIDGET: &str = "overlay-widget";
const LINE_BREAKS: [char; 2] = ['\n', '\r'];
const CHEVRON_DOWN_CODICON: char = '\u{eab4}';
const CHEVRON_RIGHT_CODICON: char = '\u{eab6}';

type KeyboardInputRoute = (Vec<(Option<bool>, bool)>, (Option<bool>, bool));

#[derive(Clone)]
pub struct EditorAppearance {
    pub font: FontId,
    pub line_height: f32,
    pub horizontal_padding: f32,
    pub background: Color32,
    pub foreground: Color32,
    pub muted: Color32,
    pub selection: Color32,
    pub cursor: Color32,
    pub current_line: Color32,
    pub line_numbers: bool,
    pub indent: String,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum RenderWhitespace {
    #[default]
    None,
    Boundary,
    Selection,
    All,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CursorStyle {
    #[default]
    LineThin,
    Line,
    Block,
    Underline,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CursorBlinking {
    #[default]
    Solid,
    Blink,
    Smooth,
    Phase,
    Expand,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct EditorDisplayOptions {
    pub word_wrap: bool,
    pub suggest_preview: bool,
    pub render_whitespace: RenderWhitespace,
    pub rulers: Vec<u32>,
    pub cursor_style: CursorStyle,
    pub cursor_blinking: CursorBlinking,
    pub smooth_caret: bool,
    pub scroll_beyond_last_line: bool,
    pub smooth_scrolling: bool,
    pub sticky_scroll: bool,
    pub minimap: bool,
    pub folding: bool,
    pub gutter: GutterOptions,
    pub bracket_pair_colorization: bool,
    pub bracket_pair_guides: bool,
    pub bold_family: Option<FontFamily>,
    pub colors: Option<crate::editor_display::EditorDisplayColors>,
    pub bracket_colors: Option<crate::editor_brackets::EditorBracketColors>,
    pub bracket_widget_focus: bool,
    /// Rects of widgets the caller draws over or beside this editor in the editor's own layer,
    /// such as the find widget or an inline message (monaco overlay and content widgets): a press
    /// that starts on them leaves the editor's cursor, folds and keyboard focus alone, a text drag
    /// over them keeps its drop marker and dropping on them changes nothing.
    pub overlay_widgets: Vec<Rect>,
    pub sticky_colors: Option<crate::editor_sticky_scroll::EditorStickyColors>,
    pub sticky_model: Option<Arc<taide_native_editor::sticky_model::StickyModel>>,
    pub sticky_toggle_label: Option<String>,
    pub minimap_colors: Option<crate::editor_minimap::EditorMinimapColors>,
    pub diagnostic_colors: Option<crate::editor_diagnostics::DiagnosticColors>,
    pub diagnostics: Option<Arc<taide_native_editor::diagnostics::MarkerSet>>,
    pub overview_colors: Option<crate::editor_overview::OverviewColors>,
    pub problem_colors: Option<crate::editor_problems::Colors>,
    pub location_colors: Option<crate::editor_locations::Colors>,
    pub documentation_colors: Option<crate::editor_documentation::Colors>,
    pub completion_colors: Option<crate::editor_completion::Colors>,
    /// A hovered or dragged sash of the peek and hover widgets (monaco `sash.hoverBorder`).
    pub sash_hover: Option<Color32>,
    pub semantic: Option<taide_native_editor::semantic_tokens::Overlay>,
    pub section_headers:
        Option<std::sync::Arc<Vec<taide_native_editor::section_headers::SectionHeader>>>,
    pub color_decorations: Option<crate::editor_color_decorators::ColorDecorations>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct EditorPresentation {
    pub options: EditorDisplayOptions,
}

#[derive(Debug, Clone, Copy)]
pub struct EditorTokens<'a> {
    pub revision: u64,
    pub lines: &'a LineTokens,
    pub styles: &'a TokenStyleTable,
}

impl EditorTokens<'_> {
    fn describes(&self, document: &DocumentSnapshot) -> bool {
        self.revision == document.revision && self.lines.line_count() == document.rope.len_lines()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FoldControl {
    pub rect: Rect,
    pub is_collapsed: bool,
    pub color: Color32,
}

impl FoldControl {
    /// Paints the codicon of `foldingDecorations.js` 26-27 at the font size of the box.
    pub fn paint(&self, ui: &Ui) {
        ui.painter().text(
            self.rect.center(),
            Align2::CENTER_CENTER,
            if self.is_collapsed {
                CHEVRON_RIGHT_CODICON
            } else {
                CHEVRON_DOWN_CODICON
            },
            FontId::new(self.rect.height(), crate::font_families::codicons(ui)),
            self.color,
        );
    }
}

pub type FoldControlPainter<'a> = dyn FnMut(&Ui, FoldControl) + 'a;

/// A blank band a caller places between document lines, such as a diff's filler rows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExtraZone {
    /// The document line the band follows; `None` places it above the first line.
    pub after_line: Option<usize>,
    pub height: f32,
}

/// Caller-owned layout additions for [`NativeEditor::show_request_with_extras`].
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SurfaceExtras {
    pub zones: Vec<ExtraZone>,
    /// Document line ranges (0-based, end exclusive) hidden on top of folds, such as a diff's
    /// collapsed unchanged regions.
    pub hidden_lines: Vec<Range<usize>>,
    /// Document line ranges (0-based, end exclusive) whose gutter rows are filled behind the line
    /// numbers, such as a diff's changed line margins (monaco `gutter-insert`/`gutter-delete`).
    pub gutter_backgrounds: Vec<(Range<usize>, Color32)>,
    /// Document bytes at a line's text end from which that line's last row is filled to the text
    /// area's right edge, such as a diff's character change that continues past the line break
    /// (monaco `shouldFillLineOnLineBreak`).
    pub line_end_fills: Vec<(usize, Color32)>,
    /// Document line ranges (0-based, end exclusive) whose content offsets
    /// [`EditorOutput::overview_offsets`] reports in the same order, such as a diff's changed
    /// lines for its overview ruler.
    pub overview_lines: Vec<Range<usize>>,
}

static NO_SURFACE_EXTRAS: SurfaceExtras = SurfaceExtras {
    zones: Vec::new(),
    hidden_lines: Vec::new(),
    gutter_backgrounds: Vec::new(),
    line_end_fills: Vec::new(),
    overview_lines: Vec::new(),
};

/// What a caller adds to an [`EditorRequest`]: the editor command keymap, the optional rename,
/// code action, inlay hint and code lens widgets, and the layout additions.
pub struct EditorAdditions<'a, EditorKeymap> {
    pub editor_keymap: EditorKeymap,
    pub rename: Option<(
        &'a mut dyn crate::editor_rename::Provider,
        crate::editor_rename::Colors,
    )>,
    pub code_actions: Option<(
        &'a mut dyn crate::editor_code_actions::Provider,
        crate::editor_code_actions::Colors,
    )>,
    pub inlay_hints: Option<crate::editor_inlay_hints::Presentation>,
    pub code_lenses: Option<crate::editor_code_lenses::Presentation>,
    pub extras: &'a SurfaceExtras,
}

impl<EditorKeymap> EditorAdditions<'_, EditorKeymap>
where
    EditorKeymap: FnMut(&Ui, &mut EditorStore, ViewId, &Event, bool) -> bool,
{
    /// Adds only `editor_keymap`: no widgets and no layout additions.
    pub fn new(editor_keymap: EditorKeymap) -> Self {
        Self {
            editor_keymap,
            rename: None,
            code_actions: None,
            inlay_hints: None,
            code_lenses: None,
            extras: &NO_SURFACE_EXTRAS,
        }
    }
}

/// How an editor shown without a full [`EditorRequest`] takes focus and keyboard input.
pub struct EditorInput<Keymap, Route> {
    pub request_focus: bool,
    pub keymap: Keymap,
    pub route: Route,
}

/// The 1-based line and column [`NativeEditor::reveal_tokenized`] scrolls into view.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RevealPosition {
    pub line: f64,
    pub column: f64,
}

pub(crate) struct WidgetFrame<'a> {
    pub store: &'a EditorStore,
    pub view: ViewId,
    pub editor: Id,
    pub geometry: &'a EditorGeometry,
}

pub struct EditorRequest<'a, Keymap, Route, Tokens> {
    pub request_focus: bool,
    pub keymap: Keymap,
    pub route: Route,
    pub presentation: &'a EditorPresentation,
    pub tokens: Tokens,
    pub language: Option<Language<'a>>,
    pub decorations: &'a [&'a DecorationLayer],
    pub fold_commands: &'a [FoldCommand],
    pub fold_controls: Option<&'a mut FoldControlPainter<'a>>,
    pub problems: Option<&'a mut dyn crate::editor_problems::Provider>,
    pub locations: Option<&'a mut dyn crate::editor_locations::Provider>,
    pub documentation: Option<&'a mut dyn crate::editor_documentation::Provider>,
    pub documentation_commands: &'a [taide_native_editor::documentation::Command],
    pub completion: Option<&'a mut dyn crate::editor_completion::Provider>,
    pub completion_commands: &'a [taide_native_editor::completion::Command],
    pub syntax_folds: Option<Arc<taide_native_editor::syntax_folding::SyntaxFolds>>,
}

fn execute_problem_shortcut(
    problems: &mut Option<&mut dyn crate::editor_problems::Provider>,
    store: &mut EditorStore,
    view: ViewId,
    event: &Event,
    composing: bool,
) -> Result<bool, EditorError> {
    let Some(provider) = problems.as_deref_mut() else {
        return Ok(false);
    };
    let visible = provider.current(store, view).is_some();
    let Some(command) = crate::editor_problems::shortcut(event, composing, visible) else {
        return Ok(false);
    };
    provider.execute(store, view, command)
}

fn tracked_layers<'a>(
    store: &EditorStore,
    document: &DocumentSnapshot,
    layers: &[&'a DecorationLayer],
) -> Result<Vec<Cow<'a, DecorationLayer>>, EditorError> {
    let mut tracked = Vec::with_capacity(layers.len());
    for layer in layers {
        let changes = store.changes_since(document.id, layer.revision())?;
        tracked.extend(
            layer
                .tracking(changes)
                .filter(|layer| layer.revision() == document.revision),
        );
    }
    tracked.sort_by_key(|layer| layer.z_order());
    Ok(tracked)
}

fn registered_family<'a>(ui: &Ui, family: Option<&'a FontFamily>) -> Option<&'a FontFamily> {
    family.filter(|family| ui.fonts(|fonts| fonts.definitions().families.contains_key(*family)))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ScrollAxis {
    Vertical,
    Horizontal,
}

#[derive(Clone, Copy)]
struct ScrollbarDrag {
    axis: ScrollAxis,
    pointer: f32,
    slider: f32,
}

#[derive(Clone, Copy)]
struct RenderedViewport {
    scroll_top: f32,
    line_height: f32,
    revision: u64,
    head: usize,
    cursor_top: f32,
    content_height: f32,
    problem_zone: Option<(usize, f32)>,
    ai_edit_zone: Option<(usize, f32)>,
    code_lens_height: f32,
}

#[derive(Clone)]
struct FoldRegionCache {
    document: DocumentId,
    revision: u64,
    tab_size: u32,
    language_id: Option<String>,
    regions: Arc<[FoldRegion]>,
    syntax: Option<Arc<taide_native_editor::syntax_folding::SyntaxFolds>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct FoldPress {
    line: usize,
    is_on_control: bool,
}

#[derive(Default, Clone)]
struct InputState {
    minimap: crate::editor_minimap::MinimapState,
    sticky: crate::editor_sticky_scroll::StickyState,
    problems: crate::editor_problems::State,
    locations: crate::editor_locations::State,
    definition_link: crate::editor_definition_link::State,
    documentation: crate::editor_documentation::State,
    completion: crate::editor_completion::State,
    ai_edit: crate::editor_ai_edit::State,
    rename: crate::editor_rename::State,
    code_actions: crate::editor_code_actions::State,
    code_lenses: crate::editor_code_lenses::State,
    code_lens_presentation: Option<crate::editor_code_lenses::Presentation>,
    caret: crate::editor_caret::CaretState,
    scroll: crate::editor_scroll::ScrollState,
    ime_revision: Option<u64>,
    widest_line: f32,
    widest_document: Option<DocumentId>,
    widest_wrap_column: Option<u32>,
    scrollbar_drag: Option<ScrollbarDrag>,
    scrolled_at: Option<f64>,
    rendered_viewport: Option<RenderedViewport>,
    rendered_extra_zones: Vec<ExtraZone>,
    rendered_hidden_lines: Vec<Range<usize>>,
    fold_regions: Option<FoldRegionCache>,
    syntax_folds: Option<Arc<taide_native_editor::syntax_folding::SyntaxFolds>>,
    fold_press: Option<FoldPress>,
    clicked_fold_line: Option<usize>,
    fold_control_fade: FoldControlFade,
    auto_closed: AutoClosedPairs,
    pointer_selection: PointerSelection,
}

impl InputState {
    fn fold_regions(
        &mut self,
        store: &mut EditorStore,
        view: ViewId,
        tab_size: u32,
        rules: Option<&dyn LanguageRules>,
    ) -> Result<Arc<[FoldRegion]>, EditorError> {
        let owner = store
            .views()
            .get(view)
            .ok_or(EditorError::NotFound)?
            .document;
        let document = store.documents().snapshot(owner)?;
        let language_id = rules.map(|_| document.metadata.language_id.as_str());
        let cached = self.fold_regions.as_ref().filter(|cache| {
            if !match (&cache.syntax, &self.syntax_folds) {
                (Some(previous), Some(current)) => Arc::ptr_eq(previous, current),
                (None, None) => true,
                _ => false,
            } {
                return false;
            }
            cache.document == document.id
                && cache.revision == document.revision
                && cache.tab_size == tab_size
                && cache.language_id.as_deref() == language_id
        });
        if let Some(cache) = cached {
            return Ok(Arc::clone(&cache.regions));
        }
        let fallback = || -> Arc<[FoldRegion]> {
            match rules {
                Some(rules) => {
                    language_regions(&document.rope, tab_size, MAX_FOLDING_REGIONS, rules)
                }
                None => indent_regions(&document.rope, tab_size, MAX_FOLDING_REGIONS),
            }
            .into()
        };
        let regions = self
            .syntax_folds
            .as_ref()
            .filter(|syntax| syntax.describes(&document))
            .map_or_else(fallback, |syntax| Arc::clone(syntax.regions()));
        reconcile_folds(store, view, &regions)?;
        self.fold_regions = Some(FoldRegionCache {
            document: document.id,
            revision: document.revision,
            tab_size,
            language_id: language_id.map(str::to_owned),
            regions: Arc::clone(&regions),
            syntax: self.syntax_folds.clone(),
        });
        Ok(regions)
    }
}

fn apply_sticky_action(
    ui: &Ui,
    store: &mut EditorStore,
    view: ViewId,
    input: &mut InputState,
    action: crate::editor_sticky_scroll::StickyAction,
    tab_size: u32,
    rules: Option<&dyn LanguageRules>,
) -> Result<bool, EditorError> {
    use crate::editor_sticky_scroll::StickyAction;
    let current = store.views().get(view).ok_or(EditorError::NotFound)?;
    let document = store.documents().snapshot(current.document)?;
    let Some(action) = input.sticky.track_action(store, &document, action)? else {
        ui.ctx().request_repaint();
        return Ok(false);
    };
    match action {
        StickyAction::Focus(_) => {}
        StickyAction::Exit => {
            return Ok(true);
        }
        StickyAction::Jump { byte, center } => {
            let current = store
                .views()
                .get(view)
                .ok_or(EditorError::NotFound)?
                .clone();
            store.set_composition(view, None)?;
            input.ime_revision = None;
            store.break_undo_group(current.document)?;
            store.set_view_state(
                view,
                SelectionSet {
                    selections: vec![Selection {
                        anchor: byte,
                        head: byte,
                    }],
                    primary: 0,
                },
                current.scroll,
                current.folds,
            )?;
            store.request_selection_reveal(view, byte..byte, center)?;
            ui.ctx().request_repaint();
            return Ok(true);
        }
        StickyAction::Fold { line, end, index } => {
            let regions = input.fold_regions(store, view, tab_size, rules)?;
            let current = store.views().get(view).ok_or(EditorError::NotFound)?;
            let document = store.documents().snapshot(current.document)?;
            let collapsed = FoldingModel::with_manual(
                &regions,
                &document,
                &current.folds,
                &current.manual_folds,
            )
            .header(line)
                == Some(true);
            if click_fold(
                store,
                view,
                &regions,
                FoldClick {
                    line,
                    is_on_control: true,
                    toggle: FoldToggle::Region,
                },
            )? {
                input
                    .sticky
                    .reveal_fold(if collapsed { line } else { end }, index);
                ui.ctx().request_repaint();
                return Ok(true);
            }
        }
    }
    Ok(false)
}

#[derive(Clone, Copy)]
enum FoldReveal {
    Head,
    SelectionStart,
    LineStart(usize),
}

fn maintain_folds(
    store: &mut EditorStore,
    view: ViewId,
    state: &mut InputState,
    tab_size: Option<u32>,
    commands: &[FoldCommand],
    rules: Option<&dyn LanguageRules>,
) -> Result<(Arc<[FoldRegion]>, Option<FoldReveal>), EditorError> {
    let clicked_line = state.clicked_fold_line.take();
    let Some(tab_size) = tab_size else {
        state.fold_regions = None;
        let current = store.views().get(view).ok_or(EditorError::NotFound)?;
        if !current.folds.is_empty() {
            let (selection, scroll) = (current.selection.clone(), current.scroll.clone());
            store.set_view_state(view, selection, scroll, Vec::new())?;
        }
        return Ok((Arc::from(Vec::new()), None));
    };
    let regions = state.fold_regions(store, view, tab_size, rules)?;
    let mut reveal = clicked_line.map(FoldReveal::LineStart);
    if reveal_carets(store, view)? {
        reveal = Some(FoldReveal::Head);
    }
    for command in commands {
        if let Some(syntax) = state.syntax_folds.as_ref().filter(|syntax| {
            store
                .views()
                .get(view)
                .and_then(|view| store.documents().snapshot(view.document).ok())
                .is_some_and(|document| syntax.describes(&document))
        }) {
            if !syntax.has_kinds()
                && matches!(
                    command,
                    FoldCommand::FoldAllBlockComments
                        | FoldCommand::FoldAllMarkerRegions
                        | FoldCommand::UnfoldAllMarkerRegions
                )
                && let Some(rules) = rules
            {
                run_language_fold_command(store, view, &regions, *command, rules)?;
                reveal = Some(FoldReveal::SelectionStart);
                continue;
            }
            taide_native_editor::folding::run_syntax_fold_command(store, view, syntax, *command)?;
            reveal = Some(FoldReveal::SelectionStart);
            continue;
        }
        match rules {
            Some(rules) => run_language_fold_command(store, view, &regions, *command, rules)?,
            None => run_fold_command(store, view, &regions, *command)?,
        };
        reveal = Some(FoldReveal::SelectionStart);
    }
    Ok((regions, reveal))
}

struct Projection<'a> {
    painter: Painter,
    appearance: &'a EditorAppearance,
    width: f32,
    wrap_tab_size: Option<u32>,
    has_folding: bool,
    gutter: GutterOptions,
    cached: Option<Arc<DisplayMap>>,
    rendered_viewport: Option<RenderedViewport>,
    stable_scroll_top: Option<f32>,
    problem_zone: Option<(usize, f32)>,
    ai_edit_zone: Option<(usize, f32)>,
    extra_zones: Vec<ExtraZone>,
    rendered_extra_zones: Vec<ExtraZone>,
    extra_hidden_lines: Vec<Range<usize>>,
    preview_views: Vec<taide_native_editor::completion_preview_view::ViewData>,
    compositions: Vec<ComposedText>,
    inlay_hints: Option<&'a crate::editor_inlay_hints::Presentation>,
    retain_cached_hints: bool,
    code_lenses: Option<crate::editor_code_lenses::Presentation>,
    rendered_code_lenses: Option<crate::editor_code_lenses::Presentation>,
    color_swatches: Option<crate::editor_color_decorators::Swatches>,
}

fn preview_layout(
    line_height: f32,
    display: &DisplayMap,
    ai_edit_zone: Option<(usize, f32)>,
    extra_zones: &[ExtraZone],
) -> VerticalLayout {
    let zones = display.preview_views().iter().map(|view| {
        let rows = display.rows_of_line(view.line);
        let after = if rows.is_empty() {
            usize::MAX
        } else {
            rows.end - 1
        };
        (after, view.additional.len() as f32 * line_height)
    });
    let zones = zones.chain(ai_edit_zone.into_iter().map(|(line, height)| {
        let rows = display.rows_of_line(line);
        (
            if rows.is_empty() {
                usize::MAX
            } else {
                rows.end - 1
            },
            height,
        )
    }));
    let zones = zones.chain(extra_zones.iter().filter_map(|zone| {
        let rows = display.rows_of_line(zone.after_line?);
        Some((
            if rows.is_empty() {
                usize::MAX
            } else {
                rows.end - 1
            },
            zone.height,
        ))
    }));
    let layout = VerticalLayout::new(line_height, display.row_count()).with_additional_zones(zones);
    let leading = extra_zones
        .iter()
        .filter(|zone| zone.after_line.is_none())
        .map(|zone| zone.height)
        .sum::<f32>();
    if leading > 0.0 {
        layout.with_before_zones([(0, leading)])
    } else {
        layout
    }
}

impl Projection<'_> {
    fn map(
        &mut self,
        document: &DocumentSnapshot,
        folds: &[Range<usize>],
    ) -> Result<&DisplayMap, EditorError> {
        Ok(self.map_with_stable_scroll_top(document, folds)?.0)
    }

    fn map_with_stable_scroll_top(
        &mut self,
        document: &DocumentSnapshot,
        folds: &[Range<usize>],
    ) -> Result<(&DisplayMap, Option<f32>), EditorError> {
        let zone_changed = self.rendered_viewport.is_some_and(|rendered| {
            rendered.problem_zone != self.problem_zone
                || rendered.ai_edit_zone != self.ai_edit_zone
                || rendered.code_lens_height
                    != crate::editor_code_lenses::presentation_height(
                        self.code_lenses.as_ref(),
                        document,
                        self.appearance,
                    )
        }) || self.code_lenses != self.rendered_code_lenses
            || self.rendered_extra_zones != self.extra_zones;
        let wrap = self.wrap_tab_size.map(|tab_size| {
            let gutter = Gutter::measure(
                &self.painter,
                document.rope.len_lines(),
                self.appearance,
                self.has_folding,
                self.gutter,
            );
            wrap_settings(
                &self.painter,
                self.appearance,
                self.width - gutter.width(),
                VERTICAL_SCROLLBAR_SIZE,
                tab_size,
            )
        });
        let hidden = if self.has_folding {
            hidden_lines(&document.rope, folds)
        } else {
            Vec::new()
        };
        let joined = joined_lines(document, &self.compositions);
        let hidden = if self.extra_hidden_lines.is_empty() && joined.is_empty() {
            hidden
        } else {
            taide_native_editor::display_map::merged_line_ranges(
                hidden
                    .into_iter()
                    .chain(self.extra_hidden_lines.iter().cloned())
                    .chain(joined),
                document.rope.len_lines(),
            )
        };
        let retained_hints = if self.retain_cached_hints {
            self.cached
                .as_ref()
                .filter(|map| map.revision() == document.revision)
                .map_or_else(Vec::new, |map| map.inlay_hints().to_vec())
        } else {
            Vec::new()
        };
        let hints = self
            .inlay_hints
            .filter(|hints| hints.describes(document))
            .map_or(retained_hints.as_slice(), |hints| hints.items.as_ref());
        let swatches = self
            .color_swatches
            .as_ref()
            .filter(|(revision, _)| *revision == document.revision)
            .map_or(&[][..], |(_, swatches)| &swatches[..]);
        let viewport_start = self
            .cached
            .as_ref()
            .filter(|stale| {
                stale.revision() == document.revision
                    && (stale.wrap_settings() != wrap.as_ref()
                        || stale.hidden_lines() != hidden
                        || stale.preview_views() != self.preview_views
                        || stale.inlay_hints() != hints
                        || stale.color_swatches() != swatches
                        || (wrap.is_some() && stale.compositions() != self.compositions)
                        || zone_changed)
            })
            .zip(
                self.rendered_viewport
                    .filter(|rendered| rendered.scroll_top > 0.0),
            )
            .map(|(stale, rendered)| {
                let layout = preview_layout(
                    rendered.line_height,
                    stale,
                    rendered.ai_edit_zone,
                    &self.rendered_extra_zones,
                );
                let layout = crate::editor_code_lenses::layout(
                    layout,
                    document,
                    stale,
                    rendered.code_lens_height,
                    self.rendered_code_lenses.as_ref(),
                );
                let layout = rendered.problem_zone.map_or_else(
                    || layout.clone(),
                    |(position, height)| {
                        layout.clone().with_zone(
                            stale.row_of_byte(document, position.min(document.rope.len_bytes())),
                            height,
                        )
                    },
                );
                let row = layout.row_at(rendered.scroll_top);
                (
                    stale.segment(document, row).bytes.start,
                    rendered.scroll_top - layout.row_top(row),
                )
            });
        self.cached
            .take_if(|map| map.wrap_settings() != wrap.as_ref());
        let map = Arc::make_mut(
            self.cached
                .get_or_insert_with(|| Arc::new(DisplayMap::build(document, wrap))),
        );
        map.refresh(document);
        map.set_hidden_lines(&hidden);
        map.set_preview_views(document, &self.preview_views)?;
        map.set_inlay_hints(
            document,
            hints,
            taide_native_editor::inlay_hints::DEFAULT_MAXIMUM_LENGTH,
        )?;
        map.set_color_swatches(document, swatches)?;
        map.set_compositions(document, &self.compositions)?;
        if let Some((byte, delta)) = viewport_start
            && map
                .hidden_lines_at(document.rope.byte_to_line(byte))
                .is_none()
        {
            let layout = preview_layout(
                self.appearance.line_height,
                map,
                self.ai_edit_zone,
                &self.extra_zones,
            );
            let layout = crate::editor_code_lenses::layout(
                layout,
                document,
                map,
                crate::editor_code_lenses::height(self.appearance),
                self.code_lenses.as_ref(),
            );
            let layout = self.problem_zone.map_or_else(
                || layout.clone(),
                |(position, height)| {
                    layout.clone().with_zone(
                        map.row_of_byte(document, position.min(document.rope.len_bytes())),
                        height,
                    )
                },
            );
            self.stable_scroll_top = Some(layout.row_top(map.row_of_byte(document, byte)) + delta);
        }
        Ok((map, self.stable_scroll_top))
    }
}

fn commit_preedit(
    ui: &Ui,
    store: &mut EditorStore,
    view: ViewId,
    input: &mut InputState,
    context: &InputContext<'_>,
) -> Result<bool, EditorError> {
    let Some(composition) = store
        .views()
        .get(view)
        .and_then(|view| view.composition.clone())
    else {
        return Ok(false);
    };
    input.ime_revision = None;
    let committed = commit_composition(
        store,
        view,
        composition.replace,
        &composition.preedit,
        &mut Typing {
            language: context.language,
            indent: context.indent,
            auto_closed: &mut input.auto_closed,
        },
    );
    store.set_composition(view, None)?;
    ui.memory_mut(|memory| memory.interrupt_ime());
    committed.map(|_| true)
}

struct InputContext<'a> {
    is_mac: bool,
    force_crlf: bool,
    tab_moves_focus: bool,
    page_lines: isize,
    line_height: f32,
    indent: IndentOptions,
    language: Option<Language<'a>>,
    clipboard: Option<ClipboardText>,
    projection: Projection<'a>,
}

pub struct EditorOutput {
    pub response: Response,
    pub save_requested: bool,
    pub changed: bool,
    pub rendered_lines: std::ops::Range<usize>,
    pub errors: Vec<EditorError>,
    /// A typed, pasted, cut, composed, deleting or line-breaking input reached a read-only
    /// document and was refused (monaco `onDidAttemptReadOnlyEdit`).
    pub read_only_attempt: bool,
    pub geometry: EditorGeometry,
    pub focus_ids: Vec<Id>,
    pub formatting_inputs: Vec<crate::editor_formatting_input::Input>,
    pub toggle_sticky_scroll: bool,
    pub code_lenses: crate::editor_code_lenses::Output,
    /// Screen rects of [`SurfaceExtras::zones`] in the same order; `None` for a band the layout
    /// could not place.
    pub extra_zones: Vec<Option<Rect>>,
    /// The scrollable height the vertical scrollbar uses (monaco `getScrollHeight` before the
    /// viewport floor).
    pub content_height: f32,
    /// Content offsets of [`SurfaceExtras::overview_lines`] in the same order: each range's first
    /// row top down by its rows' height, leaving out bands between its lines (monaco
    /// `OverviewRulerZone` with `heightInLines`).
    pub overview_offsets: Vec<Range<f32>>,
    #[cfg(all(feature = "native-host", feature = "inspection"))]
    pub documentation_geometry: crate::editor_documentation::Geometry,
    #[cfg(all(feature = "native-host", feature = "inspection"))]
    pub completion_geometry: crate::editor_completion::Geometry,
    /// The view writes of a pass joined to one part of a surface, which the surface applies once
    /// every part finished.
    pub(crate) pending_writes: Option<PendingViewWrites>,
}

#[derive(Default)]
struct InputOutput {
    copied: Option<ClipboardText>,
    errors: Vec<EditorError>,
    read_only_attempt: bool,
    formatting_inputs: Vec<crate::editor_formatting_input::Input>,
}

struct BodyInput<'a, 'context, EditorKeymap, Keymap> {
    state: &'a mut InputState,
    output: &'a mut InputOutput,
    context: &'a mut InputContext<'context>,
    editor_keymap: &'a mut EditorKeymap,
    keymap: &'a mut Keymap,
}

struct BodyWidgets<'a, 'provider> {
    id: Id,
    raw_index: usize,
    problems: &'a mut Option<&'provider mut dyn crate::editor_problems::Provider>,
    completion: &'a mut Option<&'provider mut dyn crate::editor_completion::Provider>,
    documentation: &'a mut Option<&'provider mut dyn crate::editor_documentation::Provider>,
}

enum ViewWrite {
    State {
        selection: SelectionSet,
        scroll: ScrollPosition,
        folds: Vec<Range<usize>>,
    },
    Pointer {
        document: DocumentId,
        selection: SelectionSet,
        scroll: ScrollPosition,
        folds: Vec<Range<usize>>,
        wrap_affinities: Option<WrapAffinities>,
    },
    Fold {
        click: FoldClick,
    },
    Reveal {
        byte: usize,
    },
}

struct Painted {
    writes: Vec<ViewWrite>,
    scrollbar_fills: Vec<(Rect, Color32)>,
    rendered_lines: Range<usize>,
    geometry: EditorGeometry,
    state: ViewState,
    uncovered_rect: Rect,
    layout: VerticalLayout,
    ai_edit_zone_order: usize,
    inline_edit: Option<crate::editor_ai_edit::Session>,
    preview: crate::editor_completion::Preview,
    location_widget: Option<crate::editor_locations::Widget>,
    location_zone: Option<(Rect, f32, Rect)>,
    inline_suggest_zones: Vec<Rect>,
    toggle_sticky_scroll: bool,
    code_lens_output: crate::editor_code_lenses::Output,
    extra_zone_rects: Vec<Option<Rect>>,
    content_height: f32,
    overview_offsets: Vec<Range<f32>>,
}

trait PaintStage {
    type Skipped;

    fn paint<T>(
        self,
        ui: &mut Ui,
        rect: Rect,
        paint: impl FnOnce(&mut Ui) -> T,
    ) -> Result<T, Self::Skipped>;

    fn rejoin(&self) -> Option<(JoinedBoundary, Self::Skipped)> {
        None
    }

    fn defers_view_writes(&self) -> bool {
        false
    }
}

struct Rejoin<Skipped>(Option<(JoinedBoundary, Skipped)>);

impl<Skipped> Rejoin<Skipped> {
    fn boundary(&self) -> Option<JoinedBoundary> {
        self.0.as_ref().map(|(boundary, _)| *boundary)
    }

    fn paint<T>(&mut self, ui: &mut Ui, paint: impl FnOnce(&mut Ui) -> T) -> Result<T, Skipped> {
        match self.0.take() {
            None => Ok(paint(ui)),
            Some((boundary, skipped)) => match JoinedBoundary::join(Some(boundary), ui, paint) {
                Some(value) => {
                    self.0 = Some((boundary, skipped));
                    Ok(value)
                }
                None => Err(skipped),
            },
        }
    }

    fn end(&mut self) -> Option<Skipped> {
        self.0.take().map(|(_, skipped)| skipped)
    }
}

struct Direct;

impl PaintStage for Direct {
    type Skipped = Infallible;

    fn paint<T>(
        self,
        ui: &mut Ui,
        _: Rect,
        paint: impl FnOnce(&mut Ui) -> T,
    ) -> Result<T, Infallible> {
        Ok(paint(ui))
    }
}

/// The editor area error boundary an editor's paint stage runs in, one failure state per
/// `instance` (a pane), like the editor `ErrorBoundary` of `project-shell.tsx` 155-159.
pub struct EditorBoundary<'a> {
    pub instance: Id,
    pub colors: crate::error_boundary::FallbackColors,
    pub text: &'a dyn Fn(&str) -> String,
}

impl PaintStage for EditorBoundary<'_> {
    type Skipped = ();

    fn paint<T>(self, ui: &mut Ui, rect: Rect, paint: impl FnOnce(&mut Ui) -> T) -> Result<T, ()> {
        match crate::error_boundary::show_instance(
            ui,
            rect,
            (crate::error_boundary::Region::EditorArea, self.instance),
            self.colors,
            self.text,
            paint,
        ) {
            crate::error_boundary::Outcome::Shown(value) => Ok(value),
            crate::error_boundary::Outcome::Caught | crate::error_boundary::Outcome::Fallback => {
                Err(())
            }
        }
    }

    fn rejoin(&self) -> Option<(JoinedBoundary, ())> {
        Some((JoinedBoundary::editor_area(self.instance), ()))
    }
}

/// The error boundary of a host's region instance that a part of a pass paints in outside the
/// boundary's own contents: the widgets an editor paints after its view writes, an editor nested
/// in another's pass such as the peek preview, and each part of a surface that has several, such
/// as both sides of a diff and the chrome over them. A part joins the boundary as
/// [`crate::error_boundary::catch_outside`] runs it, so it does not run while the boundary shows
/// its fallback, and a panic fails the boundary for the whole pass. The host draws the fallback.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JoinedBoundary {
    key: (crate::error_boundary::Region, Id),
    #[cfg(any(test, feature = "inspection"))]
    point: &'static str,
}

/// The [`crate::error_boundary::paint_point_at`] name at the end of a nested editor's paint
/// stage in a [`JoinedBoundary::editor_area`].
#[cfg(any(test, feature = "inspection"))]
pub const NESTED_PAINT_POINT: &str = "editor.nestedEditor";

/// The [`crate::error_boundary::paint_point_at`] name right after an editor painted its
/// scrollbar sliders, the first of the widgets it paints after its view writes.
#[cfg(any(test, feature = "inspection"))]
pub const SCROLLBAR_PAINT_POINT: &str = "editor.scrollbars";

impl JoinedBoundary {
    /// The editor area boundary of the pane `instance`, which an editor nested in a pass there
    /// joins; its paint stage ends at [`NESTED_PAINT_POINT`].
    pub fn editor_area(instance: Id) -> Self {
        Self::new(
            (crate::error_boundary::Region::EditorArea, instance),
            #[cfg(any(test, feature = "inspection"))]
            NESTED_PAINT_POINT,
        )
    }

    /// The boundary `key` of a host's region instance for one part of a surface; an editor
    /// joined to it ends its paint stage at the paint point `point`.
    pub(crate) fn new(
        key: (crate::error_boundary::Region, Id),
        #[cfg(any(test, feature = "inspection"))] point: &'static str,
    ) -> Self {
        Self {
            key,
            #[cfg(any(test, feature = "inspection"))]
            point,
        }
    }

    /// Runs `paint` in `boundary`, or directly without one. `None` means it did not run because
    /// the boundary shows its fallback, or it panicked, so the caller drops its output and ends
    /// the pass.
    pub fn join<T>(
        boundary: Option<Self>,
        ui: &mut Ui,
        paint: impl FnOnce(&mut Ui) -> T,
    ) -> Option<T> {
        let Some(boundary) = boundary else {
            return Some(paint(ui));
        };
        let context = ui.ctx().clone();
        crate::error_boundary::catch_outside(&context, boundary.key, || paint(ui))
    }

    /// Whether a part of this pass failed the boundary, as a nested editor that ended its own
    /// pass reports.
    pub fn is_failed(self, context: &egui::Context) -> bool {
        crate::error_boundary::is_fallback_shown(context, self.key)
    }
}

impl PaintStage for JoinedBoundary {
    type Skipped = ();

    fn paint<T>(self, ui: &mut Ui, _: Rect, paint: impl FnOnce(&mut Ui) -> T) -> Result<T, ()> {
        Self::join(Some(self), ui, |ui| {
            let value = paint(ui);
            #[cfg(any(test, feature = "inspection"))]
            crate::error_boundary::paint_point_at(ui.ctx(), self.point);
            value
        })
        .ok_or(())
    }

    fn rejoin(&self) -> Option<(JoinedBoundary, ())> {
        Some((*self, ()))
    }
}

struct DeferredWrites(JoinedBoundary);

impl PaintStage for DeferredWrites {
    type Skipped = ();

    fn paint<T>(self, ui: &mut Ui, rect: Rect, paint: impl FnOnce(&mut Ui) -> T) -> Result<T, ()> {
        self.0.paint(ui, rect, paint)
    }

    fn rejoin(&self) -> Option<(JoinedBoundary, ())> {
        self.0.rejoin()
    }

    fn defers_view_writes(&self) -> bool {
        true
    }
}

/// The view writes of an editor pass joined to one part of a surface, which the surface applies
/// only once every part finished, in the order the passes ran.
pub(crate) struct PendingViewWrites {
    view: ViewId,
    id: Id,
    fold_regions: Arc<[FoldRegion]>,
    writes: Vec<ViewWrite>,
}

impl PendingViewWrites {
    /// The selection the pass painted and these writes set, which the store holds only after
    /// [`Self::apply`].
    pub(crate) fn selection(&self) -> Option<&SelectionSet> {
        self.writes.iter().rev().find_map(|write| match write {
            ViewWrite::State { selection, .. } | ViewWrite::Pointer { selection, .. } => {
                Some(selection)
            }
            ViewWrite::Fold { .. } | ViewWrite::Reveal { .. } => None,
        })
    }

    pub(crate) fn apply(self, ui: &Ui, store: &mut EditorStore) -> Result<(), EditorError> {
        let written = write_view(ui, store, self.view, &self.fold_regions, self.writes)?;
        if written.fold_line.is_none() && written.reveal.is_none() {
            return Ok(());
        }
        ui.ctx().data_mut(|data| {
            let mut state = data.get_temp::<InputState>(self.id).unwrap_or_default();
            state.clicked_fold_line = written.fold_line.or(state.clicked_fold_line);
            state.scroll.immediate_reveal = written.reveal.or(state.scroll.immediate_reveal);
            data.insert_temp(self.id, state);
        });
        Ok(())
    }
}

struct Written {
    fold_line: Option<usize>,
    reveal: Option<usize>,
}

fn write_view(
    ui: &Ui,
    store: &mut EditorStore,
    view: ViewId,
    fold_regions: &[FoldRegion],
    writes: Vec<ViewWrite>,
) -> Result<Written, EditorError> {
    let mut written = Written {
        fold_line: None,
        reveal: None,
    };
    for write in writes {
        match write {
            ViewWrite::State {
                selection,
                scroll,
                folds,
            } => store.set_view_state(view, selection, scroll, folds)?,
            ViewWrite::Pointer {
                document,
                selection,
                scroll,
                folds,
                wrap_affinities,
            } => {
                store.set_composition(view, None)?;
                store.break_undo_group(document)?;
                store.set_view_state(view, selection, scroll, folds)?;
                store.set_wrap_affinities(view, wrap_affinities)?;
            }
            ViewWrite::Fold { click } => {
                if click_fold(store, view, fold_regions, click)? {
                    written.fold_line = Some(click.line);
                    ui.ctx().request_repaint();
                }
            }
            ViewWrite::Reveal { byte } => {
                store.request_selection_reveal(view, byte..byte, false)?;
                {
                    written.reveal = Some(byte);
                }
                ui.ctx().request_repaint();
            }
        }
    }
    Ok(written)
}

struct RevealTarget {
    rows: Range<usize>,
    bytes: Range<usize>,
}

fn revealed_targets(
    document: &DocumentSnapshot,
    display: &DisplayMap,
    state: &ViewState,
    requested: Option<&Range<usize>>,
) -> Vec<RevealTarget> {
    let end = document.rope.len_bytes();
    let target = |bytes: Range<usize>| RevealTarget {
        rows: display.row_of_byte(document, bytes.start)..display.row_of_byte(document, bytes.end),
        bytes,
    };
    if let Some(bytes) = requested {
        return vec![target(bytes.start.min(end)..bytes.end.min(end))];
    }
    let selections = &state.selection.selections;
    let is_single = selections.len() == 1;
    selections
        .iter()
        .enumerate()
        .map(|(index, selection)| {
            if !is_single && selection.anchor != selection.head {
                return target(
                    selection.anchor.min(selection.head)..selection.anchor.max(selection.head),
                );
            }
            let head = selection.head;
            let row = display.row_of_head(
                document,
                head,
                state.head_at_row_end(index, document.revision),
            );
            RevealTarget {
                rows: row..row,
                bytes: head..head,
            }
        })
        .collect()
}

fn revealed_columns(rows: &[Row], targets: &[RevealTarget]) -> Option<Rangef> {
    if let [target] = targets
        && target.rows.start != target.rows.end
    {
        return Some(Rangef::point(0.0));
    }
    targets
        .iter()
        .map(|target| {
            if target.rows.start != target.rows.end {
                return None;
            }
            let row = rows.iter().find(|row| row.index == target.rows.start)?;
            let left = |byte: usize| {
                row.caret(byte.clamp(row.segment.bytes.start, row.segment.bytes.end))
                    .left()
            };
            let (start, end) = (left(target.bytes.start), left(target.bytes.end));
            Some(Rangef::new(start.min(end), start.max(end)))
        })
        .try_fold(Rangef::NOTHING, |extent, target| {
            let target = target?;
            Some(Rangef::new(
                extent.min.min(target.min),
                extent.max.max(target.max),
            ))
        })
}

fn reveal_place(reveal: &SelectionReveal) -> RevealPlace {
    if reveal.is_centered {
        return RevealPlace::Center;
    }
    if reveal.center_if_outside {
        return RevealPlace::CenterIfOutside;
    }
    if reveal.near_top_if_outside {
        return RevealPlace::NearTopIfOutside;
    }
    RevealPlace::Nearest
}

enum KeyAction {
    Move(Motion),
    SelectAll,
    Undo,
    Redo,
    DeleteBackward,
    DeleteForward,
    DeleteWord { forward: bool },
    DeleteToLineStart,
    LineBreak,
    SplitLine,
    Tab,
    Outdent,
    Escape,
    ScrollLines(isize),
}

struct PointerPress {
    down: bool,
    origin: Option<Pos2>,
    position: Option<Pos2>,
}

fn reserved_right(
    ui: &Ui,
    document: &DocumentSnapshot,
    appearance: &EditorAppearance,
    options: &EditorDisplayOptions,
    rect: Rect,
) -> (
    Option<crate::editor_minimap_layout::MinimapDimensions>,
    f32,
    f32,
) {
    let dimensions = crate::editor_minimap::measure(
        ui,
        document,
        appearance,
        options,
        rect,
        VERTICAL_SCROLLBAR_SIZE,
    );
    let width = dimensions.map_or(0.0, |dimensions| dimensions.width as f32);
    let right = if width > 0.0 || options.overview_colors.is_some() {
        (rect.right() - width - VERTICAL_SCROLLBAR_SIZE).max(rect.left())
    } else {
        rect.right()
    };
    (dimensions, width, right)
}

#[derive(Clone, Copy)]
struct Scrollbar {
    axis: ScrollAxis,
    track: Rect,
    slider_size: f32,
    ratio: f32,
    maximum: f32,
}

impl Scrollbar {
    fn new(axis: ScrollAxis, track: Rect, visible: f32, content: f32) -> Option<Self> {
        let length = Self::along(axis, track.size());
        if !(content > visible && visible > 0.0) {
            return None;
        }
        let slider_size = (visible * length / content)
            .floor()
            .max(SCROLLBAR_MIN_SLIDER);
        if length <= slider_size {
            return None;
        }
        Some(Self {
            axis,
            track,
            slider_size,
            ratio: (length - slider_size) / (content - visible),
            maximum: content - visible,
        })
    }

    fn along(axis: ScrollAxis, vector: Vec2) -> f32 {
        match axis {
            ScrollAxis::Vertical => vector.y,
            ScrollAxis::Horizontal => vector.x,
        }
    }

    fn slider_position(&self, scroll: f32) -> f32 {
        (scroll * self.ratio).round()
    }

    fn scroll_for_slider(&self, slider: f32) -> f32 {
        (slider / self.ratio).round().clamp(0.0, self.maximum)
    }

    fn slider_rect(&self, scroll: f32) -> Rect {
        let start = self.slider_position(scroll);
        let offset = match self.axis {
            ScrollAxis::Vertical => vec2(0.0, start),
            ScrollAxis::Horizontal => vec2(start, 0.0),
        };
        let size = match self.axis {
            ScrollAxis::Vertical => vec2(self.track.width(), self.slider_size),
            ScrollAxis::Horizontal => vec2(self.slider_size, self.track.height()),
        };
        Rect::from_min_size(self.track.min + offset, size)
    }

    fn drag(&self, state: &mut InputState, press: &PointerPress, scroll: f32) -> f32 {
        if !press.down {
            return scroll;
        }
        let along = |position: Pos2| Self::along(self.axis, position.to_vec2());
        let mut scroll = scroll;
        if state.scrollbar_drag.is_none()
            && let Some(origin) = press.origin
            && self.track.contains(origin)
        {
            let offset = along(origin) - along(self.track.min);
            let slider = self.slider_position(scroll);
            if !(slider..=slider + self.slider_size).contains(&offset) {
                scroll = self.scroll_for_slider(offset - self.slider_size / CENTER_DIVISOR);
            }
            state.scrollbar_drag = Some(ScrollbarDrag {
                axis: self.axis,
                pointer: along(origin),
                slider: self.slider_position(scroll),
            });
        }
        match (state.scrollbar_drag, press.position) {
            (Some(drag), Some(position))
                if drag.axis == self.axis && along(position) != drag.pointer =>
            {
                self.scroll_for_slider(drag.slider + along(position) - drag.pointer)
            }
            _ => scroll,
        }
    }
}

pub struct NativeEditor {
    pub appearance: EditorAppearance,
}

impl NativeEditor {
    #[cfg(all(feature = "native-host", feature = "inspection"))]
    pub fn is_body_focus_target(context: &egui::Context, id: Id) -> bool {
        context.data(|data| data.get_temp::<InputState>(id).is_some())
    }

    pub fn with_indent(&self, options: IndentOptions) -> Self {
        let mut appearance = self.appearance.clone();
        appearance.indent = if options.insert_spaces {
            " ".repeat(options.tab_size as usize)
        } else {
            "\t".into()
        };
        Self { appearance }
    }

    pub fn indent_options(&self, document: &DocumentSnapshot) -> IndentOptions {
        if let Some(options) = document.indent_options {
            return options;
        }
        let unit = &self.appearance.indent;
        if !unit.contains('\t') {
            return IndentOptions {
                tab_size: u32::try_from(unit.len()).unwrap_or(u32::MAX).max(1),
                insert_spaces: true,
            };
        }
        let resolved = resolve(
            &document.metadata.editor_config,
            IndentOptions {
                tab_size: FALLBACK_TAB_SIZE,
                insert_spaces: false,
            },
        );
        IndentOptions {
            tab_size: resolved.tab_size.max(1),
            insert_spaces: false,
        }
    }

    fn follow_indent_options(
        &self,
        store: &EditorStore,
        view: ViewId,
        context: &mut InputContext<'_>,
    ) -> Result<IndentOptions, EditorError> {
        let owner = store.views().get(view).ok_or(EditorError::NotFound)?;
        let document = store.documents().snapshot(owner.document)?;
        let options = self.indent_options(&document);
        context.indent = options;
        context.projection.wrap_tab_size =
            context.projection.wrap_tab_size.map(|_| options.tab_size);
        Ok(options)
    }

    pub fn reveal(
        &self,
        ui: &Ui,
        store: &mut EditorStore,
        view: ViewId,
        line: f64,
        column: f64,
    ) -> Result<(), EditorError> {
        self.reveal_presented(
            ui,
            store,
            view,
            line,
            column,
            &EditorPresentation::default(),
        )
    }

    pub fn reveal_presented(
        &self,
        ui: &Ui,
        store: &mut EditorStore,
        view: ViewId,
        line: f64,
        column: f64,
        presentation: &EditorPresentation,
    ) -> Result<(), EditorError> {
        self.reveal_tokenized(
            ui,
            store,
            view,
            RevealPosition { line, column },
            presentation,
            None,
        )
    }

    pub fn reveal_tokenized(
        &self,
        ui: &Ui,
        store: &mut EditorStore,
        view: ViewId,
        RevealPosition { line, column }: RevealPosition,
        presentation: &EditorPresentation,
        tokens: Option<EditorTokens<'_>>,
    ) -> Result<(), EditorError> {
        let appearance = &self.appearance;
        if !appearance.line_height.is_finite()
            || appearance.line_height <= 0.0
            || !appearance.horizontal_padding.is_finite()
            || appearance.horizontal_padding < 0.0
        {
            return Err(EditorError::InvalidBoundary);
        }
        let rect = ui.available_rect_before_wrap().intersect(ui.clip_rect());
        if !rect.is_finite() || rect.width() <= 0.0 || rect.height() <= 0.0 {
            return Err(EditorError::InvalidBoundary);
        }
        let cached = store.take_display(view)?;
        let byte = reveal_position(store, view, line, column)?;
        if presentation.options.folding {
            reveal_carets(store, view)?;
        }
        let current = store
            .views()
            .get(view)
            .ok_or(EditorError::NotFound)?
            .clone();
        let document = store.documents().snapshot(current.document)?;
        let (_, minimap_width, editor_right) =
            reserved_right(ui, &document, appearance, &presentation.options, rect);
        let tab_size = self.indent_options(&document).tab_size;
        let problem_zone = ui
            .ctx()
            .data(|data| {
                data.get_temp::<InputState>(ui.make_persistent_id(("native-code-editor", view)))
            })
            .and_then(|input| {
                input
                    .problems
                    .zone(store, &document, appearance.line_height, rect.height())
            });
        let code_lenses = ui.ctx().data(|data| {
            data.get_temp::<InputState>(ui.make_persistent_id(("native-code-editor", view)))
                .and_then(|input| input.code_lens_presentation)
        });
        let rendered_extra_zones = ui
            .ctx()
            .data(|data| {
                data.get_temp::<InputState>(ui.make_persistent_id(("native-code-editor", view)))
            })
            .map_or_else(Vec::new, |input| input.rendered_extra_zones);
        let mut projection = Projection {
            painter: ui.painter().clone(),
            appearance,
            width: (rect.width() - minimap_width).max(0.0),
            wrap_tab_size: presentation.options.word_wrap.then_some(tab_size),
            has_folding: presentation.options.folding,
            gutter: presentation.options.gutter,
            extra_zones: rendered_extra_zones.clone(),
            rendered_extra_zones: rendered_extra_zones.clone(),
            extra_hidden_lines: ui
                .ctx()
                .data(|data| {
                    data.get_temp::<InputState>(ui.make_persistent_id(("native-code-editor", view)))
                })
                .map_or_else(Vec::new, |input| input.rendered_hidden_lines),
            preview_views: Vec::new(),
            compositions: Vec::new(),
            inlay_hints: None,
            retain_cached_hints: true,
            code_lenses: code_lenses.clone(),
            rendered_code_lenses: code_lenses.clone(),
            color_swatches: crate::editor_color_decorators::swatches(
                presentation.options.color_decorations.as_ref(),
                store,
                &document,
            ),
            cached,
            rendered_viewport: None,
            stable_scroll_top: None,
            ai_edit_zone: ui.ctx().data(|data| {
                data.get_temp::<InputState>(ui.make_persistent_id(("native-code-editor", view)))
                    .and_then(|input| input.rendered_viewport)
                    .and_then(|rendered| rendered.ai_edit_zone)
            }),
            problem_zone,
        };
        let ai_edit_zone = projection.ai_edit_zone;
        let display = projection.map(&document, &current.folds)?;
        let layout = preview_layout(
            appearance.line_height,
            display,
            ai_edit_zone,
            &rendered_extra_zones,
        );
        let layout = crate::editor_code_lenses::layout(
            layout,
            &document,
            display,
            crate::editor_code_lenses::height(appearance),
            code_lenses.as_ref(),
        );
        let layout = problem_zone.map_or_else(
            || layout.clone(),
            |(position, height)| {
                layout
                    .clone()
                    .with_zone(display.row_of_byte(&document, position), height)
            },
        );
        let index = display.row_of_byte(&document, byte);
        let row = RowLayout {
            painter: ui.painter(),
            document: &document,
            display,
            appearance,
            half_leading: half_leading(ui.painter(), appearance),
            tab_size,
            tokens: tokens.filter(|tokens| tokens.describes(&document)),
            preview_styles: &[],
            preview_colors: presentation.options.completion_colors.map_or_else(
                || crate::editor_completion::PreviewColors::for_dark_mode(ui.visuals().dark_mode),
                |colors| colors.preview,
            ),
            hint_colors: None,
            bold_family: registered_family(ui, presentation.options.bold_family.as_ref()),
            decorations: &[],
            brackets: None,
            semantic: None,
        }
        .row(index, Pos2::ZERO);
        let gutter = Gutter::measure(
            ui.painter(),
            document.rope.len_lines(),
            appearance,
            presentation.options.folding,
            presentation.options.gutter,
        );
        let text_width = (editor_right - rect.left() - gutter.width()).max(0.0);
        let mut scroll = current.scroll.clone();
        scroll.x =
            scroll_x_revealing(scroll.x, row.caret(byte).x_range(), text_width, false).max(0.0);
        let height = crate::editor_scroll::content_height(
            layout.content_height(),
            rect.height(),
            appearance.line_height,
            presentation.options.scroll_beyond_last_line,
        );
        let maximum = (height - rect.height()).max(0.0);
        scroll.y = RevealViewport {
            top: scroll.y,
            height: rect.height(),
            line_height: appearance.line_height,
            has_sticky_scroll: presentation.options.sticky_scroll,
        }
        .scroll_top(RevealedRows {
            rows: Rangef::new(layout.row_top(index), layout.row_bottom(index)),
            place: RevealPlace::Center,
            is_minimal: false,
            has_many_cursors: false,
        })
        .unwrap_or(scroll.y)
        .clamp(0.0, maximum);
        if presentation.options.smooth_scrolling {
            let id = ui.make_persistent_id(("native-code-editor", view));
            ui.ctx().data_mut(|data| {
                let mut input = data.get_temp::<InputState>(id).unwrap_or_default();
                input.scroll.reveal_from = Some(vec2(current.scroll.x, current.scroll.y));
                data.insert_temp(id, input);
            });
        }
        store.set_display(view, projection.cached)?;
        store.set_view_state(view, current.selection, scroll, current.folds)?;
        Ok(())
    }

    pub fn show(
        &self,
        ui: &mut Ui,
        store: &mut EditorStore,
        view: ViewId,
        request_focus: bool,
    ) -> Result<EditorOutput, EditorError> {
        let mut save_requested = false;
        let mut output = self.show_with_keymap(ui, store, view, request_focus, |_, event, _| {
            if matches!(event, Event::Key { key: Key::S, pressed: true, modifiers, .. } if modifiers.command) {
                save_requested = true;
                return true;
            }
            false
        })?;
        output.save_requested = save_requested;
        Ok(output)
    }

    pub fn show_with_keymap(
        &self,
        ui: &mut Ui,
        store: &mut EditorStore,
        view: ViewId,
        request_focus: bool,
        keymap: impl FnMut(&Ui, &Event, bool) -> bool,
    ) -> Result<EditorOutput, EditorError> {
        self.show_with_input_route(ui, store, view, request_focus, keymap, |_| None)
    }

    #[doc = "Renders with caller-provided (ownership, focus-lost-before-event) entries and (final-focus, focus-lost-after-events), preserving default routing when absent."]
    pub fn show_with_input_route(
        &self,
        ui: &mut Ui,
        store: &mut EditorStore,
        view: ViewId,
        request_focus: bool,
        keymap: impl FnMut(&Ui, &Event, bool) -> bool,
        route: impl FnOnce(&Response) -> Option<KeyboardInputRoute>,
    ) -> Result<EditorOutput, EditorError> {
        self.show_presented(
            ui,
            store,
            view,
            EditorInput {
                request_focus,
                keymap,
                route,
            },
            &EditorPresentation::default(),
        )
    }

    pub fn show_presented(
        &self,
        ui: &mut Ui,
        store: &mut EditorStore,
        view: ViewId,
        input: EditorInput<
            impl FnMut(&Ui, &Event, bool) -> bool,
            impl FnOnce(&Response) -> Option<KeyboardInputRoute>,
        >,
        presentation: &EditorPresentation,
    ) -> Result<EditorOutput, EditorError> {
        self.show_tokenized(ui, store, view, input, presentation, |_| None)
    }

    pub fn show_tokenized<'tokens>(
        &self,
        ui: &mut Ui,
        store: &mut EditorStore,
        view: ViewId,
        EditorInput {
            request_focus,
            keymap,
            route,
        }: EditorInput<
            impl FnMut(&Ui, &Event, bool) -> bool,
            impl FnOnce(&Response) -> Option<KeyboardInputRoute>,
        >,
        presentation: &EditorPresentation,
        tokens: impl FnOnce(&EditorStore) -> Option<EditorTokens<'tokens>>,
    ) -> Result<EditorOutput, EditorError> {
        self.show_request(
            ui,
            store,
            view,
            EditorRequest {
                request_focus,
                keymap,
                route,
                presentation,
                tokens,
                language: None,
                decorations: &[],
                fold_commands: &[],
                fold_controls: None,
                problems: None,
                locations: None,
                syntax_folds: None,
                documentation: None,
                documentation_commands: &[],
                completion: None,
                completion_commands: &[],
            },
        )
    }

    pub fn show_request<'tokens>(
        &self,
        ui: &mut Ui,
        store: &mut EditorStore,
        view: ViewId,
        request: EditorRequest<
            '_,
            impl FnMut(&Ui, &Event, bool) -> bool,
            impl FnOnce(&Response) -> Option<KeyboardInputRoute>,
            impl FnOnce(&EditorStore) -> Option<EditorTokens<'tokens>>,
        >,
    ) -> Result<EditorOutput, EditorError> {
        self.show_request_with_editor_keymap(ui, store, view, request, |_, _, _, _, _| false)
    }

    pub fn show_request_with_editor_keymap<'tokens>(
        &self,
        ui: &mut Ui,
        store: &mut EditorStore,
        view: ViewId,
        request: EditorRequest<
            '_,
            impl FnMut(&Ui, &Event, bool) -> bool,
            impl FnOnce(&Response) -> Option<KeyboardInputRoute>,
            impl FnOnce(&EditorStore) -> Option<EditorTokens<'tokens>>,
        >,
        editor_keymap: impl FnMut(&Ui, &mut EditorStore, ViewId, &Event, bool) -> bool,
    ) -> Result<EditorOutput, EditorError> {
        self.show_request_inner(
            ui,
            store,
            view,
            request,
            EditorAdditions::new(editor_keymap),
        )
    }

    /// Renders like [`Self::show_request_with_editor_keymap`] with caller-owned layout additions.
    pub fn show_request_with_extras<'tokens>(
        &self,
        ui: &mut Ui,
        store: &mut EditorStore,
        view: ViewId,
        request: EditorRequest<
            '_,
            impl FnMut(&Ui, &Event, bool) -> bool,
            impl FnOnce(&Response) -> Option<KeyboardInputRoute>,
            impl FnOnce(&EditorStore) -> Option<EditorTokens<'tokens>>,
        >,
        editor_keymap: impl FnMut(&Ui, &mut EditorStore, ViewId, &Event, bool) -> bool,
        extras: &SurfaceExtras,
    ) -> Result<EditorOutput, EditorError> {
        self.show_request_inner(
            ui,
            store,
            view,
            request,
            EditorAdditions {
                extras,
                ..EditorAdditions::new(editor_keymap)
            },
        )
    }

    pub fn show_request_with_rename<'tokens>(
        &self,
        ui: &mut Ui,
        store: &mut EditorStore,
        view: ViewId,
        request: EditorRequest<
            '_,
            impl FnMut(&Ui, &Event, bool) -> bool,
            impl FnOnce(&Response) -> Option<KeyboardInputRoute>,
            impl FnOnce(&EditorStore) -> Option<EditorTokens<'tokens>>,
        >,
        editor_keymap: impl FnMut(&Ui, &mut EditorStore, ViewId, &Event, bool) -> bool,
        rename: Option<(
            &mut dyn crate::editor_rename::Provider,
            crate::editor_rename::Colors,
        )>,
    ) -> Result<EditorOutput, EditorError> {
        self.show_request_inner(
            ui,
            store,
            view,
            request,
            EditorAdditions {
                rename,
                ..EditorAdditions::new(editor_keymap)
            },
        )
    }

    /// Renders like [`Self::show_request_with_editor_keymap`] with the widgets and layout
    /// additions of `additions`.
    pub fn show_request_with_additions<'tokens>(
        &self,
        ui: &mut Ui,
        store: &mut EditorStore,
        view: ViewId,
        request: EditorRequest<
            '_,
            impl FnMut(&Ui, &Event, bool) -> bool,
            impl FnOnce(&Response) -> Option<KeyboardInputRoute>,
            impl FnOnce(&EditorStore) -> Option<EditorTokens<'tokens>>,
        >,
        additions: EditorAdditions<
            '_,
            impl FnMut(&Ui, &mut EditorStore, ViewId, &Event, bool) -> bool,
        >,
    ) -> Result<EditorOutput, EditorError> {
        self.show_request_inner(ui, store, view, request, additions)
    }

    /// Renders like [`Self::show_request_with_additions`] with the paint stage inside the editor
    /// area error boundary of `boundary.instance`. Keyboard, IME, clipboard and command input edit
    /// `store` before the boundary; the paint stage only reads `store`; its view state, display
    /// cache and popups apply after it when it finished. `None` means the boundary shows its
    /// fallback this pass, and a panic forgets this editor's widget state so a retry mounts anew.
    pub fn show_request_bounded<'tokens>(
        &self,
        ui: &mut Ui,
        store: &mut EditorStore,
        view: ViewId,
        request: EditorRequest<
            '_,
            impl FnMut(&Ui, &Event, bool) -> bool,
            impl FnOnce(&Response) -> Option<KeyboardInputRoute>,
            impl FnOnce(&EditorStore) -> Option<EditorTokens<'tokens>>,
        >,
        additions: EditorAdditions<
            '_,
            impl FnMut(&Ui, &mut EditorStore, ViewId, &Event, bool) -> bool,
        >,
        boundary: EditorBoundary<'_>,
    ) -> Result<Option<EditorOutput>, EditorError> {
        let key = (crate::error_boundary::Region::EditorArea, boundary.instance);
        if crate::error_boundary::is_failed(ui, key) {
            let rect = ui.available_rect_before_wrap().intersect(ui.clip_rect());
            ui.allocate_rect(rect, Sense::hover());
            crate::error_boundary::show_instance(
                ui,
                rect,
                key,
                boundary.colors,
                boundary.text,
                |_| (),
            );
            return Ok(None);
        }
        Ok(self
            .show_request_staged(ui, store, view, request, additions, boundary)?
            .ok())
    }

    /// Renders like [`Self::show_request_with_additions`] for an editor nested in the pass of
    /// another (the peek preview). With `boundary` its input stage runs first, outside, and its
    /// paint stage and widgets paint in the hosting editor's boundary; `None` means a part
    /// panicked there or the boundary shows its fallback, so the host ends its own pass.
    pub fn show_request_joined<'tokens>(
        &self,
        ui: &mut Ui,
        store: &mut EditorStore,
        view: ViewId,
        request: EditorRequest<
            '_,
            impl FnMut(&Ui, &Event, bool) -> bool,
            impl FnOnce(&Response) -> Option<KeyboardInputRoute>,
            impl FnOnce(&EditorStore) -> Option<EditorTokens<'tokens>>,
        >,
        additions: EditorAdditions<
            '_,
            impl FnMut(&Ui, &mut EditorStore, ViewId, &Event, bool) -> bool,
        >,
        boundary: Option<JoinedBoundary>,
    ) -> Result<Option<EditorOutput>, EditorError> {
        let Some(boundary) = boundary else {
            return self
                .show_request_with_additions(ui, store, view, request, additions)
                .map(Some);
        };
        if boundary.is_failed(ui.ctx()) {
            return Ok(None);
        }
        Ok(self
            .show_request_staged(ui, store, view, request, additions, boundary)?
            .ok())
    }

    /// Renders like [`Self::show_request_with_extras`] as one part of a surface, with the paint
    /// stage and the widgets after it joined to the error boundary of `stage`: keyboard, IME,
    /// clipboard and command input edit `store` before it, and its view writes come back in
    /// [`EditorOutput::pending_writes`] for the surface to apply once every part finished. `None`
    /// means the boundary shows its fallback, so the input stage did not run, or the paint did not
    /// finish, which forgot this editor's widget state.
    pub(crate) fn show_request_part<'tokens>(
        &self,
        ui: &mut Ui,
        store: &mut EditorStore,
        view: ViewId,
        request: EditorRequest<
            '_,
            impl FnMut(&Ui, &Event, bool) -> bool,
            impl FnOnce(&Response) -> Option<KeyboardInputRoute>,
            impl FnOnce(&EditorStore) -> Option<EditorTokens<'tokens>>,
        >,
        additions: EditorAdditions<
            '_,
            impl FnMut(&Ui, &mut EditorStore, ViewId, &Event, bool) -> bool,
        >,
        stage: JoinedBoundary,
    ) -> Result<Option<EditorOutput>, EditorError> {
        if stage.is_failed(ui.ctx()) {
            return Ok(None);
        }
        Ok(self
            .show_request_staged(ui, store, view, request, additions, DeferredWrites(stage))?
            .ok())
    }

    /// Forgets the widget state the editor of `view` keeps in `ui` between passes, so its next
    /// pass mounts it anew.
    pub(crate) fn forget_widget_state(ui: &Ui, view: ViewId) {
        let id = ui.make_persistent_id(("native-code-editor", view));
        ui.ctx().data_mut(|data| data.remove_temp::<InputState>(id));
    }

    fn show_request_inner<'tokens>(
        &self,
        ui: &mut Ui,
        store: &mut EditorStore,
        view: ViewId,
        request: EditorRequest<
            '_,
            impl FnMut(&Ui, &Event, bool) -> bool,
            impl FnOnce(&Response) -> Option<KeyboardInputRoute>,
            impl FnOnce(&EditorStore) -> Option<EditorTokens<'tokens>>,
        >,
        additions: EditorAdditions<
            '_,
            impl FnMut(&Ui, &mut EditorStore, ViewId, &Event, bool) -> bool,
        >,
    ) -> Result<EditorOutput, EditorError> {
        let Ok(output) = self.show_request_staged(ui, store, view, request, additions, Direct)?;
        Ok(output)
    }

    fn show_request_staged<'tokens, Stage: PaintStage>(
        &self,
        ui: &mut Ui,
        store: &mut EditorStore,
        view: ViewId,
        request: EditorRequest<
            '_,
            impl FnMut(&Ui, &Event, bool) -> bool,
            impl FnOnce(&Response) -> Option<KeyboardInputRoute>,
            impl FnOnce(&EditorStore) -> Option<EditorTokens<'tokens>>,
        >,
        EditorAdditions {
            mut editor_keymap,
            mut rename,
            mut code_actions,
            inlay_hints,
            code_lenses,
            extras,
        }: EditorAdditions<
            '_,
            impl FnMut(&Ui, &mut EditorStore, ViewId, &Event, bool) -> bool,
        >,
        stage: Stage,
    ) -> Result<Result<EditorOutput, Stage::Skipped>, EditorError> {
        let EditorRequest {
            request_focus,
            mut keymap,
            route,
            presentation,
            tokens,
            language,
            decorations,
            fold_commands,
            mut fold_controls,
            mut problems,
            mut locations,
            mut documentation,
            documentation_commands,
            mut completion,
            completion_commands,
            syntax_folds,
        } = request;
        if documentation.is_none() && presentation.options.diagnostics.is_some() {
            documentation = Some(crate::editor_documentation::NoDocumentation::provider());
        }
        let appearance = &self.appearance;
        if !appearance.line_height.is_finite()
            || appearance.line_height <= 0.0
            || !appearance.horizontal_padding.is_finite()
            || appearance.horizontal_padding < 0.0
        {
            return Err(EditorError::InvalidBoundary);
        }
        let id = ui.make_persistent_id(("native-code-editor", view));
        let rect = ui.available_rect_before_wrap().intersect(ui.clip_rect());
        let current = store
            .views()
            .get(view)
            .ok_or(EditorError::NotFound)?
            .clone();
        let previous = store.documents().snapshot(current.document)?;
        let rename_active = rename
            .as_ref()
            .is_some_and(|(provider, _)| provider.current(store, view).is_some());
        let code_actions_active = !rename_active
            && code_actions.as_ref().is_some_and(|(provider, _)| {
                provider
                    .current(store, view)
                    .is_some_and(|session| session.menu_open)
            });
        let (minimap_dimensions, minimap_width, editor_right) =
            reserved_right(ui, &previous, appearance, &presentation.options, rect);
        let body_right = if minimap_width > 0.0 {
            (rect.right() - VERTICAL_SCROLLBAR_SIZE).max(rect.left())
        } else {
            rect.right()
        };
        let uncovered_right = if minimap_width > 0.0 {
            editor_right
        } else {
            rect.right()
        };
        let minimap_rect = minimap_dimensions.map(|_| {
            Rect::from_min_max(
                pos2(editor_right, rect.top()),
                pos2(rect.right() - VERTICAL_SCROLLBAR_SIZE, rect.bottom()),
            )
        });
        let tab_moves_focus = is_tab_focus_mode(ui.ctx());
        let response = ui.interact(
            Rect::from_min_max(rect.min, pos2(uncovered_right, rect.bottom())),
            id,
            Sense::click_and_drag(),
        );
        let scrollbar_strip = (minimap_width > 0.0).then(|| {
            let strip = ui.interact(
                Rect::from_min_max(pos2(body_right, rect.top()), rect.max),
                id.with(SCROLLBAR_STRIP),
                Sense::click_and_drag(),
            );
            ui.ctx().register_pointer_preserves_keyboard_focus(strip.id);
            strip
        });
        let is_overlay_widget_hovered = presentation
            .options
            .overlay_widgets
            .iter()
            .map(|widget| widget.intersect(rect))
            .enumerate()
            .filter(|(_, cover)| cover.is_positive())
            .fold(false, |is_hovered, (index, cover)| {
                let cover = ui.interact(
                    cover,
                    id.with((OVERLAY_WIDGET, index)),
                    Sense::CLICK | Sense::DRAG,
                );
                ui.ctx().register_pointer_preserves_keyboard_focus(cover.id);
                is_hovered || cover.hovered()
            });
        ui.allocate_rect(rect, Sense::hover());
        let is_body_press = (response.clicked() || response.drag_started())
            && response
                .interact_pointer_pos()
                .is_none_or(|pointer| pointer.x <= editor_right);
        if ui.is_enabled() && (request_focus || is_body_press) {
            ui.memory_mut(|memory| {
                memory.request_focus_with_filter(
                    id,
                    egui::EventFilter {
                        tab: !tab_moves_focus,
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        escape: true,
                    },
                )
            });
        }
        let cached = store.take_display(view)?;
        let mut input_state = ui
            .ctx()
            .data_mut(|data| data.get_temp::<InputState>(id).unwrap_or_default());
        let formatting_scroll = store
            .take_formatting_scroll(view)?
            .filter(|_| !input_state.scroll.y.is_animating());
        {
            input_state.syntax_folds = syntax_folds.filter(|syntax| syntax.describes(&previous));
        }
        if !ui.is_enabled() {
            input_state.problems.detach();
        }
        let external_scroll = input_state
            .scroll
            .begin(previous.id, vec2(current.scroll.x, current.scroll.y));
        let mut output = InputOutput::default();
        if let Some(provider) = completion.as_deref_mut() {
            input_state
                .completion
                .begin(ui, store, view, id, provider, completion_commands)?;
        }
        let initial_inline_edit = completion
            .as_deref_mut()
            .and_then(|provider| provider.inline_edit(store, view));
        let ai_edit_owned = initial_inline_edit
            .as_ref()
            .is_some_and(|session| input_state.ai_edit.owns_input(ui, session));
        let documentation_input = if let Some(provider) = documentation.as_deref_mut() {
            input_state.documentation.input(
                ui,
                store,
                view,
                id,
                provider,
                documentation_commands,
            )?
        } else {
            crate::editor_documentation::Input::default()
        };
        let initial_location = locations
            .as_deref_mut()
            .and_then(|provider| provider.current(store, view))
            .filter(|_| presentation.options.location_colors.is_some());
        let location_input = input_state.locations.input(
            ui,
            store,
            view,
            id,
            crate::editor_locations::InputOptions {
                rect,
                word_wrap: presentation.options.word_wrap,
                widget: initial_location.as_ref(),
            },
            &mut locations,
        )?;
        let link_pointer = input_state.definition_link.input(
            ui,
            store,
            view,
            crate::editor_definition_link::InputOptions {
                rect,
                word_wrap: presentation.options.word_wrap,
                peek: initial_location
                    .as_ref()
                    .map(|widget| widget.token.as_str()),
                overlay_widgets: &presentation.options.overlay_widgets,
            },
            &mut locations,
        )?;
        let initial_problem = problems
            .as_deref_mut()
            .and_then(|provider| provider.current(store, view))
            .filter(|_| {
                presentation.options.problem_colors.is_some() && initial_location.is_none()
            });
        let problem_ids = input_state.problems.focus_ids();
        let problem_routes = problem_ids
            .iter()
            .map(|id| ui.ctx().keyboard_input_route(*id))
            .collect::<Vec<_>>();
        let problem_start = problem_ids
            .iter()
            .position(|id| Some(*id) == ui.ctx().keyboard_focus_before_events());
        let initial_scene = initial_problem
            .as_ref()
            .map(|widget| crate::editor_problems::Scene {
                document: previous.clone(),
                widget: widget.clone(),
                rect,
                scroll: vec2(current.scroll.x, current.scroll.y),
                line_height: appearance.line_height,
                word_wrap: presentation.options.word_wrap,
                folds: current.folds.clone(),
            });
        let problem_valid = input_state.problems.prepare(initial_scene.as_ref());
        let mut problem_released = !problem_valid && problem_start.is_some();
        let os = ui.ctx().os();
        let mut indent = self.indent_options(&previous);
        input_state.auto_closed.follow(store, view)?;
        let mut input_context = InputContext {
            is_mac: os.is_mac(),
            force_crlf: os == OperatingSystem::Windows,
            tab_moves_focus,
            page_lines: ((rect.height() / appearance.line_height).floor() as isize
                - PAGE_OVERLAP_LINES)
                .max(1),
            line_height: appearance.line_height,
            indent,
            language,
            clipboard: ui
                .ctx()
                .data_mut(|data| data.get_temp(Id::new(CLIPBOARD_MEMORY))),
            projection: Projection {
                painter: ui.painter().clone(),
                appearance,
                width: (rect.width() - minimap_width).max(0.0),
                wrap_tab_size: presentation.options.word_wrap.then_some(indent.tab_size),
                has_folding: presentation.options.folding,
                gutter: presentation.options.gutter,
                extra_zones: extras.zones.clone(),
                rendered_extra_zones: input_state.rendered_extra_zones.clone(),
                extra_hidden_lines: extras.hidden_lines.clone(),
                preview_views: cached
                    .as_ref()
                    .filter(|map| map.revision() == previous.revision)
                    .map_or_else(Vec::new, |map| map.preview_views().to_vec()),
                compositions: crate::editor_composition::texts(
                    &previous,
                    &current.selection,
                    current.composition.as_ref(),
                )?,
                inlay_hints: inlay_hints.as_ref(),
                retain_cached_hints: false,
                code_lenses: code_lenses.clone(),
                rendered_code_lenses: input_state.code_lens_presentation.clone(),
                color_swatches: crate::editor_color_decorators::swatches(
                    presentation.options.color_decorations.as_ref(),
                    store,
                    &previous,
                ),
                cached,
                rendered_viewport: input_state
                    .rendered_viewport
                    .filter(|rendered| rendered.scroll_top == current.scroll.y),
                stable_scroll_top: None,
                ai_edit_zone: crate::editor_ai_edit::zone(
                    initial_inline_edit.as_ref(),
                    &previous,
                    appearance.line_height,
                ),
                problem_zone: initial_location
                    .as_ref()
                    .map(|widget| {
                        (
                            widget.position,
                            input_state
                                .locations
                                .height(appearance.line_height, rect.height()),
                        )
                    })
                    .or_else(|| {
                        initial_problem.as_ref().map(|widget| {
                            (
                                widget.position,
                                widget.height(appearance.line_height, rect.height()),
                            )
                        })
                    }),
            },
        };
        let sticky_ids = input_state.sticky.focus_ids();
        let sticky_routes = sticky_ids
            .iter()
            .map(|id| ui.ctx().keyboard_input_route(*id))
            .collect::<Vec<_>>();
        let sticky_start = sticky_ids
            .iter()
            .position(|id| Some(*id) == ui.ctx().keyboard_focus_before_events());
        let sticky_valid = input_state.sticky.prepare(
            &previous,
            crate::editor_sticky_scroll::Viewport {
                rect: Rect::from_min_max(
                    rect.min,
                    pos2(
                        (rect.right() - minimap_width - VERTICAL_SCROLLBAR_SIZE).max(rect.left()),
                        rect.bottom(),
                    ),
                ),
                scroll: vec2(current.scroll.x, current.scroll.y),
            },
            appearance,
            &presentation.options,
            indent.tab_size,
            &current.folds,
        );
        let mut sticky_released = !sticky_valid && sticky_start.is_some();
        let mut sticky_navigation = None;
        let mut sticky_detached = false;
        let (ownership, (routed_focus, lost_after_events)) = route(&response).unwrap_or_default();
        let focused = routed_focus.unwrap_or_else(|| response.has_focus());
        let has_owned_input = ownership.iter().any(|(owned, _)| *owned == Some(true));
        let mut last_editor_event = None;
        let mut keeps_scroll = false;
        let sticky_owned = sticky_start.is_some()
            || ui.memory(|memory| sticky_ids.iter().any(|id| memory.has_focus(*id)))
            || sticky_routes
                .iter()
                .flatten()
                .any(|route| route.0.iter().any(|(owned, _)| *owned == Some(true)));
        if !sticky_valid && sticky_owned {
            sticky_released = true;
        }
        let event_count = ui.input(|input| input.raw.events.len());
        let problem_owned = problem_start.is_some()
            || problem_routes
                .iter()
                .flatten()
                .any(|route| route.0.iter().any(|(owned, _)| *owned == Some(true)))
            || (0..event_count).any(|index| {
                ui.ctx()
                    .pointer_focus_preserving_trigger_at(index)
                    .is_some_and(|id| problem_ids.contains(&id))
            });
        let location_owned = !location_input.consumed.is_empty();
        let documentation_owned = !documentation_input.consumed.is_empty();
        let completion_owned =
            (0..event_count).any(|index| input_state.completion.owns_event(ui, id, index));
        if input_state.pointer_selection.has_text_drag() {
            let (released, down, modifiers, cancels) = ui.input(|input| {
                (
                    input.pointer.primary_released(),
                    input.pointer.primary_down(),
                    input.modifiers,
                    input.events.iter().any(|event| {
                        matches!(
                            event,
                            Event::Key { pressed: true, .. }
                                | Event::Copy
                                | Event::Cut
                                | Event::Paste(_)
                        )
                    }),
                )
            });
            if cancels || !(released || down) {
                input_state.pointer_selection.cancel_text_drag();
            } else if released {
                let current = store
                    .views()
                    .get(view)
                    .ok_or(EditorError::NotFound)?
                    .clone();
                let document = store.documents().snapshot(current.document)?;
                match input_state.pointer_selection.finish_text_drag(
                    &document,
                    &current.selection,
                    modifiers.shift,
                    is_text_copy(modifiers, os.is_mac()),
                ) {
                    Some(TextDrop::Move {
                        selection,
                        target,
                        copy,
                    }) => {
                        if let Err(error) = drag_and_drop(store, view, selection, target, copy) {
                            output.errors.push(error);
                        }
                    }
                    Some(TextDrop::Select(selection)) => {
                        store.set_composition(view, None)?;
                        input_state.ime_revision = None;
                        store.break_undo_group(document.id)?;
                        store.set_view_state(view, selection, current.scroll, current.folds)?;
                    }
                    None => {}
                }
            }
        }
        if (response.has_focus()
            || has_owned_input
            || sticky_owned
            || problem_owned
            || location_owned
            || documentation_owned
            || completion_owned)
            && ui.is_enabled()
        {
            ui.memory_mut(|memory| {
                memory.set_focus_lock_filter(
                    id,
                    egui::EventFilter {
                        tab: !tab_moves_focus,
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        escape: true,
                    },
                )
            });
            let raw_events = ui.input(|input| input.raw.events.clone());
            let mut raw_next = 0;
            let events = ui.input_mut(|input| std::mem::take(&mut input.events));
            let mut remaining = Vec::new();
            for event in events {
                if (rename_active || ai_edit_owned || code_actions_active)
                    && matches!(
                        event,
                        Event::Key { .. }
                            | Event::Text(_)
                            | Event::Paste(_)
                            | Event::Copy
                            | Event::Cut
                            | Event::Ime(_)
                    )
                {
                    remaining.push(event);
                    continue;
                }
                let raw_index = egui::Context::raw_event_index(&raw_events, &event, &mut raw_next);
                if location_input.consumed.contains(&raw_index)
                    || documentation_input.consumed.contains(&raw_index)
                {
                    continue;
                }
                let route_index = raw_index;
                let (owned, lost) = ownership.get(route_index).copied().unwrap_or_default();
                if matches!(event, Event::PointerButton { pressed: true, .. }) {
                    match commit_preedit(ui, store, view, &mut input_state, &input_context) {
                        Ok(committed) => keeps_scroll |= committed,
                        Err(error) => output.errors.push(error),
                    }
                }
                if lost {
                    input_state.ime_revision = None;
                    store.set_composition(view, None)?;
                }
                if crate::editor_context_menu::owns_event(ui.ctx(), id, raw_index) {
                    remaining.push(event);
                    continue;
                }
                {
                    let request = ui.ctx().keyboard_focus_request_at(raw_index);
                    let ours = request.is_some_and(|node| {
                        node == id.accesskit_id()
                            || sticky_ids.iter().any(|id| node == id.accesskit_id())
                            || problem_ids.iter().any(|id| node == id.accesskit_id())
                    }) || ui
                        .ctx()
                        .pointer_focus_preserving_trigger_at(raw_index)
                        .is_some_and(|id| problem_ids.contains(&id));
                    if !ours
                        && (request.is_some()
                            || matches!(&event, Event::PointerButton { pos, pressed: true, .. } if !rect.contains(*pos))
                            || matches!(&event, Event::WindowFocused(false)))
                    {
                        problem_released = false;
                        input_state.problems.detach();
                    }
                    if !sticky_ids.is_empty() && ours {
                        sticky_detached = false;
                    } else if !sticky_ids.is_empty()
                        && (request.is_some()
                            || matches!(&event, Event::PointerButton { pos, pressed: true, .. } if !rect.contains(*pos))
                            || matches!(&event, Event::WindowFocused(false)))
                    {
                        sticky_released = false;
                        sticky_navigation = None;
                        sticky_detached = true;
                        ui.memory_mut(|memory| {
                            memory.surrender_focus(id);
                            for id in &sticky_ids {
                                memory.surrender_focus(*id);
                            }
                        });
                    }
                    if let Some(action) = input_state.sticky.pointer(ui.ctx(), &event, raw_index) {
                        last_editor_event = Some(raw_index);
                        sticky_released |= apply_sticky_action(
                            ui,
                            store,
                            view,
                            &mut input_state,
                            action,
                            indent.tab_size,
                            language.map(|language| language.rules),
                        )?;
                        continue;
                    }
                    if matches!(event, Event::PointerButton { .. }) {
                        let document = store.documents().snapshot(
                            store
                                .views()
                                .get(view)
                                .ok_or(EditorError::NotFound)?
                                .document,
                        )?;
                        if !input_state.problems.describes(&document)
                            || problems
                                .as_deref_mut()
                                .and_then(|provider| provider.current(store, view))
                                .is_none()
                        {
                            input_state.problems.clear();
                        }
                    }
                    if let Some(command) = input_state.problems.pointer(ui.ctx(), &event, raw_index)
                        && let Some(provider) = problems.as_deref_mut()
                    {
                        provider.execute(store, view, command)?;
                        input_state.problems.clear();
                        last_editor_event = Some(raw_index);
                        problem_released = true;
                        response.request_focus();
                        continue;
                    }
                }
                let problem_owner = problem_routes
                    .iter()
                    .position(|route| {
                        route.as_ref().is_some_and(|route| {
                            route
                                .0
                                .get(route_index)
                                .is_some_and(|(owned, _)| *owned == Some(true))
                        })
                    })
                    .or_else(|| {
                        (owned.is_none() && problem_routes.iter().all(Option::is_none))
                            .then_some(problem_start)
                            .flatten()
                    });
                let sticky_owner = sticky_routes
                    .iter()
                    .position(|route| {
                        route.as_ref().is_some_and(|route| {
                            route
                                .0
                                .get(route_index)
                                .is_some_and(|(owned, _)| *owned == Some(true))
                        })
                    })
                    .or_else(|| {
                        (owned.is_none() && sticky_routes.iter().all(Option::is_none))
                            .then_some(sticky_start)
                            .flatten()
                    });
                let fallback_focus = problem_released || !sticky_detached && response.has_focus();
                let owns_body = location_input
                    .release_at
                    .is_some_and(|index| raw_index > index)
                    || documentation_input
                        .release_at
                        .is_some_and(|index| raw_index > index)
                    || documentation_input.release_from_start
                    || input_state.completion.owns_event(ui, id, raw_index)
                    || problem_released
                    || owned.unwrap_or(fallback_focus);
                if !owns_body && sticky_owner.is_none() && problem_owner.is_none() {
                    remaining.push(event);
                    continue;
                }
                let composing = store
                    .views()
                    .get(view)
                    .is_some_and(|view| view.composition.is_some());
                if let Some(index) = problem_owner.filter(|_| !problem_released) {
                    if editor_keymap(ui, store, view, &event, composing)
                        || keymap(ui, &event, composing)
                    {
                        indent = self.follow_indent_options(store, view, &mut input_context)?;
                        continue;
                    }
                    let command = (!composing)
                        .then(|| input_state.problems.key(&event, problem_ids[index]))
                        .flatten();
                    if let Some(command) = command
                        && let Some(provider) = problems.as_deref_mut()
                    {
                        provider.execute(store, view, command)?;
                        input_state.problems.clear();
                        last_editor_event = Some(raw_index);
                        problem_released = true;
                        response.request_focus();
                        continue;
                    }
                    if execute_problem_shortcut(&mut problems, store, view, &event, composing)? {
                        last_editor_event = Some(raw_index);
                        problem_released = true;
                        response.request_focus();
                        continue;
                    }
                    if matches!(
                        event,
                        Event::Text(_)
                            | Event::Paste(_)
                            | Event::Ime(_)
                            | Event::Key {
                                key: Key::Space | Key::Enter,
                                ..
                            }
                    ) {
                        continue;
                    }
                    remaining.push(event);
                    continue;
                }
                if let Some(index) = sticky_owner.filter(|_| !sticky_released) {
                    let index = sticky_navigation.unwrap_or(index);
                    if let Some(action) = input_state.sticky.key(&event, index) {
                        last_editor_event = Some(raw_index);
                        if let crate::editor_sticky_scroll::StickyAction::Focus(index) = action {
                            sticky_navigation = Some(index);
                        }
                        sticky_released |= apply_sticky_action(
                            ui,
                            store,
                            view,
                            &mut input_state,
                            action,
                            indent.tab_size,
                            language.map(|language| language.rules),
                        )?;
                        continue;
                    }
                    if editor_keymap(ui, store, view, &event, composing)
                        || keymap(ui, &event, composing)
                    {
                        indent = self.follow_indent_options(store, view, &mut input_context)?;
                        continue;
                    }
                    if execute_problem_shortcut(&mut problems, store, view, &event, composing)? {
                        last_editor_event = Some(raw_index);
                        sticky_released = true;
                        response.request_focus();
                        continue;
                    }
                    if matches!(event, Event::Text(_) | Event::Paste(_) | Event::Ime(_)) {
                        continue;
                    }
                    remaining.push(event);
                    continue;
                }
                match self.body_input(
                    ui,
                    store,
                    view,
                    &event,
                    BodyInput {
                        state: &mut input_state,
                        output: &mut output,
                        context: &mut input_context,
                        editor_keymap: &mut editor_keymap,
                        keymap: &mut keymap,
                    },
                    BodyWidgets {
                        id,
                        raw_index,
                        problems: &mut problems,
                        completion: &mut completion,
                        documentation: &mut documentation,
                    },
                ) {
                    Ok(true) => {
                        last_editor_event = Some(raw_index);
                    }
                    Ok(false) => remaining.push(event),
                    Err(error) => output.errors.push(error),
                }
                {
                    indent = input_context.indent;
                }
            }
            ui.input_mut(|input| input.events = remaining);
        }
        let focused = if sticky_released || problem_released {
            response.request_focus();
            true
        } else {
            if !sticky_detached && let Some(index) = sticky_navigation {
                input_state.sticky.focus(ui, index);
            }
            focused
        };
        if lost_after_events || !focused || !ui.is_enabled() {
            input_state.ime_revision = None;
            store.set_composition(view, None)?;
        }
        if let Some(copied) = output.copied.take() {
            ui.ctx().copy_text(copied.text.clone());
            ui.ctx()
                .data_mut(|data| data.insert_temp(Id::new(CLIPBOARD_MEMORY), copied));
        }
        let has_folding = presentation.options.folding;
        let (fold_regions, fold_reveal) = maintain_folds(
            store,
            view,
            &mut input_state,
            has_folding.then_some(indent.tab_size),
            fold_commands,
            language.map(|language| language.rules),
        )?;
        let document = store.documents().snapshot(current.document)?;
        let tokens = tokens(store).filter(|tokens| tokens.describes(&document));
        let bracket_model = presentation
            .options
            .bracket_colors
            .map(|_| {
                store.bracket_model(
                    document.id,
                    language.map(|language| language.rules),
                    indent.tab_size,
                    tokens.map(
                        |tokens| taide_native_editor::bracket_model::BracketTokenData {
                            lines: tokens.lines,
                            styles: tokens.styles,
                        },
                    ),
                )
            })
            .transpose()?;
        let scroll_restore = store.take_scroll_restore(view)?;
        let requested_reveal = store.take_selection_reveal(view)?;
        let is_immediate_reveal = input_state
            .scroll
            .immediate_reveal
            .take()
            .is_some_and(|byte| {
                requested_reveal
                    .as_ref()
                    .is_some_and(|reveal| reveal.bytes == (byte..byte))
            });
        let mut rejoin = Rejoin(stage.rejoin());
        let defers_view_writes = stage.defers_view_writes();
        let painted = {
            let store: &EditorStore = store;
            stage.paint(ui, rect, |ui: &mut Ui| -> Result<Painted, EditorError> {
                let sticky_model = if presentation.options.sticky_scroll
                    && presentation.options.sticky_colors.is_some()
                    && crate::editor_sticky_scroll::is_available(&document)
                {
                    Some(
                        input_state.sticky.model(
                            &document,
                            indent.tab_size,
                            language.map(|language| language.rules),
                            input_state
                                .syntax_folds
                                .as_ref()
                                .filter(|syntax| syntax.describes(&document))
                                .map(|syntax| syntax.regions())
                                .or_else(|| has_folding.then_some(&fold_regions)),
                            presentation.options.sticky_model.as_ref(),
                        ),
                    )
                } else {
                    input_state.sticky.clear();
                    None
                };
                let tracked = tracked_layers(store, &document, decorations)?;
                let semantic = presentation
                    .options
                    .semantic
                    .as_ref()
                    .filter(|overlay| overlay.layer.document() == document.id)
                    .and_then(|overlay| {
                        let changes = store
                            .changes_since(document.id, overlay.layer.revision())
                            .ok()?;
                        overlay
                            .layer
                            .tracking(changes, &document.rope)
                            .filter(|layer| layer.revision() == document.revision)
                            .map(|layer| (layer, overlay))
                    });
                let mut tracked = tracked;
                if let Some(bytes) = input_state.documentation.highlight() {
                    let layer = crate::editor_documentation::highlight_layer(
                        document.revision,
                        bytes,
                        ui.visuals().dark_mode,
                    );
                    tracked.insert(0, Cow::Owned(layer));
                }
                let inline_edit = completion
                    .as_deref_mut()
                    .and_then(|provider| provider.inline_edit(store, view));
                if let Some(session) = inline_edit
                    .as_ref()
                    .filter(|session| session.preview.is_some())
                {
                    let removed = completion
                        .as_deref()
                        .and_then(|provider| provider.inline_edit_colors())
                        .map(|colors| colors.removed)
                        .unwrap_or(ui.visuals().error_fg_color);
                    let layer = DecorationLayer::new(
                        document.revision,
                        u8::MAX,
                        vec![taide_native_editor::decoration::Decoration {
                            bytes: session.range.clone(),
                            kind: taide_native_editor::decoration::DecorationKind::Inline(
                                taide_native_editor::decoration::InlineStyle {
                                    background: Some(removed.to_array()),
                                    ..Default::default()
                                },
                            ),
                            stickiness: Default::default(),
                        }],
                    );
                    tracked.push(Cow::Owned(layer));
                }
                let diagnostic_markers =
                    presentation
                        .options
                        .diagnostics
                        .as_ref()
                        .and_then(|markers| {
                            markers.tracked(
                                &document,
                                store.changes_since(document.id, markers.revision()).ok()?,
                            )
                        });
                let mut state = store
                    .views()
                    .get(view)
                    .ok_or(EditorError::NotFound)?
                    .clone();
                let projection = &mut input_context.projection;
                {
                    projection.ai_edit_zone = crate::editor_ai_edit::zone(
                        inline_edit.as_ref(),
                        &document,
                        appearance.line_height,
                    );
                    projection.color_swatches = crate::editor_color_decorators::swatches(
                        presentation.options.color_decorations.as_ref(),
                        store,
                        &document,
                    );
                }
                let preview = {
                    let preview = completion.as_deref_mut().map_or_else(
                        crate::editor_completion::Preview::default,
                        |provider| {
                            input_state.completion.preview(
                                ui,
                                store,
                                view,
                                provider,
                                presentation.options.suggest_preview,
                            )
                        },
                    );
                    projection.preview_views = if state.composition.is_some() {
                        Vec::new()
                    } else {
                        preview.views.clone()
                    };
                    preview
                };
                projection.compositions = crate::editor_composition::texts(
                    &document,
                    &state.selection,
                    state.composition.as_ref(),
                )?;
                let composition = state.composition.clone();
                let stored_selection = state.selection.clone();
                if let Some(composition) = &composition {
                    state.selection = crate::editor_composition::carets(
                        &document,
                        &stored_selection,
                        composition,
                    )?;
                    state.wrap_affinities = None;
                }
                let location_widget = locations
                    .as_deref_mut()
                    .and_then(|provider| provider.current(store, view))
                    .filter(|_| presentation.options.location_colors.is_some());
                let problem_widget = problems
                    .as_deref_mut()
                    .and_then(|provider| provider.current(store, view))
                    .filter(|widget| {
                        widget.coordinate.problem.document == document.id
                            && presentation.options.problem_colors.is_some()
                            && location_widget.is_none()
                    });
                {
                    projection.problem_zone = location_widget
                        .as_ref()
                        .map(|widget| {
                            (
                                widget.position,
                                input_state
                                    .locations
                                    .height(appearance.line_height, rect.height()),
                            )
                        })
                        .or_else(|| {
                            problem_widget.as_ref().map(|widget| {
                                (
                                    widget.position,
                                    widget.height(appearance.line_height, rect.height()),
                                )
                            })
                        });
                }
                let zone_position = projection.problem_zone;
                let ai_edit_zone = projection.ai_edit_zone;
                let extra_zones = projection.extra_zones.clone();
                let (display, stable_scroll_top) =
                    projection.map_with_stable_scroll_top(&document, &state.folds)?;
                let wrap_column = display.wrap_settings().map(|settings| settings.wrap_column);
                let head_row = |state: &ViewState, selection: usize| {
                    display.row_of_head(
                        &document,
                        state.selection.selections[selection].head,
                        state.head_at_row_end(selection, document.revision),
                    )
                };
                let painter = ui.painter().with_clip_rect(rect);
                let gutter = Gutter::measure(
                    &painter,
                    document.rope.len_lines(),
                    appearance,
                    presentation.options.folding,
                    presentation.options.gutter,
                );
                let text_rect = Rect::from_min_max(
                    pos2(rect.left() + gutter.width(), rect.top()),
                    pos2(
                        editor_right.max(rect.left() + gutter.width()),
                        rect.bottom(),
                    ),
                );
                let body_rect = Rect::from_min_max(
                    text_rect.min,
                    pos2(body_right.max(text_rect.left()), text_rect.bottom()),
                );
                let uncovered_rect = Rect::from_min_max(
                    text_rect.min,
                    pos2(uncovered_right.max(text_rect.left()), text_rect.bottom()),
                );
                let horizontal_view = if wrap_column.is_some() {
                    text_rect.width()
                } else {
                    (rect.right() - minimap_width - text_rect.left()).max(0.0)
                };
                let layout =
                    preview_layout(appearance.line_height, display, ai_edit_zone, &extra_zones);
                let ai_edit_zone_order = display.preview_views().len();
                let layout = crate::editor_code_lenses::layout(
                    layout,
                    &document,
                    display,
                    crate::editor_code_lenses::height(appearance),
                    code_lenses.as_ref(),
                );
                let layout = zone_position.map_or_else(
                    || layout.clone(),
                    |(position, height)| {
                        layout
                            .clone()
                            .with_zone(display.row_of_byte(&document, position), height)
                    },
                );
                let content_height = layout.content_height();
                let base_content_height = crate::editor_scroll::content_height(
                    content_height,
                    rect.height(),
                    appearance.line_height,
                    presentation.options.scroll_beyond_last_line,
                );
                let content_height = {
                    let width = if wrap_column.is_none() {
                        input_state.widest_line
                            + painter
                                .layout_no_wrap(
                                    " ".repeat(SCROLL_BEYOND_LAST_COLUMN),
                                    appearance.font.clone(),
                                    appearance.foreground,
                                )
                                .size()
                                .x
                            + VERTICAL_SCROLLBAR_SIZE
                    } else {
                        input_state.widest_line
                    };
                    base_content_height
                        + if presentation.options.colors.is_some()
                            && !presentation.options.scroll_beyond_last_line
                            && width > horizontal_view
                        {
                            HORIZONTAL_SCROLLBAR_SIZE
                        } else {
                            0.0
                        }
                };
                let scroll_max = (content_height - rect.height()).max(0.0);
                let reveal_viewport = |top| RevealViewport {
                    top,
                    height: rect.height(),
                    line_height: appearance.line_height,
                    has_sticky_scroll: presentation.options.sticky_scroll,
                };
                let formatting_scroll_top = formatting_scroll
                    .as_ref()
                    .filter(|request| {
                        request.revision == document.revision
                            && request.head
                                == state.selection.selections[state.selection.primary].head
                            && request.previous_scroll.y > 0.0
                    })
                    .zip(input_state.rendered_viewport.filter(|rendered| {
                        formatting_scroll.as_ref().is_some_and(|request| {
                            rendered.revision == request.previous_revision
                                && rendered.head == request.previous_head
                                && rendered.scroll_top == request.previous_scroll.y
                                && (rendered.content_height != content_height
                                    || rendered.scroll_top != state.scroll.y)
                        })
                    }))
                    .map(|(_, rendered)| {
                        (state.scroll.y + layout.row_top(head_row(&state, state.selection.primary))
                            - rendered.cursor_top)
                            .clamp(0.0, scroll_max)
                    });
                let restored_scroll_top = scroll_restore
                    .filter(|anchor| anchor.revision == document.revision)
                    .map(|anchor| {
                        anchor
                            .byte
                            .map_or(state.scroll.y, |byte| {
                                layout.row_top(display.row_of_byte(&document, byte))
                                    - anchor.delta_top
                            })
                            .clamp(0.0, scroll_max)
                    });
                state.scroll.y = restored_scroll_top
                    .or(formatting_scroll_top)
                    .or(stable_scroll_top)
                    .unwrap_or(state.scroll.y)
                    .min(scroll_max);
                let sticky_reveal = input_state.sticky.take_fold_reveal();
                let did_fold_reveal = fold_reveal.is_some() || sticky_reveal.is_some();
                if let Some(reveal) = fold_reveal {
                    let primary = state.selection.selections[state.selection.primary];
                    let row = display.row_of_byte(
                        &document,
                        match reveal {
                            FoldReveal::Head => primary.head,
                            FoldReveal::SelectionStart => primary.anchor.min(primary.head),
                            FoldReveal::LineStart(line) => document
                                .rope
                                .line_to_byte(line.min(document.rope.len_lines() - 1)),
                        },
                    );
                    state.scroll.y = reveal_viewport(state.scroll.y)
                        .scroll_top(RevealedRows {
                            rows: Rangef::new(layout.row_top(row), layout.row_bottom(row)),
                            place: RevealPlace::CenterIfOutside,
                            is_minimal: false,
                            has_many_cursors: false,
                        })
                        .unwrap_or(state.scroll.y)
                        .clamp(0.0, scroll_max);
                }
                let is_cursor_key = std::mem::take(&mut input_state.scroll.by_cursor_key);
                let is_select_all = std::mem::take(&mut input_state.scroll.by_select_all);
                let pointer_reveal = input_state.scroll.pointer_reveal.take();
                let moved = !keeps_scroll
                    && (document.revision != previous.revision
                        || is_cursor_key
                        || (!is_select_all && stored_selection != current.selection)
                        || (composition.is_some() && composition != current.composition))
                    || requested_reveal.is_some();
                let pointer_reveal = pointer_reveal.filter(|_| !moved);
                let moved = moved || pointer_reveal.is_some();
                let revealed = if moved {
                    revealed_targets(
                        &document,
                        display,
                        &state,
                        requested_reveal.as_ref().map(|reveal| &reveal.bytes),
                    )
                } else {
                    Vec::new()
                };
                let is_minimal_reveal = pointer_reveal.is_some() || is_immediate_reveal;
                let caret_row = head_row(&state, state.selection.primary);
                let can_reveal_after_restore =
                    restored_scroll_top.is_none() || requested_reveal.is_some();
                let can_reveal_after_restore =
                    can_reveal_after_restore || last_editor_event.is_some();
                if moved && formatting_scroll_top.is_none() && can_reveal_after_restore {
                    let from = if stable_scroll_top.is_some() || restored_scroll_top.is_some() {
                        state.scroll.y
                    } else {
                        input_state.scroll.y.future(state.scroll.y)
                    };
                    let first = revealed.iter().map(|target| target.rows.start).min();
                    let last = revealed.iter().map(|target| target.rows.end).max();
                    state.scroll.y = first
                        .zip(last)
                        .and_then(|(first, last)| {
                            reveal_viewport(from).scroll_top(RevealedRows {
                                rows: Rangef::new(layout.row_top(first), layout.row_bottom(last)),
                                place: requested_reveal
                                    .as_ref()
                                    .map_or(RevealPlace::Nearest, reveal_place),
                                is_minimal: is_minimal_reveal,
                                has_many_cursors: revealed.len() > 1,
                            })
                        })
                        .unwrap_or(from)
                        .clamp(0.0, scroll_max);
                }
                if let Some((line, index)) = sticky_reveal {
                    let row = display.row_of_byte(
                        &document,
                        document
                            .rope
                            .line_to_byte(line.min(document.rope.len_lines() - 1)),
                    );
                    state.scroll.y = (layout.row_top(row) - index as f32 * appearance.line_height
                        + 1.0)
                        .clamp(0.0, scroll_max);
                }
                let minimap_input =
                    minimap_dimensions
                        .zip(minimap_rect)
                        .map(|(dimensions, map_rect)| {
                            let map_layout = input_state.minimap.layout(
                                &document,
                                dimensions,
                                crate::editor_minimap_layout::MinimapViewport::new(
                                    display.row_count(),
                                    f64::from(rect.height()),
                                    f64::from(appearance.line_height),
                                    f64::from(state.scroll.y),
                                    f64::from(content_height),
                                    presentation.options.scroll_beyond_last_line,
                                ),
                            );
                            input_state.minimap.interact(
                                ui,
                                id,
                                map_rect,
                                &map_layout,
                                dimensions,
                                crate::editor_minimap::ScrollExtent {
                                    viewport_height: rect.height(),
                                    line_height: appearance.line_height,
                                    row_count: display.row_count(),
                                },
                            )
                        });
                let location_hovered = location_widget.is_some()
                    && layout.zone().is_some_and(|zone| {
                        ui.input(|input| input.pointer.hover_pos())
                            .is_some_and(|point| {
                                Rect::from_min_max(
                                    pos2(rect.left(), rect.top() + zone.start - state.scroll.y),
                                    pos2(editor_right, rect.top() + zone.end - state.scroll.y),
                                )
                                .contains(point)
                            })
                    });
                let (wheel, precise_wheel) = if ui.is_enabled()
                    && !location_hovered
                    && !input_state.documentation.contains_pointer(ui)
                    && !input_state.completion.contains_pointer(ui)
                    && (response.hovered()
                        || is_overlay_widget_hovered
                        || scrollbar_strip.as_ref().is_some_and(Response::hovered)
                        || minimap_input
                            .as_ref()
                            .is_some_and(|input| input.response.hovered())
                        || input_state.sticky.focus_ids().iter().any(|id| {
                            ui.ctx()
                                .read_response(*id)
                                .is_some_and(|response| response.hovered())
                        })) {
                    input_state.scroll.wheel(ui)
                } else {
                    (Vec2::ZERO, false)
                };
                let is_scrolled_by_key = std::mem::take(&mut input_state.scroll.by_key);
                let requested_scroll_y = minimap_input
                    .as_ref()
                    .filter(|input| {
                        !((moved || did_fold_reveal || sticky_reveal.is_some())
                            && last_editor_event
                                .zip(input.event_index)
                                .is_some_and(|(editor, map)| editor > map))
                    })
                    .and_then(|input| input.requested_scroll.map(|(scroll, _)| scroll))
                    .or_else(|| {
                        if wheel.y != 0.0 {
                            return Some(input_state.scroll.y.future(state.scroll.y) - wheel.y);
                        }
                        (moved
                            || did_fold_reveal
                            || is_scrolled_by_key
                            || restored_scroll_top.is_some())
                        .then_some(state.scroll.y)
                    });
                let pressed = scrollbar_strip
                    .as_ref()
                    .filter(|strip| strip.is_pointer_button_down_on())
                    .unwrap_or(&response);
                let press = PointerPress {
                    down: ui.is_enabled()
                        && pressed.is_pointer_button_down_on()
                        && ui.input(|input| input.pointer.primary_down()),
                    origin: ui.input(|input| input.pointer.press_origin()),
                    position: pressed.interact_pointer_pos(),
                };
                let was_scrolling = input_state.scrollbar_drag.is_some();
                let vertical = Scrollbar::new(
                    ScrollAxis::Vertical,
                    Rect::from_min_max(
                        pos2(
                            (rect.right() - VERTICAL_SCROLLBAR_SIZE).max(rect.left()),
                            rect.top(),
                        ),
                        rect.max,
                    ),
                    rect.height(),
                    content_height,
                );
                let mut vertical = vertical;
                if let Some(scrollbar) = &vertical {
                    state.scroll.y = scrollbar.drag(&mut input_state, &press, state.scroll.y);
                }
                {
                    let dragging = input_state.scrollbar_drag.is_some();
                    let reveal_from = input_state.scroll.reveal_from;
                    let target = if dragging || reveal_from.is_some() {
                        Some(state.scroll.y)
                    } else {
                        requested_scroll_y.or_else(|| {
                            (external_scroll
                                || stable_scroll_top.is_some()
                                || formatting_scroll_top.is_some()
                                || restored_scroll_top.is_some())
                            .then_some(state.scroll.y)
                        })
                    };
                    let from = reveal_from.map_or(current.scroll.y, |scroll| scroll.y);
                    state.scroll.y = input_state.scroll.y.sample(
                        ui,
                        from,
                        target,
                        scroll_max,
                        rect.height(),
                        !presentation.options.smooth_scrolling
                            || is_immediate_reveal
                            || precise_wheel
                            || dragging
                            || minimap_input.as_ref().is_some_and(|input| {
                                input
                                    .requested_scroll
                                    .is_some_and(|(_, immediate)| immediate)
                            })
                            || (external_scroll && reveal_from.is_none())
                            || stable_scroll_top.is_some()
                            || formatting_scroll_top.is_some()
                            || restored_scroll_top.is_some(),
                    );
                }
                let visible = layout.visible_rows(state.scroll.y, rect.height(), ROW_OVERSCAN);
                let visible_lines = if visible.is_empty() {
                    0..0
                } else {
                    display.segment(&document, visible.start).line
                        ..display.segment(&document, visible.end - 1).line + 1
                };
                let decorations = frame_decorations(&document, &tracked, visible_lines);
                let row_layout = RowLayout {
                    painter: &painter,
                    document: &document,
                    display,
                    appearance,
                    half_leading: half_leading(&painter, appearance),
                    tab_size: indent.tab_size,
                    tokens,
                    preview_styles: &preview.styles,
                    preview_colors: presentation.options.completion_colors.map_or_else(
                        || {
                            crate::editor_completion::PreviewColors::for_dark_mode(
                                ui.visuals().dark_mode,
                            )
                        },
                        |colors| colors.preview,
                    ),
                    hint_colors: inlay_hints
                        .as_ref()
                        .filter(|hints| hints.describes(&document))
                        .map(|hints| hints.colors),
                    bold_family: registered_family(ui, presentation.options.bold_family.as_ref()),
                    decorations: &decorations,
                    brackets: bracket_model
                        .as_deref()
                        .zip(presentation.options.bracket_colors.as_ref())
                        .filter(|_| presentation.options.bracket_pair_colorization),
                    semantic: semantic
                        .as_ref()
                        .map(|(layer, overlay)| (&**layer, &*overlay.styles)),
                };
                let mut rows: Vec<Row> = visible
                    .clone()
                    .map(|index| {
                        row_layout.row(
                            index,
                            pos2(
                                text_rect.left(),
                                rect.top() + layout.row_top(index) - state.scroll.y,
                            ),
                        )
                    })
                    .collect();
                if !has_folding {
                    for row in &mut rows {
                        row.heads_hidden_lines = false;
                        row.segment.ends_folded = false;
                    }
                }
                if input_state.widest_document != Some(document.id)
                    || input_state.widest_wrap_column != wrap_column
                    || (visible.start == 0 && visible.end == display.row_count())
                {
                    input_state.widest_document = Some(document.id);
                    input_state.widest_wrap_column = wrap_column;
                    input_state.widest_line = 0.0;
                }
                input_state.widest_line = rows
                    .iter()
                    .map(|row| row.galley.size().x.ceil())
                    .fold(input_state.widest_line, f32::max);
                let beyond_last_column = painter
                    .layout_no_wrap(
                        " ".repeat(SCROLL_BEYOND_LAST_COLUMN),
                        appearance.font.clone(),
                        appearance.foreground,
                    )
                    .size()
                    .x;
                let text_width = text_rect.width().max(0.0);
                let content_width = if wrap_column.is_some() {
                    input_state.widest_line
                } else {
                    input_state.widest_line + beyond_last_column + VERTICAL_SCROLLBAR_SIZE
                };
                let scroll_x_max = (content_width - horizontal_view).max(0.0);
                let wheel_target_x =
                    (wheel.x != 0.0).then(|| input_state.scroll.x.future(state.scroll.x) - wheel.x);
                if moved
                    && can_reveal_after_restore
                    && pointer_reveal != Some(PointerReveal::Line)
                    && let Some(target) = revealed_columns(&rows, &revealed)
                {
                    let scroll_x =
                        scroll_x_revealing(state.scroll.x, target, text_width, is_minimal_reveal);
                    if revealed.len() == 1 || target.span() < text_width {
                        state.scroll.x = scroll_x;
                    }
                }
                state.scroll.x = state.scroll.x.clamp(0.0, scroll_x_max);
                let horizontal = Scrollbar::new(
                    ScrollAxis::Horizontal,
                    Rect::from_min_max(
                        pos2(
                            text_rect.left(),
                            (rect.bottom() - HORIZONTAL_SCROLLBAR_SIZE).max(rect.top()),
                        ),
                        pos2(
                            text_rect
                                .right()
                                .min(rect.right() - VERTICAL_SCROLLBAR_SIZE)
                                .max(text_rect.left()),
                            rect.bottom(),
                        ),
                    ),
                    horizontal_view,
                    content_width,
                );
                if let Some(scrollbar) = &horizontal {
                    state.scroll.x = scrollbar.drag(&mut input_state, &press, state.scroll.x);
                }
                let content_height = {
                    let adjusted = base_content_height
                        + if presentation.options.colors.is_some()
                            && !presentation.options.scroll_beyond_last_line
                            && horizontal.is_some()
                        {
                            HORIZONTAL_SCROLLBAR_SIZE
                        } else {
                            0.0
                        };
                    if adjusted != content_height {
                        let previous_y = state.scroll.y;
                        vertical = Scrollbar::new(
                            ScrollAxis::Vertical,
                            Rect::from_min_max(
                                pos2(
                                    (rect.right() - VERTICAL_SCROLLBAR_SIZE).max(rect.left()),
                                    rect.top(),
                                ),
                                rect.max,
                            ),
                            rect.height(),
                            adjusted,
                        );
                        if let Some(scrollbar) = &vertical {
                            state.scroll.y =
                                scrollbar.drag(&mut input_state, &press, state.scroll.y);
                        }
                        let dragging = input_state.scrollbar_drag.is_some();
                        let reveal_from = input_state.scroll.reveal_from;
                        let target =
                            if dragging || reveal_from.is_some() || restored_scroll_top.is_some() {
                                Some(state.scroll.y)
                            } else {
                                requested_scroll_y
                            };
                        state.scroll.y = input_state.scroll.y.sample(
                            ui,
                            reveal_from.map_or(current.scroll.y, |scroll| scroll.y),
                            target,
                            (adjusted - rect.height()).max(0.0),
                            rect.height(),
                            !presentation.options.smooth_scrolling
                                || is_immediate_reveal
                                || precise_wheel
                                || dragging
                                || (external_scroll && reveal_from.is_none())
                                || stable_scroll_top.is_some()
                                || restored_scroll_top.is_some(),
                        );
                        for row in &mut rows {
                            row.origin.y += previous_y - state.scroll.y;
                        }
                    }
                    adjusted
                };
                {
                    let dragging = input_state.scrollbar_drag.is_some();
                    let reveal_from = input_state.scroll.reveal_from.take();
                    let target = if dragging || moved || reveal_from.is_some() {
                        Some(state.scroll.x)
                    } else {
                        wheel_target_x.or_else(|| {
                            (external_scroll
                                || stable_scroll_top.is_some()
                                || restored_scroll_top.is_some())
                            .then_some(state.scroll.x)
                        })
                    };
                    let from = reveal_from.map_or(current.scroll.x, |scroll| scroll.x);
                    state.scroll.x = input_state.scroll.x.sample(
                        ui,
                        from,
                        target,
                        scroll_x_max,
                        text_width,
                        !presentation.options.smooth_scrolling
                            || is_immediate_reveal
                            || precise_wheel
                            || dragging
                            || (external_scroll && reveal_from.is_none())
                            || stable_scroll_top.is_some()
                            || restored_scroll_top.is_some(),
                    );
                    input_state
                        .scroll
                        .rendered(vec2(state.scroll.x, state.scroll.y));
                }
                let scrolling = was_scrolling || input_state.scrollbar_drag.is_some();
                if !press.down {
                    input_state.scrollbar_drag = None;
                }
                for row in &mut rows {
                    row.origin.x -= state.scroll.x;
                }
                let mut writes = vec![ViewWrite::State {
                    selection: stored_selection.clone(),
                    scroll: state.scroll.clone(),
                    folds: state.folds.clone(),
                }];
                let sticky_layout = sticky_model
                    .as_ref()
                    .map_or_else(Default::default, |model| {
                        let visible = layout.visible_rows(state.scroll.y, rect.height(), 0);
                        let lines = if visible.is_empty() {
                            0..0
                        } else {
                            display.segment(&document, visible.start).line
                                ..display.segment(&document, visible.end - 1).line + 1
                        };
                        model.layout(
                            &taide_native_editor::sticky_model::StickyViewport {
                                visible_lines: lines,
                                scroll_top: state.scroll.y,
                                height: rect.height(),
                                line_height: appearance.line_height,
                            },
                            &hidden_lines(&document.rope, &state.folds),
                            |line| {
                                layout.row_top(
                                    display
                                        .row_of_byte(&document, document.rope.line_to_byte(line)),
                                )
                            },
                            |line| layout.row_top(display.rows_of_line(line).end),
                        )
                    });
                let sticky_rect = Rect::from_min_max(
                    rect.min,
                    pos2(
                        (rect.right() - minimap_width - VERTICAL_SCROLLBAR_SIZE).max(rect.left()),
                        rect.top() + sticky_layout.height(appearance.line_height),
                    ),
                );
                let is_sticky_press = press.origin.is_some_and(|origin| {
                    sticky_rect.contains(origin) && sticky_rect.height() > 0.0
                });
                let mut code_lens_output = input_state.code_lenses.show(
                    ui,
                    crate::editor_code_lenses::Frame {
                        id,
                        document: &document,
                        display,
                        layout: &layout,
                        rows: &row_layout,
                        appearance,
                        rect,
                        text_rect: Rect::from_min_max(
                            pos2(text_rect.left(), sticky_rect.bottom()),
                            text_rect.max,
                        ),
                        scroll: vec2(state.scroll.x, state.scroll.y),
                    },
                    code_lenses.as_ref(),
                );
                let code_lens_shapes = std::mem::take(&mut code_lens_output.shapes);
                let is_code_lens_press = press.origin.is_some_and(|origin| {
                    code_lens_output
                        .geometry
                        .zones
                        .iter()
                        .any(|zone| zone.contains(origin))
                });
                let fold_placeholder_width = painter
                    .layout_no_wrap(
                        FOLD_PLACEHOLDER.into(),
                        appearance.font.clone(),
                        appearance.foreground,
                    )
                    .size()
                    .x
                    + FOLD_PLACEHOLDER_MARGIN_EM * appearance.font.size;
                let fold_target = |position: Pos2| {
                    if !has_folding || !rect.contains(position) {
                        return None;
                    }
                    if sticky_rect.height() > 0.0 && sticky_rect.contains(position) {
                        return None;
                    }
                    let row = rows.iter().find(|row| {
                        (row.origin.y..row.origin.y + appearance.line_height).contains(&position.y)
                    })?;
                    let is_on_control = gutter.fold_click_zone(rect.left()).contains(position.x);
                    let is_on_folded_end = row.segment.ends_folded
                        && text_rect.contains(position)
                        && row.byte_at(position) == row.segment.bytes.end
                        && position.x
                            < row.fold_placeholder_left(appearance) + fold_placeholder_width;
                    (is_on_control || is_on_folded_end).then_some(FoldPress {
                        line: row.segment.line,
                        is_on_control,
                    })
                };
                let (is_fold_button_pressed, is_fold_button_released, is_middle_released) = ui
                    .input(|input| {
                        let pointer = &input.pointer;
                        (
                            pointer.button_pressed(PointerButton::Primary)
                                || pointer.button_pressed(PointerButton::Middle),
                            pointer.button_released(PointerButton::Primary)
                                || pointer.button_released(PointerButton::Middle),
                            pointer.button_released(PointerButton::Middle),
                        )
                    });
                let problem_rect = layout.zone().map(|zone| {
                    Rect::from_min_max(
                        pos2(rect.left(), rect.top() + zone.start - state.scroll.y),
                        pos2(editor_right, rect.top() + zone.end - state.scroll.y),
                    )
                });
                let is_problem_press = link_pointer
                    || problem_rect
                        .is_some_and(|rect| press.origin.is_some_and(|point| rect.contains(point)));
                let is_code_action_press = !rename_active
                    && ui.is_enabled()
                    && ui.input(|input| input.raw.focused)
                    && ui.memory(|memory| memory.has_focus(id))
                    && code_actions.as_ref().is_some_and(|(provider, _)| {
                        let Some(session) = provider.current(store, view) else {
                            return false;
                        };
                        !session.menu_open
                            && session
                                .actions
                                .iter()
                                .any(|action| action.disabled.is_none())
                            && session.bulb.is_some_and(|bulb| {
                                crate::editor_geometry::caret_rect(
                                    &rows,
                                    rect,
                                    appearance.line_height,
                                    bulb.anchor,
                                )
                                .is_some_and(|anchor| {
                                    let bulb_rect = crate::editor_code_actions::bulb_rect(
                                        anchor,
                                        bulb.gutter.then_some(rect.left()),
                                    );
                                    press
                                        .origin
                                        .is_some_and(|origin| bulb_rect.contains(origin))
                                })
                            })
                    });
                if is_fold_button_pressed {
                    input_state.fold_press = press
                        .origin
                        .filter(|_| {
                            !is_code_action_press
                                && !is_code_lens_press
                                && ui.is_enabled()
                                && response.is_pointer_button_down_on()
                        })
                        .and_then(fold_target);
                }
                let fold_press = input_state.fold_press;
                if is_fold_button_released {
                    input_state.fold_press = None;
                }
                let is_pressed =
                    ui.input(|input| input.pointer.button_pressed(PointerButton::Primary));
                if !press.down && !is_pressed && !response.clicked() && !response.dragged() {
                    input_state.pointer_selection.finish_drag();
                }
                let is_dragging =
                    press.down && !is_pressed && input_state.pointer_selection.is_dragging();
                let is_selection_press = !is_sticky_press
                    && !is_problem_press
                    && !is_code_action_press
                    && !is_code_lens_press
                    && !fold_press.is_some_and(|press| press.is_on_control)
                    && (press.down
                        || response.clicked()
                        || response.drag_started()
                        || response.dragged())
                    && press.origin.is_none_or(|origin| {
                        text_rect.x_range().contains(origin.x)
                            || gutter.is_line_number(rect.left(), origin.x)
                    });
                let is_pointer_selection =
                    !scrolling && !rows.is_empty() && (is_dragging || is_selection_press);
                if is_pointer_selection && let Some(pointer) = response.interact_pointer_pos() {
                    let content_right = (rect.right() - minimap_width - VERTICAL_SCROLLBAR_SIZE)
                        .max(text_rect.left());
                    let outside = (!is_pressed
                        && input_state.pointer_selection.is_selecting(pointer))
                    .then(|| {
                        Outside::of(pointer, rect, Rangef::new(text_rect.left(), content_right))
                    })
                    .flatten();
                    let drag_scroll = outside.filter(|_| press.down).and_then(|outside| {
                        let is_vertical = matches!(outside.edge, Edge::Above | Edge::Below);
                        let room = match outside.edge {
                            Edge::Above => state.scroll.y,
                            Edge::Below => content_height - rect.height() - state.scroll.y,
                            Edge::Left => state.scroll.x,
                            Edge::Right => scroll_x_max - state.scroll.x,
                        };
                        if room <= 0.0 {
                            return None;
                        }
                        let seconds = input_state
                            .pointer_selection
                            .scroll_seconds(ui.input(|input| input.time));
                        let points = if is_vertical {
                            outside.speed(rect.height(), appearance.line_height)
                                * appearance.line_height
                        } else {
                            let unit = full_width(&painter, appearance);
                            outside.speed(horizontal_view, unit) * unit * DRAG_SCROLL_X_RATIO
                        };
                        let distance = (points * seconds).min(room);
                        let delta = match outside.edge {
                            Edge::Above => vec2(0.0, -distance),
                            Edge::Below => vec2(0.0, distance),
                            Edge::Left => vec2(-distance, 0.0),
                            Edge::Right => vec2(distance, 0.0),
                        };
                        ui.ctx().request_repaint();
                        Some(ScrollPosition {
                            x: state.scroll.x + delta.x,
                            y: state.scroll.y + delta.y,
                        })
                    });
                    if drag_scroll.is_none() {
                        input_state.pointer_selection.stop_scrolling();
                    }
                    let last_row = |covered: f32| {
                        layout.row_at(
                            state.scroll.y + rect.height() - covered - DRAG_SCROLL_EDGE_INSET,
                        )
                    };
                    let edge_row = outside.and_then(|outside| match outside.edge {
                        Edge::Above => Some(layout.row_at(state.scroll.y)),
                        Edge::Below => Some(last_row(0.0)),
                        Edge::Left | Edge::Right => None,
                    });
                    let target = edge_row
                        .unwrap_or_else(|| layout.row_at(pointer.y - rect.top() + state.scroll.y))
                        .min(display.row_count() - 1);
                    let row_at = |index| {
                        row_layout.row(
                            index,
                            pos2(
                                text_rect.left() - state.scroll.x,
                                rect.top() + layout.row_top(index) - state.scroll.y,
                            ),
                        )
                    };
                    let row = row_at(target);
                    {
                        let head = match outside.map(|outside| outside.edge) {
                            Some(Edge::Above) => row.segment.bytes.start,
                            Some(Edge::Below)
                                if drag_scroll.is_none()
                                    || pointer.x >= content_right
                                    || last_row(
                                        horizontal
                                            .map_or(0.0, |scrollbar| scrollbar.track.height()),
                                    ) != target =>
                            {
                                row.segment.bytes.end
                            }
                            _ => row.byte_at(pointer),
                        };
                        let offset = pointer.y - rect.top() + state.scroll.y;
                        let is_after_lines = offset >= layout.content_height();
                        let is_in_row =
                            (layout.row_top(target)..layout.row_bottom(target)).contains(&offset);
                        let selection_start =
                            state.selection.selections[state.selection.primary].anchor;
                        let zone_at = |offset: f32| {
                            zone_positions(&layout, display.row_count(), offset, |row| {
                                display.segment(&document, row).bytes
                            })
                        };
                        let is_over_horizontal_scrollbar =
                            horizontal.is_some_and(|scrollbar| scrollbar.track.contains(pointer));
                        let document_end = document.rope.len_bytes();
                        let is_over_layer = ui
                            .ctx()
                            .layer_id_at(pointer)
                            .is_some_and(|layer| layer != ui.layer_id());
                        let is_over_widget = is_over_layer
                            || sticky_rect.height() > 0.0 && sticky_rect.contains(pointer)
                            || presentation
                                .options
                                .overlay_widgets
                                .iter()
                                .any(|widget| widget.contains(pointer));
                        let drag_target = (!is_over_widget)
                            .then(|| {
                                if pointer.y < rect.top() {
                                    let above =
                                        (state.scroll.y - (rect.top() - pointer.y)).max(0.0);
                                    return zone_at(above)
                                        .and_then(|zone| zone.jump(selection_start))
                                        .or(Some(
                                            display
                                                .segment(&document, layout.row_at(above))
                                                .bytes
                                                .start,
                                        ));
                                }
                                if pointer.y > rect.bottom() {
                                    return zone_at(offset)
                                        .and_then(|zone| zone.jump(selection_start))
                                        .or(Some(
                                            display
                                                .segment(&document, layout.row_at(offset))
                                                .bytes
                                                .end,
                                        ));
                                }
                                if pointer.x <= text_rect.left() {
                                    return Some(row.segment.bytes.start);
                                }
                                if pointer.x >= content_right || is_over_horizontal_scrollbar {
                                    return Some(row.segment.bytes.end);
                                }
                                if let Some(zone) = zone_at(offset) {
                                    if zone.is_overlay {
                                        return None;
                                    }
                                    return zone
                                        .jump(selection_start)
                                        .or(zone.before)
                                        .or(zone.after);
                                }
                                Some(if is_after_lines { document_end } else { head })
                            })
                            .flatten();
                        let drop_target = (rect.contains(pointer)
                            && !is_over_widget
                            && !is_over_horizontal_scrollbar
                            && pointer.x < content_right)
                            .then(|| {
                                if is_after_lines {
                                    return Some(document_end);
                                }
                                if !is_in_row {
                                    return None;
                                }
                                if pointer.x < text_rect.left() {
                                    return Some(row.segment.bytes.start);
                                }
                                Some(head)
                            })
                            .flatten();
                        let on_text = pointer.x >= text_rect.left()
                            && pointer.x < content_right
                            && is_in_row
                            && !is_after_lines
                            && pointer.x < row.caret_rect(row.segment.bytes.end).left();
                        let (pressed, modifiers, time) = ui.input(|input| {
                            (
                                input.pointer.button_pressed(PointerButton::Primary),
                                input.modifiers,
                                input.time,
                            )
                        });
                        let options = ui.ctx().options(|options| options.input_options);
                        let input = PointerInput {
                            pressed,
                            down: press.down,
                            head,
                            row: target,
                            position: pointer,
                            modifiers,
                            time,
                            max_click_dist: options.max_click_dist,
                            max_double_click_delay: options.max_double_click_delay,
                            gutter: gutter.is_line_number(rect.left(), pointer.x),
                            on_text,
                            drag_target,
                            drop_target,
                            focused,
                            is_outside: outside.is_some(),
                        };
                        let update = input_state.pointer_selection.update(
                            &document,
                            &state.selection,
                            input,
                            row_at,
                            |byte| display.row_of_byte(&document, byte),
                            language,
                        );
                        if update.is_none()
                            && let Some(scroll) = drag_scroll.clone()
                        {
                            writes.push(ViewWrite::State {
                                selection: stored_selection.clone(),
                                scroll,
                                folds: state.folds.clone(),
                            });
                        }
                        if let Some(update) = update {
                            if update.reveal != PointerReveal::Nothing
                                && update.selection != state.selection
                            {
                                input_state.scroll.pointer_reveal = Some(update.reveal);
                                ui.ctx().request_repaint();
                            }
                            state.selection = update.selection;
                            state.wrap_affinities = (display.row_of_byte(&document, head)
                                != row.index)
                                .then(|| WrapAffinities {
                                    revision: document.revision,
                                    heads_at_row_end: state
                                        .selection
                                        .selections
                                        .iter()
                                        .map(|selection| selection.head == head)
                                        .collect(),
                                });
                            state.composition = None;
                            input_state.ime_revision = None;
                            ui.memory_mut(|memory| memory.interrupt_ime());
                            writes.push(ViewWrite::Pointer {
                                document: document.id,
                                selection: state.selection.clone(),
                                scroll: drag_scroll.unwrap_or_else(|| state.scroll.clone()),
                                folds: state.folds.clone(),
                                wrap_affinities: state.wrap_affinities.clone(),
                            });
                        }
                        if let Some(byte) = input_state.pointer_selection.take_text_reveal() {
                            writes.push(ViewWrite::Reveal { byte });
                        }
                        if input_state.pointer_selection.is_moving_text() {
                            ui.ctx()
                                .set_cursor_icon(if is_text_copy(modifiers, os.is_mac()) {
                                    egui::CursorIcon::Copy
                                } else {
                                    egui::CursorIcon::Default
                                });
                        }
                    }
                }
                if ui.is_enabled() && !input_state.pointer_selection.has_grabbed_text() {
                    let cursor = if is_pointer_selection && press.down {
                        Some(egui::CursorIcon::Text)
                    } else {
                        response
                            .hover_pos()
                            .filter(|_| response.hovered())
                            .and_then(|pointer| {
                                let offset = pointer.y - rect.top() + state.scroll.y;
                                let is_covered = ui
                                    .ctx()
                                    .layer_id_at(pointer)
                                    .is_some_and(|layer| layer != ui.layer_id())
                                    || presentation
                                        .options
                                        .overlay_widgets
                                        .iter()
                                        .any(|widget| widget.contains(pointer))
                                    || sticky_rect.height() > 0.0 && sticky_rect.contains(pointer)
                                    || [vertical, horizontal]
                                        .iter()
                                        .flatten()
                                        .any(|scrollbar| scrollbar.track.contains(pointer))
                                    || layout.zone().is_some_and(|zone| zone.contains(&offset))
                                    || code_lens_output
                                        .geometry
                                        .decorations
                                        .iter()
                                        .any(|decoration| decoration.contains(pointer));
                                if is_covered {
                                    return None;
                                }
                                if fold_target(pointer).is_some_and(|target| {
                                    !target.is_on_control
                                        || FoldingModel::with_manual(
                                            &fold_regions,
                                            &document,
                                            &state.folds,
                                            &state.manual_folds,
                                        )
                                        .header(target.line)
                                        .is_some()
                                }) {
                                    return Some(egui::CursorIcon::PointingHand);
                                }
                                if !text_rect.x_range().contains(pointer.x) {
                                    return None;
                                }
                                if rows
                                    .iter()
                                    .flat_map(Row::swatches)
                                    .any(|(_, _, swatch)| swatch.contains(pointer))
                                {
                                    return Some(egui::CursorIcon::PointingHand);
                                }
                                Some(egui::CursorIcon::Text)
                            })
                    };
                    if let Some(cursor) = cursor {
                        ui.ctx().set_cursor_icon(cursor);
                    }
                }
                if is_fold_button_released
                    && let Some(pressed) = fold_press
                    && ui
                        .input(|input| input.pointer.interact_pos())
                        .and_then(fold_target)
                        == Some(pressed)
                {
                    let modifiers = ui.input(|input| input.modifiers);
                    let toggle = if modifiers.alt {
                        FoldToggle::Surrounding
                    } else if modifiers.shift || is_middle_released {
                        FoldToggle::Recursive
                    } else {
                        FoldToggle::Region
                    };
                    writes.push(ViewWrite::Fold {
                        click: FoldClick {
                            line: pressed.line,
                            is_on_control: pressed.is_on_control,
                            toggle,
                        },
                    });
                }
                let text_painter = painter.with_clip_rect(body_rect);
                let (selection_color, active_line_number) = presentation.options.colors.map_or(
                    (appearance.selection, appearance.muted),
                    |colors| {
                        (
                            if focused && ui.is_enabled() {
                                appearance.selection
                            } else {
                                colors.inactive_selection
                            },
                            colors.active_line_number,
                        )
                    },
                );
                let layers = Layers {
                    painter: &painter,
                    text_painter: &text_painter,
                    rect,
                    text_rect: uncovered_rect,
                    gutter,
                    appearance,
                    decorations: &decorations,
                    gutter_backgrounds: &extras.gutter_backgrounds,
                    line_end_fills: &extras.line_end_fills,
                    current_line_right: if minimap_rect.is_some() {
                        text_rect.right()
                    } else {
                        rect.right()
                    },
                    selection: selection_color,
                    active_line_number,
                };
                let primary = state.selection.selections[state.selection.primary];
                let bracket_matches = bracket_model.as_deref().map_or_else(Vec::new, |model| {
                    let focused = ui.is_enabled()
                        && (response.has_focus()
                            || presentation.options.bracket_widget_focus
                            || ui.memory(|memory| {
                                input_state
                                    .sticky
                                    .focus_ids()
                                    .iter()
                                    .any(|id| memory.has_focus(*id))
                            }));
                    crate::editor_brackets::matching_brackets(model, &state.selection, focused)
                });
                let head_rows: Vec<usize> = (0..state.selection.selections.len())
                    .map(|selection| head_row(&state, selection))
                    .collect();
                let primary_row = head_rows[state.selection.primary];
                let highlighted_lines = if state
                    .selection
                    .selections
                    .iter()
                    .all(|selection| selection.anchor == selection.head)
                {
                    let mut lines = head_rows
                        .iter()
                        .map(|row| display.segment(&document, *row).line)
                        .collect::<Vec<_>>();
                    lines.sort_unstable();
                    lines
                } else {
                    Vec::new()
                };
                let selection_bands =
                    selection_bands(&rows, &state.selection, half_width(&painter, appearance));
                let carets = Carets {
                    selections: &state.selection,
                    selection_bands: &selection_bands,
                    head_rows: &head_rows,
                    primary_row,
                    primary_line: display.segment(&document, primary_row).line,
                    highlighted_lines: &highlighted_lines,
                    focused: focused
                        && presentation.options.cursor_style == CursorStyle::LineThin
                        && presentation.options.cursor_blinking == CursorBlinking::Solid
                        && !presentation.options.smooth_caret
                        && presentation.options.colors.is_none(),
                };
                layers.background();
                if !presentation.options.rulers.is_empty() || bracket_model.is_some() {
                    for row in &rows {
                        layers.row_background(row, &carets);
                    }
                    crate::editor_display::rulers(
                        &text_painter,
                        text_rect,
                        vec2(state.scroll.x, state.scroll.y),
                        content_height.max(rect.height()),
                        appearance,
                        &presentation.options,
                    );
                    if let Some(model) = bracket_model.as_deref() {
                        crate::editor_brackets::paint_guides(
                            &text_painter,
                            crate::editor_brackets::GuideFrame {
                                document: &document,
                                display,
                                rows: &rows,
                                model,
                                primary: primary.head,
                                tab_size: indent.tab_size,
                                appearance,
                                options: &presentation.options,
                            },
                        );
                        if let Some(colors) = presentation.options.bracket_colors.as_ref() {
                            crate::editor_brackets::paint_matching(
                                &text_painter,
                                &rows,
                                &bracket_matches,
                                colors,
                                appearance.line_height,
                            );
                        }
                    }
                    for row in &rows {
                        crate::editor_display::whitespace(
                            &text_painter,
                            row,
                            &document,
                            &state.selection,
                            appearance,
                            &presentation.options,
                        );
                        layers.row_content(row, &carets);
                    }
                } else {
                    for row in &rows {
                        layers.row(row, &carets);
                        crate::editor_display::whitespace(
                            &text_painter,
                            row,
                            &document,
                            &state.selection,
                            appearance,
                            &presentation.options,
                        );
                    }
                }
                if let Some(byte) = input_state.pointer_selection.text_marker() {
                    paint_text_marker(
                        &text_painter,
                        &rows,
                        byte,
                        appearance.line_height,
                        ui.visuals().dark_mode,
                    );
                }
                for (index, view) in display.preview_views().iter().enumerate() {
                    let Some(zone) = layout.additional_zone(index) else {
                        continue;
                    };
                    let source_start = document.rope.line_to_byte(view.line);
                    for (line_index, line) in view.additional.iter().enumerate() {
                        let y =
                            rect.top() + zone.start + line_index as f32 * appearance.line_height
                                - state.scroll.y;
                        if y + appearance.line_height <= rect.top() || y >= rect.bottom() {
                            continue;
                        }
                        let mut text = RowText::additional(
                            line,
                            source_start,
                            RowColumns {
                                tab_size: indent.tab_size,
                                start_column: 0.0,
                                indent_columns: 0,
                            },
                            appearance.foreground,
                        );
                        if let Some(tokens) = tokens {
                            text.highlight(RowTokens {
                                spans: tokens.lines.spans(view.line),
                                styles: tokens.styles,
                                row_start_byte: 0,
                            });
                        }
                        let preview_tokens = preview
                            .styles
                            .get(index)
                            .filter(|style| !style.short)
                            .and_then(|style| {
                                style.tokens.as_deref().map(|tokens| RowTokens {
                                    spans: tokens.lines.spans(style.additional_start + line_index),
                                    styles: &tokens.styles,
                                    row_start_byte: 0,
                                })
                            });
                        let is_syntax_highlighted =
                            !preview.styles.get(index).is_some_and(|style| style.short);
                        let foreground = if is_syntax_highlighted {
                            appearance
                                .foreground
                                .gamma_multiply(crate::editor_geometry::PREVIEW_OPACITY)
                        } else {
                            row_layout.preview_colors.foreground
                        };
                        text.style_injections(foreground, preview_tokens, is_syntax_highlighted);
                        text.injection_background = row_layout.preview_colors.background;
                        text.injection_border = row_layout.preview_colors.border;
                        text.injection_foreground = row_layout.preview_colors.foreground;
                        if preview.styles.get(index).is_some_and(|style| style.short) {
                            text.injection_dotted.clone_from(&text.injected);
                        }
                        let galley = text_painter.layout_job(
                            text.styled_layout_job(&appearance.font, row_layout.bold_family),
                        );
                        input_state.widest_line =
                            input_state.widest_line.max(galley.size().x.ceil());
                        let origin = pos2(
                            text_rect.left() - state.scroll.x,
                            y + row_layout.half_leading,
                        );
                        text_painter.galley(origin, galley.clone(), appearance.foreground);
                        text.paint_injections(&text_painter, origin, &galley);
                    }
                }
                painter
                    .with_clip_rect(Rect::from_min_max(
                        pos2(body_rect.left(), sticky_rect.bottom()),
                        body_rect.max,
                    ))
                    .extend(code_lens_shapes);
                if presentation.options.cursor_style != CursorStyle::LineThin
                    || presentation.options.cursor_blinking != CursorBlinking::Solid
                    || presentation.options.smooth_caret
                    || presentation.options.colors.is_some()
                {
                    input_state.caret.paint(
                        ui,
                        &text_painter,
                        crate::editor_caret::CaretFrame {
                            document: &document,
                            selections: &state.selection,
                            head_rows: &head_rows,
                            rows: &rows,
                            appearance,
                            options: &presentation.options,
                            scroll: vec2(state.scroll.x, state.scroll.y),
                            origin: text_rect.min,
                            focused: focused && ui.is_enabled(),
                            composition: state.composition.as_ref(),
                        },
                    )?;
                }
                let time = ui.input(|input| input.time);
                if has_folding && let Some(paint) = fold_controls.as_deref_mut() {
                    let gutter_rect =
                        Rect::from_min_max(rect.min, pos2(text_rect.left(), rect.bottom()));
                    let is_gutter_hovered = ui.is_enabled()
                        && response
                            .hover_pos()
                            .is_some_and(|pointer| gutter_rect.contains(pointer));
                    let (opacity, is_fading) = input_state
                        .fold_control_fade
                        .sample(is_gutter_hovered, time);
                    if is_fading {
                        ui.ctx().request_repaint();
                    }
                    let model = FoldingModel::with_manual(
                        &fold_regions,
                        &document,
                        &state.folds,
                        &state.manual_folds,
                    );
                    let color = ui.visuals().weak_text_color();
                    let clip = ui.clip_rect();
                    ui.set_clip_rect(gutter_rect.intersect(clip));
                    for row in rows.iter().filter(|row| !row.segment.is_continuation) {
                        let (is_collapsed, color) = match model.header(row.segment.line) {
                            Some(true) => (true, color),
                            Some(false) if opacity > 0.0 => (false, color.gamma_multiply(opacity)),
                            _ => continue,
                        };
                        paint(
                            ui,
                            FoldControl {
                                rect: gutter.fold_control_rect(rect.left(), row, appearance),
                                is_collapsed,
                                color,
                            },
                        );
                    }
                    ui.set_clip_rect(clip);
                }
                if state.scroll.y > 0.0
                    && let Some(colors) = presentation.options.colors
                {
                    crate::editor_display::scroll_shadow(
                        &painter,
                        Rect::from_min_max(rect.min, pos2(body_right, rect.bottom())),
                        colors.shadow,
                    );
                }
                if let Some(widget) = problem_widget.as_ref()
                    && let Some(problem_rect) = problem_rect
                    && let Some(colors) = presentation.options.problem_colors
                {
                    let arrow_x = rows
                        .iter()
                        .find(|row| {
                            row.segment.bytes.start <= widget.position
                                && widget.position <= row.segment.bytes.end
                        })
                        .map_or(text_rect.left(), |row| {
                            row.caret_rect(widget.position).left()
                        });
                    let output = crate::editor_problems::paint(
                        ui,
                        crate::editor_problems::Frame {
                            id,
                            widget,
                            rect: problem_rect,
                            clip: Rect::from_min_max(
                                pos2(
                                    rect.left(),
                                    rect.top() + sticky_layout.height(appearance.line_height),
                                ),
                                pos2(editor_right, rect.bottom()),
                            ),
                            arrow_x,
                            line_height: appearance.line_height,
                            font: &appearance.font,
                            colors,
                        },
                    );
                    input_state.problems.install(
                        crate::editor_problems::Scene {
                            document: document.clone(),
                            widget: widget.clone(),
                            rect,
                            scroll: vec2(state.scroll.x, state.scroll.y),
                            line_height: appearance.line_height,
                            word_wrap: presentation.options.word_wrap,
                            folds: state.folds.clone(),
                        },
                        output,
                    );
                } else {
                    input_state.problems.clear();
                }
                let location_zone =
                    location_widget
                        .as_ref()
                        .zip(problem_rect)
                        .map(|(widget, zone_rect)| {
                            (
                                zone_rect,
                                rows.iter()
                                    .find(|row| {
                                        row.segment.bytes.start <= widget.position
                                            && widget.position <= row.segment.bytes.end
                                    })
                                    .map_or(text_rect.left(), |row| {
                                        row.caret_rect(widget.position).left()
                                    }),
                                Rect::from_min_max(
                                    pos2(
                                        rect.left(),
                                        rect.top() + sticky_layout.height(appearance.line_height),
                                    ),
                                    pos2(editor_right, rect.bottom()),
                                ),
                            )
                        });
                if let Some(markers) = diagnostic_markers.as_ref()
                    && let Some(colors) = presentation.options.diagnostic_colors
                {
                    crate::editor_diagnostics::paint(
                        ui,
                        crate::editor_diagnostics::DiagnosticFrame {
                            rows: &rows,
                            markers: markers.markers(),
                            rect: Rect::from_min_max(
                                pos2(
                                    text_rect.left(),
                                    text_rect.top() + sticky_layout.height(appearance.line_height),
                                ),
                                uncovered_rect.max,
                            ),
                            height: appearance.line_height,
                            font: &appearance.font,
                            colors,
                            read_only: document.metadata.read_only,
                        },
                    );
                }
                let toggle_sticky_scroll = if let Some(colors) = presentation.options.sticky_colors
                {
                    crate::editor_sticky_scroll::paint(
                        ui,
                        &mut input_state.sticky,
                        crate::editor_sticky_scroll::StickyFrame {
                            id,
                            layout: &sticky_layout,
                            rows: &row_layout,
                            rect: Rect::from_min_max(
                                rect.min,
                                pos2(sticky_rect.right(), rect.bottom()),
                            ),
                            text_rect,
                            scroll: vec2(state.scroll.x, state.scroll.y),
                            gutter,
                            colors,
                            layers: &tracked,
                            regions: &fold_regions,
                            folds: &state.folds,
                            selection: &state.selection,
                            options: &presentation.options,
                        },
                        &mut fold_controls,
                    )
                } else {
                    false
                };
                if ui.is_enabled()
                    && let Some(focused) = ui.memory(|memory| memory.focused())
                    && sticky_ids.contains(&focused)
                    && !input_state.sticky.focus_ids().contains(&focused)
                {
                    response.request_focus();
                }
                let scroll_marks =
                    presentation
                        .options
                        .overview_colors
                        .map_or_else(Vec::new, |colors| {
                            crate::editor_overview::marks(
                                &tracked,
                                diagnostic_markers
                                    .as_ref()
                                    .map_or(&[], |markers| markers.markers()),
                                &bracket_matches,
                                colors,
                                document.metadata.read_only,
                            )
                        });
                let minimap_layout = if let (Some(dimensions), Some(minimap_rect), Some(colors)) = (
                    minimap_dimensions,
                    minimap_rect,
                    presentation.options.minimap_colors,
                ) {
                    let minimap_layout = input_state.minimap.layout(
                        &document,
                        dimensions,
                        crate::editor_minimap_layout::MinimapViewport::new(
                            display.row_count(),
                            f64::from(rect.height()),
                            f64::from(appearance.line_height),
                            f64::from(state.scroll.y),
                            f64::from(content_height),
                            presentation.options.scroll_beyond_last_line,
                        ),
                    );
                    crate::editor_minimap::paint(
                        ui,
                        &mut input_state.minimap,
                        crate::editor_minimap::MinimapFrame {
                            id,
                            document: &document,
                            display,
                            dimensions,
                            layout: &minimap_layout,
                            rect: minimap_rect,
                            appearance,
                            colors,
                            tokens,
                            semantic: semantic
                                .as_ref()
                                .map(|(layer, overlay)| (&**layer, *overlay)),
                            tab_size: indent.tab_size,
                            selection: &state.selection,
                            marks: &scroll_marks,
                            section_headers: presentation
                                .options
                                .section_headers
                                .as_deref()
                                .map_or(&[], Vec::as_slice),
                            hovered: minimap_input
                                .as_ref()
                                .is_some_and(|input| input.response.hovered()),
                        },
                    );
                    Some(minimap_layout)
                } else {
                    input_state.minimap.clear();
                    None
                };
                let caret_rect = rows
                    .iter()
                    .find(|row| row.index == carets.primary_row)
                    .map(|row| row.caret_rect(primary.head.min(row.segment.bytes.end)));
                if let Some(anchor) = store.selection_anchor(view)
                    && let Some(row) = rows
                        .iter()
                        .find(|row| row.index == display.row_of_byte(&document, anchor))
                {
                    layers.selection_anchor(row, anchor);
                }
                if focused && ui.is_enabled() && !document.metadata.read_only {
                    let cursor_rect = rows
                        .iter()
                        .filter(|_| state.composition.is_some())
                        .find_map(|row| {
                            let left = row.composed_left(primary.head)?;
                            let caret = row.caret_rect(primary.head);
                            Some(caret.translate(vec2(left - caret.left(), 0.0)))
                        })
                        .or(caret_rect)
                        .unwrap_or_else(|| {
                            Rect::from_min_size(
                                pos2(
                                    text_rect.left(),
                                    rect.top() + layout.row_top(primary_row) - state.scroll.y,
                                ),
                                vec2(0.0, appearance.line_height),
                            )
                        });
                    let cursor_rect = cursor_rect.translate(
                        cursor_rect
                            .min
                            .clamp(
                                text_rect.min,
                                (text_rect.max - vec2(0.0, cursor_rect.height()))
                                    .max(text_rect.min),
                            )
                            .to_vec2()
                            - cursor_rect.min.to_vec2(),
                    );
                    let transform = ui
                        .ctx()
                        .layer_transform_to_global(ui.layer_id())
                        .unwrap_or_default();
                    ui.output_mut(|output| {
                        output.mutable_text_under_cursor = response.hovered();
                        output.ime = Some(egui::output::IMEOutput {
                            purpose: egui::IMEPurpose::Normal,
                            rect: transform * cursor_rect,
                            cursor_rect: transform * cursor_rect,
                            should_interrupt_composition: false,
                        });
                    });
                }
                if let Some(colors) = presentation.options.overview_colors {
                    crate::editor_overview::paint(
                        &painter,
                        crate::editor_overview::Frame {
                            document: &document,
                            display,
                            rect: Rect::from_min_max(
                                pos2(
                                    (rect.right() - VERTICAL_SCROLLBAR_SIZE).max(rect.left()),
                                    rect.top(),
                                ),
                                rect.max,
                            ),
                            layout: &layout,
                            content_height,
                        },
                        &scroll_marks,
                        &state.selection,
                        appearance.cursor,
                        colors,
                    );
                }
                let overview_offsets = extras
                    .overview_lines
                    .iter()
                    .map(|lines| {
                        let last_line = document.rope.len_lines() - 1;
                        let start = lines.start.min(last_line);
                        let first = display.rows_of_line(start).start;
                        let end = display
                            .rows_of_line(lines.end.clamp(start + 1, last_line + 1) - 1)
                            .end;
                        let top = layout.row_top(first);
                        top..top + end.saturating_sub(first).max(1) as f32 * appearance.line_height
                    })
                    .collect::<Vec<_>>();
                if state.scroll != current.scroll {
                    input_state.scrolled_at = Some(time);
                }
                let dragged_axis = input_state.scrollbar_drag.map(|drag| drag.axis);
                let hide_after = input_state
                    .scrolled_at
                    .map(|scrolled_at| SCROLLBAR_HIDE_DELAY - (time - scrolled_at))
                    .filter(|remaining| *remaining > 0.0);
                let revealed = ui.is_enabled()
                    && (response.hovered()
                        || scrollbar_strip.as_ref().is_some_and(Response::hovered)
                        || minimap_input
                            .as_ref()
                            .is_some_and(|input| input.response.hovered())
                        || dragged_axis.is_some()
                        || hide_after.is_some());
                let opacity = ui.ctx().animate_bool_with_time(
                    id.with(SCROLLBAR_FADE),
                    revealed,
                    if revealed {
                        SCROLLBAR_FADE_IN
                    } else {
                        SCROLLBAR_FADE_OUT
                    },
                );
                if let Some(remaining) = hide_after {
                    ui.ctx()
                        .request_repaint_after(Duration::from_secs_f64(remaining));
                }
                let mut scrollbar_fills = Vec::new();
                if opacity > 0.0 {
                    let pointer = response
                        .hover_pos()
                        .or_else(|| scrollbar_strip.as_ref().and_then(Response::hover_pos));
                    for (scrollbar, scroll) in
                        [(vertical, state.scroll.y), (horizontal, state.scroll.x)]
                    {
                        let Some(scrollbar) = scrollbar else {
                            continue;
                        };
                        let slider = scrollbar.slider_rect(scroll);
                        let engaged = dragged_axis == Some(scrollbar.axis)
                            || pointer.is_some_and(|pointer| slider.contains(pointer));
                        let fill = presentation.options.colors.map_or_else(
                            || layers.scrollbar_fill(engaged, opacity),
                            |colors| {
                                if engaged {
                                    colors.scrollbar_hover
                                } else {
                                    colors.scrollbar
                                }
                                .gamma_multiply(opacity)
                            },
                        );
                        scrollbar_fills.push((slider, fill));
                    }
                }
                let rendered_lines = rows
                    .first()
                    .zip(rows.last())
                    .map_or(visible.clone(), |(first, last)| {
                        first.segment.line..last.segment.line + 1
                    });
                let rendered_lines = minimap_layout
                    .filter(|layout| !layout.rows.is_empty())
                    .map_or_else(
                        || rendered_lines.clone(),
                        |layout| {
                            let first = display.segment(&document, layout.rows.start).line;
                            let last = display.segment(&document, layout.rows.end - 1).line;
                            rendered_lines.start.min(first)..rendered_lines.end.max(last + 1)
                        },
                    );
                let inline_suggest_zones = (0..display.preview_views().len())
                    .filter_map(|index| layout.additional_zone(index))
                    .map(|zone| {
                        Rect::from_min_max(
                            pos2(text_rect.left(), rect.top() + zone.start - state.scroll.y),
                            pos2(text_rect.right(), rect.top() + zone.end - state.scroll.y),
                        )
                    })
                    .collect::<Vec<_>>();
                let extra_zone_rects = {
                    let mut after_order =
                        ai_edit_zone_order + usize::from(ai_edit_zone.is_some())..;
                    extra_zones
                        .iter()
                        .map(|zone| {
                            let band = match zone.after_line {
                                Some(_) => layout.additional_zone(after_order.next()?),
                                None => layout.before_zone(0),
                            }?;
                            Some(Rect::from_min_max(
                                pos2(text_rect.left(), rect.top() + band.start - state.scroll.y),
                                pos2(
                                    uncovered_rect.right(),
                                    rect.top() + band.end - state.scroll.y,
                                ),
                            ))
                        })
                        .collect::<Vec<_>>()
                };
                {
                    input_state.rendered_extra_zones = extra_zones;
                    input_state.rendered_hidden_lines = extras.hidden_lines.clone();
                }
                input_state.rendered_viewport = Some(RenderedViewport {
                    scroll_top: state.scroll.y,
                    line_height: appearance.line_height,
                    revision: document.revision,
                    head: state.selection.selections[state.selection.primary].head,
                    cursor_top: layout.row_top(caret_row),
                    content_height,
                    problem_zone: zone_position,
                    ai_edit_zone,
                    code_lens_height: crate::editor_code_lenses::presentation_height(
                        code_lenses.as_ref(),
                        &document,
                        appearance,
                    ),
                });
                {
                    input_state.code_lens_presentation = code_lenses
                        .clone()
                        .filter(|value| value.describes(&document));
                }
                let geometry = EditorGeometry {
                    rect,
                    content_rect: text_rect,
                    gutter_rect: Rect::from_min_max(
                        rect.min,
                        pos2(text_rect.left(), rect.bottom()),
                    ),
                    line_height: appearance.line_height,
                    visible_rows: visible,
                    scroll: vec2(state.scroll.x, state.scroll.y),
                    minimap_rect,
                    sticky_rect: (sticky_rect.height() > 0.0).then_some(sticky_rect),
                    rows: rows.into(),
                };
                #[cfg(any(test, feature = "inspection"))]
                crate::error_boundary::paint_point(ui.ctx());
                Ok(Painted {
                    writes,
                    scrollbar_fills,
                    rendered_lines,
                    geometry,
                    state,
                    uncovered_rect,
                    layout,
                    ai_edit_zone_order,
                    inline_edit,
                    preview,
                    location_widget,
                    location_zone,
                    inline_suggest_zones,
                    toggle_sticky_scroll,
                    code_lens_output,
                    extra_zone_rects,
                    content_height,
                    overview_offsets,
                })
            })
        };
        let Painted {
            writes,
            scrollbar_fills,
            rendered_lines,
            geometry,
            state,
            uncovered_rect,
            layout,
            ai_edit_zone_order,
            inline_edit,
            preview,
            location_widget,
            location_zone,
            inline_suggest_zones,
            toggle_sticky_scroll,
            code_lens_output,
            extra_zone_rects,
            content_height,
            overview_offsets,
        } = match painted {
            Ok(painted) => painted?,
            Err(skipped) => {
                ui.ctx().data_mut(|data| data.remove_temp::<InputState>(id));
                return Ok(Err(skipped));
            }
        };
        let (writes, pending_writes) = if defers_view_writes {
            let pending = PendingViewWrites {
                view,
                id,
                fold_regions: Arc::clone(&fold_regions),
                writes,
            };
            (Vec::new(), Some(pending))
        } else {
            (writes, None)
        };
        let written = write_view(ui, store, view, &fold_regions, writes)?;
        if let Some(line) = written.fold_line {
            input_state.clicked_fold_line = Some(line);
        }
        if let Some(byte) = written.reveal {
            input_state.scroll.immediate_reveal = Some(byte);
        }
        if let Some(widget) = location_widget.as_ref()
            && let Some((zone_rect, anchor_x, clip)) = location_zone
            && let Some(colors) = presentation.options.location_colors
            && let Some(provider) = locations.as_deref_mut()
        {
            let is_finished = input_state.locations.paint(
                ui,
                store,
                view,
                provider,
                crate::editor_locations::Frame {
                    id,
                    widget,
                    rect: zone_rect,
                    owner_rect: rect,
                    anchor_x,
                    word_wrap: presentation.options.word_wrap,
                    clip,
                    line_height: appearance.line_height,
                    colors,
                    sash_color: presentation.options.sash_hover,
                },
                rejoin.boundary(),
            )?;
            if !is_finished && let Some(skipped) = rejoin.end() {
                ui.ctx().data_mut(|data| data.remove_temp::<InputState>(id));
                return Ok(Err(skipped));
            }
        } else {
            input_state.locations.clear();
        }
        let paint_scrollbars = |ui: &Ui| {
            let painter = ui.painter().with_clip_rect(rect);
            for (slider, fill) in scrollbar_fills {
                painter.rect_filled(slider, 0.0, fill);
            }
        };
        store.set_display(view, input_context.projection.cached.take())?;
        let mut focus_ids: Vec<Id> = input_state
            .sticky
            .focus_ids()
            .into_iter()
            .chain(input_state.problems.focus_ids())
            .chain(input_state.locations.focus_ids())
            .collect();
        let link = input_state.definition_link.hover(
            ui,
            store,
            view,
            crate::editor_definition_link::Pointer {
                geometry: &geometry,
                sticky: &input_state.sticky,
                response: &response,
            },
            &mut locations,
        )?;
        let read: &EditorStore = store;
        let ai_edit_preview = inline_edit
            .as_ref()
            .filter(|session| session.preview.is_some())
            .and_then(|session| {
                let zone = layout.additional_zone(ai_edit_zone_order)?;
                let preview_rect = Rect::from_min_max(
                    pos2(
                        uncovered_rect.left(),
                        rect.top() + zone.start - state.scroll.y,
                    ),
                    pos2(
                        uncovered_rect.right(),
                        rect.top() + zone.end - state.scroll.y,
                    ),
                );
                Some((session, preview_rect))
            });
        let widgets = rejoin.paint(ui, |ui| {
            paint_scrollbars(ui);
            #[cfg(any(test, feature = "inspection"))]
            crate::error_boundary::paint_point_at(ui.ctx(), SCROLLBAR_PAINT_POINT);
            if let Some(hints) = &inlay_hints {
                crate::editor_inlay_hints::show_tooltips(ui, id, &document, &geometry, hints);
            }
            let ai_edit = completion.as_deref_mut().map(|provider| {
                if let Some((session, preview_rect)) = ai_edit_preview {
                    crate::editor_ai_edit::paint_preview(
                        ui,
                        session,
                        preview_rect,
                        state.scroll.x,
                        appearance,
                        provider,
                    );
                }
                input_state
                    .ai_edit
                    .show(ui, read, view, id, &geometry, provider)
            });
            let widget_frame = || WidgetFrame {
                store: read,
                view,
                editor: id,
                geometry: &geometry,
            };
            let rename_output = rename.as_ref().map(|(provider, colors)| {
                input_state
                    .rename
                    .show(ui, widget_frame(), appearance, *colors, &**provider)
            });
            let code_action_output = if rename_active {
                None
            } else {
                code_actions.as_ref().map(|(provider, colors)| {
                    input_state
                        .code_actions
                        .show(ui, widget_frame(), *colors, &**provider)
                })
            };
            let completion_output = completion
                .as_deref_mut()
                .zip(presentation.options.completion_colors)
                .map(|(provider, colors)| -> Result<_, EditorError> {
                    let list = input_state.completion.paint(
                        ui,
                        widget_frame(),
                        appearance,
                        colors,
                        provider,
                    )?;
                    let ghosts = if state.composition.is_none()
                        && (provider.current(read, view).is_none() || list.accepts())
                    {
                        preview.views.as_slice()
                    } else {
                        &[]
                    };
                    let toolbar = crate::editor_inline_suggest_toolbar::show(
                        ui,
                        id,
                        crate::editor_inline_suggest_toolbar::Request {
                            geometry: &geometry,
                            document: &document,
                            ghosts,
                            zones: &inline_suggest_zones,
                            colors: colors.documentation,
                            count: provider.inline_suggestion_count(view),
                        },
                    );
                    Ok((list, toolbar))
                });
            let problem_markers = presentation
                .options
                .diagnostics
                .as_ref()
                .and_then(|markers| {
                    markers.tracked(
                        &document,
                        read.changes_since(document.id, markers.revision()).ok()?,
                    )
                });
            let documentation_output = documentation
                .as_deref_mut()
                .zip(crate::editor_documentation::popup_colors(
                    &presentation.options,
                ))
                .map(|(provider, colors)| {
                    let definition_active = locations
                        .as_deref()
                        .and_then(|provider| provider.keyboard_link(read, view))
                        .is_some();
                    input_state.documentation.paint(
                        ui,
                        widget_frame(),
                        appearance,
                        crate::editor_documentation::PopupOptions {
                            problems: crate::editor_documentation::Problems {
                                markers: problem_markers.as_deref(),
                                can_view: problems.is_some(),
                                ..Default::default()
                            },
                            ..colors
                        },
                        provider,
                        definition_active,
                    )
                });
            let link_output = input_state.definition_link.paint(
                ui,
                read,
                view,
                crate::editor_definition_link::Pointer {
                    geometry: &geometry,
                    sticky: &input_state.sticky,
                    response: &response,
                },
                crate::editor_definition_link::PaintOptions {
                    word_wrap: presentation.options.word_wrap,
                    peek: location_widget.as_ref().map(|widget| widget.token.clone()),
                    color: presentation
                        .options
                        .location_colors
                        .map_or(appearance.foreground, |colors| colors.link),
                    hovered: link,
                },
                &mut locations,
            );
            (
                ai_edit,
                rename_output,
                code_action_output,
                completion_output,
                documentation_output,
                link_output,
            )
        });
        let (
            ai_edit_output,
            rename_output,
            code_action_output,
            completion_output,
            documentation_output,
            link_output,
        ) = match widgets {
            Ok(widgets) => widgets,
            Err(skipped) => {
                ui.ctx().data_mut(|data| data.remove_temp::<InputState>(id));
                return Ok(Err(skipped));
            }
        };
        if let Some(edit_output) = ai_edit_output
            && let Some(provider) = completion.as_deref_mut()
        {
            focus_ids.extend(edit_output.focus_ids);
            let applied =
                input_state
                    .ai_edit
                    .apply(ui, store, view, id, provider, edit_output.effects);
            output.errors.extend(applied.errors);
            if applied.changed {
                input_state.rendered_viewport = None;
                ui.ctx().request_repaint();
            }
        }
        let mut released = Vec::new();
        if let Some(rename_output) = rename_output
            && let Some((provider, _)) = rename.as_mut()
        {
            focus_ids.extend(rename_output.focus_ids);
            released.extend(rename_output.released);
            if let Some(effect) = rename_output.effect {
                effect.apply(store, view, *provider);
            }
        }
        if let Some(code_action_output) = code_action_output
            && let Some((provider, _)) = code_actions.as_mut()
        {
            focus_ids.extend(code_action_output.focus_ids);
            released.extend(code_action_output.released);
            for effect in code_action_output.effects {
                effect.apply(store, view, *provider);
            }
        }
        if let Some(painted) = completion_output
            && let Some(provider) = completion.as_deref_mut()
        {
            let (list, toolbar) = painted?;
            let crate::editor_completion::Output {
                focus_ids: list_focus_ids,
                effects,
            } = list;
            if !input_state
                .completion
                .apply(ui, store, view, id, provider, effects)?
            {
                focus_ids.extend(list_focus_ids);
            }
            if toolbar.toggle_always {
                crate::editor_inline_suggest_toolbar::toggle_always_shown(ui.ctx());
            }
            if let Some(command) = toolbar.command {
                if let Err(error) = input_state
                    .completion
                    .command(ui, store, view, id, provider, command)
                {
                    output.errors.push(error);
                }
                ui.memory_mut(|memory| memory.request_focus(id));
                input_state.rendered_viewport = None;
                ui.ctx().request_repaint();
            }
        }
        if let Some(painted) = documentation_output
            && let Some(provider) = documentation.as_deref_mut()
        {
            let painted = painted?;
            focus_ids.extend(painted.focus_ids);
            for target in painted.links {
                crate::editor_documentation::Provider::open_link(provider, ui, &target);
            }
            match painted.action {
                Some(crate::editor_documentation::ProblemAction::View(marker)) => {
                    if let Some(problems) = problems.as_deref_mut() {
                        problems.show_at(store, view, &marker)?;
                        input_state.rendered_viewport = None;
                    }
                }
                Some(crate::editor_documentation::ProblemAction::QuickFixes(anchor)) => {
                    provider.show_quick_fixes(store, view, anchor);
                    provider.close(view, taide_native_editor::documentation::Kind::Hover);
                }
                None => {}
            }
        }
        link_output?;
        {
            if !released.is_empty() {
                input_context.projection.cached = store.take_display(view)?;
                let mut remaining = Vec::new();
                for (raw_index, event) in released {
                    match self.body_input(
                        ui,
                        store,
                        view,
                        &event,
                        BodyInput {
                            state: &mut input_state,
                            output: &mut output,
                            context: &mut input_context,
                            editor_keymap: &mut editor_keymap,
                            keymap: &mut keymap,
                        },
                        BodyWidgets {
                            id,
                            raw_index,
                            problems: &mut problems,
                            completion: &mut completion,
                            documentation: &mut documentation,
                        },
                    ) {
                        Ok(true) => (),
                        Ok(false) => remaining.push(event),
                        Err(error) => output.errors.push(error),
                    }
                }
                store.set_display(view, input_context.projection.cached)?;
                ui.input_mut(|input| input.events.extend(remaining));
                if let Some(copied) = output.copied.take() {
                    ui.ctx().copy_text(copied.text.clone());
                    ui.ctx()
                        .data_mut(|data| data.insert_temp(Id::new(CLIPBOARD_MEMORY), copied));
                }
                input_state.rendered_viewport = None;
                ui.ctx().request_repaint();
            }
        }
        #[cfg(all(feature = "native-host", feature = "inspection"))]
        let documentation_geometry = input_state.documentation.geometry();
        #[cfg(all(feature = "native-host", feature = "inspection"))]
        let completion_geometry = input_state.completion.geometry();
        ui.ctx().data_mut(|data| data.insert_temp(id, input_state));
        Ok(Ok(EditorOutput {
            response,
            save_requested: false,
            changed: store.documents().snapshot(document.id)?.revision != previous.revision,
            rendered_lines,
            errors: output.errors,
            read_only_attempt: output.read_only_attempt,
            focus_ids,
            formatting_inputs: output.formatting_inputs,
            toggle_sticky_scroll,
            code_lenses: code_lens_output,
            extra_zones: extra_zone_rects,
            content_height,
            overview_offsets,
            #[cfg(all(feature = "native-host", feature = "inspection"))]
            documentation_geometry,
            #[cfg(all(feature = "native-host", feature = "inspection"))]
            completion_geometry,
            pending_writes,
            geometry,
        }))
    }

    fn body_input(
        &self,
        ui: &Ui,
        store: &mut EditorStore,
        view: ViewId,
        event: &Event,
        BodyInput {
            state,
            output,
            context,
            editor_keymap,
            keymap,
        }: BodyInput<
            '_,
            '_,
            impl FnMut(&Ui, &mut EditorStore, ViewId, &Event, bool) -> bool,
            impl FnMut(&Ui, &Event, bool) -> bool,
        >,
        BodyWidgets {
            id,
            raw_index,
            problems,
            completion,
            documentation,
        }: BodyWidgets<'_, '_>,
    ) -> Result<bool, EditorError> {
        let composing = store
            .views()
            .get(view)
            .is_some_and(|view| view.composition.is_some());
        if editor_keymap(ui, store, view, event, composing) || keymap(ui, event, composing) {
            {
                self.follow_indent_options(store, view, context)?;
                if let Some(provider) = completion.as_deref_mut() {
                    if let Err(error) = state
                        .completion
                        .flush_commands(ui, store, view, id, provider)
                    {
                        output.errors.push(error);
                    }
                    if let Err(error) = provider.after_event(store, view, event) {
                        output.errors.push(error);
                    }
                }
            }
            return Ok(true);
        }
        if execute_problem_shortcut(problems, store, view, event, composing)? {
            ui.memory_mut(|memory| memory.request_focus(id));
            return Ok(true);
        }
        if let Some(provider) = completion.as_deref_mut() {
            let typed_before = if matches!(event, Event::Text(_)) {
                let current = store.views().get(view).ok_or(EditorError::NotFound)?;
                Some((
                    current.selection.clone(),
                    store.documents().snapshot(current.document)?.revision,
                ))
            } else {
                None
            };
            match state.completion.event(
                ui,
                store,
                view,
                id,
                provider,
                crate::editor_completion::InputEvent {
                    event,
                    index: raw_index,
                    composing,
                },
            ) {
                Ok(true) => {
                    if let Err(error) = provider.after_event(store, view, event) {
                        output.errors.push(error);
                    }
                    if let Event::Text(text) = event
                        && let Some((selection, revision)) = typed_before
                    {
                        let current = store.views().get(view).ok_or(EditorError::NotFound)?;
                        if current.selection != selection
                            || store.documents().snapshot(current.document)?.revision != revision
                        {
                            output.formatting_inputs.extend(
                                crate::editor_formatting_input::Input::typed(store, view, text)?,
                            );
                        }
                    }

                    return Ok(true);
                }
                Ok(false) => {}
                Err(error) => {
                    output.errors.push(error);
                    return Ok(true);
                }
            }
        }
        if let Some(provider) = documentation.as_deref_mut() {
            match state.documentation.event(ui, store, view, provider, event) {
                Ok(true) => {
                    return Ok(true);
                }
                Ok(false) => {}
                Err(error) => {
                    output.errors.push(error);
                    return Ok(true);
                }
            }
        }
        if let Some(language) = context.language {
            language.syntax.follow_edits(store);
        }
        let documentation_before = store.views().get(view).and_then(|view| {
            Some((
                store.documents().snapshot(view.document).ok()?.revision,
                view.selection.clone(),
            ))
        });
        match self.input(store, view, event, state, output, context) {
            Ok(true) => {
                state.auto_closed.follow(store, view)?;
                if let Some(provider) = completion.as_deref_mut()
                    && let Err(error) = state
                        .completion
                        .after_event(ui, store, view, provider, event)
                {
                    output.errors.push(error);
                }
                if let Some(provider) = documentation.as_deref_mut() {
                    let changed = store.views().get(view).is_some_and(|view| {
                        store
                            .documents()
                            .snapshot(view.document)
                            .is_ok_and(|document| {
                                documentation_before
                                    .as_ref()
                                    .is_none_or(|(revision, selection)| {
                                        *revision != document.revision
                                            || *selection != view.selection
                                    })
                            })
                    });
                    state
                        .documentation
                        .after_event(ui, store, view, provider, event, changed);
                }
            }
            Ok(false) => return Ok(false),
            Err(error) => return Err(error),
        }
        Ok(true)
    }

    fn input(
        &self,
        store: &mut EditorStore,
        view: ViewId,
        event: &Event,
        state: &mut InputState,
        output: &mut InputOutput,
        context: &mut InputContext<'_>,
    ) -> Result<bool, EditorError> {
        let current = store
            .views()
            .get(view)
            .ok_or(EditorError::NotFound)?
            .clone();
        let document = store.documents().snapshot(current.document)?;
        let is_edit_attempt = match event {
            Event::Paste(_) | Event::Ime(ImeEvent::DeleteSurrounding { .. }) => true,
            Event::Ime(ImeEvent::Preedit { text, .. } | ImeEvent::Commit(text)) => !text.is_empty(),
            Event::Text(_) => current.composition.is_none(),
            _ => false,
        };
        if document.metadata.read_only && is_edit_attempt {
            output.read_only_attempt = true;
            return Ok(true);
        }
        let mut typing = Typing {
            language: context.language,
            indent: context.indent,
            auto_closed: &mut state.auto_closed,
        };
        match event {
            Event::Copy => {
                if let Some(copied) = clipboard_text(store, view, context.force_crlf)? {
                    output.copied = Some(copied);
                }
            }
            Event::Cut => {
                if let Some(copied) = clipboard_text(store, view, context.force_crlf)? {
                    output.copied = Some(copied);
                }
                if document.metadata.read_only {
                    output.read_only_attempt = true;
                } else {
                    cut(store, view)?;
                }
            }
            Event::Paste(text) => {
                state.ime_revision = None;
                let source = output
                    .copied
                    .as_ref()
                    .or(context.clipboard.as_ref())
                    .filter(|copied| is_same_clipboard_text(&copied.text, text));
                paste(store, view, text, source)?;
                {
                    let selection = current.selection.selections[current.selection.primary];
                    let start = taide_native_editor::lsp::byte_to_position(
                        &document,
                        selection.anchor.min(selection.head),
                    )?;
                    output
                        .formatting_inputs
                        .extend(crate::editor_formatting_input::Input::pasted(
                            store, view, start,
                        )?);
                }
            }
            Event::Text(text) if current.composition.is_none() => {
                type_text(store, view, text, &mut typing)?;
                output
                    .formatting_inputs
                    .extend(crate::editor_formatting_input::Input::typed(
                        store, view, text,
                    )?);
            }
            Event::Text(_) => {}
            Event::Ime(ImeEvent::Preedit { text, .. }) => {
                if document.metadata.read_only {
                    return Err(EditorError::ReadOnly);
                }
                let preedit = text.replace(LINE_BREAKS, "");
                if preedit.is_empty() && !text.is_empty() {
                    return Ok(true);
                }
                if state
                    .ime_revision
                    .is_some_and(|revision| revision != document.revision)
                {
                    state.ime_revision = None;
                    store.set_composition(view, None)?;
                    return Err(EditorError::StaleRevision);
                }
                let primary = current.selection.selections[current.selection.primary];
                let replace = current
                    .composition
                    .map(|composition| composition.replace)
                    .unwrap_or(primary.anchor.min(primary.head)..primary.anchor.max(primary.head));
                state.ime_revision = Some(document.revision);
                if preedit.is_empty() {
                    store.set_composition(view, None)?;
                } else {
                    store.set_composition(
                        view,
                        Some(Composition {
                            revision: document.revision,
                            replace,
                            preedit,
                        }),
                    )?;
                }
            }
            Event::Ime(ImeEvent::Commit(text)) => {
                let revision = state.ime_revision.take();
                if revision.is_some_and(|revision| revision != document.revision) {
                    store.set_composition(view, None)?;
                    return Err(EditorError::StaleRevision);
                }
                if !text.is_empty() {
                    if let Some(composition) = current.composition {
                        commit_composition(store, view, composition.replace, text, &mut typing)?;
                    } else {
                        type_text(store, view, text, &mut typing)?;
                    }
                }
                store.set_composition(view, None)?;
            }
            Event::Ime(ImeEvent::DeleteSurrounding {
                before_chars,
                after_chars,
            }) => {
                let primary = current.selection.selections[current.selection.primary];
                let scalar = document.rope.byte_to_char(primary.head);
                let start = document
                    .rope
                    .char_to_byte(scalar.saturating_sub(*before_chars));
                let end = document.rope.char_to_byte(
                    scalar
                        .saturating_add(*after_chars)
                        .min(document.rope.len_chars()),
                );
                compose_text(store, view, start..end, "")?;
            }
            Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } => {
                let action = match command_action(*key, *modifiers, context.is_mac) {
                    Some(action) => action,
                    None if current.composition.is_some() => return Ok(false),
                    None => match key_action(*key, *modifiers, context) {
                        Some(action) => action,
                        None => return Ok(false),
                    },
                };
                if document.metadata.read_only
                    && matches!(
                        action,
                        KeyAction::DeleteBackward | KeyAction::DeleteForward | KeyAction::LineBreak
                    )
                {
                    output.read_only_attempt = true;
                    return Ok(true);
                }
                if document.metadata.read_only && matches!(action, KeyAction::SplitLine) {
                    return Ok(false);
                }
                context.projection.compositions = crate::editor_composition::texts(
                    &document,
                    &current.selection,
                    current.composition.as_ref(),
                )?;
                match action {
                    KeyAction::Move(motion) => {
                        move_selection_displayed(
                            store,
                            view,
                            motion,
                            modifiers.shift,
                            context.projection.map(&document, &current.folds)?,
                        )?;
                        state.scroll.by_cursor_key = true;
                    }
                    KeyAction::SelectAll => {
                        select_all(store, view)?;
                        state.scroll.by_select_all = true;
                    }
                    KeyAction::Undo => {
                        store.undo(document.id)?;
                    }
                    KeyAction::Redo => {
                        store.redo(document.id)?;
                    }
                    KeyAction::DeleteBackward => {
                        delete_backward(store, view, &mut typing)?;
                    }
                    KeyAction::DeleteForward => {
                        delete_forward(store, view)?;
                    }
                    KeyAction::DeleteWord { forward } => {
                        delete_word(store, view, forward)?;
                    }
                    KeyAction::DeleteToLineStart => {
                        delete_to_line_start(store, view)?;
                    }
                    KeyAction::LineBreak => {
                        insert_line_break(store, view, &mut typing)?;
                        output.formatting_inputs.extend(
                            crate::editor_formatting_input::Input::typed(store, view, "\n")?,
                        );
                    }
                    KeyAction::SplitLine => {
                        split_line(store, view, &mut typing)?;
                    }
                    KeyAction::ScrollLines(lines) => {
                        let scroll = ScrollPosition {
                            y: (current.scroll.y + lines as f32 * context.line_height).max(0.0),
                            ..current.scroll
                        };
                        store.set_view_state(view, current.selection, scroll, current.folds)?;
                        state.scroll.by_key = true;
                    }
                    KeyAction::Tab => {
                        tab_with_language(store, view, context.indent, context.language)?;
                    }
                    KeyAction::Outdent => {
                        taide_native_editor::line_commands::run_line_command(
                            store,
                            view,
                            taide_native_editor::line_commands::LineCommand::OutdentLines,
                            taide_native_editor::line_commands::LineCommandContext {
                                indent: context.indent,
                                language: context.language,
                                syntax: context.language.map_or(
                                    &taide_native_editor::language_configuration::UntokenizedLines,
                                    |language| language.syntax,
                                ),
                                compare: None,
                                transforms: None,
                                word_rules: None,
                            },
                        )?;
                    }
                    KeyAction::Escape => {
                        let primary = current.selection.selections[current.selection.primary];
                        if current.selection.selections.len() == 1 && primary.anchor == primary.head
                        {
                            return Ok(false);
                        }
                        let selection = if current.selection.selections.len() > 1 {
                            primary
                        } else {
                            Selection {
                                anchor: primary.head,
                                head: primary.head,
                            }
                        };
                        let affinities = current
                            .head_at_row_end(current.selection.primary, document.revision)
                            .then(|| WrapAffinities {
                                revision: document.revision,
                                heads_at_row_end: vec![true],
                            });
                        store.break_undo_group(document.id)?;
                        store.set_view_state(
                            view,
                            SelectionSet {
                                primary: 0,
                                selections: vec![selection],
                            },
                            current.scroll,
                            current.folds,
                        )?;
                        store.set_wrap_affinities(view, affinities)?;
                    }
                }
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}

fn command_action(key: Key, modifiers: Modifiers, is_mac: bool) -> Option<KeyAction> {
    if !modifiers.command {
        return None;
    }
    Some(match key {
        Key::A => KeyAction::SelectAll,
        Key::Z if modifiers.shift => KeyAction::Redo,
        Key::Z => KeyAction::Undo,
        Key::Y if !is_mac => KeyAction::Redo,
        Key::Home => KeyAction::Move(Motion::DocumentStart),
        Key::End => KeyAction::Move(Motion::DocumentEnd),
        _ => return None,
    })
}

fn key_action(key: Key, modifiers: Modifiers, context: &InputContext<'_>) -> Option<KeyAction> {
    let line_chord = context.is_mac && modifiers.mac_cmd && !modifiers.alt && !modifiers.ctrl;
    let word_chord = if context.is_mac {
        modifiers.alt && !modifiers.ctrl && !modifiers.command
    } else {
        modifiers.ctrl && !modifiers.alt && !modifiers.mac_cmd
    };
    let is_plain = !(modifiers.alt || modifiers.ctrl || modifiers.mac_cmd || modifiers.command);
    let vertical = |lines| {
        KeyAction::Move(Motion::Vertical {
            lines,
            tab_size: context.indent.tab_size,
        })
    };
    let control_chord = context.is_mac
        && modifiers.ctrl
        && !modifiers.alt
        && !modifiers.mac_cmd
        && !modifiers.command;
    if control_chord {
        return Some(match key {
            Key::A => KeyAction::Move(Motion::DocumentLineStart),
            Key::E => KeyAction::Move(Motion::DocumentLineEnd),
            _ if modifiers.shift => return None,
            Key::B => KeyAction::Move(Motion::Left),
            Key::F => KeyAction::Move(Motion::Right),
            Key::N => vertical(1),
            Key::P => vertical(-1),
            Key::D | Key::Delete => KeyAction::DeleteForward,
            Key::H | Key::Backspace => KeyAction::DeleteBackward,
            Key::O => KeyAction::SplitLine,
            Key::PageUp => KeyAction::ScrollLines(-1),
            Key::PageDown => KeyAction::ScrollLines(1),
            _ => return None,
        });
    }
    Some(match key {
        Key::PageUp if line_chord && !modifiers.shift => {
            KeyAction::ScrollLines(-context.page_lines)
        }
        Key::PageDown if line_chord && !modifiers.shift => {
            KeyAction::ScrollLines(context.page_lines)
        }
        Key::ArrowLeft if line_chord => KeyAction::Move(Motion::LineStart),
        Key::ArrowRight if line_chord => KeyAction::Move(Motion::LineEnd),
        Key::ArrowUp if line_chord => KeyAction::Move(Motion::DocumentStart),
        Key::ArrowDown if line_chord => KeyAction::Move(Motion::DocumentEnd),
        Key::Backspace if line_chord && !modifiers.shift => KeyAction::DeleteToLineStart,
        Key::ArrowLeft if word_chord => KeyAction::Move(Motion::WordLeft),
        Key::ArrowRight if word_chord => KeyAction::Move(Motion::WordRight),
        Key::Backspace if word_chord && !modifiers.shift => {
            KeyAction::DeleteWord { forward: false }
        }
        Key::Delete if word_chord && !modifiers.shift => KeyAction::DeleteWord { forward: true },
        _ if !is_plain => return None,
        Key::ArrowLeft => KeyAction::Move(Motion::Left),
        Key::ArrowRight => KeyAction::Move(Motion::Right),
        Key::ArrowUp => vertical(-1),
        Key::ArrowDown => vertical(1),
        Key::PageUp => vertical(-context.page_lines),
        Key::PageDown => vertical(context.page_lines),
        Key::Home => KeyAction::Move(Motion::LineStart),
        Key::End => KeyAction::Move(Motion::LineEnd),
        Key::Backspace => KeyAction::DeleteBackward,
        Key::Delete => KeyAction::DeleteForward,
        Key::Enter => KeyAction::LineBreak,
        Key::Tab if context.tab_moves_focus => return None,
        Key::Tab if modifiers.shift => KeyAction::Outdent,
        Key::Tab => KeyAction::Tab,
        Key::Escape => KeyAction::Escape,
        _ => return None,
    })
}

/// Flips the window-scoped Tab focus mode (`toggleTabFocusMode.js` 28-38): while it is on, Tab
/// and Shift+Tab move keyboard focus instead of indenting.
pub fn toggle_tab_focus_mode(context: &egui::Context) {
    let key = tab_focus_mode_key(context);
    let value = !is_tab_focus_mode(context);
    context.data_mut(|data| data.insert_temp(key, value));
}

pub fn is_tab_focus_mode(context: &egui::Context) -> bool {
    let key = tab_focus_mode_key(context);
    context.data(|data| data.get_temp(key)).unwrap_or_default()
}

fn tab_focus_mode_key(context: &egui::Context) -> Id {
    Id::new(TAB_FOCUS_MODE_MEMORY).with(context.viewport_id())
}

pub fn remember_clipboard(context: &egui::Context, text: ClipboardText) {
    context.data_mut(|data| data.insert_temp(Id::new(CLIPBOARD_MEMORY), text));
}

pub fn clipboard_source(context: &egui::Context, text: &str) -> Option<ClipboardText> {
    context
        .data(|data| data.get_temp::<ClipboardText>(Id::new(CLIPBOARD_MEMORY)))
        .filter(|copied| is_same_clipboard_text(&copied.text, text))
}

fn is_same_clipboard_text(copied: &str, pasted: &str) -> bool {
    copied.replace("\r\n", "\n") == pasted.replace("\r\n", "\n")
}
