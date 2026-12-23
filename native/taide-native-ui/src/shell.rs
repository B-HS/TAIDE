use egui::emath::GuiRounding as _;
use egui::layers::ShapeIdx;
use egui::{
    Align, Color32, Id, Layout, Painter, Rect, RichText, Sense, Stroke, Ui, UiBuilder, Vec2, pos2,
    vec2,
};
use taide_model::agent::{AgentActivity, DetectedAgent};
use taide_model::ids::{PaneId, ProjectGroupId, ProjectId, ShellSlotId, TabId};
use taide_model::layout::{
    AuxWindowLayout, DropEdge, PaneNode, SplitDir, Tab, TabKind, TabWindowTarget,
};
use taide_model::project::{ProjectGroup, ProjectRef, ShellSlotEdge, ShellSlotTree};

use crate::commands::{ShellIntent, ShellMutation, request_close_tab};
use crate::error_boundary::{FallbackColors, Outcome, Region};
use crate::lucide_icons::Lucide;
use crate::project_drag::{self, DRAGGING_OPACITY, DropRequest, RailItem, RailTier};
use crate::project_rail::{
    ProjectDisplayResolution, RailColors, RailIcon, agent_status_label_key,
    cleared_project_display_patch, is_project_display_customized, paint_agent_badge,
    paint_project_glyph, pulse_opacity, resolve_project_color_lane, resolve_project_display,
    top_priority_agent,
};
use crate::snapshot::{
    ShellSnapshot, active_tab, project_group_sections, slot_count, slot_project,
};
use crate::split::{
    DividerPointer, KEYBOARD_RESIZE_PERCENT, PERCENT_TOTAL, RESIZE_HIT_SIZE, child_rects,
    divider_color, divider_cursor, divider_pointer, normalized_sizes, resized_layout,
};
use crate::surfaces::editor::EditorArea;
use crate::tab_drag::{self, TabArea};
use crate::{line_text, ui_focus, ui_menu, ui_scroll};

const TITLE_BAR_CONTENT_HEIGHT: f32 = 28.0;
pub const TITLE_HEIGHT: f32 = TITLE_BAR_CONTENT_HEIGHT + BORDER_WIDTH;
pub const STATUS_HEIGHT: f32 = 24.0;
pub const PROJECT_RAIL_WIDTH: f32 = 56.0;
pub const SLOT_HEADER_HEIGHT: f32 = 24.0;
const SLOT_HEADER_GAP: f32 = 4.0;
const SLOT_HEADER_ICON_SIZE: f32 = 12.0;
const SLOT_HEADER_FONT_SIZE: f32 = 12.0;
const SLOT_HEADER_LINE_HEIGHT: f32 = 16.0;
const SLOT_HEADER_LABEL_OPACITY: f32 = 0.7;
pub const TAB_HEIGHT: f32 = 36.0;
pub const TAB_MIN_WIDTH: f32 = 96.0;
pub const TAB_MAX_WIDTH: f32 = 208.0;
pub const EXPLORER_DEFAULT_WIDTH: f32 = 240.0;
pub const EXPLORER_MIN_WIDTH: f32 = 180.0;
pub const EXPLORER_MAX_FRACTION: f32 = 0.4;
pub const TRAFFIC_LIGHT_INSET: f32 = 78.0;
const TITLE_SECONDARY_MIN_WIDTH: f32 = 768.0;
const TITLE_BRANCH_MIN_WIDTH: f32 = 1024.0;
const TITLE_SECONDARY_OPACITY: f32 = 0.7;
const TITLE_GAP: f32 = 6.0;
const TITLE_FONT_SIZE: f32 = 12.0;
const TITLE_LINE_HEIGHT: f32 = 16.0;
const TITLE_BRANCH_ICON_SIZE: f32 = 12.0;
const TITLE_BRANCH_ICON_GAP: f32 = 4.0;
const TITLE_BRANCH_MAX_WIDTH: f32 = 96.0;
const ICON_SIZE: f32 = 16.0;
const SLOT_CLOSE_ICON_SIZE: f32 = 12.0;
const RAIL_BUTTON_SIZE: f32 = 40.0;
const RAIL_GAP: f32 = 4.0;
const PADDING: f32 = 8.0;
const WELCOME_WIDTH: f32 = 384.0;
const WELCOME_GAP: f32 = 24.0;
const TAB_BAR_FILLER_MIN_WIDTH: f32 = 32.0;
const RAIL_ADD_ICON_SIZE: f32 = 20.0;
const RAIL_SETTINGS_ICON_SIZE: f32 = 20.0;
const RAIL_UNGROUPED_PADDING_TOP: f32 = 4.0;
const RAIL_RECENT_MAX_WIDTH: f32 = 288.0;
const RAIL_RECENT_LABEL_FONT_SIZE: f32 = 12.0;
const WELCOME_RECENT_ICON_SIZE: f32 = 14.0;
const WELCOME_RECENT_ICON_GAP: f32 = 6.0;
const WELCOME_BUTTON_ICON_SIZE: f32 = 16.0;
const WELCOME_ROOT_MISSING_ICON_SIZE: f32 = 12.0;
const WELCOME_ROOT_MISSING_ICON_GAP: f32 = 4.0;
const WELCOME_RECENT_CONTENT_ATOM: &str = "welcome-recent-content";
const RAIL_RECENT_LABEL_LINE_HEIGHT: f32 = 16.0;
const WELCOME_SHORTCUT_COLUMNS: usize = 2;
const WELCOME_CARD_PADDING: f32 = 16.0;
const WELCOME_CARD_GAP: f32 = 16.0;
const WELCOME_CARD_ICON_SIZE: f32 = 14.0;
const WELCOME_CARD_ICON_GAP: f32 = 6.0;
const WELCOME_SHORTCUT_COLUMN_GAP: f32 = 16.0;
const WELCOME_SHORTCUT_ROW_GAP: f32 = 6.0;
const WELCOME_SHORTCUT_GAP: f32 = 8.0;
const WELCOME_SHORTCUT_FONT_SIZE: f32 = 12.0;
const WELCOME_SHORTCUT_LINE_HEIGHT: f32 = 16.0;
const WELCOME_SHORTCUT_KEY_OPACITY: f32 = 0.7;
const WELCOME_TITLE: &str = "TAIDE";
const WELCOME_PADDING_Y: f32 = 40.0;
const WELCOME_TITLE_GAP: f32 = 4.0;
const WELCOME_GROUP_GAP: f32 = 8.0;
const WELCOME_TITLE_FONT_SIZE: f32 = 24.0;
const WELCOME_TITLE_LINE_HEIGHT: f32 = 32.0;
const WELCOME_TITLE_TRACKING_EM: f32 = -0.025;
const WELCOME_TITLE_OPTICAL_TRACKING_EM: f32 = -0.0425;
const WELCOME_BODY_LINE_HEIGHT: f32 = 19.5;
const WELCOME_TEXT_XS_SIZE: f32 = 12.0;
const WELCOME_TEXT_XS_LINE_HEIGHT: f32 = 16.0;
const WELCOME_RECENT_ROW_PADDING: Vec2 = vec2(8.0, 4.0);
const WELCOME_COLUMN_HEIGHT_ATOM: &str = "welcome-column-height";
const WELCOME_COLUMN_HEIGHT_SETTLE: f32 = 0.5;
const WELCOME_COLUMN_DISCARD_REASON: &str = "Welcome column height changed";
const WELCOME_SCROLL_SALT: &str = "welcome-scroll";
const BORDER_WIDTH: f32 = 1.0;
const DIRTY_RADIUS: f32 = 4.0;
const TAB_ACTION_ICON_SIZE: f32 = 12.0;
const TAB_FONT_SIZE: f32 = 12.0;
const TAB_LINE_HEIGHT: f32 = 16.0;
const TAB_ICON_SIZE: f32 = 14.0;
const TAB_ICON_GAP: f32 = 6.0;
const TAB_PADDING_X: i8 = 12;
const TAB_BORDER_RIGHT: i8 = 1;
const TAB_HORIZONTAL_INSET: f32 = (2 * TAB_PADDING_X + TAB_BORDER_RIGHT) as f32;
const TAB_ACTIVE_INDICATOR_HEIGHT: f32 = 2.0;
const ADD_MENU_SIZE: f32 = 24.0;
const ADD_MENU_PADDING_X: f32 = 4.0;
const ADD_MENU_ICON_SIZE: f32 = 14.0;
const ADD_MENU_RADIUS: f32 = crate::ui_tokens::RADIUS_SM;
const TAB_BAR_TRACK_THICKNESS: f32 = 3.0;
const TAB_BAR_SCROLL: &str = "tab-bar-scroll";
const PROBLEMS_DEFAULT_HEIGHT: f32 = 220.0;
const PROBLEMS_MIN_HEIGHT: f32 = 120.0;
const PROBLEMS_MAX_FRACTION: f32 = 0.7;
const PROBLEMS_KEYBOARD_STEP: f32 = 0.05;
const EXPLORER_KEYBOARD_STEP: f32 = 0.05;
const EXPLORER_SIZE_TOLERANCE: f32 = 0.01;
const PANEL_PERCENT_PRECISION: f32 = 1000.0;
const SPLIT_RELEASED_SALT: &str = "released";
const SPLIT_ORIGIN_SALT: &str = "origin";
const EMPTY_EDITOR_FONT_SIZE: f32 = 14.0;
const EMPTY_EDITOR_LINE_HEIGHT: f32 = 20.0;
const EMPTY_EDITOR_TEXT_OPACITY: f32 = 0.4;
const RAIL_BUTTON_RADIUS: f32 = 6.0;
const RAIL_ACTIVE_INDICATOR_SIZE: Vec2 = vec2(2.0, 20.0);
const RAIL_ACTIVE_INDICATOR_OFFSET: f32 = 6.0;
const RAIL_ROOT_MISSING_OPACITY: f32 = 0.5;
pub const TOOLTIP_ICON_SIZE: f32 = 12.0;
const TOOLTIP_ICON_GAP: f32 = 4.0;
const TOOLTIP_SECONDARY_OPACITY: f32 = 0.7;
const GROUP_HEADER_WIDTH: f32 = 44.0;
const GROUP_HEADER_HEIGHT: f32 = 17.5;
const GROUP_HEADER_PADDING_X: f32 = 4.0;
const GROUP_HEADER_GAP: f32 = 2.0;
const GROUP_HEADER_RADIUS: f32 = 4.0;
const GROUP_HEADER_FONT_SIZE: f32 = 9.0;
const GROUP_CHEVRON_SIZE: f32 = 12.0;
const GROUP_CHEVRON_STROKE: f32 = 1.0;
const CHEVRON_DOWN_POINTS: [[f32; 2]; 3] = [[0.25, 0.375], [0.5, 0.625], [0.75, 0.375]];
const CHEVRON_RIGHT_POINTS: [[f32; 2]; 3] = [[0.375, 0.25], [0.625, 0.5], [0.375, 0.75]];
const DROP_PREVIEW_FILL_OPACITY: f32 = 0.25;
const PROJECT_DRAG_PREVIEW_OPACITY: f32 = 0.9;
const PROJECT_DRAG_SHADOWS: [DragShadow; 2] = [
    DragShadow {
        offset: [0, 10],
        blur: 15,
        inset: 3.0,
    },
    DragShadow {
        offset: [0, 4],
        blur: 6,
        inset: 4.0,
    },
];
const PROJECT_DRAG_SHADOW_ALPHA: u8 = 26;
const LANDING_SOURCE_OPACITY: f32 = 0.0;
const SLOT_DROP_PREVIEW_LAYER: &str = "project-drag-slot-preview";
const PROJECT_DRAG_PREVIEW_LAYER: &str = "project-drag-preview";
const TAB_DRAG_PREVIEW_OPACITY: f32 = 0.9;
const TAB_DRAG_PREVIEW_LAYER: &str = "tab-drag-preview";

struct DragShadow {
    offset: [i8; 2],
    blur: u8,
    inset: f32,
}

#[derive(Clone, Copy)]
pub struct ShellColors {
    pub background: Color32,
    pub foreground: Color32,
    pub sidebar: Color32,
    pub explorer: Color32,
    pub muted: Color32,
    pub section_header: Color32,
    pub border: Color32,
    pub focus_border: Color32,
    pub tab_border: Color32,
    pub tab_bar: Color32,
    pub active_tab: Color32,
    pub inactive_tab: Color32,
    pub active_indicator: Color32,
    pub active_tab_foreground: Color32,
    pub inactive_tab_foreground: Color32,
    pub preview_tab_foreground: Color32,
    pub dirty_dot: Color32,
    pub list_hover: Color32,
    pub editor_background: Color32,
    pub editor_foreground: Color32,
    pub drop_target: Color32,
    pub rail: RailColors,
}

/// A recent project row of the Welcome surface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WelcomeRecent {
    pub id: ProjectId,
    pub name: String,
    pub root: String,
    pub root_missing: bool,
}

/// A shortcut row of the Welcome card with its localized description.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WelcomeShortcutRow {
    pub description: String,
    pub label: String,
}

/// Welcome data owned by the host; `recent` is `None` when the recent list failed to load.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WelcomeContent {
    pub recent: Option<Vec<WelcomeRecent>>,
    pub shortcuts: Vec<WelcomeShortcutRow>,
}

impl Default for WelcomeContent {
    fn default() -> Self {
        Self {
            recent: Some(Vec::new()),
            shortcuts: Vec::new(),
        }
    }
}

#[derive(Clone)]
pub enum WindowScope {
    Main,
    Auxiliary { project: ProjectId, slot: u32 },
}

/// One row of a shell tooltip: an optional [`TOOLTIP_ICON_SIZE`] glyph, then the text at
/// `opacity` (`sortable-project-icon.tsx` 145-154).
#[derive(Clone, Debug, PartialEq)]
pub struct TooltipLine {
    pub icon: Option<RailIcon<'static>>,
    pub text: String,
    pub opacity: f32,
}

impl TooltipLine {
    pub fn text(text: impl Into<String>) -> Self {
        Self {
            icon: None,
            text: text.into(),
            opacity: 1.0,
        }
    }

    fn secondary(text: impl Into<String>) -> Self {
        Self {
            opacity: TOOLTIP_SECONDARY_OPACITY,
            ..Self::text(text)
        }
    }
}

/// [`ShellSurfaces::tooltip`] without a host tooltip owner: an egui tooltip of the rows, the icons
/// drawn through [`ShellSurfaces::rail_icon`].
pub fn egui_tooltip<S: ShellSurfaces + ?Sized>(
    surfaces: &mut S,
    response: &egui::Response,
    align: egui::RectAlign,
    lines: &[TooltipLine],
) {
    let mut tooltip = egui::Tooltip::for_enabled(response);
    tooltip.popup = tooltip.popup.align(align);
    tooltip.show(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for line in lines {
            let foreground = ui.visuals().text_color();
            let mut text = RichText::new(&line.text);
            if line.opacity < 1.0 {
                text = text.color(foreground.gamma_multiply(line.opacity));
            }
            let Some(icon) = line.icon else {
                ui.label(text);
                continue;
            };
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = TOOLTIP_ICON_GAP;
                let (rect, _) =
                    ui.allocate_exact_size(Vec2::splat(TOOLTIP_ICON_SIZE), Sense::hover());
                let painter = ui.painter().clone();
                let slot = painter.add(egui::Shape::Noop);
                surfaces.rail_icon(&painter, slot, rect, icon, foreground);
                ui.label(text);
            });
        }
    });
}

/// A region's fallback texts resolved before its boundary, for contents that borrow the host
/// mutably while the fallback could need them.
struct FallbackTexts([(&'static str, String); 3]);

impl FallbackTexts {
    fn new(region: Region, surfaces: &impl ShellSurfaces) -> Self {
        Self(region.fallback_keys().map(|key| (key, surfaces.text(key))))
    }

    fn text(&self, key: &str) -> String {
        self.0
            .iter()
            .find(|(candidate, _)| *candidate == key)
            .map(|(_, text)| text.clone())
            .unwrap_or_default()
    }
}

/// A tooltip a read-only region asked for, registered after its render inside the same boundary.
struct DeferredTooltip {
    response: egui::Response,
    align: egui::RectAlign,
    lines: Vec<TooltipLine>,
}

pub trait ShellSurfaces:
    crate::surfaces::editor::EditorSurfaces
    + crate::surfaces::explorer_search::ExplorerSearchSurfaces
    + crate::surfaces::git::GitSurfaces
    + crate::surfaces::preview::PreviewSurfaces
    + crate::surfaces::terminal_agent::TerminalAgentSurfaces
{
    fn text(&self, key: &str) -> String;
    fn text_with_args(&self, key: &str, arguments: &[(&str, &str)]) -> String;
    fn can_manage_agent_hooks(&self) -> bool {
        false
    }
    type StatusOutput: Default;
    fn prepare_status_bar(&mut self, _context: &egui::Context) {}
    fn status_bar(&self, ui: &mut Ui, project: Option<&ProjectId>, output: &mut Self::StatusOutput);
    fn apply_status_bar(&mut self, output: Self::StatusOutput);
    fn discard_status_bar(&mut self) {}
    /// Recent projects (already excluding `project` and limited) and shortcut rows to show.
    fn welcome_content(&self, _project: Option<&ProjectId>) -> WelcomeContent {
        WelcomeContent::default()
    }
    /// Recent projects for the rail `+` menu, already excluding open ones and limited.
    fn rail_recent_projects(&self) -> Vec<WelcomeRecent> {
        Vec::new()
    }
    fn is_reduced_motion(&self) -> bool {
        false
    }
    fn rail_icon(
        &mut self,
        _painter: &Painter,
        _slot: ShapeIdx,
        _rect: Rect,
        _icon: RailIcon<'_>,
        _color: Color32,
    ) {
    }
    /// Every shell tooltip goes through here, called each frame for its trigger: the host's one
    /// tooltip owner stands in for `app-providers.tsx`'s `TooltipProvider` (400ms delay, opening on
    /// keyboard focus, `tooltip.background`/`tooltip.border` and `text-xs`).
    fn tooltip(
        &mut self,
        response: &egui::Response,
        align: egui::RectAlign,
        lines: Vec<TooltipLine>,
    ) {
        egui_tooltip(self, response, align, &lines);
    }
}

/// Where a sidebar panel is mounted: a main window shell slot or an auxiliary window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExplorerMount<'a> {
    Slot(&'a ShellSlotId),
    Auxiliary(u32),
}

pub struct NativeShell {
    pub scope: WindowScope,
    pub colors: ShellColors,
    pub has_title_bar: bool,
}

#[derive(Clone, Copy)]
struct PaneViewContext<'a> {
    project: &'a ProjectId,
    slot: Option<&'a ShellSlotId>,
    window: Option<u32>,
    auxiliary_windows: &'a [AuxWindowLayout],
    root: Option<&'a str>,
    has_closed_tabs: bool,
    focused_pane: &'a PaneId,
    zen: bool,
    resizer_thickness: f32,
    welcome_on_empty: bool,
}

#[derive(Clone, Copy)]
struct SplitStyle {
    thickness: f32,
    border: Color32,
    ring: Color32,
}

#[derive(Clone, Copy)]
struct ProblemsSplit {
    fraction: f32,
}

#[derive(Clone, Copy)]
struct ExplorerSplit {
    share: f32,
    place: Id,
    is_opening: bool,
    is_collapsed: bool,
    is_preference_collapsed: bool,
    drag: Option<ExplorerDrag>,
}

#[derive(Clone, Copy)]
struct ExplorerLimits {
    extent: f32,
    minimum: f32,
    maximum: f32,
}

impl ExplorerLimits {
    fn new(extent: f32) -> Self {
        let maximum = extent * EXPLORER_MAX_FRACTION;
        Self {
            extent,
            minimum: EXPLORER_MIN_WIDTH.min(maximum),
            maximum,
        }
    }

    fn default_size(self) -> f32 {
        EXPLORER_DEFAULT_WIDTH.clamp(self.minimum, self.maximum)
    }

    fn share(self, size: f32) -> f32 {
        if self.extent > 0.0 {
            size / self.extent
        } else {
            0.0
        }
    }
}

impl ExplorerSplit {
    fn expanded_size(&self, limits: ExplorerLimits) -> f32 {
        (self.share * limits.extent).clamp(limits.minimum, limits.maximum)
    }

    fn size(&self, limits: ExplorerLimits) -> f32 {
        if self.is_collapsed {
            0.0
        } else {
            self.expanded_size(limits)
        }
    }

    fn resize(&mut self, size: f32, limits: ExplorerLimits) {
        self.is_collapsed = size <= 0.0;
        if !self.is_collapsed {
            self.share = limits.share(size);
        }
    }
}

#[derive(Clone, Copy)]
struct ExplorerDrag {
    size: f32,
    origin: f32,
}

struct ExplorerRegions {
    panel: Option<Rect>,
    separator: Rect,
    editor: Rect,
    limits: ExplorerLimits,
}

struct ProblemsRegions {
    editor: Rect,
    panel: Rect,
    divider: Rect,
    extent: f32,
    minimum: f32,
    maximum: f32,
}

#[derive(Default)]
struct RailOutput {
    intents: Vec<ShellIntent>,
    icons: Vec<DeferredIcon>,
    tooltips: Vec<DeferredTooltip>,
}

enum RailGlyph {
    Project(Option<String>),
    RootMissing,
}

struct DeferredIcon {
    painter: Painter,
    slot: ShapeIdx,
    rect: Rect,
    glyph: RailGlyph,
    color: Color32,
}

impl DeferredIcon {
    fn reserve(ui: &Ui, rect: Rect, icon: RailIcon<'_>, color: Color32) -> Self {
        let painter = ui.painter().clone();
        let slot = painter.add(egui::Shape::Noop);
        let glyph = match icon {
            RailIcon::Project(name) => RailGlyph::Project(name.map(str::to_owned)),
            RailIcon::RootMissing => RailGlyph::RootMissing,
        };
        Self {
            painter,
            slot,
            rect,
            glyph,
            color,
        }
    }

    fn paint(self, surfaces: &mut impl ShellSurfaces) {
        let icon = match &self.glyph {
            RailGlyph::Project(name) => RailIcon::Project(name.as_deref()),
            RailGlyph::RootMissing => RailIcon::RootMissing,
        };
        surfaces.rail_icon(&self.painter, self.slot, self.rect, icon, self.color);
    }
}

impl NativeShell {
    /// The window's shell inside the root error boundary (`main.tsx` `errorBoundary.app`): a
    /// panic in the shell's own rendering replaces the whole window with the fallback and drops
    /// the pass's intents, and the fallback's retry asks to reload the window. Host work that
    /// changes shared state runs [`crate::error_boundary::uncaught`].
    pub fn show(
        &self,
        ui: &mut Ui,
        snapshot: &ShellSnapshot,
        surfaces: &mut impl ShellSurfaces,
    ) -> Vec<ShellIntent> {
        let rect = ui.available_rect_before_wrap();
        ui.painter().rect_filled(rect, 0.0, self.colors.background);
        ui.visuals_mut().override_text_color = Some(self.colors.foreground);
        let texts = FallbackTexts::new(Region::App, surfaces);
        let root = self.root_boundary();
        let shown = crate::error_boundary::show_instance(
            ui,
            rect,
            root,
            self.fallback_colors(),
            &|key| texts.text(key),
            |ui| self.window(ui, rect, snapshot, surfaces),
        );
        let intents = match shown {
            Outcome::Shown(intents) => intents,
            #[cfg(feature = "native-host")]
            Outcome::Fallback if !crate::error_boundary::is_failed(ui, root) => {
                vec![ShellIntent::Commands(
                    crate::intents::commands::Intent::ReloadWindow,
                )]
            }
            Outcome::Caught | Outcome::Fallback => {
                tab_drag::discard(ui.ctx());
                if matches!(self.scope, WindowScope::Main) {
                    project_drag::discard(ui.ctx());
                }
                Vec::new()
            }
        };
        ui.allocate_rect(rect, Sense::hover());
        intents
    }

    /// The window's root boundary, for the host UI drawn outside the shell that the original root
    /// boundary also wraps ([`crate::error_boundary::catch_outside`]).
    pub fn root_boundary(&self) -> (Region, Id) {
        (Region::App, self.root_instance())
    }

    fn root_instance(&self) -> Id {
        match &self.scope {
            WindowScope::Main => Id::NULL,
            WindowScope::Auxiliary { project, slot } => Id::new((project, slot)),
        }
    }

    fn window(
        &self,
        ui: &mut Ui,
        rect: Rect,
        snapshot: &ShellSnapshot,
        surfaces: &mut impl ShellSurfaces,
    ) -> Vec<ShellIntent> {
        let mut intents = Vec::new();
        tab_drag::begin_frame(ui.ctx());
        match &self.scope {
            WindowScope::Main => {
                project_drag::begin_frame(ui.ctx(), snapshot);
                self.main_window(ui, rect, snapshot, surfaces, &mut intents);
                self.project_drag_feedback(ui, snapshot, surfaces, &mut intents);
            }
            WindowScope::Auxiliary { project, slot } => {
                if let Some(layout) = snapshot.layouts.get(project)
                    && let Some(window) = layout
                        .auxiliary_windows
                        .iter()
                        .find(|window| &window.slot == slot)
                {
                    let branch = surfaces.branch(project);
                    let body = self.title_bar(
                        ui,
                        rect,
                        snapshot.project(project),
                        active_tab(&window.root, &window.focused_pane),
                        branch.as_deref(),
                        surfaces,
                    );
                    let record_open = |is_open: bool| {
                        ShellIntent::ExplorerSearch(
                            crate::intents::explorer_search::Intent::SetAuxiliaryExplorerOpen {
                                project: project.clone(),
                                slot: *slot,
                                is_open,
                            },
                        )
                    };
                    let separator = Id::new(("auxiliary-explorer-separator", project, *slot));
                    let is_preference_collapsed =
                        !surfaces.is_auxiliary_explorer_open(project, *slot);
                    let (regions, collapsed) = explorer_regions(
                        ui,
                        body,
                        (separator, Id::NULL),
                        is_preference_collapsed,
                        snapshot.resizer_thickness,
                    );
                    let panel_control = regions.panel.map(|panel| {
                        self.explorer_panel(
                            ui,
                            panel,
                            (
                                ("auxiliary-explorer", project, *slot),
                                Id::new(("auxiliary-explorer", project, *slot)),
                            ),
                            (project, ExplorerMount::Auxiliary(*slot)),
                            surfaces,
                            &mut intents,
                        )
                    });
                    if let Some(collapsed) = collapsed {
                        intents.push(record_open(!collapsed));
                    }
                    let body = regions.editor;
                    self.editor_area(
                        ui,
                        body,
                        (project, None, &window.root),
                        surfaces,
                        &mut intents,
                        |ui, surfaces, intents| {
                            self.pane_tree(
                                ui,
                                body,
                                &window.root,
                                PaneViewContext {
                                    project,
                                    slot: None,
                                    window: Some(*slot),
                                    auxiliary_windows: &layout.auxiliary_windows,
                                    root: snapshot
                                        .project(project)
                                        .map(|project| project.root.as_str()),
                                    has_closed_tabs: !layout.closed_tabs.is_empty(),
                                    focused_pane: &window.focused_pane,
                                    zen: false,
                                    resizer_thickness: snapshot.resizer_thickness,
                                    welcome_on_empty: false,
                                },
                                surfaces,
                                intents,
                            )
                        },
                    );
                    if let Some(collapsed) = explorer_resize(
                        ui,
                        separator,
                        &regions,
                        is_preference_collapsed,
                        panel_control,
                        (self.colors.border, self.colors.focus_border),
                    ) {
                        intents.push(record_open(!collapsed));
                    }
                }
            }
        }
        self.tab_drag_feedback(ui, surfaces, &mut intents);
        intents
    }

    fn explorer_panel(
        &self,
        ui: &mut Ui,
        panel: Rect,
        (salt, id): (impl std::hash::Hash + std::fmt::Debug, Id),
        (project, mount): (&ProjectId, ExplorerMount<'_>),
        surfaces: &mut impl ShellSurfaces,
        intents: &mut Vec<ShellIntent>,
    ) -> Id {
        child(ui, panel, salt, |ui| {
            let control = ui.unique_id();
            ui.ctx().accesskit_node_builder(control, |node| {
                node.set_role(egui::accesskit::Role::Group);
                node.set_bounds(egui::accesskit::Rect {
                    x0: f64::from(panel.left()),
                    y0: f64::from(panel.top()),
                    x1: f64::from(panel.right()),
                    y1: f64::from(panel.bottom()),
                });
            });
            egui::Panel::left(id)
                .exact_size(panel.width())
                .resizable(false)
                .show_separator_line(false)
                .frame(egui::Frame::NONE.fill(self.colors.explorer))
                .show(ui, |ui| {
                    self.sidebar_panel(ui, project, mount, surfaces, intents)
                });
            control
        })
    }

    fn main_window(
        &self,
        ui: &mut Ui,
        rect: Rect,
        snapshot: &ShellSnapshot,
        surfaces: &mut impl ShellSurfaces,
        intents: &mut Vec<ShellIntent>,
    ) {
        let focused = snapshot.focused_project();
        let project = focused.and_then(|project| snapshot.project(project));
        let branch = focused.and_then(|project| surfaces.branch(project));
        let mut body = self.title_bar(
            ui,
            rect,
            project,
            snapshot.focused_tab(),
            branch.as_deref(),
            surfaces,
        );
        let zen = snapshot.shell.window_chrome.zen;
        let fallback = self.fallback_colors();
        if !(zen && snapshot.hide_status_in_zen) {
            let status = Rect::from_min_max(
                pos2(body.left(), (body.bottom() - STATUS_HEIGHT).max(body.top())),
                body.max,
            );
            let texts = FallbackTexts::new(Region::StatusBar, surfaces);
            let shown = crate::error_boundary::show(
                ui,
                status,
                Region::StatusBar,
                fallback,
                &|key| texts.text(key),
                |ui| {
                    surfaces.prepare_status_bar(ui.ctx());
                    ui.painter().rect_filled(status, 0.0, self.colors.sidebar);
                    ui.painter().hline(
                        status.x_range(),
                        status.top() + BORDER_WIDTH / 2.0,
                        Stroke::new(BORDER_WIDTH, self.colors.border),
                    );
                    let mut output = Default::default();
                    let content = Rect::from_min_max(
                        pos2(status.left() + PADDING, status.top() + BORDER_WIDTH),
                        pos2(status.right() - PADDING, status.bottom()),
                    );
                    child(ui, content, "status", |ui| {
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            surfaces.status_bar(ui, focused, &mut output)
                        });
                    });
                    output
                },
            );
            crate::error_boundary::uncaught(|| match shown {
                Outcome::Shown(output) => surfaces.apply_status_bar(output),
                Outcome::Caught => surfaces.discard_status_bar(),
                Outcome::Fallback => {}
            });
            body.max.y = status.top();
        }
        if snapshot.projects.is_empty() {
            let reader = &*surfaces;
            if let Outcome::Shown(welcome) = crate::error_boundary::show(
                ui,
                body,
                Region::Welcome,
                fallback,
                &|key| reader.text(key),
                |ui| {
                    let mut welcome = Vec::new();
                    self.welcome(ui, body, None, reader, &mut welcome);
                    welcome
                },
            ) {
                intents.extend(welcome);
            }
            return;
        }
        if !zen && !snapshot.shell.window_chrome.sidebar_rail_collapsed {
            let rail = Rect::from_min_max(
                body.min,
                pos2(
                    (body.left() + PROJECT_RAIL_WIDTH).min(body.right()),
                    body.bottom(),
                ),
            );
            project_drag::register_rail(ui.ctx(), rail);
            let texts = FallbackTexts::new(Region::ActivityBar, surfaces);
            if let Outcome::Shown(rail_intents) = crate::error_boundary::show(
                ui,
                rail,
                Region::ActivityBar,
                fallback,
                &|key| texts.text(key),
                |ui| {
                    let mut output = RailOutput::default();
                    self.project_rail(ui, rail, snapshot, &*surfaces, &mut output);
                    for icon in output.icons {
                        icon.paint(&mut *surfaces);
                    }
                    for tooltip in output.tooltips {
                        surfaces.tooltip(&tooltip.response, tooltip.align, tooltip.lines);
                    }
                    output.intents
                },
            ) {
                intents.extend(rail_intents);
            }
            body.min.x = rail.right();
        }
        let Some(tree) = snapshot.shell.tree.as_ref() else {
            child(ui, body, "select-project", |ui| {
                ui.centered_and_justified(|ui| {
                    ui.label(
                        RichText::new(surfaces.text("app.selectProject")).color(self.colors.muted),
                    );
                });
            });
            return;
        };
        self.slot_tree(ui, body, (tree, &[]), snapshot, surfaces, intents);
    }

    fn fallback_colors(&self) -> FallbackColors {
        FallbackColors {
            background: self.colors.background,
            foreground: self.colors.foreground,
            muted: self.colors.muted,
        }
    }

    /// The sidebar panel's error boundary inside the explorer `Panel` (`project-shell.tsx`
    /// 150-152, `auxiliary-window-shell.tsx` 132-134).
    fn sidebar_panel(
        &self,
        ui: &mut Ui,
        project: &ProjectId,
        mount: ExplorerMount<'_>,
        surfaces: &mut impl ShellSurfaces,
        intents: &mut Vec<ShellIntent>,
    ) {
        let mut explorer =
            crate::error_boundary::uncaught(|| surfaces.begin_explorer(project, mount));
        let instance = match mount {
            ExplorerMount::Slot(slot) => Id::new(slot),
            ExplorerMount::Auxiliary(slot) => Id::new((project, slot)),
        };
        let rect = ui.max_rect();
        let texts = FallbackTexts::new(Region::SidebarPanel, surfaces);
        let shown = crate::error_boundary::show_instance(
            ui,
            rect,
            (Region::SidebarPanel, instance),
            self.fallback_colors(),
            &|key| texts.text(key),
            |ui| {
                let mut panel = Vec::new();
                surfaces.explorer(ui, project, mount, &mut explorer, &mut panel);
                #[cfg(any(test, feature = "inspection"))]
                crate::error_boundary::paint_point(ui.ctx());
                surfaces.paint_deferred_explorer(&mut explorer);
                panel
            },
        );
        crate::error_boundary::uncaught(|| match shown {
            Outcome::Shown(panel) => {
                intents.extend(panel);
                surfaces.finish_explorer(ui.ctx(), project, mount, explorer);
            }
            Outcome::Caught => surfaces.discard_explorer(project, mount, explorer),
            Outcome::Fallback => surfaces.finish_explorer(ui.ctx(), project, mount, explorer),
        });
    }

    /// The project's editor area boundary (`project-shell.tsx` 156-158,
    /// `auxiliary-window-shell.tsx` 138-140) around its tab bars, pane tree, splits and problems
    /// panel: their paint panicking replaces this area alone with the fallback, and the pass's
    /// intents and the problems panel's requests are dropped. Each pane keeps its own narrower
    /// boundary around its tab content inside. The instance is the slot in the main window and the
    /// window's own (like its root and sidebar panel boundaries) in an auxiliary window.
    fn editor_area<S: ShellSurfaces>(
        &self,
        ui: &mut Ui,
        rect: Rect,
        (project, slot, root): (&ProjectId, Option<&ShellSlotId>, &PaneNode),
        surfaces: &mut S,
        intents: &mut Vec<ShellIntent>,
        contents: impl FnOnce(&mut Ui, &mut S, &mut Vec<ShellIntent>),
    ) {
        let texts = FallbackTexts::new(Region::EditorArea, surfaces);
        let mut area_intents = Vec::new();
        let shown = child(ui, rect, ("editor-area", project, slot), |ui| {
            crate::error_boundary::show_instance(
                ui,
                rect,
                (
                    Region::EditorArea,
                    slot.map_or_else(|| self.root_instance(), Id::new),
                ),
                self.fallback_colors(),
                &|key| texts.text(key),
                |ui| contents(ui, surfaces, &mut area_intents),
            )
        });
        let area = TabArea {
            project: project.clone(),
            slot: slot.cloned(),
        };
        match shown {
            Outcome::Shown(()) => {
                intents.extend(area_intents);
                crate::error_boundary::uncaught(|| surfaces.finish_editor_area(project, slot));
            }
            Outcome::Caught => {
                tab_drag::discard_area(ui.ctx(), &area);
                if let Some(slot) = slot {
                    ui.data_mut(|data| data.remove::<ProblemsSplit>(problems_divider_id(slot)));
                }
                crate::error_boundary::uncaught(|| {
                    surfaces.discard_editor_area(ui.ctx(), project, slot, root)
                });
            }
            Outcome::Fallback => tab_drag::discard_area(ui.ctx(), &area),
        }
    }

    /// The window's single project drag (`use-project-drag.ts` 79-142, `app-shell.tsx` 192-224):
    /// the hovered slot's drop preview (`split-drop-zones.tsx` 29-34), the glyph that follows the
    /// pointer (`project-drag-preview.tsx`), and the request a release makes.
    fn project_drag_feedback(
        &self,
        ui: &mut Ui,
        snapshot: &ShellSnapshot,
        surfaces: &mut impl ShellSurfaces,
        intents: &mut Vec<ShellIntent>,
    ) {
        let feedback = project_drag::end_frame(ui.ctx(), snapshot);
        if let Some(preview) = feedback.slot_preview {
            self.paint_drop_preview(ui, preview);
        }
        if let Some((project, rect)) = feedback.overlay
            && let Some(project) = snapshot.project(&project)
        {
            let mut overlay = ui.new_child(
                UiBuilder::new()
                    .layer_id(egui::LayerId::new(
                        egui::Order::Tooltip,
                        Id::new(PROJECT_DRAG_PREVIEW_LAYER),
                    ))
                    .max_rect(rect),
            );
            overlay.multiply_opacity(PROJECT_DRAG_PREVIEW_OPACITY);
            let display = resolve_project_display(&project.display);
            let painter = overlay.painter().clone();
            let shadow = Color32::from_black_alpha(PROJECT_DRAG_SHADOW_ALPHA);
            for DragShadow {
                offset,
                blur,
                inset,
            } in PROJECT_DRAG_SHADOWS
            {
                painter.add(
                    crate::ui_tokens::css_shadow(offset, blur, shadow)
                        .as_shape(rect.shrink(inset), RAIL_BUTTON_RADIUS - inset),
                );
            }
            painter.rect_filled(rect, RAIL_BUTTON_RADIUS, self.colors.rail.item_active);
            let color = display
                .lane
                .map_or(self.colors.foreground, |lane| self.colors.rail.lanes[lane]);
            paint_project_glyph(
                &overlay,
                &painter,
                rect,
                &display,
                color,
                &mut |ui, rect, icon, color| {
                    DeferredIcon::reserve(ui, rect, icon, color).paint(&mut *surfaces)
                },
            );
        }
        intents.extend(feedback.request.map(|request| match request {
            DropRequest::ReorderProjects(order) => ShellIntent::ReorderProjects(order),
            DropRequest::ReorderGroups(order) => ShellIntent::ReorderProjectGroups(order),
            DropRequest::OpenInSlot {
                project,
                slot,
                edge,
            } => ShellIntent::OpenProjectInSlot {
                project,
                slot,
                edge,
            },
            DropRequest::MoveToSlot {
                project,
                from,
                slot,
                edge,
            } => ShellIntent::Shell(crate::intents::shell::Intent::MoveProjectToSlot {
                project,
                from,
                slot,
                edge,
            }),
        }));
    }

    /// The hovered zone's half or whole (`split-drop-zones.tsx` 29-34).
    fn paint_drop_preview(&self, ui: &Ui, preview: Rect) {
        ui.ctx()
            .layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                Id::new(SLOT_DROP_PREVIEW_LAYER),
            ))
            .rect(
                preview,
                0.0,
                self.colors
                    .drop_target
                    .gamma_multiply(DROP_PREVIEW_FILL_OPACITY),
                Stroke::new(BORDER_WIDTH, self.colors.drop_target),
                egui::StrokeKind::Inside,
            );
    }

    /// The window's tab drag (`editor-area.tsx` 445-504): the hovered pane zone's preview, the
    /// `DragOverlay` tab that follows the pointer (536-552), and the request a release makes.
    fn tab_drag_feedback(
        &self,
        ui: &mut Ui,
        surfaces: &mut impl ShellSurfaces,
        intents: &mut Vec<ShellIntent>,
    ) {
        let feedback = tab_drag::end_frame(ui.ctx());
        if let Some(preview) = feedback.split_preview {
            self.paint_drop_preview(ui, preview);
        }
        if let Some((tab, rect)) = feedback.overlay {
            let mut overlay = ui.new_child(
                UiBuilder::new()
                    .layer_id(egui::LayerId::new(
                        egui::Order::Tooltip,
                        Id::new(TAB_DRAG_PREVIEW_LAYER),
                    ))
                    .max_rect(rect),
            );
            overlay.multiply_opacity(TAB_DRAG_PREVIEW_OPACITY);
            let painter = overlay.painter().clone();
            painter.rect_filled(rect, 0.0, self.colors.active_tab);
            painter.rect_filled(
                tab_active_indicator(rect),
                0.0,
                self.colors.active_indicator,
            );
            let text_color = self.colors.active_tab_foreground;
            let title_color = if tab.preview {
                self.colors.preview_tab_foreground
            } else {
                text_color
            };
            painter.vline(
                rect.right() - BORDER_WIDTH / 2.0,
                rect.y_range(),
                Stroke::new(BORDER_WIDTH, self.colors.tab_border),
            );
            let icon = Rect::from_min_size(
                pos2(
                    rect.left() + f32::from(TAB_PADDING_X),
                    rect.center().y - TAB_ICON_SIZE / 2.0,
                )
                .round_to_pixels(overlay.pixels_per_point()),
                Vec2::splat(TAB_ICON_SIZE),
            );
            surfaces.tab_icon(&overlay, icon, &tab, None, text_color);
            let title_left = icon.right() + TAB_ICON_GAP;
            let trailing = Rect::from_min_size(
                pos2(
                    rect.right() - f32::from(TAB_PADDING_X + TAB_BORDER_RIGHT) - ICON_SIZE,
                    rect.center().y - ICON_SIZE / 2.0,
                ),
                Vec2::splat(ICON_SIZE),
            );
            let galley = tab_title(
                &overlay,
                &tab,
                (trailing.left() - TAB_ICON_GAP - title_left).max(0.0),
            );
            let title_size = galley.size();
            painter.galley(
                pos2(title_left, rect.center().y - title_size.y / 2.0),
                galley,
                title_color,
            );
            paint_tab_action(
                &painter,
                trailing,
                &tab,
                (self.colors.muted, self.colors.dirty_dot),
                false,
            );
        }
        intents.extend(feedback.request.map(ShellIntent::Mutate));
    }

    fn title_bar(
        &self,
        ui: &mut Ui,
        rect: Rect,
        project: Option<&ProjectRef>,
        tab: Option<&Tab>,
        branch: Option<&str>,
        surfaces: &mut impl ShellSurfaces,
    ) -> Rect {
        if !self.has_title_bar {
            return rect;
        }
        let title = Rect::from_min_max(
            rect.min,
            pos2(
                rect.right(),
                (rect.top() + TITLE_BAR_CONTENT_HEIGHT).min(rect.bottom()),
            ),
        );
        let body_top = (title.bottom() + BORDER_WIDTH).min(rect.bottom());
        ui.painter().hline(
            title.x_range(),
            title.bottom() + BORDER_WIDTH / 2.0,
            Stroke::new(BORDER_WIDTH, self.colors.tab_border),
        );
        let drag_region = ui.interact(
            title,
            ui.id().with("title-bar-drag-region"),
            Sense::CLICK | Sense::DRAG,
        );
        if drag_region.double_clicked() {
            let is_maximized = ui.input(|input| input.viewport().maximized.unwrap_or(false));
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::Maximized(!is_maximized));
        } else if drag_region.drag_started_by(egui::PointerButton::Primary) {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
        let text_rect = title.shrink2(vec2(
            (TRAFFIC_LIGHT_INSET + PADDING).min(title.width() / 2.0),
            0.0,
        ));
        let primary = tab
            .map(|tab| tab.title.as_str())
            .or(project.map(|project| project.name.as_str()))
            .filter(|primary| !primary.is_empty());
        let secondary = tab
            .filter(|tab| !tab.title.is_empty())
            .and(project.filter(|project| !project.name.is_empty()))
            .filter(|_| title.width() >= TITLE_SECONDARY_MIN_WIDTH);
        let branch =
            branch.filter(|branch| !branch.is_empty() && title.width() >= TITLE_BRANCH_MIN_WIDTH);
        let primary_text = primary;
        child(ui, text_rect, "title", |ui| {
            let faded = self
                .colors
                .foreground
                .gamma_multiply(TITLE_SECONDARY_OPACITY);
            let primary =
                primary.map(|text| title_text(ui, text, self.colors.foreground, f32::INFINITY));
            let secondary = secondary.map(|project| {
                let separator = surfaces.text("window.titleSeparator");
                (
                    title_text(ui, &separator, faded, f32::INFINITY),
                    title_text(ui, &project.name, faded, f32::INFINITY),
                    &project.name,
                )
            });
            let branch = branch
                .map(|branch| title_text(ui, branch, self.colors.muted, TITLE_BRANCH_MAX_WIDTH));
            let primary_width = primary.as_ref().map_or(0.0, |text| text.size().x);
            let secondary_width = secondary.as_ref().map_or(0.0, |(separator, project, _)| {
                separator.size().x + TITLE_GAP + project.size().x
            });
            let gap_before = |is_shown: bool| {
                if is_shown && primary.is_some() {
                    TITLE_GAP
                } else {
                    0.0
                }
            };
            let secondary_gap = gap_before(secondary.is_some());
            let branch_gap = gap_before(branch.is_some());
            let branch_width = branch.as_ref().map_or(0.0, |text| {
                TITLE_BRANCH_ICON_SIZE + TITLE_BRANCH_ICON_GAP + text.size().x
            });
            let flexible = primary_width + secondary_width;
            let fixed = secondary_gap + branch_gap + branch_width;
            let shown = (text_rect.width() - fixed).clamp(0.0, flexible);
            let scale = if flexible > 0.0 {
                shown / flexible
            } else {
                1.0
            };
            let mut left = text_rect.center().x - (shown + fixed) / 2.0;
            let put = |ui: &mut Ui, left: f32, text: std::sync::Arc<egui::Galley>| {
                ui.put(
                    Rect::from_x_y_ranges(left..=left + text.size().x, text_rect.y_range()),
                    line_text::Label::new(text)
                        .selectable(false)
                        .show_tooltip_when_elided(false),
                );
            };
            if let (Some(natural), Some(source)) = (primary, primary_text) {
                let text = if scale < 1.0 {
                    title_text(ui, source, self.colors.foreground, primary_width * scale)
                } else {
                    natural
                };
                put(ui, left, text);
                left += primary_width * scale;
            }
            if let Some((separator, natural, source)) = secondary {
                left += secondary_gap;
                let end = left + secondary_width * scale;
                let project_left = left + separator.size().x + TITLE_GAP;
                put(ui, left, separator);
                let text = if scale < 1.0 {
                    title_text(ui, source, faded, (end - project_left).max(0.0))
                } else {
                    natural
                };
                put(ui, project_left, text);
                left = end;
            }
            if let Some(text) = branch {
                left += branch_gap;
                let icon = Rect::from_center_size(
                    pos2(left + TITLE_BRANCH_ICON_SIZE / 2.0, text_rect.center().y),
                    Vec2::splat(TITLE_BRANCH_ICON_SIZE),
                );
                surfaces.title_branch_icon(ui, icon, self.colors.muted);
                put(ui, icon.right() + TITLE_BRANCH_ICON_GAP, text);
            }
        });
        Rect::from_min_max(pos2(rect.left(), body_top), rect.max)
    }

    fn project_rail(
        &self,
        ui: &mut Ui,
        rect: Rect,
        snapshot: &ShellSnapshot,
        surfaces: &impl ShellSurfaces,
        output: &mut RailOutput,
    ) {
        ui.painter().rect_filled(rect, 0.0, self.colors.sidebar);
        ui.painter().vline(
            rect.right() - BORDER_WIDTH / 2.0,
            rect.y_range(),
            Stroke::new(BORDER_WIDTH, self.colors.border),
        );
        let footer = Rect::from_min_max(
            pos2(
                rect.left(),
                (rect.bottom() - RAIL_BUTTON_SIZE - PADDING).max(rect.top()),
            ),
            pos2(rect.right() - BORDER_WIDTH, rect.bottom()),
        );
        let column = egui::Rangef::point(footer.center().x).expand(RAIL_BUTTON_SIZE / 2.0);
        child(ui, footer, "rail-settings", |ui| {
            ui.with_layout(Layout::top_down(Align::Center), |ui| {
                let label = surfaces.text("sidebar.settingsAriaLabel");
                let response = self.square_button(ui, RAIL_BUTTON_SIZE, RAIL_BUTTON_RADIUS, &label);
                crate::lucide_icons::paint(
                    ui.painter(),
                    Rect::from_center_size(
                        response.rect.center(),
                        Vec2::splat(RAIL_SETTINGS_ICON_SIZE),
                    ),
                    Lucide::Settings,
                    self.colors.muted,
                );
                if response.clicked() {
                    output.intents.push(ShellIntent::Settings(
                        crate::intents::settings::Intent::OpenSettings,
                    ));
                }
                output.tooltips.push(DeferredTooltip {
                    response,
                    align: egui::RectAlign::RIGHT,
                    lines: vec![TooltipLine::text(label)],
                });
            });
        });
        child(
            ui,
            Rect::from_x_y_ranges(column, rect.top() + PADDING..=footer.top() - PADDING),
            "project-rail",
            |ui| {
                ui.spacing_mut().item_spacing.y = RAIL_GAP;
                let scroll = egui::ScrollArea::vertical()
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden);
                scroll.show(ui, |ui| {
                    let rail = project_group_sections(&snapshot.projects, &snapshot.groups);
                    let has_ungrouped_divider =
                        !rail.sections.is_empty() && !rail.ungrouped.is_empty();
                    for (group, members) in rail.sections {
                        rail_group(ui, ("rail-section", &group.id), &group.name, |ui| {
                            self.group_header(
                                ui,
                                group,
                                rect.x_range(),
                                surfaces,
                                &mut output.intents,
                            );
                            if !group.collapsed {
                                for project in members {
                                    self.project_button(
                                        ui,
                                        project,
                                        snapshot,
                                        (rect.x_range(), RailTier::Members(group.id.clone())),
                                        surfaces,
                                        output,
                                    );
                                }
                            }
                        });
                    }
                    let ungrouped = surfaces.text("projectGroup.ungrouped");
                    rail_group(ui, "rail-ungrouped", &ungrouped, |ui| {
                        if has_ungrouped_divider {
                            let top = ui.cursor().top();
                            let mut painter = ui.painter().clone();
                            painter.set_clip_rect(Rect::from_x_y_ranges(
                                rect.x_range(),
                                ui.clip_rect().y_range(),
                            ));
                            painter.hline(
                                rect.x_range(),
                                top + BORDER_WIDTH / 2.0,
                                Stroke::new(BORDER_WIDTH, self.colors.border),
                            );
                            ui.add_space(BORDER_WIDTH + RAIL_UNGROUPED_PADDING_TOP);
                        }
                        for project in rail.ungrouped {
                            self.project_button(
                                ui,
                                project,
                                snapshot,
                                (rect.x_range(), RailTier::Ungrouped),
                                surfaces,
                                output,
                            );
                        }
                    });
                    self.add_project_menu(ui, surfaces, output);
                });
            },
        );
    }

    /// One group's rail row (`sortable-project-group-header.tsx` 93-117): a 44px fold toggle whose
    /// chevron and name take the group color, carrying the group's own menu.
    fn group_header(
        &self,
        ui: &mut Ui,
        group: &ProjectGroup,
        rail: egui::Rangef,
        surfaces: &impl ShellSurfaces,
        intents: &mut Vec<ShellIntent>,
    ) {
        let (row, _) = ui.allocate_exact_size(
            vec2(ui.available_width(), GROUP_HEADER_HEIGHT),
            Sense::hover(),
        );
        let rect =
            Rect::from_center_size(row.center(), vec2(GROUP_HEADER_WIDTH, GROUP_HEADER_HEIGHT));
        let clip = Rect::from_x_y_ranges(rail, ui.clip_rect().y_range());
        let mut header = ui.new_child(UiBuilder::new());
        header.set_clip_rect(clip);
        let response = header.interact(
            rect,
            Id::new(("rail-group", &group.id)),
            Sense::click_and_drag(),
        );
        let drag = project_drag::rail_item(
            &header,
            &response,
            RailItem::Group(group.id.clone()),
            RailTier::Groups,
        );
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), &group.name)
        });
        let rect = rect.translate(vec2(0.0, drag.offset));
        let mut painter = ui.painter().clone();
        painter.set_clip_rect(clip);
        if response.hovered() {
            painter.rect_filled(rect, GROUP_HEADER_RADIUS, self.colors.rail.item_hover);
        }
        ui_focus::paint_outline(
            &header,
            &response,
            rect,
            GROUP_HEADER_RADIUS,
            self.colors.focus_border,
        );
        let color = resolve_project_color_lane(group.color.as_deref())
            .map_or(self.colors.muted, |lane| self.colors.rail.lanes[lane]);
        let content = rect.shrink2(vec2(GROUP_HEADER_PADDING_X, 0.0));
        let chevron = Rect::from_min_size(
            pos2(content.left(), rect.center().y - GROUP_CHEVRON_SIZE / 2.0),
            Vec2::splat(GROUP_CHEVRON_SIZE),
        );
        let points = if group.collapsed {
            CHEVRON_RIGHT_POINTS
        } else {
            CHEVRON_DOWN_POINTS
        };
        painter.add(egui::Shape::line(
            points
                .map(|[x, y]| chevron.min + vec2(chevron.width() * x, chevron.height() * y))
                .to_vec(),
            Stroke::new(GROUP_CHEVRON_STROKE, color),
        ));
        let text_left = chevron.right() + GROUP_HEADER_GAP;
        let mut job = egui::text::LayoutJob::single_section(
            group.name.clone(),
            egui::TextFormat::simple(egui::FontId::proportional(GROUP_HEADER_FONT_SIZE), color),
        );
        job.wrap =
            egui::text::TextWrapping::truncate_at_width((content.right() - text_left).max(0.0));
        let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
        line_text::paint(
            &painter,
            pos2(text_left, rect.center().y - galley.size().y / 2.0),
            galley,
            color,
        );
        if response.clicked() && !drag.suppresses_click {
            intents.push(ShellIntent::Mutate(ShellMutation::SetGroupCollapsed {
                group: group.id.clone(),
                collapsed: !group.collapsed,
            }));
        }
        ui_menu::context_menu(&response, |ui, entries| {
            group_menu(ui, entries, &group.id, surfaces, intents)
        });
    }

    fn square_button(&self, ui: &mut Ui, side: f32, radius: f32, label: &str) -> egui::Response {
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(side), Sense::click());
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), label)
        });
        if is_button_hovered(&response) {
            ui.painter()
                .rect_filled(rect, radius, self.colors.rail.item_hover);
        }
        ui_focus::paint_outline(ui, &response, rect, radius, self.colors.focus_border);
        response
    }

    /// The rail `+` menu (`sidebar-add-project-menu.tsx`).
    fn add_project_menu(
        &self,
        ui: &mut Ui,
        surfaces: &impl ShellSurfaces,
        output: &mut RailOutput,
    ) {
        let intents = &mut output.intents;
        let label = surfaces.text("sidebar.addProjectMenu");
        let response = self.square_button(ui, RAIL_BUTTON_SIZE, RAIL_BUTTON_RADIUS, &label);
        crate::lucide_icons::paint(
            ui.painter(),
            Rect::from_center_size(response.rect.center(), Vec2::splat(RAIL_ADD_ICON_SIZE)),
            Lucide::Plus,
            self.colors.muted,
        );
        output.tooltips.push(DeferredTooltip {
            response: response.clone(),
            align: egui::RectAlign::RIGHT,
            lines: vec![TooltipLine::text(label)],
        });
        ui_menu::dropdown(&response, egui::RectAlign::RIGHT_START, |ui, entries| {
            if menu_item(ui, entries, surfaces.text("sidebar.openByPath")) {
                intents.push(ShellIntent::OpenProjectByPath);
            }
            if menu_item(ui, entries, surfaces.text("sidebar.openViaFinder")) {
                intents.push(ShellIntent::OpenFolder);
            }
            let recent = surfaces.rail_recent_projects();
            if !recent.is_empty() {
                ui_menu::separator(ui);
                ui_menu::label(
                    ui,
                    &surfaces.text("app.recentItems"),
                    egui::FontId::proportional(RAIL_RECENT_LABEL_FONT_SIZE),
                    RAIL_RECENT_LABEL_LINE_HEIGHT,
                );
                ui.set_max_width(RAIL_RECENT_MAX_WIDTH);
                for project in &recent {
                    if welcome_recent_row(
                        ui,
                        project,
                        RecentRowPlace::RailMenu,
                        surfaces,
                        self.colors,
                        intents,
                    ) {
                        ui.close();
                    }
                }
            }
        });
    }

    fn project_button(
        &self,
        ui: &mut Ui,
        project: &ProjectRef,
        snapshot: &ShellSnapshot,
        placement: (egui::Rangef, RailTier),
        surfaces: &impl ShellSurfaces,
        output: &mut RailOutput,
    ) {
        let (rail, tier) = placement;
        let active = snapshot.focused_project() == Some(&project.id);
        let display = resolve_project_display(&project.display);
        let agents = surfaces.project_agents(&project.id);
        let badge = top_priority_agent(&agents)
            .filter(|_| surfaces.is_agent_status_badge_enabled())
            .map(|agent| {
                (
                    agent.activity,
                    surfaces.text(agent_status_label_key(agent.activity, agent.blocked_reason)),
                )
            });
        let label = badge.as_ref().map_or_else(
            || project.name.clone(),
            |(_, status)| format!("{} — {status}", project.name),
        );
        ui.push_id(&project.id, |ui| {
            let (response, drag) = ui
                .scope(|ui| {
                    let (rect, response) = ui.allocate_exact_size(
                        Vec2::splat(RAIL_BUTTON_SIZE),
                        Sense::click_and_drag(),
                    );
                    let drag = project_drag::rail_item(
                        ui,
                        &response,
                        RailItem::Project(project.id.clone()),
                        tier,
                    );
                    if drag.is_landing {
                        ui.multiply_opacity(LANDING_SOURCE_OPACITY);
                    } else if drag.is_dragging {
                        ui.multiply_opacity(DRAGGING_OPACITY);
                    }
                    if project.root_missing {
                        ui.multiply_opacity(RAIL_ROOT_MISSING_OPACITY);
                    }
                    let rect = rect.translate(vec2(0.0, drag.offset));
                    response.widget_info(|| {
                        egui::WidgetInfo::selected(
                            egui::WidgetType::SelectableLabel,
                            true,
                            active,
                            &label,
                        )
                    });
                    let mut painter = ui.painter().clone();
                    painter.set_clip_rect(Rect::from_x_y_ranges(rail, ui.clip_rect().y_range()));
                    if response.hovered() || active {
                        let fill = if response.hovered() {
                            self.colors.rail.item_hover
                        } else {
                            self.colors.rail.item_active
                        };
                        painter.rect_filled(rect, RAIL_BUTTON_RADIUS, fill);
                    }
                    if ui_focus::is_visible(ui, &response) {
                        painter.rect_stroke(
                            rect,
                            RAIL_BUTTON_RADIUS,
                            Stroke::new(BORDER_WIDTH, self.colors.focus_border),
                            egui::StrokeKind::Inside,
                        );
                    }
                    if active {
                        let indicator = Rect::from_min_size(
                            pos2(
                                rect.left() - RAIL_ACTIVE_INDICATOR_OFFSET,
                                rect.center().y - RAIL_ACTIVE_INDICATOR_SIZE.y / 2.0,
                            ),
                            RAIL_ACTIVE_INDICATOR_SIZE,
                        );
                        painter.rect_filled(
                            indicator,
                            RAIL_ACTIVE_INDICATOR_SIZE.x / 2.0,
                            self.colors.rail.accent,
                        );
                    }
                    let text_color = if active {
                        self.colors.foreground
                    } else {
                        self.colors.muted
                    };
                    let glyph_color = display
                        .lane
                        .map_or(text_color, |lane| self.colors.rail.lanes[lane]);
                    paint_project_glyph(
                        ui,
                        &painter,
                        rect,
                        &display,
                        glyph_color,
                        &mut |ui, rect, icon, color| {
                            output
                                .icons
                                .push(DeferredIcon::reserve(ui, rect, icon, color))
                        },
                    );
                    if let Some((activity, _)) = &badge {
                        let is_pulsing =
                            *activity == AgentActivity::Working && !surfaces.is_reduced_motion();
                        let opacity = if is_pulsing {
                            pulse_opacity(ui.input(|input| input.time))
                        } else {
                            1.0
                        };
                        paint_agent_badge(
                            &painter,
                            rect,
                            *activity,
                            &self.colors.rail,
                            self.colors.sidebar,
                            opacity,
                        );
                        if is_pulsing {
                            ui.ctx().request_repaint();
                        }
                    }
                    (response, drag)
                })
                .inner;
            if response.clicked() && !drag.suppresses_click {
                output
                    .intents
                    .push(ShellIntent::Mutate(ShellMutation::ActivateProject(
                        project.id.clone(),
                    )));
            }
            ui_menu::context_menu(&response, |ui, entries| {
                project_menu(
                    ui,
                    entries,
                    &ProjectMenuContext {
                        project,
                        display: &display,
                        groups: &snapshot.groups,
                        focused_slot: snapshot.focused_slot(),
                    },
                    surfaces,
                    &mut output.intents,
                )
            });
            output.tooltips.push(DeferredTooltip {
                response: response.clone(),
                align: egui::RectAlign::RIGHT,
                lines: project_tooltip(project, &agents, surfaces),
            });
        });
    }

    fn slot_tree(
        &self,
        ui: &mut Ui,
        rect: Rect,
        position: (&ShellSlotTree, &[u32]),
        snapshot: &ShellSnapshot,
        surfaces: &mut impl ShellSurfaces,
        intents: &mut Vec<ShellIntent>,
    ) {
        let (tree, path) = position;
        if snapshot.shell.window_chrome.zen {
            let focused = snapshot.shell.focused.as_ref();
            if focused.is_none_or(|focused| slot_project(tree, focused).is_none()) {
                return;
            }
            if let ShellSlotTree::Split { children, .. } = tree {
                for (index, child_node) in children.iter().enumerate() {
                    let mut child_path = path.to_vec();
                    child_path.push(index as u32);
                    self.slot_tree(
                        ui,
                        rect,
                        (child_node, &child_path),
                        snapshot,
                        surfaces,
                        intents,
                    );
                }
                return;
            }
        }
        match tree {
            ShellSlotTree::Leaf {
                slot_id,
                project_id,
            } => {
                self.project_shell(
                    ui,
                    rect,
                    (slot_id, project_id, path),
                    snapshot,
                    surfaces,
                    intents,
                );
            }
            ShellSlotTree::Split {
                dir,
                children,
                sizes,
            } => {
                let id = Id::new(("shell-split", path));
                let (rects, resized, pointers) = split_regions(
                    ui,
                    rect,
                    id,
                    *dir,
                    sizes,
                    children.len(),
                    SplitStyle {
                        thickness: snapshot.resizer_thickness,
                        border: self.colors.border,
                        ring: self.colors.focus_border,
                    },
                );
                if let Some(sizes) = resized {
                    intents.push(ShellIntent::Mutate(ShellMutation::ResizeSlots {
                        path: path.to_vec(),
                        sizes,
                    }));
                }
                for (index, (node, child_rect)) in children.iter().zip(rects).enumerate() {
                    let mut child_path = path.to_vec();
                    child_path.push(index as u32);
                    self.slot_tree(
                        ui,
                        child_rect,
                        (node, &child_path),
                        snapshot,
                        surfaces,
                        intents,
                    );
                }
                for pointer in pointers {
                    pointer.raise(ui);
                }
            }
        }
    }

    fn project_shell(
        &self,
        ui: &mut Ui,
        mut rect: Rect,
        target: (&ShellSlotId, &ProjectId, &[u32]),
        snapshot: &ShellSnapshot,
        surfaces: &mut impl ShellSurfaces,
        intents: &mut Vec<ShellIntent>,
    ) {
        let (slot, project, path) = target;
        let zen = snapshot.shell.window_chrome.zen;
        let press = Press::observe(ui, rect);
        let mut focus_ignored = None;
        if !zen
            && snapshot
                .shell
                .tree
                .as_ref()
                .is_some_and(|tree| slot_count(tree) > 1)
        {
            let header = Rect::from_min_max(
                rect.min,
                pos2(
                    rect.right(),
                    (rect.top() + SLOT_HEADER_HEIGHT).min(rect.bottom()),
                ),
            );
            let grip = ui.interact(header, Id::new(("slot-header-grip", slot)), Sense::CLICK);
            let mut grip_ignored = Vec::new();
            ui.painter().rect_filled(header, 0.0, self.colors.sidebar);
            ui.painter().hline(
                header.x_range(),
                header.bottom() - BORDER_WIDTH / 2.0,
                Stroke::new(BORDER_WIDTH, self.colors.tab_border),
            );
            let project_ref = snapshot.project(project);
            child(
                ui,
                Rect::from_min_max(
                    pos2(header.left() + PADDING, header.top()),
                    pos2(header.right() - PADDING, header.bottom() - BORDER_WIDTH),
                ),
                ("slot-header", slot),
                |ui| {
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = SLOT_HEADER_GAP;
                        if project_ref.is_some_and(|project| project.root_missing) {
                            let warning = surfaces.text("app.recentProjectRootMissing");
                            let (rect, response) = ui.allocate_exact_size(
                                Vec2::splat(SLOT_HEADER_ICON_SIZE),
                                Sense::hover(),
                            );
                            response.widget_info(|| {
                                egui::WidgetInfo::labeled(egui::WidgetType::Image, true, &warning)
                            });
                            grip_ignored.push(rect);
                            let painter = ui.painter();
                            let icon = painter.add(egui::Shape::Noop);
                            surfaces.rail_icon(
                                painter,
                                icon,
                                rect,
                                RailIcon::RootMissing,
                                self.colors.muted,
                            );
                            surfaces.tooltip(
                                &response,
                                egui::RectAlign::BOTTOM,
                                vec![TooltipLine::text(warning)],
                            );
                        }
                        let name_width =
                            (ui.available_width() - ICON_SIZE - SLOT_HEADER_GAP).max(0.0);
                        ui.scope(|ui| {
                            ui.set_max_width(name_width);
                            ui.add(
                                line_text::Label::new(
                                    RichText::new(
                                        project_ref
                                            .map(|project| project.name.as_str())
                                            .unwrap_or(project.as_str()),
                                    )
                                    .size(SLOT_HEADER_FONT_SIZE)
                                    .line_height(Some(SLOT_HEADER_LINE_HEIGHT))
                                    .color(
                                        self.colors
                                            .foreground
                                            .gamma_multiply(SLOT_HEADER_LABEL_OPACITY),
                                    ),
                                )
                                .truncate()
                                .show_tooltip_when_elided(false),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let label = surfaces.text("shellSlot.close");
                            let close = close_button(ui, &label, &self.colors);
                            surfaces.tooltip(
                                &close,
                                egui::RectAlign::BOTTOM,
                                vec![TooltipLine::text(label)],
                            );
                            focus_ignored = Some(close.rect);
                            grip_ignored.push(close.rect);
                            if close.clicked() {
                                intents.push(ShellIntent::Mutate(ShellMutation::CloseSlot(
                                    slot.clone(),
                                )));
                            }
                        });
                    });
                },
            );
            project_drag::slot_header(
                ui,
                &grip,
                (slot, project),
                &grip_ignored,
                Vec2::splat(RAIL_BUTTON_SIZE),
            );
            rect.min.y = header.bottom();
        }
        project_drag::register_slot(ui.ctx(), slot, rect);
        let Some(layout) = snapshot.layouts.get(project) else {
            return;
        };
        let start = intents.len();
        let mut explorer_separator = None;
        if !zen {
            let id = Id::new(("explorer-separator", slot));
            let (regions, collapsed) = explorer_regions(
                ui,
                rect,
                (id, Id::new(path)),
                layout.shell_view.sidebar_collapsed,
                snapshot.resizer_thickness,
            );
            let panel_control = regions.panel.map(|panel| {
                self.explorer_panel(
                    ui,
                    panel,
                    (("project-explorer", slot), Id::new(("explorer", slot))),
                    (project, ExplorerMount::Slot(slot)),
                    surfaces,
                    intents,
                )
            });
            if let Some(collapsed) = collapsed {
                intents.push(ShellIntent::Mutate(ShellMutation::SetSidebarCollapsed {
                    project: project.clone(),
                    collapsed,
                }));
            }
            rect = regions.editor;
            explorer_separator = Some((id, regions, panel_control));
        }
        let area = rect;
        self.editor_area(
            ui,
            area,
            (project, Some(slot), &layout.root),
            surfaces,
            intents,
            |ui, surfaces, intents| {
                let mut rect = area;
                let problems_id = problems_divider_id(slot);
                let problems = if surfaces.problems_open(slot) {
                    let regions =
                        problems_regions(ui, rect, problems_id, snapshot.resizer_thickness);
                    child(ui, regions.panel, ("project-problems", slot), |ui| {
                        surfaces.problems_panel(ui, project, slot);
                    });
                    rect = regions.editor;
                    Some(regions)
                } else {
                    ui.data_mut(|data| data.remove::<ProblemsSplit>(problems_id));
                    None
                };
                let mut editor_ui = problems.as_ref().map(|_| {
                    let mut editor_ui = ui.new_child(
                        UiBuilder::new()
                            .id_salt(("problems-editor", slot))
                            .max_rect(rect)
                            .layout(Layout::top_down(Align::Min)),
                    );
                    editor_ui.set_clip_rect(rect.intersect(ui.clip_rect()));
                    editor_ui.set_min_size(rect.size());
                    editor_ui
                        .ctx()
                        .accesskit_node_builder(editor_ui.unique_id(), |node| {
                            node.set_role(egui::accesskit::Role::Group);
                            node.set_bounds(egui::accesskit::Rect {
                                x0: f64::from(rect.left()),
                                y0: f64::from(rect.top()),
                                x1: f64::from(rect.right()),
                                y1: f64::from(rect.bottom()),
                            });
                        });
                    editor_ui
                });
                let editor_control = editor_ui.as_ref().map(Ui::unique_id);
                self.pane_tree(
                    editor_ui.as_mut().unwrap_or(ui),
                    rect,
                    &layout.root,
                    PaneViewContext {
                        project,
                        slot: Some(slot),
                        window: None,
                        auxiliary_windows: &layout.auxiliary_windows,
                        root: snapshot
                            .project(project)
                            .map(|project| project.root.as_str()),
                        has_closed_tabs: !layout.closed_tabs.is_empty(),
                        focused_pane: &layout.focused_pane,
                        zen,
                        resizer_thickness: snapshot.resizer_thickness,
                        welcome_on_empty: snapshot.welcome_on_empty_editor,
                    },
                    surfaces,
                    intents,
                );
                drop(editor_ui);
                if let (Some(regions), Some(editor_control)) = (problems, editor_control) {
                    problems_resize(
                        ui,
                        problems_id,
                        regions,
                        (self.colors.border, self.colors.focus_border),
                        editor_control,
                    );
                }
            },
        );
        if let Some((id, regions, panel_control)) = explorer_separator
            && let Some(collapsed) = explorer_resize(
                ui,
                id,
                &regions,
                layout.shell_view.sidebar_collapsed,
                panel_control,
                (self.colors.border, self.colors.focus_border),
            )
        {
            intents.push(ShellIntent::Mutate(ShellMutation::SetSidebarCollapsed {
                project: project.clone(),
                collapsed,
            }));
        }
        let pointer_in_body = press.is_some_and(|press| {
            press.is_within(ui.ctx())
                && !focus_ignored.is_some_and(|ignored: Rect| ignored.contains(press.position))
        });
        let widget_activated = !intents[start..].is_empty();
        if (pointer_in_body || widget_activated) && snapshot.shell.focused.as_ref() != Some(slot) {
            intents.insert(
                start,
                ShellIntent::Mutate(ShellMutation::FocusSlot(slot.clone())),
            );
        }
    }

    fn pane_tree(
        &self,
        ui: &mut Ui,
        rect: Rect,
        node: &PaneNode,
        context: PaneViewContext<'_>,
        surfaces: &mut impl ShellSurfaces,
        intents: &mut Vec<ShellIntent>,
    ) {
        let PaneViewContext {
            project,
            slot,
            window,
            auxiliary_windows,
            root,
            has_closed_tabs,
            focused_pane,
            zen,
            resizer_thickness,
            welcome_on_empty,
        } = context;
        match node {
            PaneNode::Split {
                id,
                dir,
                children,
                sizes,
            } => {
                let (rects, resized, pointers) = split_regions(
                    ui,
                    rect,
                    Id::new(("pane-split", project, id)),
                    *dir,
                    sizes,
                    children.len(),
                    SplitStyle {
                        thickness: resizer_thickness,
                        border: self.colors.border,
                        ring: self.colors.focus_border,
                    },
                );
                if let Some(sizes) = resized {
                    intents.push(ShellIntent::Mutate(ShellMutation::ResizePane {
                        pane: id.clone(),
                        sizes,
                    }));
                }
                for (child_node, child_rect) in children.iter().zip(rects) {
                    self.pane_tree(ui, child_rect, child_node, context, surfaces, intents);
                }
                for pointer in pointers {
                    pointer.raise(ui);
                }
            }
            PaneNode::Leaf { id, tabs, active } => {
                let area = TabArea {
                    project: project.clone(),
                    slot: slot.cloned(),
                };
                let press = Press::observe(ui, rect);
                let mut content = rect;
                if !zen {
                    let bar = Rect::from_min_max(
                        rect.min,
                        pos2(rect.right(), (rect.top() + TAB_HEIGHT).min(rect.bottom())),
                    );
                    ui.painter().rect_filled(bar, 0.0, self.colors.tab_bar);
                    let add_width = ADD_MENU_SIZE.min(bar.width());
                    let add_right = (bar.right() - ADD_MENU_PADDING_X)
                        .max(bar.left() + add_width)
                        .min(bar.right());
                    let add_rect = Rect::from_center_size(
                        pos2(
                            add_right - add_width / 2.0,
                            bar.center().y - BORDER_WIDTH / 2.0,
                        ),
                        vec2(add_width, ADD_MENU_SIZE.min(bar.height())),
                    );
                    let tabs_rect = Rect::from_min_max(
                        bar.min,
                        pos2(
                            (add_rect.left() - ADD_MENU_PADDING_X).max(bar.left()),
                            bar.bottom(),
                        ),
                    );
                    let agents = surfaces.project_agents(project);
                    tab_drag::sync_order(ui.ctx(), &area, id, tabs);
                    child(ui, bar, ("tab-bar", project, id), |ui| {
                        ui.style_mut().always_scroll_the_only_direction = true;
                        let tracks = ui_scroll::Tracks::new(ui_scroll::Orientation::Horizontal)
                            .thickness(TAB_BAR_TRACK_THICKNESS)
                            .end_inset(tabs_rect.right() - bar.right());
                        let scroll = egui::ScrollArea::horizontal().max_width(tabs_rect.width());
                        ui_scroll::show(ui, TAB_BAR_SCROLL, tracks, scroll, |ui| {
                            let scroll = tab_drag::auto_scroll(ui.ctx(), &area, id, ui.clip_rect());
                            if scroll != 0.0 {
                                ui.scroll_with_delta_animation(
                                    vec2(-scroll, 0.0),
                                    egui::style::ScrollAnimation::none(),
                                );
                                ui.ctx().request_repaint();
                            }
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 0.0;
                                let menu = TabMenuContext {
                                    project,
                                    slot,
                                    window,
                                    auxiliary_windows,
                                    pane: id,
                                    root,
                                    tabs,
                                    agents: &agents,
                                    active: active.as_ref(),
                                    has_closed_tabs,
                                };
                                for tab in tabs {
                                    self.tab(
                                        ui,
                                        tab,
                                        active.as_ref() == Some(&tab.id),
                                        &menu,
                                        surfaces,
                                        intents,
                                    );
                                }
                                #[cfg(any(test, feature = "inspection"))]
                                crate::error_boundary::paint_point(ui.ctx());
                                let filler = ui.allocate_response(
                                    vec2(
                                        ui.available_width().max(TAB_BAR_FILLER_MIN_WIDTH),
                                        TAB_HEIGHT,
                                    ),
                                    Sense::click(),
                                );
                                tab_drag::register_container(
                                    ui.ctx(),
                                    &area,
                                    id,
                                    filler.rect.intersect(ui.clip_rect()),
                                );
                                if filler.double_clicked() {
                                    intents.push(ShellIntent::Editor(
                                        crate::intents::editor::Intent::NewUntitled {
                                            project: project.clone(),
                                            pane: id.clone(),
                                        },
                                    ));
                                }
                                ui_menu::context_menu(&filler, |ui, entries| {
                                    tab_bar_menu(ui, entries, &menu, surfaces, intents)
                                });
                            });
                        });
                    });
                    let add_cell = Rect::from_min_max(pos2(tabs_rect.right(), bar.top()), bar.max);
                    let add_cell = ui.interact(
                        add_cell,
                        Id::new(("tab-add-cell", project, id)),
                        Sense::CLICK,
                    );
                    child(ui, add_rect, ("tab-add-menu", project, id), |ui| {
                        let label = surfaces.text("tab.newTabMenu");
                        let response =
                            self.square_button(ui, ADD_MENU_SIZE, ADD_MENU_RADIUS, &label);
                        crate::lucide_icons::paint(
                            ui.painter(),
                            Rect::from_center_size(
                                response.rect.center(),
                                Vec2::splat(ADD_MENU_ICON_SIZE),
                            ),
                            Lucide::Plus,
                            if is_button_hovered(&response) {
                                self.colors.foreground
                            } else {
                                self.colors.muted
                            },
                        );
                        surfaces.tooltip(
                            &response,
                            egui::RectAlign::BOTTOM,
                            vec![TooltipLine::text(label)],
                        );
                        ui_menu::context_menu(&add_cell.union(response.clone()), |ui, entries| {
                            tab_bar_menu(
                                ui,
                                entries,
                                &TabMenuContext {
                                    project,
                                    slot,
                                    window,
                                    auxiliary_windows,
                                    pane: id,
                                    root,
                                    tabs,
                                    agents: &agents,
                                    active: active.as_ref(),
                                    has_closed_tabs,
                                },
                                surfaces,
                                intents,
                            )
                        });
                        ui_menu::dropdown(&response, egui::RectAlign::BOTTOM_END, |ui, entries| {
                            if menu_item(ui, entries, surfaces.text("tab.newUntitledFile")) {
                                intents.push(ShellIntent::Editor(
                                    crate::intents::editor::Intent::NewUntitled {
                                        project: project.clone(),
                                        pane: id.clone(),
                                    },
                                ));
                            }
                            if menu_item(ui, entries, surfaces.text("tab.newTerminal")) {
                                intents.push(ShellIntent::TerminalAgent(
                                    crate::intents::terminal_agent::Intent::NewTerminal {
                                        project: project.clone(),
                                        pane: id.clone(),
                                    },
                                ));
                            }
                        });
                    });
                    let border = if id == focused_pane {
                        self.colors.focus_border
                    } else {
                        self.colors.tab_border
                    };
                    ui.painter().hline(
                        bar.x_range(),
                        bar.bottom() - BORDER_WIDTH / 2.0,
                        Stroke::new(BORDER_WIDTH, border),
                    );
                    content.min.y = bar.bottom();
                }
                tab_drag::register_pane(ui.ctx(), &area, id, content, tabs);
                child(ui, content, ("pane-content", project, id), |ui| {
                    let editor_area = EditorArea {
                        instance: Id::new(id),
                        colors: self.fallback_colors(),
                    };
                    let boundary = (Region::EditorArea, editor_area.instance);
                    if crate::error_boundary::is_failed(ui, boundary) {
                        let reader = &*surfaces;
                        crate::error_boundary::show_instance(
                            ui,
                            content,
                            boundary,
                            editor_area.colors,
                            &|key| reader.text(key),
                            |_| (),
                        );
                        return;
                    }
                    let shown_tab = tabs.iter().find(|tab| Some(&tab.id) == active.as_ref());
                    let shows_welcome = match shown_tab {
                        Some(tab) => matches!(tab.kind, TabKind::Welcome),
                        None => welcome_on_empty,
                    };
                    if shows_welcome {
                        self.welcome(ui, content, Some((project, id)), surfaces, intents);
                    } else if let Some(tab) = shown_tab {
                        crate::error_boundary::uncaught(|| {
                            surfaces.begin_editor_region(project, id, editor_area);
                            surfaces.tab_content(ui, project, id, tab, intents);
                            if crate::error_boundary::is_failed(ui, boundary) {
                                surfaces.discard_editor_region(project, id);
                            } else {
                                surfaces.finish_editor_region(project, id);
                            }
                        });
                    } else {
                        ui.painter()
                            .rect_filled(content, 0.0, self.colors.editor_background);
                        ui.centered_and_justified(|ui| {
                            ui.add(line_text::Label::new(
                                RichText::new(surfaces.text("editor.noFileOpen"))
                                    .size(EMPTY_EDITOR_FONT_SIZE)
                                    .line_height(Some(EMPTY_EDITOR_LINE_HEIGHT))
                                    .color(
                                        self.colors
                                            .editor_foreground
                                            .gamma_multiply(EMPTY_EDITOR_TEXT_OPACITY),
                                    ),
                            ));
                        });
                    }
                });
                let focus_requested = press.is_some_and(|press| press.is_within(ui.ctx()));
                if focus_requested && id != focused_pane {
                    intents.push(ShellIntent::Mutate(ShellMutation::FocusPane(id.clone())));
                }
            }
        }
    }

    fn tab(
        &self,
        ui: &mut Ui,
        tab: &Tab,
        active: bool,
        menu: &TabMenuContext<'_>,
        surfaces: &mut impl ShellSurfaces,
        intents: &mut Vec<ShellIntent>,
    ) {
        let area = TabArea {
            project: menu.project.clone(),
            slot: menu.slot.cloned(),
        };
        ui.push_id(&tab.id, |ui| {
            let held = ui.scope_builder(UiBuilder::new().sense(Sense::drag()), |ui| {
                self.tab_face(ui, tab, active, menu, surfaces, intents);
            });
            tab_drag::register_tab(ui, &held.response, &area, menu.pane, tab);
        });
    }

    /// One `SortableTab` (`sortable-tab.tsx` 73-121): faded while it is the dragged tab and shifted
    /// to where the hovered tab of its own pinned or unpinned run puts it.
    fn tab_face(
        &self,
        ui: &mut Ui,
        tab: &Tab,
        active: bool,
        menu: &TabMenuContext<'_>,
        surfaces: &mut impl ShellSurfaces,
        intents: &mut Vec<ShellIntent>,
    ) {
        let drag = tab_drag::tab_view(ui.ctx(), &tab.id);
        let laid_out = ui.response().rect;
        let is_tab_hovered = ui.rect_contains_pointer(laid_out);
        let surface = ui.interact(laid_out, ui.id().with("tab-surface"), Sense::CLICK);
        let text_color = if active || is_tab_hovered {
            self.colors.active_tab_foreground
        } else {
            self.colors.inactive_tab_foreground
        };
        let title_color = if tab.preview {
            self.colors.preview_tab_foreground
        } else {
            text_color
        };
        if drag.is_landing {
            ui.multiply_opacity(LANDING_SOURCE_OPACITY);
        } else if drag.is_dragging {
            ui.multiply_opacity(DRAGGING_OPACITY);
        }
        let shift = vec2(drag.offset, 0.0);
        ui.with_visual_transform(egui::emath::TSTransform::from_translation(shift), |ui| {
            ui.set_clip_rect(ui.clip_rect().translate(-shift));
            let face = egui::Frame::NONE
                .fill(if active {
                    self.colors.active_tab
                } else {
                    self.colors.inactive_tab
                })
                .inner_margin(egui::Margin {
                    left: TAB_PADDING_X,
                    right: TAB_PADDING_X + TAB_BORDER_RIGHT,
                    ..egui::Margin::ZERO
                })
                .show(ui, |ui| {
                    ui.set_min_height(TAB_HEIGHT);
                    ui.set_max_width(TAB_MAX_WIDTH - TAB_HORIZONTAL_INSET);
                    ui.set_min_width(TAB_MIN_WIDTH - TAB_HORIZONTAL_INSET);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = TAB_ICON_GAP;
                        let icon_left = ui.cursor().left();
                        ui.add_space(TAB_ICON_SIZE + TAB_ICON_GAP);
                        let title_width =
                            (ui.available_width() - ICON_SIZE - ui.spacing().item_spacing.x)
                                .max(0.0);
                        let text = tab_title(ui, tab, title_width);
                        let response = ui
                            .scope(|ui| {
                                ui.set_max_width(title_width);
                                ui.visuals_mut().override_text_color = Some(title_color);
                                ui.visuals_mut().selection.stroke.color = title_color;
                                ui.add(
                                    egui::Button::selectable(active, text)
                                        .frame(false)
                                        .wrap_mode(egui::TextWrapMode::Truncate),
                                )
                            })
                            .inner;
                        let icon_top = response.rect.center().y - TAB_ICON_SIZE / 2.0;
                        let icon = Rect::from_min_size(
                            pos2(icon_left, icon_top).round_to_pixels(ui.pixels_per_point()),
                            Vec2::splat(TAB_ICON_SIZE),
                        );
                        let agent = match &tab.kind {
                            TabKind::Terminal { session_id, .. } if !session_id.is_empty() => menu
                                .agents
                                .iter()
                                .find(|agent| &agent.session_id == session_id),
                            _ => None,
                        };
                        let agent_color = agent.map(|agent| match agent.activity {
                            AgentActivity::Working => self.colors.rail.agent_working,
                            AgentActivity::AwaitingInput => self.colors.rail.agent_awaiting,
                            AgentActivity::Idle => self.colors.rail.agent_idle,
                            AgentActivity::Unknown => self.colors.rail.agent_unknown,
                        });
                        surfaces.tab_icon(ui, icon, tab, agent_color, text_color);
                        if let Some(agent) = agent {
                            let hover =
                                ui.interact(icon, ui.id().with("agent-icon"), Sense::hover());
                            let status = surfaces
                                .text(agent_status_label_key(agent.activity, agent.blocked_reason));
                            let label = surfaces.text_with_args(
                                "agent.sessionTooltip",
                                &[("name", &agent.name), ("status", &status)],
                            );
                            surfaces.tooltip(
                                &hover,
                                egui::RectAlign::BOTTOM,
                                vec![TooltipLine::text(label)],
                            );
                        }
                        let activation = response.union(surface.clone());
                        if activation.clicked() && !drag.suppresses_click {
                            intents.push(ShellIntent::Mutate(ShellMutation::ActivateTab(
                                tab.id.clone(),
                            )));
                        }
                        let trailing_left =
                            icon_left + TAB_MIN_WIDTH - TAB_HORIZONTAL_INSET - ICON_SIZE;
                        let trailing_offset = trailing_left - ui.cursor().left();
                        if trailing_offset > 0.0 {
                            ui.add_space(trailing_offset);
                        }
                        let label_key = if tab.pinned {
                            "tab.unpinAriaLabel"
                        } else {
                            "tab.closeAriaLabel"
                        };
                        let label = surfaces.text_with_args(label_key, &[("title", &tab.title)]);
                        let trailing =
                            tab_action_button(ui, &label, tab, &self.colors, is_tab_hovered);
                        surfaces.tooltip(
                            &trailing,
                            egui::RectAlign::BOTTOM,
                            vec![TooltipLine::text(label)],
                        );
                        if is_tab_hovered
                            && !trailing.contains_pointer()
                            && !ui_menu::is_open(ui.ctx())
                        {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        let anywhere = activation.union(trailing.clone());
                        ui_menu::context_menu(&anywhere, |ui, entries| {
                            tab_menu(ui, entries, tab, menu, surfaces, intents)
                        });
                        if anywhere.clicked_by(egui::PointerButton::Middle)
                            && let Ok(intent) = request_close_tab(tab)
                        {
                            intents.push(intent);
                        }
                        if trailing.clicked() && !drag.suppresses_click {
                            if tab.pinned {
                                intents.push(ShellIntent::Mutate(ShellMutation::PinTab {
                                    tab: tab.id.clone(),
                                    pinned: false,
                                }));
                            } else if let Ok(intent) = request_close_tab(tab) {
                                intents.push(intent);
                            }
                        }
                    });
                })
                .response
                .rect;
            ui.painter().vline(
                face.right() - BORDER_WIDTH / 2.0,
                face.y_range(),
                Stroke::new(BORDER_WIDTH, self.colors.tab_border),
            );
            if active {
                ui.painter().rect_filled(
                    tab_active_indicator(face),
                    0.0,
                    self.colors.active_indicator,
                );
            }
        });
    }

    fn welcome(
        &self,
        ui: &mut Ui,
        rect: Rect,
        target: Option<(&ProjectId, &PaneId)>,
        surfaces: &impl ShellSurfaces,
        intents: &mut Vec<ShellIntent>,
    ) {
        child(ui, rect, "welcome", |ui| {
            let measured = ui.id().with(WELCOME_COLUMN_HEIGHT_ATOM);
            let previous = ui.data(|data| data.get_temp::<f32>(measured));
            crate::ui_scroll::show_default(
                ui,
                WELCOME_SCROLL_SALT,
                crate::ui_scroll::Orientation::Vertical,
                egui::ScrollArea::vertical().auto_shrink([false, false]),
                |ui| {
                    let area = ui.max_rect();
                    let width = WELCOME_WIDTH.min(area.width());
                    let top = previous.map_or(WELCOME_PADDING_Y, |height| {
                        ((area.height() - height) / 2.0).max(WELCOME_PADDING_Y)
                    });
                    let column = Rect::from_min_size(
                        pos2(area.center().x - width / 2.0, area.top() + top),
                        vec2(width, f32::INFINITY),
                    );
                    ui.spacing_mut().item_spacing = Vec2::ZERO;
                    let height = ui
                        .scope_builder(
                            UiBuilder::new()
                                .max_rect(column)
                                .layout(Layout::top_down(Align::Min)),
                            |ui| self.welcome_column(ui, target, surfaces, intents),
                        )
                        .response
                        .rect
                        .height();
                    ui.add_space(WELCOME_PADDING_Y);
                    if previous.is_none_or(|previous| {
                        (previous - height).abs() > WELCOME_COLUMN_HEIGHT_SETTLE
                    }) {
                        ui.data_mut(|data| data.insert_temp(measured, height));
                        ui.ctx().request_discard(WELCOME_COLUMN_DISCARD_REASON);
                    }
                },
            );
        });
    }

    fn welcome_column(
        &self,
        ui: &mut Ui,
        target: Option<(&ProjectId, &PaneId)>,
        surfaces: &impl ShellSurfaces,
        intents: &mut Vec<ShellIntent>,
    ) {
        let inherited = if target.is_some() {
            self.colors.editor_foreground
        } else {
            self.colors.foreground
        };
        let title_family = crate::font_families::semibold(ui);
        ui.add(line_text::Label::new(
            RichText::new(WELCOME_TITLE)
                .size(WELCOME_TITLE_FONT_SIZE)
                .line_height(Some(WELCOME_TITLE_LINE_HEIGHT))
                .extra_letter_spacing(
                    WELCOME_TITLE_FONT_SIZE
                        * (WELCOME_TITLE_TRACKING_EM + WELCOME_TITLE_OPTICAL_TRACKING_EM),
                )
                .family(title_family)
                .color(inherited),
        ));
        ui.add_space(WELCOME_TITLE_GAP);
        welcome_hint(ui, &surfaces.text("app.openFolderHint"), self.colors.muted);
        ui.add_space(WELCOME_GAP);
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(WELCOME_GROUP_GAP);
            let wrapped = Layout::left_to_right(Align::Min).with_main_wrap(true);
            ui.with_layout(wrapped, |ui| {
                let tokens = crate::ui_tokens::Tokens {
                    foreground: inherited,
                    ..crate::ui_tokens::Tokens::resolve(ui.ctx())
                };
                let welcome_button = |ui: &mut Ui, key: &str, icon, variant, enabled| {
                    let image = crate::lucide_icons::image(
                        ui.ctx(),
                        icon,
                        WELCOME_BUTTON_ICON_SIZE,
                        tokens.foreground,
                    );
                    crate::ui_button::show(
                        ui,
                        crate::ui_button::Spec::new(
                            &surfaces.text(key),
                            variant,
                            crate::ui_button::Size::Default,
                        )
                        .icon(image, None)
                        .enabled(enabled),
                        &tokens,
                    )
                };
                if welcome_button(
                    ui,
                    "app.openFolder",
                    Lucide::FolderOpen,
                    crate::ui_button::Variant::Default,
                    true,
                )
                .clicked()
                {
                    intents.push(ShellIntent::OpenFolder);
                }
                let outline = crate::ui_button::Variant::Outline;
                if welcome_button(
                    ui,
                    "app.openFile",
                    Lucide::FileText,
                    outline,
                    target.is_some(),
                )
                .clicked()
                    && let Some((project, pane)) = target
                {
                    intents.push(ShellIntent::OpenFile {
                        project: project.clone(),
                        pane: pane.clone(),
                    });
                }
                if welcome_button(
                    ui,
                    "keymap.newTerminal",
                    Lucide::Terminal,
                    outline,
                    target.is_some(),
                )
                .clicked()
                    && let Some((project, pane)) = target
                {
                    intents.push(ShellIntent::TerminalAgent(
                        crate::intents::terminal_agent::Intent::NewTerminal {
                            project: project.clone(),
                            pane: pane.clone(),
                        },
                    ));
                }
            });
            if target.is_none() {
                ui.add(welcome_text_xs(
                    surfaces.text("app.openFileHint"),
                    self.colors.muted,
                ));
            }
        });
        let content = surfaces.welcome_content(target.map(|(project, _)| project));
        match &content.recent {
            None => {
                ui.add_space(WELCOME_GAP);
                ui.add(welcome_text_xs(
                    surfaces.text("app.recentProjectsUnavailable"),
                    self.colors.muted,
                ));
            }
            Some(recent) if !recent.is_empty() => {
                ui.add_space(WELCOME_GAP);
                self.welcome_recent_heading(ui, &surfaces.text("app.recentItems"));
                ui.add_space(WELCOME_GROUP_GAP);
                for project in recent {
                    let _ = welcome_recent_row(
                        ui,
                        project,
                        RecentRowPlace::Welcome { name: inherited },
                        surfaces,
                        self.colors,
                        intents,
                    );
                }
            }
            Some(_) => {}
        }
        if !content.shortcuts.is_empty() {
            ui.add_space(WELCOME_GAP);
            let padding = crate::ui_card::Padding {
                vertical: WELCOME_CARD_PADDING,
                horizontal: WELCOME_CARD_PADDING,
            };
            crate::ui_card::show(ui, padding, |ui| {
                ui.spacing_mut().item_spacing.y = WELCOME_CARD_GAP;
                welcome_card_title(
                    ui,
                    &surfaces.text("app.keyboardShortcutsTitle"),
                    self.colors.foreground,
                );
                welcome_shortcut_grid(ui, &content.shortcuts, self.colors);
            });
        }
    }

    fn welcome_recent_heading(&self, ui: &mut Ui, title: &str) {
        let row = vec2(ui.available_width(), WELCOME_TEXT_XS_LINE_HEIGHT);
        ui.allocate_ui_with_layout(row, Layout::left_to_right(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = WELCOME_RECENT_ICON_GAP;
            let color = self.colors.section_header;
            if let Some(clock) =
                crate::lucide_icons::image(ui.ctx(), Lucide::Clock, WELCOME_RECENT_ICON_SIZE, color)
            {
                ui.add(clock);
            }
            let family = crate::font_families::medium(ui);
            ui.add(line_text::Label::new(
                RichText::new(title)
                    .size(WELCOME_TEXT_XS_SIZE)
                    .line_height(Some(WELCOME_TEXT_XS_LINE_HEIGHT))
                    .family(family)
                    .color(color),
            ));
        });
    }
}

fn tab_title(ui: &Ui, tab: &Tab, max_width: f32) -> std::sync::Arc<egui::Galley> {
    let mut text = RichText::new(&tab.title)
        .size(TAB_FONT_SIZE)
        .line_height(Some(TAB_LINE_HEIGHT));
    if tab.preview {
        text = text.italics();
    }
    line_text::centered(egui::WidgetText::from(text).into_galley(
        ui,
        Some(egui::TextWrapMode::Truncate),
        max_width,
        egui::TextStyle::Button,
    ))
}

fn title_text(ui: &Ui, text: &str, color: Color32, max_width: f32) -> std::sync::Arc<egui::Galley> {
    egui::WidgetText::from(
        RichText::new(text)
            .size(TITLE_FONT_SIZE)
            .line_height(Some(TITLE_LINE_HEIGHT))
            .color(color),
    )
    .into_galley(
        ui,
        Some(egui::TextWrapMode::Truncate),
        max_width,
        egui::TextStyle::Body,
    )
}

fn welcome_text_xs(text: String, color: Color32) -> line_text::Label {
    line_text::Label::new(
        RichText::new(text)
            .size(WELCOME_TEXT_XS_SIZE)
            .line_height(Some(WELCOME_TEXT_XS_LINE_HEIGHT))
            .color(color),
    )
}

fn css_height(galley: &egui::Galley, line_height: f32) -> f32 {
    galley.rows.len() as f32 * line_height
}

fn welcome_hint(ui: &mut Ui, text: &str, color: Color32) {
    let galley = egui::WidgetText::from(
        RichText::new(text)
            .line_height(Some(WELCOME_BODY_LINE_HEIGHT))
            .color(color),
    )
    .into_galley(
        ui,
        Some(egui::TextWrapMode::Wrap),
        ui.available_width(),
        egui::TextStyle::Body,
    );
    let (rect, response) = ui.allocate_exact_size(
        vec2(
            galley.size().x,
            css_height(&galley, WELCOME_BODY_LINE_HEIGHT),
        ),
        Sense::hover(),
    );
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, ui.is_enabled(), text));
    line_text::paint(ui.painter(), rect.min, galley, color);
}

#[derive(Clone, Copy)]
struct TabMenuContext<'a> {
    project: &'a ProjectId,
    slot: Option<&'a ShellSlotId>,
    window: Option<u32>,
    auxiliary_windows: &'a [AuxWindowLayout],
    pane: &'a PaneId,
    root: Option<&'a str>,
    tabs: &'a [Tab],
    agents: &'a [DetectedAgent],
    active: Option<&'a TabId>,
    has_closed_tabs: bool,
}

const SPLIT_EDGES: [(DropEdge, &str); 4] = [
    (DropEdge::Left, "editorArea.splitLeft"),
    (DropEdge::Right, "editorArea.splitRight"),
    (DropEdge::Top, "editorArea.splitTop"),
    (DropEdge::Bottom, "editorArea.splitBottom"),
];

fn menu_item(ui: &mut Ui, entries: &mut ui_menu::Menu, label: String) -> bool {
    enabled_menu_item(ui, entries, true, label)
}

fn enabled_menu_item(
    ui: &mut Ui,
    entries: &mut ui_menu::Menu,
    is_enabled: bool,
    label: String,
) -> bool {
    entries
        .item(ui, ui_menu::Item::new(&label).enabled(is_enabled))
        .clicked()
}

struct ProjectMenuContext<'a> {
    project: &'a ProjectRef,
    display: &'a ProjectDisplayResolution,
    groups: &'a [ProjectGroup],
    focused_slot: Option<&'a ShellSlotId>,
}

/// Original `SHELL_SLOT_OPEN_EDGES`, in the contract's order.
const SHELL_SLOT_OPEN_EDGES: [(ShellSlotEdge, &str); 4] = [
    (ShellSlotEdge::Right, "shellSlot.openToTheRight"),
    (ShellSlotEdge::Bottom, "shellSlot.openBelow"),
    (ShellSlotEdge::Left, "shellSlot.openToTheLeft"),
    (ShellSlotEdge::Top, "shellSlot.openAbove"),
];

/// The rail project's context menu (`sortable-project-icon.tsx` 169-203). The project's group is
/// the last group claiming it, as `resolveProjectGroupSections` assigns sections.
fn project_menu(
    ui: &mut Ui,
    entries: &mut ui_menu::Menu,
    menu: &ProjectMenuContext<'_>,
    surfaces: &impl ShellSurfaces,
    intents: &mut Vec<ShellIntent>,
) {
    let project = &menu.project.id;
    let current = menu
        .groups
        .iter()
        .rev()
        .find(|group| group.members.contains(project));
    if menu_item(ui, entries, surfaces.text("project.close")) {
        intents.push(ShellIntent::CloseProject(project.clone()));
    }
    ui_menu::separator(ui);
    for (edge, key) in SHELL_SLOT_OPEN_EDGES {
        if enabled_menu_item(ui, entries, menu.focused_slot.is_some(), surfaces.text(key))
            && let Some(slot) = menu.focused_slot
        {
            intents.push(ShellIntent::OpenProjectInSlot {
                project: project.clone(),
                slot: slot.clone(),
                edge,
            });
        }
    }
    ui_menu::separator(ui);
    let add_to = surfaces.text("projectGroup.addTo");
    entries.submenu(ui, ui_menu::Item::new(&add_to), |ui, entries| {
        for group in menu.groups {
            let is_member = current.is_some_and(|current| current.id == group.id);
            if enabled_menu_item(ui, entries, !is_member, group.name.clone()) {
                let mut members = group.members.clone();
                if !members.contains(project) {
                    members.push(project.clone());
                }
                intents.push(ShellIntent::SetProjectGroupMembers {
                    group: group.id.clone(),
                    members,
                });
            }
        }
        if !menu.groups.is_empty() {
            ui_menu::separator(ui);
        }
        if menu_item(ui, entries, surfaces.text("projectGroup.newGroup")) {
            intents.push(ShellIntent::NewProjectGroup(project.clone()));
        }
    });
    if enabled_menu_item(
        ui,
        entries,
        current.is_some(),
        surfaces.text("projectGroup.removeFrom"),
    ) && let Some(group) = current
    {
        intents.push(ShellIntent::SetProjectGroupMembers {
            group: group.id.clone(),
            members: group
                .members
                .iter()
                .filter(|member| *member != project)
                .cloned()
                .collect(),
        });
    }
    ui_menu::separator(ui);
    if menu_item(ui, entries, surfaces.text("project.openInFileManager")) {
        intents.push(ShellIntent::OpenPath(menu.project.root.clone()));
    }
    if menu_item(ui, entries, surfaces.text("project.copyPath")) {
        intents.push(ShellIntent::CopyText(menu.project.root.clone()));
    }
    ui_menu::separator(ui);
    if menu_item(ui, entries, surfaces.text("project.displayMenu")) {
        intents.push(ShellIntent::EditProjectDisplay(project.clone()));
    }
    if enabled_menu_item(
        ui,
        entries,
        is_project_display_customized(menu.display),
        surfaces.text("project.displayReset"),
    ) {
        intents.push(ShellIntent::SetProjectDisplay {
            project: project.clone(),
            patch: cleared_project_display_patch(),
        });
    }
}

/// The group header's menu (`sortable-project-group-header.tsx` 111-116).
fn group_menu(
    ui: &mut Ui,
    entries: &mut ui_menu::Menu,
    group: &ProjectGroupId,
    surfaces: &impl ShellSurfaces,
    intents: &mut Vec<ShellIntent>,
) {
    if menu_item(ui, entries, surfaces.text("projectGroup.open")) {
        intents.push(ShellIntent::OpenProjectGroup(group.clone()));
    }
    ui_menu::separator(ui);
    if menu_item(ui, entries, surfaces.text("projectGroup.edit")) {
        intents.push(ShellIntent::EditProjectGroup(group.clone()));
    }
    if menu_item(ui, entries, surfaces.text("projectGroup.delete")) {
        intents.push(ShellIntent::DeleteProjectGroup(group.clone()));
    }
}

fn close_requests(tabs: impl Iterator<Item = Tab>) -> ShellIntent {
    ShellIntent::RequestCloseTabs(tabs.filter(|tab| !tab.pinned).map(|tab| tab.id).collect())
}

fn close_saved_and_all(
    ui: &mut Ui,
    entries: &mut ui_menu::Menu,
    menu: &TabMenuContext<'_>,
    surfaces: &impl ShellSurfaces,
    intents: &mut Vec<ShellIntent>,
) {
    if menu_item(ui, entries, surfaces.text("tab.closeSaved")) {
        intents.push(close_requests(
            menu.tabs.iter().filter(|tab| !tab.dirty).cloned(),
        ));
    }
    if menu_item(ui, entries, surfaces.text("tab.closeAll")) {
        intents.push(close_requests(menu.tabs.iter().cloned()));
    }
}

fn split_menu(
    ui: &mut Ui,
    entries: &mut ui_menu::Menu,
    pane: &PaneId,
    tab: &TabId,
    surfaces: &impl ShellSurfaces,
    intents: &mut Vec<ShellIntent>,
) {
    let split = surfaces.text("tab.split");
    let trigger = ui_menu::Item::new(&split);
    entries.submenu(ui, trigger, |ui, entries| {
        for (edge, key) in SPLIT_EDGES {
            if menu_item(ui, entries, surfaces.text(key)) {
                intents.push(ShellIntent::Mutate(ShellMutation::SplitTab {
                    pane: pane.clone(),
                    edge,
                    tab: tab.clone(),
                }));
            }
        }
    });
}

/// The tab's own context menu (`tab-context-menu.tsx`). Entries whose native consumer does not
/// exist yet (Git file history) are not shown.
fn tab_menu(
    ui: &mut Ui,
    entries: &mut ui_menu::Menu,
    tab: &Tab,
    menu: &TabMenuContext<'_>,
    surfaces: &impl ShellSurfaces,
    intents: &mut Vec<ShellIntent>,
) {
    if menu_item(ui, entries, surfaces.text("tab.close")) {
        intents.push(ShellIntent::RequestCloseTab(tab.id.clone()));
    }
    if menu_item(ui, entries, surfaces.text("tab.closeOthers")) {
        intents.push(close_requests(
            menu.tabs.iter().filter(|other| other.id != tab.id).cloned(),
        ));
    }
    if menu_item(ui, entries, surfaces.text("tab.closeToRight"))
        && let Some(index) = menu.tabs.iter().position(|other| other.id == tab.id)
    {
        intents.push(close_requests(menu.tabs[index + 1..].iter().cloned()));
    }
    close_saved_and_all(ui, entries, menu, surfaces, intents);
    ui_menu::separator(ui);
    let pin_key = if tab.pinned { "tab.unpin" } else { "tab.pin" };
    if menu_item(ui, entries, surfaces.text(pin_key)) {
        intents.push(ShellIntent::Mutate(ShellMutation::PinTab {
            tab: tab.id.clone(),
            pinned: !tab.pinned,
        }));
    }
    if tab.preview && menu_item(ui, entries, surfaces.text("tab.keepOpen")) {
        intents.push(ShellIntent::Mutate(ShellMutation::KeepTab(tab.id.clone())));
    }
    if surfaces.can_manage_agent_hooks()
        && let TabKind::Terminal { session_id, .. } = &tab.kind
        && let Some(agent) = menu
            .agents
            .iter()
            .find(|agent| &agent.session_id == session_id)
    {
        ui_menu::separator(ui);
        for (key, action) in [
            (
                "agent.hooksInstall",
                crate::intents::terminal_agent::HookAction::Install,
            ),
            (
                "agent.hooksUninstall",
                crate::intents::terminal_agent::HookAction::Uninstall,
            ),
        ] {
            if menu_item(ui, entries, surfaces.text(key)) {
                intents.push(ShellIntent::TerminalAgent(
                    crate::intents::terminal_agent::Intent::AgentHooks {
                        project: menu.project.clone(),
                        agent: agent.name.clone(),
                        action,
                    },
                ));
            }
        }
    }
    if let TabKind::File { path } = &tab.kind {
        ui_menu::separator(ui);
        if menu_item(ui, entries, surfaces.text("explorer.copyPath")) {
            intents.push(ShellIntent::CopyText(path.clone()));
        }
        if let Some(root) = menu.root
            && menu_item(ui, entries, surfaces.text("tab.copyRelativePath"))
        {
            intents.push(ShellIntent::CopyText(relative_path(root, path).to_owned()));
        }
        ui_menu::separator(ui);
        if menu_item(ui, entries, surfaces.text("explorer.revealInFinder")) {
            intents.push(ShellIntent::RevealPath(path.clone()));
        }
        let reveal = |rename| match (menu.slot, menu.window) {
            (Some(slot), _) => Some(ShellIntent::ExplorerSearch(
                crate::intents::explorer_search::Intent::RevealInExplorer {
                    project: menu.project.clone(),
                    slot: slot.clone(),
                    path: path.clone(),
                    rename,
                },
            )),
            (None, Some(window)) => Some(ShellIntent::ExplorerSearch(
                crate::intents::explorer_search::Intent::RevealInAuxiliaryExplorer {
                    project: menu.project.clone(),
                    slot: window,
                    path: path.clone(),
                    rename,
                },
            )),
            (None, None) => None,
        };
        if menu.slot.is_some() || menu.window.is_some() {
            for (key, rename) in [("tab.revealInExplorerView", false), ("tab.rename", true)] {
                if menu_item(ui, entries, surfaces.text(key)) {
                    intents.extend(reveal(rename));
                }
            }
        }
        if menu_item(ui, entries, surfaces.text("tab.openChanges")) {
            intents.push(ShellIntent::Git(
                crate::intents::git::Intent::OpenTabChanges {
                    project: menu.project.clone(),
                    path: path.clone(),
                    title: format!("{} (diff)", tab.title),
                    window: menu.window,
                },
            ));
        }
        if menu_item(ui, entries, surfaces.text("git.fileHistory")) {
            intents.push(ShellIntent::Git(
                crate::intents::git::Intent::OpenFileHistory {
                    project: menu.project.clone(),
                    path: path.clone(),
                },
            ));
        }
        if surfaces.can_reopen_with(path) {
            let reopen = surfaces.text("tab.reopenEditorWith");
            entries.submenu(ui, ui_menu::Item::new(&reopen), |ui, entries| {
                for (key, preview) in [
                    ("explorer.openWithEditor", false),
                    ("explorer.openWithPreview", true),
                ] {
                    if menu_item(ui, entries, surfaces.text(key)) {
                        intents.push(ShellIntent::Preview(
                            crate::intents::preview::Intent::ReopenWith {
                                path: path.clone(),
                                preview,
                            },
                        ));
                    }
                }
            });
        }
    }
    ui_menu::separator(ui);
    split_menu(ui, entries, menu.pane, &tab.id, surfaces, intents);
    ui_menu::separator(ui);
    let move_to = |target| ShellIntent::MoveTabToWindow {
        tab: tab.id.clone(),
        target,
    };
    if menu_item(ui, entries, surfaces.text("tab.moveToNewWindow")) {
        intents.push(move_to(TabWindowTarget::NewAuxiliary));
    }
    if menu.window.is_some() && menu_item(ui, entries, surfaces.text("tab.moveToMainWindow")) {
        intents.push(move_to(TabWindowTarget::Main));
    }
    for slot in menu
        .auxiliary_windows
        .iter()
        .map(|window| window.slot)
        .filter(|slot| Some(*slot) != menu.window)
    {
        let label = surfaces.text_with_args(
            "tab.moveToWindowNumbered",
            &[("slot", slot.to_string().as_str())],
        );
        if menu_item(ui, entries, label) {
            intents.push(move_to(TabWindowTarget::Existing { slot }));
        }
    }
}

/// The tab bar's empty-space menu (`tab-bar-context-menu.tsx`, `buildTabBarMenuItems`).
fn tab_bar_menu(
    ui: &mut Ui,
    entries: &mut ui_menu::Menu,
    menu: &TabMenuContext<'_>,
    surfaces: &impl ShellSurfaces,
    intents: &mut Vec<ShellIntent>,
) {
    if menu_item(ui, entries, surfaces.text("tab.newUntitledFile")) {
        intents.push(ShellIntent::Editor(
            crate::intents::editor::Intent::NewUntitled {
                project: menu.project.clone(),
                pane: menu.pane.clone(),
            },
        ));
    }
    if menu_item(ui, entries, surfaces.text("tab.newTerminal")) {
        intents.push(ShellIntent::TerminalAgent(
            crate::intents::terminal_agent::Intent::NewTerminal {
                project: menu.project.clone(),
                pane: menu.pane.clone(),
            },
        ));
    }
    if menu.has_closed_tabs {
        ui_menu::separator(ui);
        if menu_item(ui, entries, surfaces.text("keymap.reopenClosedTab")) {
            intents.push(ShellIntent::Mutate(ShellMutation::ReopenClosed(
                menu.project.clone(),
            )));
        }
    }
    if !menu.tabs.is_empty() {
        ui_menu::separator(ui);
        close_saved_and_all(ui, entries, menu, surfaces, intents);
    }
    if let Some(active) = menu.active {
        ui_menu::separator(ui);
        split_menu(ui, entries, menu.pane, active, surfaces, intents);
    }
    ui_menu::separator(ui);
    if menu_item(ui, entries, surfaces.text("tab.openWelcome")) {
        intents.push(ShellIntent::OpenWelcome {
            project: menu.project.clone(),
            pane: menu.pane.clone(),
        });
    }
}

/// Original `toRelativePath`: strips `root/` when the path is inside it, otherwise keeps it.
fn relative_path<'a>(root: &str, path: &'a str) -> &'a str {
    let trimmed = root.strip_suffix('/').unwrap_or(root);
    path.strip_prefix(trimmed)
        .and_then(|rest| rest.strip_prefix('/'))
        .unwrap_or(path)
}

fn welcome_card_title(ui: &mut Ui, title: &str, color: Color32) {
    let row = vec2(ui.available_width(), WELCOME_TEXT_XS_LINE_HEIGHT);
    ui.allocate_ui_with_layout(row, Layout::left_to_right(Align::Center), |ui| {
        ui.set_min_size(row);
        ui.spacing_mut().item_spacing.x = WELCOME_CARD_ICON_GAP;
        let (icon, _) = ui.allocate_exact_size(Vec2::splat(WELCOME_CARD_ICON_SIZE), Sense::hover());
        crate::lucide_icons::paint(ui.painter(), icon, Lucide::Keyboard, color);
        let family = crate::font_families::semibold(ui);
        ui.add(
            line_text::Label::new(
                RichText::new(title)
                    .size(WELCOME_TEXT_XS_SIZE)
                    .line_height(Some(WELCOME_TEXT_XS_LINE_HEIGHT))
                    .family(family)
                    .color(color),
            )
            .truncate()
            .show_tooltip_when_elided(false),
        );
    });
}

fn welcome_shortcut_grid(ui: &mut Ui, shortcuts: &[WelcomeShortcutRow], colors: ShellColors) {
    let columns = WELCOME_SHORTCUT_COLUMNS as f32;
    let cell =
        ((ui.available_width() - WELCOME_SHORTCUT_COLUMN_GAP * (columns - 1.0)) / columns).max(0.0);
    let text = |value: &str, color: Color32| {
        RichText::new(value)
            .size(WELCOME_SHORTCUT_FONT_SIZE)
            .line_height(Some(WELCOME_SHORTCUT_LINE_HEIGHT))
            .color(color)
    };
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = WELCOME_SHORTCUT_ROW_GAP;
        for row in shortcuts.chunks(WELCOME_SHORTCUT_COLUMNS) {
            let height = vec2(ui.available_width(), WELCOME_SHORTCUT_LINE_HEIGHT);
            ui.allocate_ui_with_layout(height, Layout::left_to_right(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = WELCOME_SHORTCUT_COLUMN_GAP;
                for shortcut in row {
                    ui.allocate_ui_with_layout(
                        vec2(cell, WELCOME_SHORTCUT_LINE_HEIGHT),
                        Layout::right_to_left(Align::Center),
                        |ui| {
                            ui.set_min_size(vec2(cell, WELCOME_SHORTCUT_LINE_HEIGHT));
                            ui.spacing_mut().item_spacing.x = WELCOME_SHORTCUT_GAP;
                            ui.add(line_text::Label::new(
                                text(
                                    &shortcut.label,
                                    colors
                                        .foreground
                                        .gamma_multiply(WELCOME_SHORTCUT_KEY_OPACITY),
                                )
                                .monospace(),
                            ));
                            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                ui.add(
                                    line_text::Label::new(text(
                                        &shortcut.description,
                                        colors.muted,
                                    ))
                                    .truncate()
                                    .show_tooltip_when_elided(false),
                                );
                            });
                        },
                    );
                }
            });
        }
    });
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RecentRowPlace {
    Welcome { name: Color32 },
    RailMenu,
}

fn welcome_recent_row(
    ui: &mut Ui,
    project: &WelcomeRecent,
    place: RecentRowPlace,
    surfaces: &impl ShellSurfaces,
    colors: ShellColors,
    intents: &mut Vec<ShellIntent>,
) -> bool {
    let is_welcome = place != RecentRowPlace::RailMenu;
    let (padding, name_font, name_line_height, name_color) = match place {
        RecentRowPlace::Welcome { name } => (
            WELCOME_RECENT_ROW_PADDING,
            egui::TextStyle::Body.resolve(ui.style()),
            WELCOME_BODY_LINE_HEIGHT,
            name,
        ),
        RecentRowPlace::RailMenu => (
            ui_menu::ITEM_PADDING,
            egui::FontId::proportional(ui_menu::FONT_SIZE),
            ui_menu::LINE_HEIGHT,
            colors.foreground,
        ),
    };
    let row_width = ui.available_width();
    let width = (row_width - padding.x * 2.0).max(0.0);
    let mut detail = String::new();
    if project.root_missing {
        detail.push_str(&surfaces.text("app.recentProjectRootMissing"));
        detail.push(' ');
    }
    detail.push_str(&project.root);
    let warning_space = if project.root_missing {
        WELCOME_ROOT_MISSING_ICON_SIZE + WELCOME_ROOT_MISSING_ICON_GAP
    } else {
        0.0
    };
    let layout = |text: &str, font: egui::FontId, line_height: Option<f32>, color, wrap| {
        let mut job = egui::text::LayoutJob::single_section(
            text.to_owned(),
            egui::TextFormat {
                line_height,
                ..egui::TextFormat::simple(font, color)
            },
        );
        job.wrap = wrap;
        ui.painter().layout_job(job)
    };
    let name_wrap = if is_welcome {
        egui::text::TextWrapping::wrap_at_width(width)
    } else {
        egui::text::TextWrapping::truncate_at_width(width)
    };
    let name = layout(
        &project.name,
        name_font,
        Some(name_line_height),
        name_color,
        name_wrap,
    );
    let detail_galley = layout(
        &detail,
        egui::FontId::proportional(WELCOME_TEXT_XS_SIZE),
        Some(WELCOME_TEXT_XS_LINE_HEIGHT),
        colors.muted,
        egui::text::TextWrapping::truncate_at_width((width - warning_space).max(0.0)),
    );
    let name_height = css_height(&name, name_line_height);
    let content = Id::new(WELCOME_RECENT_CONTENT_ATOM);
    let content_size = vec2(
        row_width,
        name_height + detail_galley.size().y + padding.y * 2.0,
    );
    let response = ui
        .add_enabled_ui(!project.root_missing, |ui| {
            let row = egui::Button::new(egui::Atom::custom(content, content_size))
                .frame(false)
                .min_size(vec2(row_width, 0.0))
                .atom_ui(ui);
            let highlight = match place {
                RecentRowPlace::Welcome { .. } => row
                    .response
                    .contains_pointer()
                    .then_some((crate::ui_tokens::RADIUS_MD, colors.rail.item_hover)),
                RecentRowPlace::RailMenu => (ui.is_enabled()
                    && (row.response.hovered() || row.response.has_focus()))
                .then(|| {
                    (
                        crate::ui_tokens::RADIUS_SM,
                        crate::ui_tokens::Tokens::resolve(ui.ctx()).menu_item_hover,
                    )
                }),
            };
            if let Some((radius, fill)) = highlight {
                ui.painter().rect_filled(row.response.rect, radius, fill);
            }
            if let Some(rect) = row.rect(content).map(|rect| rect.shrink2(padding)) {
                let painter = ui.painter();
                let detail_top = rect.top() + name_height;
                line_text::paint(painter, rect.min, name.clone(), name_color);
                if project.root_missing {
                    crate::lucide_icons::paint(
                        painter,
                        Rect::from_min_size(
                            pos2(
                                rect.left(),
                                detail_top
                                    + (detail_galley.size().y - WELCOME_ROOT_MISSING_ICON_SIZE)
                                        / 2.0,
                            ),
                            Vec2::splat(WELCOME_ROOT_MISSING_ICON_SIZE),
                        ),
                        Lucide::TriangleAlert,
                        colors.muted,
                    );
                }
                line_text::paint(
                    painter,
                    pos2(rect.left() + warning_space, detail_top),
                    detail_galley.clone(),
                    colors.muted,
                );
            }
            row.response
        })
        .inner;
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_label(format!("{}\n{detail}", project.name));
    });
    let response = response
        .on_hover_text(&project.root)
        .on_disabled_hover_text(&project.root);
    if is_welcome && project.root_missing && response.contains_pointer() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::NotAllowed);
    }
    if place == RecentRowPlace::RailMenu {
        ui_menu::register_choice(&response);
    }
    let clicked = response.clicked();
    if clicked {
        intents.push(ShellIntent::SelectRecentProject {
            project: project.id.clone(),
            root: project.root.clone(),
        });
    }
    clicked
}

/// The rail button's tooltip column (`sortable-project-icon.tsx` 145-154).
fn project_tooltip(
    project: &ProjectRef,
    agents: &[DetectedAgent],
    surfaces: &impl ShellSurfaces,
) -> Vec<TooltipLine> {
    let mut lines = vec![TooltipLine::text(&project.name)];
    if project.root_missing {
        lines.push(TooltipLine {
            icon: Some(RailIcon::RootMissing),
            ..TooltipLine::text(surfaces.text("app.recentProjectRootMissing"))
        });
    }
    lines.push(TooltipLine::secondary(&project.root));
    lines.extend(agents.iter().map(|agent| {
        let status = surfaces.text(agent_status_label_key(agent.activity, agent.blocked_reason));
        TooltipLine::secondary(surfaces.text_with_args(
            "agent.sessionTooltip",
            &[("name", &agent.name), ("status", &status)],
        ))
    }));
    lines
}

fn child<R>(
    ui: &mut Ui,
    rect: Rect,
    id: impl std::hash::Hash + std::fmt::Debug,
    contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    ui.scope_builder(
        UiBuilder::new()
            .id_salt(Id::new(id))
            .max_rect(rect)
            .layout(Layout::top_down(Align::Min)),
        |ui| {
            ui.set_clip_rect(rect.intersect(ui.clip_rect()));
            contents(ui)
        },
    )
    .inner
}

fn rail_group(
    ui: &mut Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    label: &str,
    contents: impl FnOnce(&mut Ui),
) {
    ui.scope_builder(UiBuilder::new().id_salt(id), |ui| {
        ui.ctx().accesskit_node_builder(ui.unique_id(), |node| {
            node.set_role(egui::accesskit::Role::Group);
            node.set_label(label);
        });
        contents(ui);
    });
}

fn is_button_hovered(response: &egui::Response) -> bool {
    response.hovered() && !ui_menu::is_open(&response.ctx)
}

fn icon_button(
    ui: &mut Ui,
    label: &str,
    hover_fill: Color32,
    focus_border: Color32,
) -> egui::Response {
    let response = ui.add(
        egui::Button::new(())
            .frame(false)
            .small()
            .min_size(Vec2::splat(ICON_SIZE)),
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    if response.hovered() {
        ui.painter()
            .rect_filled(response.rect, crate::ui_tokens::RADIUS_SM, hover_fill);
    }
    ui_focus::paint_outline(
        ui,
        &response,
        response.rect,
        crate::ui_tokens::RADIUS_SM,
        focus_border,
    );
    response
}

fn close_button(ui: &mut Ui, label: &str, colors: &ShellColors) -> egui::Response {
    let response = icon_button(ui, label, colors.rail.item_hover, colors.focus_border);
    crate::lucide_icons::paint(
        ui.painter(),
        Rect::from_center_size(response.rect.center(), Vec2::splat(SLOT_CLOSE_ICON_SIZE)),
        Lucide::X,
        colors.foreground,
    );
    response
}

fn tab_action_button(
    ui: &mut Ui,
    label: &str,
    tab: &Tab,
    colors: &ShellColors,
    is_tab_hovered: bool,
) -> egui::Response {
    let response = icon_button(ui, label, colors.list_hover, colors.focus_border);
    let glyph = if response.hovered() {
        colors.foreground
    } else {
        colors.muted
    };
    paint_tab_action(
        ui.painter(),
        response.rect,
        tab,
        (glyph, colors.dirty_dot),
        is_tab_hovered || response.hovered(),
    );
    response
}

fn paint_tab_action(
    painter: &egui::Painter,
    button: Rect,
    tab: &Tab,
    (glyph, dot): (Color32, Color32),
    is_hovered: bool,
) {
    if tab.dirty && !is_hovered {
        painter.circle_filled(button.center(), DIRTY_RADIUS, dot);
        return;
    }
    let icon = if tab.pinned { Lucide::Pin } else { Lucide::X };
    crate::lucide_icons::paint(
        painter,
        Rect::from_center_size(button.center(), Vec2::splat(TAB_ACTION_ICON_SIZE)),
        icon,
        glyph,
    );
}

fn tab_active_indicator(tab: Rect) -> Rect {
    Rect::from_min_max(
        tab.left_top(),
        pos2(
            tab.right() - BORDER_WIDTH,
            tab.top() + TAB_ACTIVE_INDICATOR_HEIGHT,
        ),
    )
}

fn dragged_explorer_size(start: f32, delta: f32, minimum: f32, maximum: f32) -> f32 {
    let collapse_threshold = minimum / 2.0;
    let size = if start < minimum && delta > 0.0 && start + delta < minimum {
        if delta <= collapse_threshold {
            start
        } else {
            minimum
        }
    } else {
        start + delta
    };
    validated_explorer_size(size, minimum, maximum)
}

fn keyboard_explorer_size(size: f32, delta: f32, minimum: f32, maximum: f32) -> f32 {
    let delta = if size <= 0.0 && delta > 0.0 {
        delta.max(minimum)
    } else if size > 0.0 && size <= minimum + EXPLORER_SIZE_TOLERANCE && delta < 0.0 {
        delta.min(-minimum)
    } else {
        delta
    };
    validated_explorer_size(size + delta, minimum, maximum)
}

fn validated_explorer_size(size: f32, minimum: f32, maximum: f32) -> f32 {
    if size < minimum / 2.0 {
        return 0.0;
    }
    size.max(minimum).min(maximum)
}

fn is_window_enlarged(ui: &Ui) -> bool {
    ui.input(|input| {
        let viewport = input.viewport();
        viewport.fullscreen.unwrap_or(false) || viewport.maximized.unwrap_or(false)
    })
}

#[derive(Clone, Copy)]
struct Press {
    position: egui::Pos2,
    overlay: Option<(egui::LayerId, usize)>,
}

impl Press {
    fn observe(ui: &Ui, area: Rect) -> Option<Self> {
        let position = ui.input(|input| {
            input
                .pointer
                .any_pressed()
                .then(|| input.pointer.interact_pos())
                .flatten()
        })?;
        let has_modal = ui.memory(|memory| memory.top_modal_layer().is_some());
        if has_modal || !area.contains(position) {
            return None;
        }
        let overlay = ui
            .ctx()
            .layer_id_at(position)
            .filter(|layer| *layer != ui.layer_id())
            .map(|layer| (layer, painted_shapes(ui.ctx(), layer)));
        Some(Self { position, overlay })
    }

    fn is_within(self, context: &egui::Context) -> bool {
        self.overlay
            .is_none_or(|(layer, before)| painted_shapes(context, layer) > before)
    }
}

fn painted_shapes(context: &egui::Context, layer: egui::LayerId) -> usize {
    context.graphics(|graphics| graphics.get(layer).map_or(0, |list| list.next_idx().0))
}

fn has_press(ui: &Ui) -> bool {
    ui.input(|input| {
        input.pointer.any_pressed()
            || input
                .events
                .iter()
                .any(|event| matches!(event, egui::Event::Key { pressed: true, .. }))
    })
}

fn explorer_regions(
    ui: &Ui,
    rect: Rect,
    (id, place): (Id, Id),
    is_preference_collapsed: bool,
    thickness: f32,
) -> (ExplorerRegions, Option<bool>) {
    let thickness = thickness.max(0.0).min(rect.width().max(0.0));
    let limits = ExplorerLimits::new((rect.width() - thickness).max(0.0));
    let mut state = ui
        .data_mut(|data| data.get_temp::<ExplorerSplit>(id))
        .filter(|state| state.place == place)
        .unwrap_or(ExplorerSplit {
            share: limits.share(EXPLORER_DEFAULT_WIDTH),
            place,
            is_opening: true,
            is_collapsed: is_preference_collapsed,
            is_preference_collapsed,
            drag: None,
        });
    if state.is_opening && is_window_enlarged(ui) {
        state.share = limits.share(EXPLORER_DEFAULT_WIDTH);
    }
    state.is_opening &= !has_press(ui);
    if state.is_preference_collapsed != is_preference_collapsed {
        state.is_collapsed = is_preference_collapsed;
        state.is_preference_collapsed = is_preference_collapsed;
    }
    let mut committed = None;
    let response = ui.ctx().read_response(id);
    if let Some(response) = &response {
        if response.drag_started() || (response.dragged() && state.drag.is_none()) {
            let size = state.size(limits);
            state.drag = ui
                .input(|input| input.pointer.press_origin())
                .or(response.interact_pointer_pos())
                .map(|origin| ExplorerDrag {
                    size,
                    origin: origin.x,
                });
        }
        if (response.dragged() || response.drag_stopped())
            && let Some(drag) = state.drag
            && let Some(pointer) = response.interact_pointer_pos()
        {
            let size = dragged_explorer_size(
                drag.size,
                pointer.x - drag.origin,
                limits.minimum,
                limits.maximum,
            );
            state.resize(size, limits);
        }
        if response.drag_stopped() && state.is_collapsed != is_preference_collapsed {
            committed = Some(state.is_collapsed);
        }
    }
    if !response.is_some_and(|response| response.dragged()) {
        state.drag = None;
    }
    if limits.extent > 0.0 {
        if !state.is_collapsed {
            state.share = limits.share(state.expanded_size(limits));
        }
        ui.data_mut(|data| data.insert_temp(id, state));
    }
    let panel_right = (rect.left() + state.size(limits)).round_to_pixels(ui.pixels_per_point());
    let separator = Rect::from_min_max(
        pos2(panel_right, rect.top()),
        pos2((panel_right + thickness).min(rect.right()), rect.bottom()),
    );
    let regions = ExplorerRegions {
        panel: (!state.is_collapsed)
            .then(|| Rect::from_min_max(rect.min, pos2(panel_right, rect.bottom()))),
        separator,
        editor: Rect::from_min_max(pos2(separator.right(), rect.top()), rect.max),
        limits,
    };
    (regions, committed)
}

fn is_divider_double_clicked(ui: &Ui, response: &egui::Response) -> bool {
    response.contains_pointer()
        && ui.input(|input| {
            input
                .pointer
                .button_double_clicked(egui::PointerButton::Primary)
        })
}

fn explorer_resize(
    ui: &mut Ui,
    id: Id,
    regions: &ExplorerRegions,
    is_preference_collapsed: bool,
    panel_control: Option<Id>,
    colors: (Color32, Color32),
) -> Option<bool> {
    let &ExplorerRegions {
        separator, limits, ..
    } = regions;
    let ExplorerLimits {
        extent,
        minimum,
        maximum,
    } = limits;
    let response = ui.interact(
        Rect::from_center_size(
            separator.center(),
            vec2(RESIZE_HIT_SIZE.max(separator.width()), separator.height()),
        ),
        id,
        Sense::drag(),
    );
    response.widget_info(|| egui::WidgetInfo::new(egui::WidgetType::ResizeHandle));
    if response.drag_started() {
        response.request_focus();
    }
    let mut state = ui.data_mut(|data| data.get_temp::<ExplorerSplit>(id))?;
    let previous = state.size(limits);
    if is_divider_double_clicked(ui, &response) {
        state.resize(limits.default_size(), limits);
    }
    if response.has_focus() {
        ui.memory_mut(|memory| {
            memory.set_focus_lock_filter(
                id,
                egui::EventFilter {
                    vertical_arrows: true,
                    horizontal_arrows: true,
                    ..Default::default()
                },
            )
        });
        let step = extent * EXPLORER_KEYBOARD_STEP;
        ui.input_mut(|input| {
            for (key, delta) in [
                (egui::Key::ArrowLeft, -step),
                (egui::Key::ArrowRight, step),
                (egui::Key::Home, -extent),
                (egui::Key::End, extent),
            ] {
                if input.consume_key(egui::Modifiers::NONE, key) {
                    let size = keyboard_explorer_size(state.size(limits), delta, minimum, maximum);
                    state.resize(size, limits);
                }
            }
            if input.consume_key(egui::Modifiers::NONE, egui::Key::Enter) {
                let expanded = state.expanded_size(limits);
                state.resize(if state.is_collapsed { expanded } else { 0.0 }, limits);
            }
            input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp);
            input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown);
            input.events.retain(|event| {
                !matches!(
                    event,
                    egui::Event::Key {
                        key: egui::Key::F6,
                        pressed: true,
                        ..
                    }
                )
            });
        });
    }
    let size = state.size(limits);
    let is_changed = size != previous;
    if is_changed {
        ui.data_mut(|data| data.insert_temp(id, state));
        ui.ctx().request_repaint();
    }
    ui.ctx().accesskit_node_builder(id, |node| {
        if let Some(panel) = panel_control {
            node.set_controls(vec![panel.accesskit_id()]);
        }
        node.set_orientation(egui::accesskit::Orientation::Vertical);
        if extent > 0.0 {
            node.set_numeric_value(f64::from(size / extent * PERCENT_TOTAL));
            node.set_min_numeric_value(0.0);
            node.set_max_numeric_value(f64::from(maximum / extent * PERCENT_TOTAL));
        }
    });
    if response.hovered() || response.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeColumn);
    }
    ui.painter().rect_filled(
        separator,
        0.0,
        divider_color(&response, separator, colors.0, colors.1),
    );
    (is_changed && state.is_collapsed != is_preference_collapsed).then_some(state.is_collapsed)
}

fn problems_divider_id(slot: &ShellSlotId) -> Id {
    Id::new(("problems-divider", slot))
}

fn problems_regions(ui: &mut Ui, rect: Rect, id: Id, thickness: f32) -> ProblemsRegions {
    let thickness = thickness.max(0.0).min(rect.height().max(0.0));
    let extent = (rect.height() - thickness).max(0.0);
    if extent <= 0.0 {
        return ProblemsRegions {
            editor: rect,
            panel: Rect::from_min_max(rect.max, rect.max),
            divider: Rect::from_min_max(rect.max, rect.max),
            extent,
            minimum: 0.0,
            maximum: 0.0,
        };
    }
    let precision = PERCENT_TOTAL * PANEL_PERCENT_PRECISION;
    let minimum_weight = ((PROBLEMS_MIN_HEIGHT / extent * precision).round() / precision).min(1.0);
    let (minimum, maximum) = if minimum_weight > PROBLEMS_MAX_FRACTION {
        let fraction = minimum_weight / (1.0 - PROBLEMS_MAX_FRACTION + minimum_weight);
        (fraction, fraction)
    } else {
        (minimum_weight, PROBLEMS_MAX_FRACTION)
    };
    let mut state = ui
        .data_mut(|data| data.get_temp::<ProblemsSplit>(id))
        .unwrap_or(ProblemsSplit {
            fraction: PROBLEMS_DEFAULT_HEIGHT / extent,
        });
    state.fraction = state.fraction.clamp(minimum, maximum);
    ui.data_mut(|data| data.insert_temp(id, state));
    let panel_top = rect.bottom() - extent * state.fraction;
    ProblemsRegions {
        editor: Rect::from_min_max(rect.min, pos2(rect.right(), panel_top - thickness)),
        panel: Rect::from_min_max(pos2(rect.left(), panel_top), rect.max),
        divider: Rect::from_min_max(
            pos2(rect.left(), panel_top - thickness),
            pos2(rect.right(), panel_top),
        ),
        extent,
        minimum,
        maximum,
    }
}

fn problems_resize(
    ui: &mut Ui,
    id: Id,
    regions: ProblemsRegions,
    colors: (Color32, Color32),
    editor_control: Id,
) {
    let ProblemsRegions {
        divider,
        extent,
        minimum,
        maximum,
        ..
    } = regions;
    if extent <= 0.0 {
        return;
    }
    let Some(mut state) = ui.data_mut(|data| data.get_temp::<ProblemsSplit>(id)) else {
        return;
    };
    let previous_fraction = state.fraction;
    let response = ui
        .interact(
            Rect::from_center_size(
                divider.center(),
                vec2(divider.width(), RESIZE_HIT_SIZE.max(divider.height())),
            ),
            id,
            Sense::drag(),
        )
        .on_hover_cursor(divider_cursor(SplitDir::Vertical));
    response.widget_info(|| egui::WidgetInfo::new(egui::WidgetType::ResizeHandle));
    if response.drag_started() {
        response.request_focus();
    }
    if response.dragged() {
        state.fraction =
            (state.fraction - response.drag_delta().y / extent).clamp(minimum, maximum);
    }
    if is_divider_double_clicked(ui, &response) {
        state.fraction = (PROBLEMS_DEFAULT_HEIGHT / extent).clamp(minimum, maximum);
    }
    if response.has_focus() {
        ui.memory_mut(|memory| {
            memory.set_focus_lock_filter(
                id,
                egui::EventFilter {
                    vertical_arrows: true,
                    horizontal_arrows: true,
                    ..Default::default()
                },
            )
        });
        ui.input_mut(|input| {
            if input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp) {
                state.fraction += PROBLEMS_KEYBOARD_STEP;
            }
            if input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown) {
                state.fraction -= PROBLEMS_KEYBOARD_STEP;
            }
            if input.consume_key(egui::Modifiers::NONE, egui::Key::Home) {
                state.fraction = maximum;
            }
            if input.consume_key(egui::Modifiers::NONE, egui::Key::End) {
                state.fraction = minimum;
            }
            input.consume_key(egui::Modifiers::NONE, egui::Key::Enter);
            input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowLeft);
            input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight);
            input.events.retain(|event| {
                !matches!(
                    event,
                    egui::Event::Key {
                        key: egui::Key::F6,
                        pressed: true,
                        ..
                    }
                )
            });
        });
        state.fraction = state.fraction.clamp(minimum, maximum);
    }
    ui.ctx().accesskit_node_builder(id, |node| {
        node.set_controls(vec![editor_control.accesskit_id()]);
        node.set_orientation(egui::accesskit::Orientation::Horizontal);
        let (value, min_value, max_value) = if maximum > PROBLEMS_MAX_FRACTION {
            let editor_weight = (1.0 - PROBLEMS_MAX_FRACTION) * PERCENT_TOTAL;
            (editor_weight, editor_weight, editor_weight)
        } else {
            (
                (1.0 - state.fraction) * PERCENT_TOTAL,
                (1.0 - maximum) * PERCENT_TOTAL,
                (1.0 - minimum) * PERCENT_TOTAL,
            )
        };
        node.set_numeric_value(f64::from(value));
        node.set_min_numeric_value(f64::from(min_value));
        node.set_max_numeric_value(f64::from(max_value));
    });
    if state.fraction != previous_fraction {
        ui.ctx().request_repaint();
    }
    ui.data_mut(|data| data.insert_temp(id, state));
    ui.painter().rect_filled(
        divider,
        0.0,
        divider_color(&response, divider, colors.0, colors.1),
    );
}

fn split_regions(
    ui: &mut Ui,
    rect: Rect,
    id: Id,
    dir: SplitDir,
    sizes: &[f32],
    count: usize,
    style: SplitStyle,
) -> (Vec<Rect>, Option<Vec<f32>>, Vec<DividerPointer>) {
    let SplitStyle {
        thickness,
        border,
        ring,
    } = style;
    let normalized = normalized_sizes(sizes, count);
    let released_id = id.with(SPLIT_RELEASED_SALT);
    let origin_id = id.with(SPLIT_ORIGIN_SALT);
    let released = ui
        .data_mut(|data| data.get_temp::<(Vec<f32>, Vec<f32>)>(released_id))
        .filter(|(base, sizes)| *base == normalized && sizes.len() == count)
        .map(|(_, sizes)| sizes);
    if released.is_none() {
        ui.data_mut(|data| data.remove::<(Vec<f32>, Vec<f32>)>(released_id));
    }
    let mut live = ui
        .data_mut(|data| data.get_temp::<Vec<f32>>(id))
        .filter(|sizes| sizes.len() == count)
        .or(released)
        .unwrap_or_else(|| normalized.clone());
    let mut committed = None;
    let mut pointers = Vec::new();
    let rects = child_rects(rect, dir, &live, thickness);
    let extent = match dir {
        SplitDir::Horizontal => rect.width(),
        SplitDir::Vertical => rect.height(),
    } - thickness * count.saturating_sub(1) as f32;
    for (index, pair) in rects.windows(2).enumerate() {
        let center = match dir {
            SplitDir::Horizontal => pos2((pair[0].right() + pair[1].left()) / 2.0, rect.center().y),
            SplitDir::Vertical => pos2(rect.center().x, (pair[0].bottom() + pair[1].top()) / 2.0),
        };
        let hit_size = match dir {
            SplitDir::Horizontal => vec2(RESIZE_HIT_SIZE, rect.height()),
            SplitDir::Vertical => vec2(rect.width(), RESIZE_HIT_SIZE),
        };
        let hit = Rect::from_center_size(center, hit_size);
        let handle = id.with(index);
        let response = ui.interact(hit, handle, Sense::focusable_noninteractive());
        let (pointer, raised) = divider_pointer(ui, handle, hit, divider_cursor(dir));
        pointers.push(raised);
        let line = Rect::from_center_size(
            center,
            match dir {
                SplitDir::Horizontal => vec2(thickness, rect.height()),
                SplitDir::Vertical => vec2(rect.width(), thickness),
            },
        );
        let stroke = Stroke::new(thickness, divider_color(&pointer, line, border, ring));
        match dir {
            SplitDir::Horizontal => {
                ui.painter().vline(center.x, rect.y_range(), stroke);
            }
            SplitDir::Vertical => {
                ui.painter().hline(rect.x_range(), center.y, stroke);
            }
        }
        if pointer.drag_started() {
            ui.data_mut(|data| data.insert_temp(origin_id, live.clone()));
        }
        if pointer.dragged()
            && let Some(moved) = pointer.total_drag_delta()
            && let Some(origin) = ui
                .data(|data| data.get_temp::<Vec<f32>>(origin_id))
                .filter(|sizes| sizes.len() == count)
            && let Some(resized) = resized_layout(
                &origin,
                index,
                match dir {
                    SplitDir::Horizontal => moved.x,
                    SplitDir::Vertical => moved.y,
                },
                extent,
            )
        {
            live = resized;
        }
        if pointer.drag_stopped() {
            committed = Some(live.clone());
            ui.data_mut(|data| {
                data.remove::<Vec<f32>>(id);
                data.remove::<Vec<f32>>(origin_id);
                data.insert_temp(released_id, (normalized.clone(), live.clone()));
            });
        } else if pointer.dragged() {
            ui.data_mut(|data| data.insert_temp(id, live.clone()));
        }
        if response.has_focus() {
            ui.memory_mut(|memory| {
                memory.set_focus_lock_filter(
                    handle,
                    egui::EventFilter {
                        vertical_arrows: true,
                        horizontal_arrows: true,
                        ..Default::default()
                    },
                )
            });
            let (decrease, increase) = match dir {
                SplitDir::Horizontal => (egui::Key::ArrowLeft, egui::Key::ArrowRight),
                SplitDir::Vertical => (egui::Key::ArrowUp, egui::Key::ArrowDown),
            };
            let step = KEYBOARD_RESIZE_PERCENT / PERCENT_TOTAL * extent;
            let delta = ui.input_mut(|input| {
                [
                    (decrease, -step),
                    (increase, step),
                    (egui::Key::Home, -extent),
                    (egui::Key::End, extent),
                ]
                .into_iter()
                .find(|(key, _)| input.consume_key(egui::Modifiers::NONE, *key))
                .map(|(_, delta)| delta)
            });
            if let Some(delta) = delta
                && let Some(resized) = resized_layout(&live, index, delta, extent)
            {
                live = resized;
                committed = Some(live.clone());
                ui.data_mut(|data| {
                    data.insert_temp(released_id, (normalized.clone(), live.clone()));
                });
            }
        }
    }
    (
        child_rects(rect, dir, &live, thickness),
        committed,
        pointers,
    )
}
