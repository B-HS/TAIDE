use std::sync::Mutex;

use egui::{Color32, CornerRadius, Rect, Stroke, Ui, pos2, vec2};
use taide_model::agent::{AgentActivity, BlockedReason, DetectedAgent};
use taide_model::app_event::AppEvent;
use taide_model::ids::{PaneId, ProjectGroupId, ProjectId, ShellSlotId, TabId};
use taide_model::layout::{
    AuxWindowLayout, DropEdge, PaneNode, ProjectLayout, SplitDir, Tab, TabKind, TabWindowTarget,
};
use taide_model::paths::AppPaths;
use taide_model::project::{
    ProjectDisplay, ProjectGroup, ProjectRef, SessionShellState, ShellSlotEdge, ShellSlotTree,
    WindowChrome,
};
use taide_native_ui::button_audit;
use taide_native_ui::commands::{ShellIntent, ShellMutation, dispatch, request_close_tab};
use taide_native_ui::error_boundary::Region;
use taide_native_ui::intents::explorer_search;
use taide_native_ui::lucide_icons::{self, Lucide};
use taide_native_ui::presentation::{apply_visuals, visuals};
use taide_native_ui::project_drag::{
    DRAGGING_OPACITY, is_dragging, shell_slot_edge, slot_drop_preview,
};
use taide_native_ui::project_rail::{RailColors, RailIcon};
use taide_native_ui::shell::{
    EXPLORER_DEFAULT_WIDTH, EXPLORER_MAX_FRACTION, EXPLORER_MIN_WIDTH, ExplorerMount, NativeShell,
    PROJECT_RAIL_WIDTH, SLOT_HEADER_HEIGHT, STATUS_HEIGHT, ShellColors, ShellSurfaces, TAB_HEIGHT,
    TITLE_HEIGHT, TOOLTIP_ICON_SIZE, TooltipLine, WelcomeContent, WelcomeRecent,
    WelcomeShortcutRow, WindowScope, egui_tooltip,
};
use taide_native_ui::snapshot::{ShellSnapshot, project_group_sections};
use taide_native_ui::split::{MIN_PANE_SIZE, child_rects, normalized_sizes, resized_layout};
use taide_native_ui::surfaces::editor::{EditorArea, EditorSurfaces};
use taide_native_ui::surfaces::explorer_search::ExplorerSearchSurfaces;
use taide_native_ui::surfaces::git::GitSurfaces;
use taide_native_ui::surfaces::preview::PreviewSurfaces;
use taide_native_ui::surfaces::terminal_agent::TerminalAgentSurfaces;
use taide_native_ui::tab_drag;
use taide_native_ui::ui_tokens::css_shadow;
use taide_runtime::{AppState, EventSink, theme_actions};

#[path = "workbench/shell-parity.rs"]
mod shell_parity;
#[path = "workbench/shell-tabs-rail.rs"]
mod shell_tabs_rail;

const WINDOW_SIZE: [f32; 2] = [1280.0, 800.0];
const AUX_SLOT: u32 = 1;
const SPLIT_THICKNESS: f32 = 1.0;
const RESIZE_DELTA: f32 = 60.0;
const COLOR: Color32 = Color32::GRAY;
const PROBLEMS_DIVIDER_THICKNESS: f32 = 5.0;
const PROBLEMS_KEYBOARD_FRACTION: f32 = 0.05;
const PROBLEMS_MAX_FRACTION: f32 = 0.7;
const GEOMETRY_EPSILON: f32 = egui::emath::GUI_ROUNDING;
const PROBLEMS_MIN_HEIGHT: f32 = 120.0;
const PROBLEMS_DEFAULT_HEIGHT: f32 = 220.0;
const RESIZED_WINDOW_HEIGHT: f32 = 1100.0;
const LOW_WINDOW_HEIGHTS: [f32; 2] = [180.0, 220.0];
const PANEL_PERCENT_PRECISION: f32 = 1000.0;
const CSS_BORDER_WIDTH: f32 = 1.0;
const CSS_RADIUS_MEDIUM: u8 = 6;
const CSS_RADIUS_LARGE: u8 = 8;
const MENU_SETTLE_SECONDS: f64 = 0.2;
const CSS_SHADOW_OVERLAY: ([i8; 2], u8) = ([0, 2], 8);
const CSS_SHADOW_OVERLAY_LARGE: ([i8; 2], u8) = ([0, 8], 24);
const CLICK_INTERVAL_SECONDS: f64 = 0.05;
const DRAG_DISTANCE: f32 = 40.0;
const OVERFLOWING_TAB_COUNT: usize = 24;
const WHEEL_DELTA: f32 = -200.0;
const WHEEL_SETTLE_FRAMES: usize = 30;
const FRAME_SECONDS: f64 = 1.0 / 60.0;
const TAB_ICON_SIDE: f32 = 14.0;
const TAB_ICON_GAP: f32 = 6.0;
const PIXEL_SNAP_TOLERANCE: f32 = 0.5;
const RAIL_HOVER: Color32 = Color32::from_rgb(1, 2, 3);
const RAIL_ACTIVE: Color32 = Color32::from_rgb(4, 5, 6);
const RAIL_ACCENT: Color32 = Color32::from_rgb(7, 8, 9);
const DROP_TARGET: Color32 = Color32::from_rgb(11, 12, 250);
const AGENT_WORKING: Color32 = Color32::from_rgb(10, 200, 10);
const AGENT_AWAITING: Color32 = Color32::from_rgb(200, 200, 10);
const AGENT_IDLE: Color32 = Color32::from_rgb(10, 10, 200);
const AGENT_UNKNOWN: Color32 = Color32::from_rgb(90, 90, 90);
const TAB_ACTIVE_TEXT: Color32 = Color32::from_rgb(201, 202, 203);
const TAB_INACTIVE_TEXT: Color32 = Color32::from_rgb(101, 102, 103);
const TAB_PREVIEW_TEXT: Color32 = Color32::from_rgb(151, 152, 153);
const TAB_DIRTY_DOT: Color32 = Color32::from_rgb(249, 226, 175);
const LIST_HOVER: Color32 = Color32::from_rgb(41, 42, 43);
const LANE_RED: u8 = 240;
const RAIL_GLYPH_ICON_SIDE: f32 = 20.0;
const RAIL_BUTTON_SIDE: f32 = 40.0;
const ROOT_MISSING_OPACITY: f32 = 0.5;
const TOOLTIP_HOVER_SECONDS: f64 = 10.0;
const TOOLTIP_SECONDARY_OPACITY: f32 = 0.7;
const TOOLTIP_FADE_SECONDS: f64 = 0.5;
const TOOLTIP_SETTLE_SECONDS: f64 = 1.0;
const GROUP_HEADER_SIZE: [f32; 2] = [44.0, 17.5];
const GROUP_NAME_MAX_WIDTH: f32 = 22.0;
const GROUP_NAME_FONT_SIZE: f32 = 9.0;
const GROUP_CHEVRON_POINTS: usize = 3;
const BELOW_ACTIVATION_DISTANCE: f32 = 3.0;
const ABOVE_ACTIVATION_DISTANCE: f32 = 5.0;
const DRAG_PREVIEW_OPACITY: f32 = 0.9;
const DROP_PREVIEW_FILL_OPACITY: f32 = 0.25;
const SLOT_EDGE_INSET: f32 = 10.0;
const SLOT_HEADER_PROBE: f32 = 12.0;
const AUTO_SCROLL_EDGE_PROBE: f32 = 24.0;
const AUTO_SCROLL_HOLD_FRAMES: usize = 6;
const TAB_TRAILING_EDGE_PROBE: f32 =
    TAB_ICON_SIDE + TAB_ICON_GAP + ORIGINAL_TAB_PADDING_X_PX + CSS_BORDER_WIDTH / 2.0;
const PANEL_SETTLE_FRAMES: usize = 2;
const SORTING_SETTLE_FRAMES: usize = 14;
const DIVIDER_COLOR_SETTLE_FRAMES: usize = 12;
const DISCARDED_FRAME_PASSES: u64 = 2;
const PANEL_SEPARATOR_WIDTH: f32 = 1.0;
const SYNTHETIC_BRANCH: &str = "synthetic/title-branch";
const TITLE_BRANCH_ICON_SIDE: f32 = 12.0;
const TITLE_CENTER_TOLERANCE: f32 = 4.0;
const SLOT_HEADER_PADDING: f32 = 8.0;
const SLOT_HEADER_GAP: f32 = 4.0;
const SLOT_HEADER_ICON_SIDE: f32 = 12.0;
const SLOT_HEADER_FONT_SIZE: f32 = 12.0;
const SLOT_HEADER_LABEL_OPACITY: f32 = 0.7;

#[derive(Default)]
struct Sink(Mutex<Vec<AppEvent>>);

impl EventSink for Sink {
    fn publish(&self, event: AppEvent) {
        self.0.lock().unwrap().push(event);
    }
}

#[derive(Default)]
struct Surfaces {
    panes: Vec<(ProjectId, PaneId, TabId, Rect)>,
    explorers: Vec<(ProjectId, ShellSlotId)>,
    status_projects: Vec<Option<ProjectId>>,
    problems_open: std::collections::HashSet<ShellSlotId>,
    problems: Vec<(ShellSlotId, Rect)>,
    tab_icons: Vec<(TabId, Rect, Color32)>,
    agent_tab_icons: Vec<(TabId, Option<Color32>)>,
    reopen_with_extension: Option<&'static str>,
    welcome: Option<WelcomeContent>,
    rail: Vec<WelcomeRecent>,
    agents: std::collections::HashMap<ProjectId, Vec<DetectedAgent>>,
    is_badge_disabled: bool,
    is_reduced_motion: bool,
    rail_icons: Vec<(String, Rect, Color32, f32)>,
    is_auxiliary_explorer_open: bool,
    auxiliary_explorers: Vec<(ProjectId, u32, Rect)>,
    branch: Option<&'static str>,
    title_branch_icons: Vec<(Rect, Color32)>,
    is_status_panicking: bool,
    is_first_pass_discarded: bool,
    status_discards: usize,
    panicking_explorer: Option<ShellSlotId>,
    explorer_rects: Vec<Rect>,
    explorer_begins: usize,
    explorer_discards: Vec<String>,
    tooltips: Vec<(Rect, egui::RectAlign, Vec<TooltipLine>)>,
    is_editor_bounded: bool,
    editor_area: Option<EditorArea>,
    editor_regions: Vec<(&'static str, PaneId, egui::Id)>,
    panicking_text: Option<&'static str>,
    is_tab_content_panicking: bool,
    editor_areas: Vec<(&'static str, Option<ShellSlotId>)>,
    is_problems_panicking: bool,
    is_status_prepare_panicking: bool,
    is_deferred_explorer_panicking: bool,
    deferred_explorers: usize,
    is_rail_icon_panicking: bool,
    is_rail_tooltip_panicking: bool,
    rail_icon_passes: Vec<usize>,
    is_explorer_filling: bool,
}

enum ExplorerRecord {
    Slot(ProjectId, ShellSlotId, Rect),
    Auxiliary(ProjectId, u32, Rect),
}

impl ShellSurfaces for Surfaces {
    type StatusOutput = Vec<Option<ProjectId>>;
    fn rail_recent_projects(&self) -> Vec<WelcomeRecent> {
        self.rail.clone()
    }
    fn is_reduced_motion(&self) -> bool {
        self.is_reduced_motion
    }
    fn rail_icon(
        &mut self,
        painter: &egui::Painter,
        _: egui::layers::ShapeIdx,
        rect: Rect,
        icon: RailIcon<'_>,
        color: Color32,
    ) {
        if self.is_rail_icon_panicking {
            panic!("synthetic rail icon panic");
        }
        self.rail_icon_passes
            .push(painter.ctx().current_pass_index());
        self.rail_icons
            .push((format!("{icon:?}"), rect, color, painter.opacity()));
    }
    fn welcome_content(&self, _: Option<&ProjectId>) -> WelcomeContent {
        self.welcome.clone().unwrap_or_default()
    }
    fn text(&self, key: &str) -> String {
        if self.panicking_text == Some(key) {
            panic!("synthetic shell text panic for {key}");
        }
        key.to_owned()
    }
    fn text_with_args(&self, key: &str, arguments: &[(&str, &str)]) -> String {
        format!("{key}: {arguments:?}")
    }
    fn prepare_status_bar(&mut self, _: &egui::Context) {
        if self.is_status_prepare_panicking {
            panic!("synthetic status bar prepare panic");
        }
    }
    fn status_bar(
        &self,
        ui: &mut Ui,
        project: Option<&ProjectId>,
        output: &mut Vec<Option<ProjectId>>,
    ) {
        output.push(project.cloned());
        ui.label("test-only status");
        if self.is_first_pass_discarded && ui.ctx().current_pass_index() == 0 {
            ui.ctx().request_discard("test-only discarded first pass");
        }
        if self.is_status_panicking {
            panic!("synthetic status bar panic");
        }
    }
    fn apply_status_bar(&mut self, output: Vec<Option<ProjectId>>) {
        self.status_projects.extend(output);
    }
    fn discard_status_bar(&mut self) {
        self.status_discards += 1;
    }
    fn tooltip(
        &mut self,
        response: &egui::Response,
        align: egui::RectAlign,
        lines: Vec<TooltipLine>,
    ) {
        if self.is_rail_tooltip_panicking
            && window_body().contains_rect(response.rect)
            && response.rect.right() <= PROJECT_RAIL_WIDTH
        {
            panic!("synthetic rail tooltip panic");
        }
        self.tooltips.push((response.rect, align, lines.clone()));
        egui_tooltip(self, response, align, &lines);
    }
}

impl ExplorerSearchSurfaces for Surfaces {
    type Explorer = Option<ExplorerRecord>;
    fn is_auxiliary_explorer_open(&self, _: &ProjectId, _: u32) -> bool {
        self.is_auxiliary_explorer_open
    }
    fn begin_explorer(&mut self, _: &ProjectId, _: ExplorerMount<'_>) -> Option<ExplorerRecord> {
        self.explorer_begins += 1;
        None
    }
    fn explorer(
        &self,
        ui: &mut Ui,
        project: &ProjectId,
        mount: ExplorerMount<'_>,
        explorer: &mut Option<ExplorerRecord>,
        _: &mut Vec<ShellIntent>,
    ) {
        match mount {
            ExplorerMount::Slot(slot) => {
                *explorer = Some(ExplorerRecord::Slot(
                    project.clone(),
                    slot.clone(),
                    ui.max_rect(),
                ));
                ui.label("test-only explorer");
                if self.is_explorer_filling {
                    ui.allocate_space(ui.available_size());
                }
                if self.panicking_explorer.as_ref() == Some(slot) {
                    panic!("synthetic sidebar panel panic");
                }
            }
            ExplorerMount::Auxiliary(slot) => {
                *explorer = Some(ExplorerRecord::Auxiliary(
                    project.clone(),
                    slot,
                    ui.available_rect_before_wrap(),
                ));
                ui.label("test-only auxiliary explorer");
                ui.allocate_space(ui.available_size());
            }
        }
    }
    fn paint_deferred_explorer(&mut self, _: &mut Option<ExplorerRecord>) {
        self.deferred_explorers += 1;
        if self.is_deferred_explorer_panicking {
            panic!("synthetic deferred explorer paint panic");
        }
    }
    fn finish_explorer(
        &mut self,
        _: &egui::Context,
        _: &ProjectId,
        _: ExplorerMount<'_>,
        explorer: Option<ExplorerRecord>,
    ) {
        match explorer {
            Some(ExplorerRecord::Slot(project, slot, rect)) => {
                self.explorers.push((project, slot));
                self.explorer_rects.push(rect);
            }
            Some(ExplorerRecord::Auxiliary(project, slot, rect)) => {
                self.auxiliary_explorers.push((project, slot, rect))
            }
            None => {}
        }
    }
    fn discard_explorer(
        &mut self,
        _: &ProjectId,
        mount: ExplorerMount<'_>,
        _: Option<ExplorerRecord>,
    ) {
        self.explorer_discards.push(format!("{mount:?}"));
    }
}

impl GitSurfaces for Surfaces {
    fn title_branch_icon(&mut self, _: &Ui, rect: Rect, color: Color32) {
        self.title_branch_icons.push((rect, color));
    }
    fn branch(&self, _: &ProjectId) -> Option<String> {
        self.branch.map(str::to_owned)
    }
}

impl EditorSurfaces for Surfaces {
    fn problems_open(&self, slot: &ShellSlotId) -> bool {
        self.problems_open.contains(slot)
    }
    fn problems_panel(&mut self, ui: &mut Ui, _: &ProjectId, slot: &ShellSlotId) {
        self.problems
            .push((slot.clone(), ui.available_rect_before_wrap()));
        ui.label("test-only problems");
        if self.is_problems_panicking {
            panic!("synthetic problems panel panic");
        }
    }
    fn finish_editor_area(&mut self, _: &ProjectId, slot: Option<&ShellSlotId>) {
        self.editor_areas.push(("finish", slot.cloned()));
    }
    fn discard_editor_area(
        &mut self,
        _: &egui::Context,
        _: &ProjectId,
        slot: Option<&ShellSlotId>,
        _: &PaneNode,
    ) {
        self.editor_areas.push(("discard", slot.cloned()));
    }
    fn begin_editor_region(&mut self, _: &ProjectId, pane: &PaneId, area: EditorArea) {
        self.editor_regions
            .push(("begin", pane.clone(), area.instance));
        self.editor_area = Some(area);
    }
    fn tab_content(
        &mut self,
        ui: &mut Ui,
        project: &ProjectId,
        pane: &PaneId,
        tab: &Tab,
        _: &mut Vec<ShellIntent>,
    ) {
        self.panes
            .push((project.clone(), pane.clone(), tab.id.clone(), ui.max_rect()));
        if self.is_tab_content_panicking {
            panic!("synthetic tab content panic");
        }
        match self.editor_area.filter(|_| self.is_editor_bounded) {
            Some(area) => {
                let rect = ui.max_rect();
                taide_native_ui::error_boundary::show_instance(
                    ui,
                    rect,
                    (Region::EditorArea, area.instance),
                    area.colors,
                    &str::to_owned,
                    |ui| ui.label(&tab.title),
                );
            }
            None => {
                ui.label(&tab.title);
            }
        }
    }
    fn finish_editor_region(&mut self, _: &ProjectId, pane: &PaneId) {
        let area = self.editor_area.take().expect("begun editor region");
        self.editor_regions
            .push(("finish", pane.clone(), area.instance));
    }
    fn discard_editor_region(&mut self, _: &ProjectId, pane: &PaneId) {
        let area = self.editor_area.take().expect("begun editor region");
        self.editor_regions
            .push(("discard", pane.clone(), area.instance));
    }
    fn tab_icon(
        &mut self,
        _: &Ui,
        rect: Rect,
        tab: &Tab,
        agent_color: Option<Color32>,
        title_color: Color32,
    ) {
        self.tab_icons.push((tab.id.clone(), rect, title_color));
        self.agent_tab_icons.push((tab.id.clone(), agent_color));
    }
}

impl PreviewSurfaces for Surfaces {
    fn can_reopen_with(&self, path: &str) -> bool {
        self.reopen_with_extension
            .is_some_and(|extension| path.ends_with(extension))
    }
}

impl TerminalAgentSurfaces for Surfaces {
    fn project_agents(&self, project: &ProjectId) -> Vec<DetectedAgent> {
        self.agents.get(project).cloned().unwrap_or_default()
    }
    fn is_agent_status_badge_enabled(&self) -> bool {
        !self.is_badge_disabled
    }
}

fn shell(scope: WindowScope) -> NativeShell {
    NativeShell {
        scope,
        colors: ShellColors {
            background: COLOR,
            foreground: COLOR,
            sidebar: COLOR,
            explorer: COLOR,
            muted: COLOR,
            section_header: COLOR,
            border: COLOR,
            focus_border: COLOR,
            tab_border: COLOR,
            tab_bar: COLOR,
            active_tab: COLOR,
            inactive_tab: COLOR,
            active_indicator: COLOR,
            active_tab_foreground: TAB_ACTIVE_TEXT,
            inactive_tab_foreground: TAB_INACTIVE_TEXT,
            preview_tab_foreground: TAB_PREVIEW_TEXT,
            dirty_dot: TAB_DIRTY_DOT,
            list_hover: LIST_HOVER,
            editor_background: COLOR,
            editor_foreground: COLOR,
            drop_target: DROP_TARGET,
            rail: RailColors {
                item_hover: RAIL_HOVER,
                item_active: RAIL_ACTIVE,
                accent: RAIL_ACCENT,
                agent_working: AGENT_WORKING,
                agent_awaiting: AGENT_AWAITING,
                agent_idle: AGENT_IDLE,
                agent_unknown: AGENT_UNKNOWN,
                lanes: std::array::from_fn(|lane| Color32::from_rgb(LANE_RED, lane as u8, 0)),
            },
        },
        has_title_bar: true,
    }
}

fn frame(
    context: &egui::Context,
    shell: &NativeShell,
    snapshot: &ShellSnapshot,
    time: f64,
    events: Vec<egui::Event>,
) -> (Surfaces, egui::FullOutput) {
    let mut surfaces = Surfaces::default();
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(
            pos2(0.0, 0.0),
            vec2(WINDOW_SIZE[0], WINDOW_SIZE[1]),
        )),
        time: Some(time),
        events,
        ..Default::default()
    };
    let mut output = context.run_ui(input, |ui| {
        shell.show(ui, snapshot, &mut surfaces);
    });
    output.textures_delta.clear();
    (surfaces, output)
}

fn render(shell: &NativeShell, snapshot: &ShellSnapshot) -> Surfaces {
    frame(&egui::Context::default(), shell, snapshot, 0.0, Vec::new()).0
}

fn rendered_texts(shell: &NativeShell, snapshot: &ShellSnapshot) -> (Surfaces, Vec<String>) {
    let (surfaces, output) = frame(&egui::Context::default(), shell, snapshot, 0.0, Vec::new());
    let texts = output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
            _ => None,
        })
        .collect();
    (surfaces, texts)
}

fn surface_layout() -> ProjectLayout {
    let mut layout = taide_layout::service::default_layout();
    let PaneNode::Leaf { tabs, active, .. } = &mut layout.root else {
        panic!("expected leaf")
    };
    *active = tabs
        .iter()
        .find(|tab| !matches!(tab.kind, TabKind::Welcome))
        .map(|tab| tab.id.clone());
    layout
}

fn rgb(hex: u32) -> Color32 {
    let [_, red, green, blue] = hex.to_be_bytes();
    Color32::from_rgb(red, green, blue)
}

fn fixture() -> ShellSnapshot {
    let projects = [ProjectId::new(), ProjectId::new()];
    let slots = [ShellSlotId::new(), ShellSlotId::new()];
    let tree = ShellSlotTree::Split {
        dir: SplitDir::Horizontal,
        children: projects
            .iter()
            .zip(&slots)
            .map(|(project, slot)| ShellSlotTree::Leaf {
                slot_id: slot.clone(),
                project_id: project.clone(),
            })
            .collect(),
        sizes: vec![50.0, 50.0],
    };
    ShellSnapshot {
        projects: projects
            .iter()
            .map(|id| ProjectRef {
                id: id.clone(),
                root: "/synthetic".into(),
                name: id.to_string(),
                display: ProjectDisplay::default(),
                root_missing: false,
            })
            .collect(),
        groups: Vec::new(),
        shell: SessionShellState {
            tree: Some(tree),
            focused: Some(slots[1].clone()),
            window_chrome: WindowChrome::default(),
        },
        layouts: projects
            .into_iter()
            .map(|project| (project, surface_layout()))
            .collect(),
        hide_status_in_zen: true,
        resizer_thickness: SPLIT_THICKNESS,
        welcome_on_empty_editor: true,
    }
}

#[test]
fn 실제_레이아웃_렌더는_두_프로젝트와_zen_보조창_범위를_분리한다() {
    let mut snapshot = fixture();
    let normal = render(&shell(WindowScope::Main), &snapshot);
    assert_eq!(normal.panes.len(), snapshot.projects.len());
    assert_eq!(normal.explorers.len(), snapshot.projects.len());
    for (project, slot) in &normal.explorers {
        assert_eq!(
            taide_native_ui::snapshot::slot_project(snapshot.shell.tree.as_ref().unwrap(), slot),
            Some(project)
        );
    }
    assert_eq!(
        normal.status_projects,
        vec![snapshot.focused_project().cloned()]
    );
    assert!(!normal.panes[0].3.intersects(normal.panes[1].3));
    let layout = snapshot.layouts.get_mut(&snapshot.projects[0].id).unwrap();
    let auxiliary = surface_layout();
    let expected_tab = match &auxiliary.root {
        PaneNode::Leaf { active, .. } => active.clone().unwrap(),
        _ => panic!("expected leaf"),
    };
    layout.auxiliary_windows.push(AuxWindowLayout {
        slot: AUX_SLOT,
        root: auxiliary.root,
        focused_pane: auxiliary.focused_pane,
    });
    snapshot.shell.window_chrome.zen = true;
    let zen = render(&shell(WindowScope::Main), &snapshot);
    assert_eq!(zen.panes.len(), 1);
    assert_eq!(&zen.panes[0].0, snapshot.focused_project().unwrap());
    assert!(zen.explorers.is_empty());
    assert!(zen.status_projects.is_empty());
    let auxiliary = render(
        &shell(WindowScope::Auxiliary {
            project: snapshot.projects[0].id.clone(),
            slot: AUX_SLOT,
        }),
        &snapshot,
    );
    assert_eq!(auxiliary.panes.len(), 1);
    assert_eq!(auxiliary.panes[0].2, expected_tab);
    assert!(auxiliary.explorers.is_empty());
    assert!(auxiliary.status_projects.is_empty());
}

#[test]
fn zen은_rail과_슬롯헤더와_탭바와_탐색기와_다른_슬롯을_숨겨_포커스_편집기가_본문을_채우고_상태바는_설정을_따른다()
 {
    let mut snapshot = fixture();
    let shell = shell(WindowScope::Main);
    let context = egui::Context::default();
    context.enable_accesskit();
    let rail_labels = ["sidebar.addProjectMenu", "sidebar.settingsAriaLabel"];

    let (normal, output) = frame(&context, &shell, &snapshot, 0.0, Vec::new());
    for label in rail_labels {
        assert_eq!(labeled_nodes(&output, label), 1, "{label}");
    }
    assert_eq!(labeled_nodes(&output, "shellSlot.close"), 2);
    assert_eq!(normal.panes.len(), 2);
    assert_eq!(normal.explorers.len(), 2);
    for (_, _, _, content) in &normal.panes {
        assert!(content.left() > PROJECT_RAIL_WIDTH);
        assert!(content.top() >= TITLE_HEIGHT + SLOT_HEADER_HEIGHT + TAB_HEIGHT);
    }

    snapshot.shell.window_chrome.zen = true;
    let body = Rect::from_min_max(
        pos2(0.0, TITLE_HEIGHT),
        pos2(WINDOW_SIZE[0], WINDOW_SIZE[1]),
    );
    let (zen, output) = frame(&context, &shell, &snapshot, FRAME_SECONDS, Vec::new());
    for label in rail_labels {
        assert_eq!(labeled_nodes(&output, label), 0, "{label}");
    }
    assert_eq!(labeled_nodes(&output, "shellSlot.close"), 0);
    assert!(zen.explorers.is_empty());
    assert!(zen.status_projects.is_empty());
    let [(project, _, _, content)] = zen.panes.as_slice() else {
        panic!("only the focused slot is shown: {:?}", zen.panes);
    };
    assert_eq!(Some(project), snapshot.focused_project());
    assert!(
        (content.min - body.min).length() <= PIXEL_SNAP_TOLERANCE
            && (content.max - body.max).length() <= PIXEL_SNAP_TOLERANCE,
        "{content:?} fills {body:?}"
    );

    snapshot.hide_status_in_zen = false;
    let (zen, _) = frame(&context, &shell, &snapshot, FRAME_SECONDS * 2.0, Vec::new());
    assert_eq!(
        zen.status_projects,
        vec![snapshot.focused_project().cloned()]
    );
    let [(_, _, _, content)] = zen.panes.as_slice() else {
        panic!("only the focused slot is shown");
    };
    assert!((content.bottom() - (body.bottom() - STATUS_HEIGHT)).abs() <= PIXEL_SNAP_TOLERANCE);
}

#[test]
fn 보조_창은_같은_프로젝트의_메인_슬롯이_problems를_열어도_problems와_상태바를_그리지_않는다() {
    let mut snapshot = fixture();
    let slot = snapshot.shell.focused.clone().unwrap();
    let project = snapshot.focused_project().unwrap().clone();
    let auxiliary = surface_layout();
    snapshot
        .layouts
        .get_mut(&project)
        .unwrap()
        .auxiliary_windows
        .push(AuxWindowLayout {
            slot: AUX_SLOT,
            root: auxiliary.root,
            focused_pane: auxiliary.focused_pane,
        });
    let draw = |scope: WindowScope| {
        let shell = shell(scope);
        let mut surfaces = Surfaces {
            problems_open: std::collections::HashSet::from([slot.clone()]),
            ..Default::default()
        };
        let mut output = egui::Context::default().run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    pos2(0.0, 0.0),
                    vec2(WINDOW_SIZE[0], WINDOW_SIZE[1]),
                )),
                ..Default::default()
            },
            |ui| {
                shell.show(ui, &snapshot, &mut surfaces);
            },
        );
        output.textures_delta.clear();
        let texts = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                _ => None,
            })
            .collect::<Vec<_>>();
        (surfaces, texts)
    };
    let (main, main_texts) = draw(WindowScope::Main);
    assert_eq!(main.problems.len(), 1);
    assert_eq!(main.problems[0].0, slot);
    assert_eq!(main.status_projects, vec![Some(project.clone())]);
    assert!(main_texts.iter().any(|text| text == "test-only status"));
    let (auxiliary, auxiliary_texts) = draw(WindowScope::Auxiliary {
        project,
        slot: AUX_SLOT,
    });
    assert_eq!(auxiliary.panes.len(), 1);
    assert!(auxiliary.problems.is_empty());
    assert!(auxiliary.status_projects.is_empty());
    assert!(
        !auxiliary_texts
            .iter()
            .any(|text| text == "test-only problems" || text == "test-only status")
    );
}

#[test]
fn problems_panel은_열린_슬롯의_편집기_영역만_분리한다() {
    let mut snapshot = fixture();
    snapshot.resizer_thickness = PROBLEMS_DIVIDER_THICKNESS;
    let slot = snapshot.shell.focused.clone().unwrap();
    let baseline = render(&shell(WindowScope::Main), &snapshot);
    let mut surfaces = Surfaces {
        problems_open: std::collections::HashSet::from([slot.clone()]),
        ..Default::default()
    };
    let context = egui::Context::default();
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                pos2(0.0, 0.0),
                vec2(WINDOW_SIZE[0], WINDOW_SIZE[1]),
            )),
            ..Default::default()
        },
        |ui| {
            shell(WindowScope::Main).show(ui, &snapshot, &mut surfaces);
        },
    );
    output.textures_delta.clear();
    assert_eq!(surfaces.problems.len(), 1);
    let (mounted, panel) = &surfaces.problems[0];
    assert_eq!(mounted, &slot);
    assert!(panel.height() >= 120.0 && panel.height() <= 220.0);
    let project = snapshot.focused_project().unwrap();
    let content = surfaces
        .panes
        .iter()
        .find(|pane| &pane.0 == project)
        .unwrap()
        .3;
    assert!(!content.intersects(*panel));
    assert!(content.bottom() <= panel.top());
    assert_eq!(panel.top() - content.bottom(), PROBLEMS_DIVIDER_THICKNESS);
    let unaffected = surfaces
        .panes
        .iter()
        .find(|pane| &pane.0 != project)
        .unwrap();
    assert_eq!(
        unaffected.3,
        baseline
            .panes
            .iter()
            .find(|pane| pane.0 == unaffected.0)
            .unwrap()
            .3
    );
    let divider = egui::Id::new(("problems-divider", &slot));
    let initial_height = panel.height();
    let extent = panel.height() + content.height() + taide_native_ui::shell::TAB_HEIGHT;
    context.memory_mut(|memory| memory.request_focus(divider));
    let run = |events: Vec<egui::Event>, size: [f32; 2], is_open: bool| {
        let mut surfaces = Surfaces::default();
        if is_open {
            surfaces.problems_open.insert(slot.clone());
        }
        let mut output = context.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(size[0], size[1]),
                )),
                events,
                ..Default::default()
            },
            |ui| {
                shell(WindowScope::Main).show(ui, &snapshot, &mut surfaces);
            },
        );
        output.textures_delta.clear();
        surfaces
    };
    let key = |key| {
        vec![egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }]
    };
    run(Vec::new(), WINDOW_SIZE, true);
    run(key(egui::Key::ArrowUp), WINDOW_SIZE, true);
    let resized = run(Vec::new(), WINDOW_SIZE, true);
    assert!(
        (resized.problems[0].1.height() - initial_height - extent * PROBLEMS_KEYBOARD_FRACTION)
            .abs()
            < GEOMETRY_EPSILON,
        "initial={initial_height}, resized={}, extent={extent}, focused={:?}",
        resized.problems[0].1.height(),
        context.memory(|memory| memory.focused())
    );
    run(key(egui::Key::End), WINDOW_SIZE, true);
    let minimum = run(Vec::new(), WINDOW_SIZE, true);
    assert!((minimum.problems[0].1.height() - PROBLEMS_MIN_HEIGHT).abs() < GEOMETRY_EPSILON);
    run(key(egui::Key::Home), WINDOW_SIZE, true);
    let maximum = run(Vec::new(), WINDOW_SIZE, true);
    assert!(
        (maximum.problems[0].1.height() - extent * PROBLEMS_MAX_FRACTION).abs() < GEOMETRY_EPSILON
    );
    run(Vec::new(), WINDOW_SIZE, true);
    let start = context.read_response(divider).unwrap().rect.center();
    let pointer = |position, pressed| {
        vec![
            egui::Event::PointerMoved(position),
            egui::Event::PointerButton {
                pos: position,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            },
        ]
    };
    run(pointer(start, true), WINDOW_SIZE, true);
    let moved = start + vec2(0.0, RESIZE_DELTA);
    run(vec![egui::Event::PointerMoved(moved)], WINDOW_SIZE, true);
    let dragged = run(pointer(moved, false), WINDOW_SIZE, true);
    assert!(
        (maximum.problems[0].1.height() - dragged.problems[0].1.height() - RESIZE_DELTA).abs()
            < GEOMETRY_EPSILON,
        "maximum={}, dragged={}, response={:?}",
        maximum.problems[0].1.height(),
        dragged.problems[0].1.height(),
        context.read_response(divider)
    );
    let closed = run(Vec::new(), WINDOW_SIZE, false);
    assert!(closed.problems.is_empty());
    let reopened = run(Vec::new(), WINDOW_SIZE, true);
    assert!((reopened.problems[0].1.height() - PROBLEMS_DEFAULT_HEIGHT).abs() < GEOMETRY_EPSILON);
}

#[test]
fn problems_낮은창은_원본의_상충_최소크기_flex배분과_고정_separator를_유지한다() {
    let mut snapshot = fixture();
    snapshot.resizer_thickness = PROBLEMS_DIVIDER_THICKNESS;
    let slot = snapshot.shell.focused.clone().unwrap();
    let divider = egui::Id::new(("problems-divider", &slot));
    let context = egui::Context::default();
    context.enable_accesskit();
    let run = |events, height| {
        let mut surfaces = Surfaces {
            problems_open: std::collections::HashSet::from([slot.clone()]),
            ..Default::default()
        };
        let mut output = context.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(WINDOW_SIZE[0], height),
                )),
                events,
                ..Default::default()
            },
            |ui| {
                shell(WindowScope::Main).show(ui, &snapshot, &mut surfaces);
            },
        );
        output.textures_delta.clear();
        let access = output.platform_output.accesskit_update.as_ref().unwrap();
        let node = access
            .nodes
            .iter()
            .find(|(id, _)| *id == divider.accesskit_id())
            .unwrap()
            .1
            .clone();
        let editor = access
            .nodes
            .iter()
            .find(|(id, _)| *id == node.controls()[0])
            .unwrap()
            .1
            .bounds()
            .unwrap();
        (surfaces.problems[0].1, editor, node)
    };
    for height in LOW_WINDOW_HEIGHTS {
        let (panel, editor, node) = run(Vec::new(), height);
        let extent = panel.bottom() - editor.y0 as f32 - PROBLEMS_DIVIDER_THICKNESS;
        let percent_total = taide_native_ui::split::PERCENT_TOTAL;
        let editor_weight = (1.0 - PROBLEMS_MAX_FRACTION) * percent_total;
        let panel_weight =
            ((PROBLEMS_MIN_HEIGHT / extent * percent_total * PANEL_PERCENT_PRECISION).round()
                / PANEL_PERCENT_PRECISION)
                .min(percent_total);
        assert!(panel_weight > PROBLEMS_MAX_FRACTION * percent_total);
        let expected = extent * panel_weight / (editor_weight + panel_weight);
        assert!(
            (panel.height() - expected).abs() < GEOMETRY_EPSILON,
            "extent={extent}, actual={}, expected={expected}",
            panel.height()
        );
        assert!(
            (editor.y1 as f32 - editor.y0 as f32 + panel.height() - extent).abs()
                < GEOMETRY_EPSILON
        );
        for value in [
            node.numeric_value(),
            node.min_numeric_value(),
            node.max_numeric_value(),
        ] {
            assert!((value.unwrap() as f32 - editor_weight).abs() < GEOMETRY_EPSILON);
        }
        context.memory_mut(|memory| memory.request_focus(divider));
        run(Vec::new(), height);
        for key in [
            egui::Key::ArrowUp,
            egui::Key::ArrowDown,
            egui::Key::Home,
            egui::Key::End,
        ] {
            run(
                vec![egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                }],
                height,
            );
            let (unchanged, _, _) = run(
                vec![egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed: false,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                }],
                height,
            );
            assert!((unchanged.height() - expected).abs() < GEOMETRY_EPSILON);
        }
    }
    let (restored, editor, _) = run(Vec::new(), WINDOW_SIZE[1]);
    let extent = restored.bottom() - editor.y0 as f32 - PROBLEMS_DIVIDER_THICKNESS;
    assert!((restored.height() - extent * PROBLEMS_MAX_FRACTION).abs() < GEOMETRY_EPSILON);
}

#[test]
fn problems_separator는_실제_editor를_제어하고_창_resize와_f6_그룹포커스를_보존한다() {
    let mut snapshot = fixture();
    snapshot.resizer_thickness = PROBLEMS_DIVIDER_THICKNESS;
    let slot = snapshot.shell.focused.clone().unwrap();
    let project = snapshot.focused_project().unwrap();
    let divider = egui::Id::new(("problems-divider", &slot));
    let context = egui::Context::default();
    context.enable_accesskit();
    let run = |events, height| {
        let mut surfaces = Surfaces {
            problems_open: std::collections::HashSet::from([slot.clone()]),
            ..Default::default()
        };
        let mut output = context.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(WINDOW_SIZE[0], height),
                )),
                events,
                ..Default::default()
            },
            |ui| {
                shell(WindowScope::Main).show(ui, &snapshot, &mut surfaces);
            },
        );
        output.textures_delta.clear();
        (surfaces, output)
    };
    let (initial, output) = run(Vec::new(), WINDOW_SIZE[1]);
    let access = output.platform_output.accesskit_update.as_ref().unwrap();
    let node = access
        .nodes
        .iter()
        .find(|(id, _)| *id == divider.accesskit_id())
        .unwrap()
        .1
        .clone();
    assert_eq!(node.role(), egui::accesskit::Role::Splitter);
    assert_eq!(node.controls().len(), 1);
    let controlled = access
        .nodes
        .iter()
        .find(|(id, _)| *id == node.controls()[0])
        .unwrap()
        .1
        .clone();
    assert_eq!(controlled.role(), egui::accesskit::Role::Group);
    let content = initial
        .panes
        .iter()
        .find(|pane| &pane.0 == project)
        .unwrap()
        .3;
    let bounds = controlled.bounds().unwrap();
    assert!((bounds.x0 as f32 - content.left()).abs() < GEOMETRY_EPSILON);
    assert!((bounds.y1 as f32 - content.bottom()).abs() < GEOMETRY_EPSILON);
    assert!(!controlled.children().is_empty());
    let extent =
        content.height() + taide_native_ui::shell::TAB_HEIGHT + initial.problems[0].1.height();
    let fraction = initial.problems[0].1.height() / extent;
    let (resized, _) = run(Vec::new(), RESIZED_WINDOW_HEIGHT);
    let content = resized
        .panes
        .iter()
        .find(|pane| &pane.0 == project)
        .unwrap()
        .3;
    let resized_extent =
        content.height() + taide_native_ui::shell::TAB_HEIGHT + resized.problems[0].1.height();
    assert!((resized.problems[0].1.height() - fraction * resized_extent).abs() < GEOMETRY_EPSILON);
    context.memory_mut(|memory| memory.request_focus(divider));
    run(Vec::new(), RESIZED_WINDOW_HEIGHT);
    for modifiers in [egui::Modifiers::NONE, egui::Modifiers::SHIFT] {
        run(
            vec![egui::Event::Key {
                key: egui::Key::F6,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            }],
            RESIZED_WINDOW_HEIGHT,
        );
        assert_eq!(context.memory(|memory| memory.focused()), Some(divider));
        assert!(!context.input(|input| input.key_pressed(egui::Key::F6)));
        run(
            vec![egui::Event::Key {
                key: egui::Key::F6,
                physical_key: None,
                pressed: false,
                repeat: false,
                modifiers,
            }],
            RESIZED_WINDOW_HEIGHT,
        );
    }
}

#[test]
fn 분할_좌표와_resize는_퍼센트_보존과_최소크기를_유지한다() {
    let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(WINDOW_SIZE[0], WINDOW_SIZE[1]));
    assert_eq!(normalized_sizes(&[f32::NAN], 2), vec![50.0, 50.0]);
    for dir in [SplitDir::Horizontal, SplitDir::Vertical] {
        let regions = child_rects(rect, dir, &[25.0, 75.0], SPLIT_THICKNESS);
        assert_eq!(regions.len(), 2);
        assert!(rect.contains_rect(regions[0]));
        assert!(rect.contains_rect(regions[1]));
        assert!(!regions[0].intersects(regions[1]));
    }
    let resized = resized_layout(&[50.0, 50.0], 0, RESIZE_DELTA, WINDOW_SIZE[0]).unwrap();
    assert_eq!(resized.iter().sum::<f32>(), 100.0);
    let clamped = resized_layout(&resized, 0, -WINDOW_SIZE[0], WINDOW_SIZE[0]).unwrap();
    assert_eq!(clamped[0] / 100.0 * WINDOW_SIZE[0], MIN_PANE_SIZE);
    assert!(resized_layout(&resized, 1, RESIZE_DELTA, WINDOW_SIZE[0]).is_none());
}

struct CssVariables {
    theme: &'static str,
    is_dark: bool,
    background: u32,
    foreground: u32,
    border: u32,
    ring: u32,
    secondary: u32,
    secondary_foreground: u32,
    button_hover: u32,
    input_background: u32,
    input_border: u32,
    list_active: u32,
    accent_foreground: u32,
    app_accent: u32,
    muted_foreground: u32,
    destructive: u32,
    warning: u32,
    menu_background: u32,
    menu_border: u32,
    menu_item_hover: u32,
    shadow_alpha: u8,
}

const BUILTIN_CSS_VARIABLES: [CssVariables; 2] = [
    CssVariables {
        theme: "taide-dark",
        is_dark: true,
        background: 0x1e1e2e,
        foreground: 0xcdd6f4,
        border: 0x313244,
        ring: 0x89b4fa,
        secondary: 0x313244,
        secondary_foreground: 0xcdd6f4,
        button_hover: 0x45475a,
        input_background: 0x1e1e2e,
        input_border: 0x313244,
        list_active: 0x45475a,
        accent_foreground: 0xcdd6f4,
        app_accent: 0x89b4fa,
        muted_foreground: 0xa6adc8,
        destructive: 0xf38ba8,
        warning: 0xf9e2af,
        menu_background: 0x181825,
        menu_border: 0x313244,
        menu_item_hover: 0x45475a,
        shadow_alpha: 0x66,
    },
    CssVariables {
        theme: "taide-light",
        is_dark: false,
        background: 0xeff1f5,
        foreground: 0x4c4f69,
        border: 0xccd0da,
        ring: 0x1e66f5,
        secondary: 0xccd0da,
        secondary_foreground: 0x4c4f69,
        button_hover: 0xbcc0cc,
        input_background: 0xeff1f5,
        input_border: 0xccd0da,
        list_active: 0xbcc0cc,
        accent_foreground: 0x4c4f69,
        app_accent: 0x1e66f5,
        muted_foreground: 0x6c6f85,
        destructive: 0xd20f39,
        warning: 0xba7718,
        menu_background: 0xe6e9ef,
        menu_border: 0xccd0da,
        menu_item_hover: 0xbcc0cc,
        shadow_alpha: 0x26,
    },
];

#[test]
fn 테마_토큰은_원본_css변수의_egui_visuals로_변환되어_두_테마_슬롯에_적용된다() {
    let state = AppState::new(AppPaths::new(
        std::env::temp_dir().join(format!("taide-native-visuals-{}", ProjectId::new())),
    ));
    for css in BUILTIN_CSS_VARIABLES {
        let theme = theme_actions::theme_get(&state, css.theme.into()).unwrap();
        let converted = visuals(&theme).unwrap();
        let shadow = Color32::from_rgba_unmultiplied(0, 0, 0, css.shadow_alpha);
        assert_eq!(converted.dark_mode, css.is_dark);
        assert_eq!(converted.panel_fill, rgb(css.background));
        assert_eq!(converted.text_color(), rgb(css.foreground));
        assert_eq!(
            converted.widgets.noninteractive.bg_stroke,
            Stroke::new(CSS_BORDER_WIDTH, rgb(css.border))
        );
        assert_eq!(converted.widgets.inactive.weak_bg_fill, rgb(css.secondary));
        assert_eq!(converted.widgets.inactive.bg_fill, rgb(css.secondary));
        assert_eq!(
            converted.widgets.inactive.bg_stroke,
            Stroke::new(CSS_BORDER_WIDTH, rgb(css.input_border))
        );
        assert_eq!(
            converted.widgets.hovered.weak_bg_fill,
            rgb(css.button_hover)
        );
        assert_eq!(
            converted.widgets.active.bg_stroke,
            Stroke::new(CSS_BORDER_WIDTH, rgb(css.ring))
        );
        for widget in [
            converted.widgets.inactive,
            converted.widgets.hovered,
            converted.widgets.active,
        ] {
            assert_eq!(widget.text_color(), rgb(css.secondary_foreground));
            assert_eq!(widget.corner_radius, CornerRadius::same(CSS_RADIUS_MEDIUM));
        }
        assert_eq!(
            converted.widgets.open.weak_bg_fill,
            rgb(css.menu_item_hover)
        );
        assert_eq!(converted.text_edit_bg_color(), rgb(css.input_background));
        assert_eq!(converted.text_cursor.stroke.color, rgb(css.foreground));
        assert_eq!(converted.selection.bg_fill, rgb(css.list_active));
        assert_eq!(
            converted.selection.stroke,
            Stroke::new(CSS_BORDER_WIDTH, rgb(css.accent_foreground))
        );
        assert_eq!(converted.hyperlink_color, rgb(css.app_accent));
        assert_eq!(converted.weak_text_color(), rgb(css.muted_foreground));
        assert_eq!(converted.error_fg_color, rgb(css.destructive));
        assert_eq!(converted.warn_fg_color, rgb(css.warning));
        assert_eq!(converted.window_fill, rgb(css.menu_background));
        assert_eq!(
            converted.window_stroke,
            Stroke::new(CSS_BORDER_WIDTH, rgb(css.menu_border))
        );
        assert_eq!(
            converted.menu_corner_radius,
            CornerRadius::same(CSS_RADIUS_MEDIUM)
        );
        assert_eq!(
            converted.window_corner_radius,
            CornerRadius::same(CSS_RADIUS_LARGE)
        );
        assert_eq!(
            converted.popup_shadow,
            css_shadow(CSS_SHADOW_OVERLAY.0, CSS_SHADOW_OVERLAY.1, shadow)
        );
        assert_eq!(
            converted.window_shadow,
            css_shadow(
                CSS_SHADOW_OVERLAY_LARGE.0,
                CSS_SHADOW_OVERLAY_LARGE.1,
                shadow
            )
        );
        let context = egui::Context::default();
        apply_visuals(&context, &converted);
        for slot in [egui::Theme::Dark, egui::Theme::Light] {
            assert_eq!(context.style_of(slot).visuals, converted);
        }
        let mut incomplete = theme;
        incomplete.colors.remove("menu.background");
        assert!(visuals(&incomplete).is_err());
    }
}

#[test]
fn 프로젝트_rail_구역은_열린_순서와_마지막_그룹_소속으로_한번씩만_배치한다() {
    let mut snapshot = fixture();
    let template = snapshot.projects[0].clone();
    snapshot.projects.push(ProjectRef {
        id: ProjectId::new(),
        ..template
    });
    let ids: Vec<_> = snapshot
        .projects
        .iter()
        .map(|project| project.id.clone())
        .collect();
    let group = |members: Vec<ProjectId>| ProjectGroup {
        id: ProjectGroupId::new(),
        name: String::new(),
        color: None,
        members,
        collapsed: false,
    };
    snapshot.groups = vec![
        group(vec![ids[2].clone(), ids[0].clone(), ProjectId::new()]),
        group(vec![ids[0].clone()]),
    ];
    let rail = project_group_sections(&snapshot.projects, &snapshot.groups);
    let member_ids = |index: usize| -> Vec<&ProjectId> {
        rail.sections[index]
            .1
            .iter()
            .map(|project| &project.id)
            .collect()
    };
    assert_eq!(rail.sections.len(), snapshot.groups.len());
    assert_eq!(rail.sections[0].0.id, snapshot.groups[0].id);
    assert_eq!(member_ids(0), [&ids[2]]);
    assert_eq!(member_ids(1), [&ids[0]]);
    assert_eq!(
        rail.ungrouped
            .iter()
            .map(|project| &project.id)
            .collect::<Vec<_>>(),
        [&ids[1]]
    );
    snapshot.groups.reverse();
    let rail = project_group_sections(&snapshot.projects, &snapshot.groups);
    assert!(rail.sections[0].1.is_empty());
    assert_eq!(
        rail.sections[1]
            .1
            .iter()
            .map(|project| &project.id)
            .collect::<Vec<_>>(),
        [&ids[0], &ids[2]]
    );
}

#[test]
fn 빈_pane과_welcome_탭은_설정과_창_범위에_따라_welcome과_파일없음_안내로_나뉜다() {
    let count = |texts: &[String], key: &str| texts.iter().filter(|text| *text == key).count();
    let mut snapshot = fixture();
    let project = snapshot.projects[0].id.clone();
    let mut welcome_tab = snapshot.clone();
    for layout in snapshot.layouts.values_mut() {
        let PaneNode::Leaf { tabs, active, .. } = &mut layout.root else {
            panic!("expected leaf")
        };
        tabs.clear();
        *active = None;
    }
    let (surfaces, texts) = rendered_texts(&shell(WindowScope::Main), &snapshot);
    assert!(surfaces.panes.is_empty());
    assert_eq!(count(&texts, "app.openFolderHint"), snapshot.projects.len());
    assert_eq!(count(&texts, "editor.noFileOpen"), 0);
    snapshot.welcome_on_empty_editor = false;
    let (surfaces, texts) = rendered_texts(&shell(WindowScope::Main), &snapshot);
    assert!(surfaces.panes.is_empty());
    assert_eq!(count(&texts, "app.openFolderHint"), 0);
    assert_eq!(count(&texts, "editor.noFileOpen"), snapshot.projects.len());
    welcome_tab.welcome_on_empty_editor = false;
    for layout in welcome_tab.layouts.values_mut() {
        *layout = taide_layout::service::default_layout();
    }
    let (surfaces, texts) = rendered_texts(&shell(WindowScope::Main), &welcome_tab);
    assert!(surfaces.panes.is_empty());
    assert_eq!(
        count(&texts, "app.openFolderHint"),
        welcome_tab.projects.len()
    );
    snapshot.welcome_on_empty_editor = true;
    let empty = snapshot.layouts[&project].clone();
    snapshot
        .layouts
        .get_mut(&project)
        .unwrap()
        .auxiliary_windows
        .push(AuxWindowLayout {
            slot: AUX_SLOT,
            root: empty.root,
            focused_pane: empty.focused_pane,
        });
    let (_, texts) = rendered_texts(
        &shell(WindowScope::Auxiliary {
            project,
            slot: AUX_SLOT,
        }),
        &snapshot,
    );
    assert_eq!(count(&texts, "app.openFolderHint"), 0);
    assert_eq!(count(&texts, "editor.noFileOpen"), 1);
}

#[test]
fn 타이틀바는_mac_전용_drag_region이고_없으면_본문이_창_위에서_시작한다() {
    let snapshot = fixture();
    let titled = shell(WindowScope::Main);
    let plain = NativeShell {
        has_title_bar: false,
        ..shell(WindowScope::Main)
    };
    let with_title = render(&titled, &snapshot);
    let without_title = render(&plain, &snapshot);
    for (project, _, _, rect) in &with_title.panes {
        let other = without_title
            .panes
            .iter()
            .find(|pane| &pane.0 == project)
            .unwrap()
            .3;
        assert_eq!(rect.top() - other.top(), TITLE_HEIGHT);
    }
    let position = pos2(WINDOW_SIZE[0] / 2.0, TITLE_HEIGHT / 2.0);
    let button = |pressed| egui::Event::PointerButton {
        pos: position,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    let starts_drag = |output: &egui::FullOutput| {
        output
            .viewport_output
            .values()
            .flat_map(|viewport| &viewport.commands)
            .any(|command| matches!(command, egui::ViewportCommand::StartDrag))
    };
    let drag = |shell: &NativeShell| {
        let context = egui::Context::default();
        frame(&context, shell, &snapshot, 0.0, Vec::new());
        let (_, pressed) = frame(
            &context,
            shell,
            &snapshot,
            CLICK_INTERVAL_SECONDS,
            vec![egui::Event::PointerMoved(position), button(true)],
        );
        let (_, dragged) = frame(
            &context,
            shell,
            &snapshot,
            CLICK_INTERVAL_SECONDS * 2.0,
            vec![egui::Event::PointerMoved(
                position + vec2(DRAG_DISTANCE, 0.0),
            )],
        );
        (starts_drag(&pressed), starts_drag(&dragged))
    };
    assert_eq!(drag(&titled), (false, true));
    assert_eq!(drag(&plain), (false, false));
    let context = egui::Context::default();
    frame(&context, &titled, &snapshot, 0.0, Vec::new());
    let mut is_maximize_requested = false;
    for (step, pressed) in [true, false, true, false].into_iter().enumerate() {
        let (_, output) = frame(
            &context,
            &titled,
            &snapshot,
            CLICK_INTERVAL_SECONDS * (step + 1) as f64,
            vec![egui::Event::PointerMoved(position), button(pressed)],
        );
        assert!(!starts_drag(&output));
        is_maximize_requested |= output
            .viewport_output
            .values()
            .flat_map(|viewport| &viewport.commands)
            .any(|command| matches!(command, egui::ViewportCommand::Maximized(true)));
    }
    assert!(is_maximize_requested);
}

#[test]
fn 탭바는_세로_휠을_가로_스크롤로_바꾼다() {
    let mut snapshot = fixture();
    let project = snapshot.focused_project().unwrap().clone();
    let layout = snapshot.layouts.get_mut(&project).unwrap();
    let PaneNode::Leaf { tabs, active, .. } = &mut layout.root else {
        panic!("expected leaf")
    };
    *tabs = (0..OVERFLOWING_TAB_COUNT)
        .map(|index| Tab {
            id: TabId::new(),
            kind: TabKind::Settings,
            title: format!("synthetic-tab-{index}"),
            pinned: false,
            preview: false,
            dirty: false,
            view_state: None,
        })
        .collect();
    *active = tabs.first().map(|tab| tab.id.clone());
    let first_title = tabs[0].title.clone();
    let shell = shell(WindowScope::Main);
    let context = egui::Context::default();
    context.enable_accesskit();
    let tab_left = |output: &egui::FullOutput| {
        output
            .platform_output
            .accesskit_update
            .as_ref()
            .unwrap()
            .nodes
            .iter()
            .find(|(_, node)| node.label() == Some(first_title.as_str()))
            .and_then(|(_, node)| node.bounds())
            .unwrap()
            .x0
    };
    let (surfaces, output) = frame(&context, &shell, &snapshot, 0.0, Vec::new());
    let before = tab_left(&output);
    let content = surfaces
        .panes
        .iter()
        .find(|pane| pane.0 == project)
        .unwrap()
        .3;
    let hover = pos2(
        content.center().x,
        content.top() - taide_native_ui::shell::TAB_HEIGHT / 2.0,
    );
    let mut output = frame(
        &context,
        &shell,
        &snapshot,
        FRAME_SECONDS,
        vec![
            egui::Event::PointerMoved(hover),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: vec2(0.0, WHEEL_DELTA),
                phase: egui::TouchPhase::Move,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    )
    .1;
    for step in 2..WHEEL_SETTLE_FRAMES {
        output = frame(
            &context,
            &shell,
            &snapshot,
            FRAME_SECONDS * step as f64,
            Vec::new(),
        )
        .1;
    }
    assert!(tab_left(&output) < before);
    const TRACK_THICKNESS: f32 = 3.0;
    const TOLERANCE: f32 = 0.5;
    let tracks = taide_native_ui::ui_scroll::inspection_tracks(&context, &output.shapes);
    let [(track, thumb)] = tracks.as_slice() else {
        panic!("one overlay track with its thumb: {tracks:?}");
    };
    assert!((track.height() - TRACK_THICKNESS).abs() < TOLERANCE);
    assert!((track.bottom() - content.top()).abs() < TOLERANCE);
    assert!((track.left() - content.left()).abs() < TOLERANCE);
    assert!(
        (track.right() - content.right()).abs() < TOLERANCE,
        "the track also spans the add menu: {track:?} {content:?}"
    );
    assert!((thumb.height() - TRACK_THICKNESS).abs() < TOLERANCE && thumb.left() > track.left());
}

#[test]
fn 탭은_제목_앞에_14px_아이콘_칸을_두고_6px_뒤에_제목을_그린다() {
    let mut snapshot = fixture();
    let project = snapshot.focused_project().unwrap().clone();
    let layout = snapshot.layouts.get_mut(&project).unwrap();
    let PaneNode::Leaf { tabs, active, .. } = &mut layout.root else {
        panic!("expected leaf")
    };
    *tabs = ["synthetic-first", "synthetic-second"]
        .into_iter()
        .map(|title| Tab {
            id: TabId::new(),
            kind: TabKind::Settings,
            title: title.into(),
            pinned: false,
            preview: false,
            dirty: false,
            view_state: None,
        })
        .collect();
    *active = tabs.first().map(|tab| tab.id.clone());
    let tabs = tabs.clone();
    let (surfaces, output) = frame(
        &egui::Context::default(),
        &shell(WindowScope::Main),
        &snapshot,
        0.0,
        Vec::new(),
    );
    let content = surfaces
        .panes
        .iter()
        .find(|pane| pane.0 == project)
        .unwrap()
        .3;
    let bar_top = content.top() - taide_native_ui::shell::TAB_HEIGHT;
    let title = |tab: &Tab| {
        output
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text)
                    if text.galley.text() == tab.title
                        && (bar_top..content.top()).contains(&text.pos.y) =>
                {
                    Some((
                        Rect::from_min_size(text.pos, text.galley.size()),
                        glyph_color(text),
                    ))
                }
                _ => None,
            })
            .unwrap()
    };
    let icons = tabs
        .iter()
        .map(|tab| {
            let recorded = surfaces
                .tab_icons
                .iter()
                .filter(|(id, _, _)| id == &tab.id)
                .collect::<Vec<_>>();
            assert_eq!(recorded.len(), 1, "{}", tab.title);
            (recorded[0].1, recorded[0].2)
        })
        .collect::<Vec<_>>();
    for (tab, (icon, icon_color)) in tabs.iter().zip(&icons) {
        let (title, title_color) = title(tab);
        assert_eq!(icon.size(), vec2(TAB_ICON_SIDE, TAB_ICON_SIDE));
        assert_eq!(
            icon.min,
            icon.min.round(),
            "{}: 아이콘은 픽셀 격자에 맞춰 그린다",
            tab.title
        );
        assert!(
            (title.left() - icon.right() - TAB_ICON_GAP).abs() <= PIXEL_SNAP_TOLERANCE,
            "{}: {icon:?} {title:?}",
            tab.title
        );
        assert!(
            (title.center().y - icon.center().y).abs() <= PIXEL_SNAP_TOLERANCE,
            "{}: {icon:?} {title:?}",
            tab.title
        );
        assert!(icon.top() >= bar_top && icon.bottom() <= content.top());
        assert_eq!(
            *icon_color, title_color,
            "{}: 종류 색이 없는 아이콘은 제목 글자색을 따른다",
            tab.title
        );
    }
    assert_ne!(
        icons[0].1, icons[1].1,
        "활성 탭과 비활성 탭의 제목 글자색이 다르다"
    );
    assert!(
        (icons[0].0.left() - content.left() - ORIGINAL_TAB_PADDING_X_PX).abs()
            <= PIXEL_SNAP_TOLERANCE,
        "the first icon sits after the tab's px-3: {icons:?} {content:?}"
    );
    assert!(icons[1].0.left() - icons[0].0.left() >= taide_native_ui::shell::TAB_MIN_WIDTH);
}

#[test]
fn 탭은_원본처럼_좌우_12px_여백을_두고_닫기_버튼을_제목_6px_뒤에_붙이며_탭_사이에는_1px_경계선만_둔다()
 {
    let titles = [
        "q",
        "synthetic-second",
        &"synthetic-long-title-".repeat(LONG_TITLE_REPEAT),
    ];
    let tabs: Vec<Tab> = titles
        .iter()
        .map(|title| synthetic_tab(title, TabKind::Settings))
        .collect();
    let (snapshot, project, _) = single_slot_snapshot(tabs.clone());
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut time = 0.0;
    let (surfaces, _, output) = (0..PANEL_SETTLE_FRAMES)
        .map(|_| {
            time += FRAME_SECONDS;
            rail_frame(&context, &snapshot, Surfaces::default(), time, Vec::new())
        })
        .last()
        .unwrap();
    let content = surfaces
        .panes
        .iter()
        .find(|pane| pane.0 == project)
        .unwrap()
        .3;
    let bar = content.top() - taide_native_ui::shell::TAB_HEIGHT..=content.top();
    let icon = |tab: &Tab| {
        surfaces
            .tab_icons
            .iter()
            .find(|(id, ..)| id == &tab.id)
            .unwrap()
            .1
    };
    let close = |tab: &Tab| {
        access_node(&output, &trailing_label("tab.closeAriaLabel", &tab.title))
            .unwrap()
            .0
    };
    let borders: Vec<f32> = flat_shapes(&output)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::LineSegment { points, .. }
                if points[0].x == points[1].x
                    && bar.contains(&points[0].y.min(points[1].y))
                    && bar.contains(&points[0].y.max(points[1].y))
                    && (points[0].y - points[1].y).abs()
                        >= taide_native_ui::shell::TAB_HEIGHT - CSS_BORDER_WIDTH =>
            {
                Some(points[0].x)
            }
            _ => None,
        })
        .collect();
    let starts: Vec<f32> = tabs
        .iter()
        .map(|tab| icon(tab).left() - ORIGINAL_TAB_PADDING_X_PX)
        .collect();
    assert!(
        (starts[0] - content.left()).abs() <= PIXEL_SNAP_TOLERANCE,
        "{starts:?}"
    );
    for (index, tab) in tabs.iter().enumerate() {
        let end = starts
            .get(index + 1)
            .copied()
            .unwrap_or_else(|| close(tab).right() + ORIGINAL_TAB_PADDING_X_PX + CSS_BORDER_WIDTH);
        let blank = end - close(tab).right() - ORIGINAL_TAB_PADDING_X_PX - CSS_BORDER_WIDTH;
        assert_eq!(
            blank > PIXEL_SNAP_TOLERANCE,
            index == 0,
            "{}: only min-w-24 leaves room between the close button and px-3: {:?} {end}",
            tab.title,
            close(tab)
        );
        assert!(
            blank >= -PIXEL_SNAP_TOLERANCE,
            "{}: the close button keeps px-3 and the border-r before the next tab: {blank}",
            tab.title
        );
        assert!(
            borders
                .iter()
                .any(|x| (x - (end - CSS_BORDER_WIDTH / 2.0)).abs() <= PIXEL_SNAP_TOLERANCE),
            "{}: one border-r line at the tab's right edge: {borders:?} {end}",
            tab.title
        );
        let width = end - starts[index];
        assert!(
            (taide_native_ui::shell::TAB_MIN_WIDTH - PIXEL_SNAP_TOLERANCE
                ..=taide_native_ui::shell::TAB_MAX_WIDTH + PIXEL_SNAP_TOLERANCE)
                .contains(&width),
            "{}: {width}",
            tab.title
        );
    }
    let indicators: Vec<Rect> = flat_shapes(&output)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Rect(indicator)
                if (indicator.rect.height() - ORIGINAL_TAB_ACTIVE_INDICATOR_PX).abs()
                    <= PIXEL_SNAP_TOLERANCE
                    && (indicator.rect.top() - bar.start()).abs() <= PIXEL_SNAP_TOLERANCE =>
            {
                Some(indicator.rect)
            }
            _ => None,
        })
        .collect();
    let [indicator] = indicators.as_slice() else {
        panic!("one h-0.5 indicator on the active tab: {indicators:?}")
    };
    assert!(
        (indicator.left() - starts[0]).abs() <= PIXEL_SNAP_TOLERANCE
            && (indicator.right() - (starts[1] - CSS_BORDER_WIDTH)).abs() <= PIXEL_SNAP_TOLERANCE,
        "inset-x-0 spans the padding box up to the border-r: {indicator:?} {starts:?}"
    );
    assert!(
        (starts[1] - starts[0] - taide_native_ui::shell::TAB_MIN_WIDTH).abs()
            <= PIXEL_SNAP_TOLERANCE,
        "a short title keeps min-w-24: {starts:?}"
    );
    assert!(
        (starts[2] - starts[1] - taide_native_ui::shell::TAB_MIN_WIDTH).abs()
            > PIXEL_SNAP_TOLERANCE,
        "a longer title widens its tab: {starts:?}"
    );
    let title_right = |tab: &Tab| {
        output
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text)
                    if text.galley.text() == tab.title && bar.contains(&text.pos.y) =>
                {
                    Some(text.pos.x + text.galley.size().x)
                }
                _ => None,
            })
            .unwrap()
    };
    for tab in &tabs {
        assert!(
            (close(tab).left() - title_right(tab) - ORIGINAL_TAB_GAP_PX).abs()
                <= PIXEL_SNAP_TOLERANCE,
            "{}: gap-1.5 between the title and the close button",
            tab.title
        );
    }
}

#[test]
fn 미리보기_탭은_제목_더블클릭으로_고정되지_않고_원본처럼_탭_메뉴의_열어두기로만_고정된다() {
    let mut preview = synthetic_tab("preview.rs", TabKind::Settings);
    preview.preview = true;
    let id = preview.id.clone();
    let (snapshot, ..) =
        single_slot_snapshot(vec![synthetic_tab("active.rs", TabKind::Settings), preview]);
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut time = 0.0;
    let keeps = |intents: &[ShellIntent]| {
        intents
            .iter()
            .filter(|intent| {
                matches!(intent, ShellIntent::Mutate(ShellMutation::KeepTab(tab)) if tab == &id)
            })
            .count()
    };
    let (_, output) = menu_step(&context, &snapshot, &mut time, Vec::new());
    let title = tab_node(&output, "preview.rs").center();
    let (first, _) = menu_step(
        &context,
        &snapshot,
        &mut time,
        pointer(title, egui::PointerButton::Primary),
    );
    let (second, _) = menu_step(
        &context,
        &snapshot,
        &mut time,
        pointer(title, egui::PointerButton::Primary),
    );
    assert!(is_tab_activated(&first, &id), "{first:?}");
    assert!(is_tab_activated(&second, &id), "{second:?}");
    assert_eq!(
        keeps(&first) + keeps(&second),
        0,
        "tab-item.tsx has no double-click handler: {first:?} {second:?}"
    );
    menu_step(
        &context,
        &snapshot,
        &mut time,
        pointer(title, egui::PointerButton::Secondary),
    );
    let (_, output) = menu_step(&context, &snapshot, &mut time, Vec::new());
    let item = welcome_text_rect(&output, "tab.keepOpen").expect("tab.keepOpen");
    let (chosen, _) = menu_step(
        &context,
        &snapshot,
        &mut time,
        pointer(item.center(), egui::PointerButton::Primary),
    );
    assert_eq!(keeps(&chosen), 1, "{chosen:?}");
}

#[tokio::test]
async fn native_mutation은_기존_runtime의_revision_이벤트와_dirty_보호를_사용한다() {
    let dir = std::env::temp_dir().join(format!("taide-native-workbench-{}", ProjectId::new()));
    let state = AppState::new(AppPaths::new(dir.clone()));
    let project = ProjectId::new();
    let layout = taide_layout::service::default_layout();
    let PaneNode::Leaf { tabs, .. } = &layout.root else {
        panic!("expected leaf")
    };
    let target = tabs[1].id.clone();
    let pane = layout.focused_pane.clone();
    state.layouts.write().insert(project.clone(), layout);
    let sink = Sink::default();
    dispatch(&sink, &state, ShellMutation::ActivateTab(target.clone()))
        .await
        .unwrap();
    dispatch(
        &sink,
        &state,
        ShellMutation::PinTab {
            tab: target.clone(),
            pinned: true,
        },
    )
    .await
    .unwrap();
    dispatch(
        &sink,
        &state,
        ShellMutation::SetSidebarCollapsed {
            project: project.clone(),
            collapsed: true,
        },
    )
    .await
    .unwrap();
    let snapshot = ShellSnapshot::read(&state).await;
    let layout = &snapshot.layouts[&project];
    let tab = taide_native_ui::snapshot::active_tab(&layout.root, &pane).unwrap();
    assert_eq!(tab.id, target);
    assert!(tab.pinned);
    assert!(request_close_tab(tab).is_err());
    let mut dirty = tab.clone();
    dirty.pinned = false;
    dirty.dirty = true;
    assert!(
        matches!(request_close_tab(&dirty).unwrap(), ShellIntent::RequestCloseTab(id) if id == target)
    );
    assert!(layout.shell_view.sidebar_collapsed);
    assert!(layout.revision > 0);
    assert!(state.dirty_layouts.read().contains(&project));
    assert_eq!(sink.0.lock().unwrap().len(), 3);
    assert!(!dir.exists());
}

fn welcome_frame(
    context: &egui::Context,
    snapshot: &ShellSnapshot,
    content: &WelcomeContent,
    time: f64,
    events: Vec<egui::Event>,
) -> (Vec<ShellIntent>, egui::FullOutput) {
    let mut surfaces = Surfaces {
        welcome: Some(content.clone()),
        ..Default::default()
    };
    let shell = shell(WindowScope::Main);
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(
            pos2(0.0, 0.0),
            vec2(WINDOW_SIZE[0], WINDOW_SIZE[1]),
        )),
        time: Some(time),
        events,
        ..Default::default()
    };
    let mut intents = Vec::new();
    let mut output = context.run_ui(input, |ui| {
        intents.extend(shell.show(ui, snapshot, &mut surfaces));
    });
    output.textures_delta.clear();
    (intents, output)
}

fn welcome_text_rect(output: &egui::FullOutput, needle: &str) -> Option<Rect> {
    output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if text.galley.text().contains(needle) => {
                Some(text.visual_bounding_rect())
            }
            _ => None,
        })
}

fn flat_shapes(output: &egui::FullOutput) -> Vec<&egui::Shape> {
    output
        .shapes
        .iter()
        .flat_map(|clipped| match &clipped.shape {
            egui::Shape::Vec(shapes) => shapes.iter().collect::<Vec<_>>(),
            shape => vec![shape],
        })
        .collect()
}

fn text_galley(
    output: &egui::FullOutput,
    text: &str,
) -> Option<(egui::Pos2, std::sync::Arc<egui::Galley>)> {
    flat_shapes(output)
        .into_iter()
        .find_map(|shape| match shape {
            egui::Shape::Text(shape) if shape.galley.text() == text => {
                Some((shape.pos, shape.galley.clone()))
            }
            _ => None,
        })
}

fn lucide_rects(
    context: &egui::Context,
    output: &egui::FullOutput,
    icon: Lucide,
    size: f32,
) -> Vec<Rect> {
    let texture = lucide_icons::texture(context, icon, size).expect("lucide raster");
    flat_shapes(output)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Rect(rect)
                if rect
                    .brush
                    .as_ref()
                    .is_some_and(|brush| brush.fill_texture_id == texture) =>
            {
                Some(rect.rect)
            }
            egui::Shape::Mesh(mesh) if mesh.texture_id == texture => Some(mesh.calc_bounds()),
            _ => None,
        })
        .collect()
}

const RECENT_ROW_TOLERANCE: f32 = 0.5;

fn recent_row_lines(output: &egui::FullOutput, name: &str, detail: &str) -> (Rect, Rect) {
    let line = |text: &str| {
        let (position, galley) = text_galley(output, text).unwrap_or_else(|| panic!("{text}"));
        assert!(
            !galley.elided && galley.rows.iter().any(|row| !row.glyphs.is_empty()),
            "{text} is drawn in full"
        );
        galley.rect.translate(position.to_vec2())
    };
    let (name, detail) = (line(name), line(detail));
    assert!(
        (detail.top() - name.bottom()).abs() <= RECENT_ROW_TOLERANCE,
        "the detail line sits right below the name: {name:?} {detail:?}"
    );
    (name, detail)
}

fn assert_root_missing_icon(
    context: &egui::Context,
    output: &egui::FullOutput,
    name: &str,
    detail: &str,
) {
    const ICON: f32 = 12.0;
    const GAP: f32 = 4.0;
    let (name, line) = recent_row_lines(output, name, detail);
    let icons = lucide_rects(context, output, Lucide::TriangleAlert, ICON);
    let [warning] = icons.as_slice() else {
        panic!("one TriangleAlert for the root-missing row: {icons:?}")
    };
    assert_eq!(warning.size(), vec2(ICON, ICON));
    assert!(
        (warning.left() - name.left()).abs() <= RECENT_ROW_TOLERANCE,
        "{warning:?} {name:?}"
    );
    assert!(
        (line.left() - warning.right() - GAP).abs() <= RECENT_ROW_TOLERANCE,
        "{warning:?} {line:?}"
    );
    assert!(
        (warning.center().y - line.center().y).abs() <= RECENT_ROW_TOLERANCE,
        "{warning:?} {line:?}"
    );
}

#[test]
fn welcome는_최근_프로젝트_root누락_비활성과_조회실패와_단축키카드를_원본처럼_보인다() {
    let mut snapshot = fixture();
    snapshot.projects.clear();
    snapshot.shell.tree = None;
    snapshot.shell.focused = None;
    snapshot.layouts.clear();
    let open = ProjectId::new();
    let missing = ProjectId::new();
    let content = WelcomeContent {
        recent: Some(vec![
            WelcomeRecent {
                id: open.clone(),
                name: "alpha".into(),
                root: "/work/alpha".into(),
                root_missing: false,
            },
            WelcomeRecent {
                id: missing.clone(),
                name: "beta".into(),
                root: "/work/beta".into(),
                root_missing: true,
            },
        ]),
        shortcuts: vec![
            WelcomeShortcutRow {
                description: "Quick Open File".into(),
                label: "⌘P".into(),
            },
            WelcomeShortcutRow {
                description: "Save".into(),
                label: String::new(),
            },
        ],
    };
    let context = egui::Context::default();
    let (_, output) = welcome_frame(&context, &snapshot, &content, 0.0, Vec::new());
    let texts = output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
            _ => None,
        })
        .collect::<Vec<_>>();
    for expected in [
        "app.recentItems",
        "app.keyboardShortcutsTitle",
        "Quick Open File",
        "⌘P",
        "Save",
    ] {
        assert!(
            texts.iter().any(|text| text == expected),
            "{expected}: {texts:?}"
        );
    }
    let heading = welcome_text_rect(&output, "app.recentItems").unwrap();
    assert!(
        output.shapes.iter().any(|clipped| match &clipped.shape {
            egui::Shape::Rect(image) if image.brush.is_some() => {
                let clock = image.rect;
                clock.width() == 14.0
                    && (heading.left() - clock.right() - 6.0).abs() <= 1.0
                    && clock.y_range().intersects(heading.y_range())
            }
            _ => false,
        }),
        "lucide Clock before the recent heading"
    );
    let (alpha_name, alpha_root) = recent_row_lines(&output, "alpha", "/work/alpha");
    assert!((alpha_root.left() - alpha_name.left()).abs() <= RECENT_ROW_TOLERANCE);
    assert_root_missing_icon(
        &context,
        &output,
        "beta",
        "app.recentProjectRootMissing /work/beta",
    );
    const BUTTON_ICON: f32 = 16.0;
    const BUTTON_ICON_GAP: f32 = 8.0;
    const BUTTON_ICON_PADDING: f32 = 12.0;
    const BUTTON_TOLERANCE: f32 = 0.5;
    let shapes = flat_shapes(&output);
    for (key, lucide, border) in [
        ("app.openFolder", Lucide::FolderOpen, 0.0),
        ("app.openFile", Lucide::FileText, CSS_BORDER_WIDTH),
        ("keymap.newTerminal", Lucide::Terminal, CSS_BORDER_WIDTH),
    ] {
        let (position, galley) = text_galley(&output, key).unwrap_or_else(|| panic!("{key}"));
        let label = galley.rect.translate(position.to_vec2());
        let icons = lucide_rects(&context, &output, lucide, BUTTON_ICON);
        let [icon] = icons.as_slice() else {
            panic!("{key}: one {lucide:?} icon: {icons:?}")
        };
        assert_eq!(icon.size(), vec2(BUTTON_ICON, BUTTON_ICON), "{key}");
        assert!(
            (label.left() - icon.right() - BUTTON_ICON_GAP).abs() <= BUTTON_TOLERANCE,
            "{key}: {icon:?} {label:?}"
        );
        assert!(
            (icon.center().y - label.center().y).abs() <= BUTTON_TOLERANCE,
            "{key}: {icon:?} {label:?}"
        );
        assert!(
            shapes.iter().any(|shape| matches!(
                shape,
                egui::Shape::Rect(frame)
                    if frame.corner_radius == CornerRadius::same(CSS_RADIUS_MEDIUM)
                        && frame.brush.is_none()
                        && frame.rect.contains(icon.center())
                        && (icon.left() - frame.rect.left() - BUTTON_ICON_PADDING - border).abs()
                            <= BUTTON_TOLERANCE
            )),
            "{key}: border + has-[>svg]:px-3 left padding"
        );
    }
    let click = |rect: Rect| {
        let position = rect.center();
        vec![
            egui::Event::PointerMoved(position),
            egui::Event::PointerButton {
                pos: position,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::PointerButton {
                pos: position,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ]
    };
    let beta = welcome_text_rect(&output, "beta").unwrap();
    let (intents, _) = welcome_frame(&context, &snapshot, &content, FRAME_SECONDS, click(beta));
    assert!(
        !intents
            .iter()
            .any(|intent| matches!(intent, ShellIntent::SelectRecentProject { .. }))
    );
    let alpha = welcome_text_rect(&output, "alpha").unwrap();
    let (intents, _) = welcome_frame(
        &context,
        &snapshot,
        &content,
        FRAME_SECONDS * 2.0,
        click(alpha),
    );
    assert!(intents.iter().any(|intent| matches!(
        intent,
        ShellIntent::SelectRecentProject { project, root } if *project == open && root == "/work/alpha"
    )));
    let unavailable = WelcomeContent {
        recent: None,
        shortcuts: Vec::new(),
    };
    let (_, output) = welcome_frame(
        &egui::Context::default(),
        &snapshot,
        &unavailable,
        0.0,
        Vec::new(),
    );
    assert!(welcome_text_rect(&output, "app.recentProjectsUnavailable").is_some());
    assert!(welcome_text_rect(&output, "app.recentItems").is_none());
    assert!(welcome_text_rect(&output, "app.keyboardShortcutsTitle").is_none());
}

#[test]
fn welcome_탭의_폴더_파일_터미널_버튼은_그_프로젝트와_pane으로_열기를_요청하고_프로젝트없는_welcome은_폴더만_연다()
 {
    let (snapshot, project, _) =
        single_slot_snapshot(vec![synthetic_tab("welcome", TabKind::Welcome)]);
    let PaneNode::Leaf { id: pane, .. } = &snapshot.layouts[&project].root else {
        panic!("expected leaf")
    };
    let content = WelcomeContent::default();
    let click = |snapshot: &ShellSnapshot, key: &str| {
        let context = egui::Context::default();
        let (_, output) = welcome_frame(&context, snapshot, &content, 0.0, Vec::new());
        let (position, galley) = text_galley(&output, key).unwrap_or_else(|| panic!("{key}"));
        welcome_frame(
            &context,
            snapshot,
            &content,
            FRAME_SECONDS,
            pointer(
                galley.rect.translate(position.to_vec2()).center(),
                egui::PointerButton::Primary,
            ),
        )
        .0
    };

    let is_open_folder = |intent: &ShellIntent| matches!(intent, ShellIntent::OpenFolder);
    let is_open_file = |intent: &ShellIntent| {
        matches!(
            intent,
            ShellIntent::OpenFile { project: target, pane: in_pane }
                if *target == project && in_pane == pane
        )
    };
    let is_new_terminal = |intent: &ShellIntent| {
        matches!(
            intent,
            ShellIntent::TerminalAgent(
                taide_native_ui::intents::terminal_agent::Intent::NewTerminal {
                    project: target,
                    pane: in_pane,
                }
            ) if *target == project && in_pane == pane
        )
    };
    for (key, expected) in [
        (
            "app.openFolder",
            &is_open_folder as &dyn Fn(&ShellIntent) -> bool,
        ),
        ("app.openFile", &is_open_file),
        ("keymap.newTerminal", &is_new_terminal),
    ] {
        let intents = click(&snapshot, key);
        assert_eq!(
            intents.iter().filter(|intent| expected(intent)).count(),
            1,
            "{key}: {intents:?}"
        );
    }

    let mut empty = fixture();
    empty.projects.clear();
    empty.shell.tree = None;
    empty.shell.focused = None;
    empty.layouts.clear();
    assert!(click(&empty, "app.openFolder").iter().any(is_open_folder));
    for key in ["app.openFile", "keymap.newTerminal"] {
        let intents = click(&empty, key);
        assert!(
            !intents.iter().any(|intent| matches!(
                intent,
                ShellIntent::OpenFile { .. } | ShellIntent::TerminalAgent(_)
            )),
            "{key}: {intents:?}"
        );
    }
}

#[test]
fn welcome_단축키_카드는_원본_여백과_제목_아이콘_간격과_2열_grid_간격으로_그린다() {
    const CARD_INSET: f32 = 17.0;
    const TITLE_ROW: f32 = 16.0;
    const TITLE_TEXT_INSET: f32 = 37.0;
    const HEADER_GAP: f32 = 16.0;
    const COLUMN_GAP: f32 = 16.0;
    const ROW_STEP: f32 = 22.0;
    const TOLERANCE: f32 = 0.5;
    const PIXEL: f32 = 1.0;
    let mut snapshot = fixture();
    snapshot.projects.clear();
    snapshot.shell.tree = None;
    snapshot.shell.focused = None;
    snapshot.layouts.clear();
    let shortcut = |description: &str, label: &str| WelcomeShortcutRow {
        description: description.into(),
        label: label.into(),
    };
    let content = WelcomeContent {
        recent: Some(Vec::new()),
        shortcuts: vec![
            shortcut("Quick Open File", "⌘P"),
            shortcut("Save", "⌘S"),
            shortcut("Find", "⌘F"),
        ],
    };
    let (_, output) = welcome_frame(
        &egui::Context::default(),
        &snapshot,
        &content,
        0.0,
        Vec::new(),
    );
    let text_position = |needle: &str| {
        output
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) if text.galley.text() == needle => Some(text.pos),
                _ => None,
            })
            .unwrap_or_else(|| panic!("{needle}"))
    };
    let title = text_position("app.keyboardShortcutsTitle");
    let card = output
        .shapes
        .iter()
        .flat_map(|clipped| match &clipped.shape {
            egui::Shape::Vec(shapes) => shapes.iter().collect::<Vec<_>>(),
            shape => vec![shape],
        })
        .find_map(|shape| match shape {
            egui::Shape::Rect(rect)
                if rect.corner_radius == egui::CornerRadius::same(8)
                    && rect.rect.contains(title) =>
            {
                Some(rect.rect)
            }
            _ => None,
        })
        .expect("welcome card");
    let near = |actual: f32, expected: f32| (actual - expected).abs() < TOLERANCE;
    assert!(
        near(title.x, card.left() + TITLE_TEXT_INSET),
        "{title:?} {card:?}"
    );
    let title_box = output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if text.galley.text() == "app.keyboardShortcutsTitle" => {
                Some(text.galley.rect.translate(text.pos.to_vec2()))
            }
            _ => None,
        })
        .unwrap();
    let row_top = title_box.center().y - TITLE_ROW / 2.0;
    assert!(
        (row_top - (card.top() + CARD_INSET)).abs() <= PIXEL,
        "{title_box:?} {card:?}"
    );
    let first = text_position("Quick Open File");
    let second = text_position("Save");
    let third = text_position("Find");
    let cell = (card.width() - CARD_INSET * 2.0 - COLUMN_GAP) / 2.0;
    assert!(near(first.x, card.left() + CARD_INSET), "{first:?}");
    assert!(
        near(first.y, row_top + TITLE_ROW + HEADER_GAP),
        "{first:?} {row_top}"
    );
    assert!(
        near(second.x, first.x + cell + COLUMN_GAP),
        "{second:?} {cell}"
    );
    assert!(near(second.y, first.y), "{second:?}");
    assert!(
        near(third.x, first.x) && near(third.y, first.y + ROW_STEP),
        "{third:?}"
    );
    let key = text_position("⌘S");
    let key_right = output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if text.galley.text() == "⌘S" => {
                Some(text.galley.rect.translate(text.pos.to_vec2()).right())
            }
            _ => None,
        })
        .unwrap();
    assert!(
        near(key_right, card.right() - CARD_INSET),
        "{key:?} {key_right}"
    );
    assert!(near(key.y, second.y));
}

const WELCOME_COLUMN_WIDTH: f32 = 384.0;
const WELCOME_COLUMN_PADDING_Y: f32 = 40.0;
const WELCOME_SECTION_GAP: f32 = 24.0;
const WELCOME_TITLE_GAP: f32 = 4.0;
const WELCOME_GROUP_GAP: f32 = 8.0;
const WELCOME_TITLE_FONT_SIZE: f32 = 24.0;
const WELCOME_TITLE_LINE_HEIGHT: f32 = 32.0;
const WELCOME_TITLE_LETTER_SPACING: f32 = -1.62;
const WELCOME_BODY_LINE_HEIGHT: f32 = 19.5;
const WELCOME_TEXT_XS: f32 = 12.0;
const WELCOME_TEXT_XS_LINE_HEIGHT: f32 = 16.0;
const WELCOME_RECENT_ROW_PADDING: [f32; 2] = [8.0, 4.0];
const WELCOME_TOLERANCE: f32 = 0.5;
const WELCOME_CENTER_TOLERANCE: f32 = 1.0;
const WELCOME_WIDE_WINDOW: [f32; 2] = [1100.0, 800.0];
const WELCOME_EMPTY_NARROW_WINDOW: [f32; 2] = [320.0, 800.0];
const WELCOME_PANE_NARROW_WINDOW: [f32; 2] = [600.0, 800.0];
const WELCOME_LOW_WINDOW: [f32; 2] = [1100.0, 380.0];
const WELCOME_SCROLL_DELTA: f32 = -4000.0;
const WELCOME_SCROLLBAR_SIZE: f32 = 10.0;
const WELCOME_SCROLLBAR_THUMB_RADIUS: u8 = 5;
const WELCOME_SCROLLBAR_THUMB: Color32 = Color32::from_rgb(37, 38, 39);
const WELCOME_MUTED: Color32 = Color32::from_rgb(31, 32, 33);
const WELCOME_SECTION_HEADER: Color32 = Color32::from_rgb(34, 35, 36);
const WELCOME_TITLE_TEXT: &str = "TAIDE";
const WELCOME_SHORTCUT_TITLE: &str = "app.keyboardShortcutsTitle";
const WELCOME_BUTTON_KEYS: [&str; 3] = ["app.openFolder", "app.openFile", "keymap.newTerminal"];
const WELCOME_SHORTCUT_DESCRIPTIONS: [&str; 6] = [
    "Quick Open File",
    "Command Palette",
    "Search",
    "Toggle Terminal",
    "Toggle Sidebar",
    "Save",
];

#[derive(Clone, Copy, Debug)]
enum WelcomeUse {
    NoProjects,
    ProjectTab,
    EmptyPane,
}

#[derive(Debug)]
struct WelcomeMeasure {
    area: Rect,
    title: Rect,
    hint: Rect,
    buttons: [Rect; 3],
    card: Rect,
}

type WelcomeOffset = fn(&WelcomeMeasure) -> f32;

fn welcome_context() -> egui::Context {
    use taide_native_ui::font_families::{MEDIUM_FAMILY, SEMIBOLD_FAMILY};
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut definitions = egui::FontDefinitions::default();
    for name in [MEDIUM_FAMILY, SEMIBOLD_FAMILY] {
        definitions.families.insert(
            egui::FontFamily::Name(name.into()),
            definitions.families[&egui::FontFamily::Proportional].clone(),
        );
    }
    context.set_fonts(definitions);
    context
}

fn welcome_render(
    context: &egui::Context,
    snapshot: &ShellSnapshot,
    content: &WelcomeContent,
    window: [f32; 2],
    time: f64,
    events: Vec<egui::Event>,
) -> (Surfaces, Vec<ShellIntent>, egui::FullOutput) {
    let fixture_shell = shell(WindowScope::Main);
    let shell = NativeShell {
        colors: ShellColors {
            muted: WELCOME_MUTED,
            section_header: WELCOME_SECTION_HEADER,
            ..fixture_shell.colors
        },
        ..fixture_shell
    };
    let mut surfaces = Surfaces {
        welcome: Some(content.clone()),
        ..Default::default()
    };
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(
            pos2(0.0, 0.0),
            vec2(window[0], window[1]),
        )),
        time: Some(time),
        events,
        ..Default::default()
    };
    let mut intents = Vec::new();
    let mut output = context.run_ui(input, |ui| {
        intents.extend(shell.show(ui, snapshot, &mut surfaces));
    });
    output.textures_delta.clear();
    (surfaces, intents, output)
}

fn welcome_shortcut_content() -> WelcomeContent {
    WelcomeContent {
        recent: Some(Vec::new()),
        shortcuts: WELCOME_SHORTCUT_DESCRIPTIONS
            .into_iter()
            .map(|description| WelcomeShortcutRow {
                description: description.into(),
                label: "⌘K".into(),
            })
            .collect(),
    }
}

fn welcome_snapshot(usage: WelcomeUse, window: [f32; 2]) -> (ShellSnapshot, Rect) {
    match usage {
        WelcomeUse::NoProjects => {
            let mut snapshot = fixture();
            snapshot.projects.clear();
            snapshot.shell.tree = None;
            snapshot.shell.focused = None;
            snapshot.layouts.clear();
            let area = Rect::from_min_max(
                pos2(0.0, TITLE_HEIGHT),
                pos2(window[0], window[1] - STATUS_HEIGHT),
            );
            (snapshot, area)
        }
        WelcomeUse::ProjectTab | WelcomeUse::EmptyPane => {
            let file = synthetic_tab(
                "main.rs",
                TabKind::File {
                    path: "/synthetic/root/main.rs".into(),
                },
            );
            let (file_shown, _, _) = single_slot_snapshot(vec![file]);
            let (surfaces, _, _) = welcome_render(
                &welcome_context(),
                &file_shown,
                &WelcomeContent::default(),
                window,
                0.0,
                Vec::new(),
            );
            let area = surfaces.panes.first().expect("the pane content").3;
            let tabs = match usage {
                WelcomeUse::ProjectTab => vec![synthetic_tab("welcome", TabKind::Welcome)],
                WelcomeUse::NoProjects | WelcomeUse::EmptyPane => Vec::new(),
            };
            let (mut snapshot, _, _) = single_slot_snapshot(tabs);
            snapshot.welcome_on_empty_editor = true;
            (snapshot, area)
        }
    }
}

fn welcome_text(
    output: &egui::FullOutput,
    text: &str,
    area: Rect,
) -> Option<(Rect, std::sync::Arc<egui::Galley>)> {
    flat_shapes(output)
        .into_iter()
        .find_map(|shape| match shape {
            egui::Shape::Text(shape) if shape.galley.text() == text => {
                let rect = shape.galley.rect.translate(shape.pos.to_vec2());
                area.intersects(rect).then(|| (rect, shape.galley.clone()))
            }
            _ => None,
        })
}

fn welcome_card(output: &egui::FullOutput, area: Rect) -> Rect {
    let (title, _) = welcome_text(output, WELCOME_SHORTCUT_TITLE, area).expect("card title");
    flat_shapes(output)
        .into_iter()
        .find_map(|shape| match shape {
            egui::Shape::Rect(rect)
                if rect.corner_radius == CornerRadius::same(CSS_RADIUS_LARGE)
                    && rect.blur_width == 0.0
                    && rect.stroke.width > 0.0
                    && rect.rect.contains(title.center()) =>
            {
                Some(rect.rect)
            }
            _ => None,
        })
        .expect("shortcut card")
}

fn welcome_measure(output: &egui::FullOutput, area: Rect) -> WelcomeMeasure {
    let text = |key: &str| {
        welcome_text(output, key, area)
            .unwrap_or_else(|| panic!("{key} in {area:?}"))
            .0
    };
    WelcomeMeasure {
        area,
        title: text(WELCOME_TITLE_TEXT),
        hint: text("app.openFolderHint"),
        buttons: WELCOME_BUTTON_KEYS.map(|key| {
            access_node(output, key)
                .unwrap_or_else(|| panic!("{key}"))
                .0
        }),
        card: welcome_card(output, area),
    }
}

fn welcome_near(actual: f32, expected: f32) -> bool {
    (actual - expected).abs() <= WELCOME_TOLERANCE
}

fn assert_welcome_column(label: &str, measure: &WelcomeMeasure) {
    let width = WELCOME_COLUMN_WIDTH.min(measure.area.width());
    let left = measure.area.center().x - width / 2.0;
    assert!(
        welcome_near(measure.title.left(), left)
            && welcome_near(measure.hint.left(), left)
            && welcome_near(measure.buttons[0].left(), left),
        "{label}: the w-96 column is centered by justify-center, starting at {left}: {measure:#?}"
    );
    assert!(
        welcome_near(measure.card.left(), left) && welcome_near(measure.card.width(), width),
        "{label}: the shortcut card stretches over the {width}px column: {measure:#?}"
    );
    let mut cursor = left;
    let mut row_top = measure.buttons[0].top();
    let mut row_bottom = measure.buttons[0].bottom();
    for (index, button) in measure.buttons.iter().enumerate() {
        if index > 0 && cursor + button.width() > left + width + WELCOME_TOLERANCE {
            cursor = left;
            row_top = row_bottom + WELCOME_GROUP_GAP;
        }
        assert!(
            welcome_near(button.left(), cursor) && welcome_near(button.top(), row_top),
            "{label}: flex-wrap gap-2 puts button {index} at ({cursor}, {row_top}): {measure:#?}"
        );
        cursor = button.right() + WELCOME_GROUP_GAP;
        row_bottom = button.bottom();
    }
}

fn assert_welcome_centered(label: &str, measure: &WelcomeMeasure) {
    let height = measure.card.bottom() - measure.title.top();
    assert!(
        height + WELCOME_COLUMN_PADDING_Y * 2.0 <= measure.area.height(),
        "{label}: the column with py-10 fits the area: {measure:#?}"
    );
    let center = (measure.title.top() + measure.card.bottom()) / 2.0;
    assert!(
        (center - measure.area.center().y).abs() <= WELCOME_CENTER_TOLERANCE,
        "{label}: my-auto centers the column vertically at {}, drawn at {center}: {measure:#?}",
        measure.area.center().y
    );
}

fn welcome_scroll_to_end(
    context: &egui::Context,
    snapshot: &ShellSnapshot,
    content: &WelcomeContent,
    area: Rect,
) -> egui::FullOutput {
    let mut output = welcome_render(
        context,
        snapshot,
        content,
        WELCOME_LOW_WINDOW,
        FRAME_SECONDS,
        vec![
            egui::Event::PointerMoved(area.center()),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: vec2(0.0, WELCOME_SCROLL_DELTA),
                phase: egui::TouchPhase::Move,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    )
    .2;
    for step in 2..WHEEL_SETTLE_FRAMES {
        output = welcome_render(
            context,
            snapshot,
            content,
            WELCOME_LOW_WINDOW,
            FRAME_SECONDS * step as f64,
            Vec::new(),
        )
        .2;
    }
    output
}

#[test]
fn welcome_열은_두_사용처_모두_원본처럼_384px로_영역_가운데에_놓이고_좁으면_줄며_낮으면_위_40px부터_스크롤된다()
 {
    let content = welcome_shortcut_content();
    let mut wide = Vec::new();
    for usage in [
        WelcomeUse::NoProjects,
        WelcomeUse::ProjectTab,
        WelcomeUse::EmptyPane,
    ] {
        let context = welcome_context();
        let (snapshot, area) = welcome_snapshot(usage, WELCOME_WIDE_WINDOW);
        let (_, _, output) = welcome_render(
            &context,
            &snapshot,
            &content,
            WELCOME_WIDE_WINDOW,
            0.0,
            Vec::new(),
        );
        let measure = welcome_measure(&output, area);
        assert!(area.width() > WELCOME_COLUMN_WIDTH, "{measure:#?}");
        assert_welcome_column(&format!("{usage:?} wide"), &measure);
        assert_welcome_centered(&format!("{usage:?} wide"), &measure);
        wide.push(measure);

        let window = match usage {
            WelcomeUse::NoProjects => WELCOME_EMPTY_NARROW_WINDOW,
            WelcomeUse::ProjectTab | WelcomeUse::EmptyPane => WELCOME_PANE_NARROW_WINDOW,
        };
        let context = welcome_context();
        let (snapshot, area) = welcome_snapshot(usage, window);
        let (_, _, output) = welcome_render(&context, &snapshot, &content, window, 0.0, Vec::new());
        let measure = welcome_measure(&output, area);
        let widest = measure.buttons.iter().map(Rect::width).fold(0.0, f32::max);
        assert!(
            area.width() < WELCOME_COLUMN_WIDTH && area.width() > widest,
            "{usage:?}: the narrow area is below w-96 and above the widest button: {measure:#?}"
        );
        assert_welcome_column(&format!("{usage:?} narrow"), &measure);
        assert_welcome_centered(&format!("{usage:?} narrow"), &measure);

        let context = welcome_context();
        let (snapshot, area) = welcome_snapshot(usage, WELCOME_LOW_WINDOW);
        let (_, _, output) = welcome_render(
            &context,
            &snapshot,
            &content,
            WELCOME_LOW_WINDOW,
            0.0,
            Vec::new(),
        );
        let measure = welcome_measure(&output, area);
        let beside_scrollbar = WelcomeMeasure {
            area: area.with_max_x(area.right() - WELCOME_SCROLLBAR_SIZE),
            ..measure
        };
        assert_welcome_column(
            &format!("{usage:?} low, centered beside the 10px scrollbar"),
            &beside_scrollbar,
        );
        assert!(
            measure.card.bottom() - measure.title.top() + WELCOME_COLUMN_PADDING_Y * 2.0
                > area.height(),
            "{usage:?}: the low area is shorter than the column with py-10: {measure:#?}"
        );
        assert!(
            welcome_near(measure.title.top(), area.top() + WELCOME_COLUMN_PADDING_Y),
            "{usage:?}: an overflowing column starts at py-10 below the area top: {measure:#?}"
        );
        let output = welcome_scroll_to_end(&context, &snapshot, &content, area);
        let card = welcome_card(&output, area);
        assert!(
            welcome_near(card.bottom(), area.bottom() - WELCOME_COLUMN_PADDING_Y)
                && welcome_near(card.height(), measure.card.height()),
            "{usage:?}: scrolled to the end, the whole card ends py-10 above the area bottom: \
             {card:?} {area:?}"
        );
    }
    let [empty, tab, pane] = wide.as_slice() else {
        panic!("three usages")
    };
    let offsets: [(&str, WelcomeOffset); 3] = [
        ("hint", |measure| measure.hint.top() - measure.title.top()),
        ("buttons", |measure| {
            measure.buttons[0].top() - measure.title.top()
        }),
        ("card width", |measure| measure.card.width()),
    ];
    for (name, offset) in offsets {
        assert!(
            welcome_near(offset(empty), offset(tab)) && welcome_near(offset(pane), offset(tab)),
            "{name}: one WelcomeScreen for every usage: {empty:#?} {tab:#?} {pane:#?}"
        );
    }
    assert!(
        welcome_near(tab.title.top(), pane.title.top())
            && welcome_near(tab.card.bottom(), pane.card.bottom()),
        "a welcome tab and an empty pane draw the same column: {tab:#?} {pane:#?}"
    );
}

fn welcome_scrollbar_thumbs(output: &egui::FullOutput, area: Rect) -> Vec<egui::epaint::RectShape> {
    flat_shapes(output)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Rect(rect)
                if rect.fill == WELCOME_SCROLLBAR_THUMB && area.intersects(rect.rect) =>
            {
                Some(rect.clone())
            }
            _ => None,
        })
        .collect()
}

#[test]
fn welcome이_넘치면_원본_기본_스크롤_막대처럼_영역_오른쪽_10px에_둥근_scrollbar_thumb를_그리고_넘치지_않으면_막대가_없다()
 {
    use taide_native_ui::ui_tokens::Tokens;
    let content = welcome_shortcut_content();
    for usage in [
        WelcomeUse::NoProjects,
        WelcomeUse::ProjectTab,
        WelcomeUse::EmptyPane,
    ] {
        for (window, is_overflowing) in [(WELCOME_WIDE_WINDOW, false), (WELCOME_LOW_WINDOW, true)] {
            let context = welcome_context();
            Tokens {
                scrollbar_thumb: WELCOME_SCROLLBAR_THUMB,
                ..Tokens::resolve(&context)
            }
            .store(&context);
            let (snapshot, area) = welcome_snapshot(usage, window);
            let (_, _, output) =
                welcome_render(&context, &snapshot, &content, window, 0.0, Vec::new());
            let thumbs = welcome_scrollbar_thumbs(&output, area);
            if !is_overflowing {
                assert!(
                    thumbs.is_empty(),
                    "{usage:?}: no scrollbar while the column fits: {thumbs:?}"
                );
                continue;
            }
            let [thumb] = thumbs.as_slice() else {
                panic!("{usage:?}: one vertical thumb in the first frame: {thumbs:?} {area:?}");
            };
            assert!(
                welcome_near(thumb.rect.left(), area.right() - WELCOME_SCROLLBAR_SIZE)
                    && welcome_near(thumb.rect.right(), area.right())
                    && welcome_near(thumb.rect.top(), area.top()),
                "{usage:?}: the overflow-y-auto bar takes the right 10px of the area: {thumb:?} \
                 {area:?}"
            );
            assert_eq!(
                thumb.corner_radius,
                CornerRadius::same(WELCOME_SCROLLBAR_THUMB_RADIUS),
                "{usage:?}: border-radius 9999px"
            );
        }
    }
}

fn assert_welcome_text_xs(label: &str, rect: Rect, galley: &egui::Galley, color: Color32) {
    let format = &galley.job.sections[0].format;
    assert_eq!(format.font_id.size, WELCOME_TEXT_XS, "{label}: text-xs");
    assert_eq!(format.color, color, "{label}");
    assert!(
        welcome_near(rect.height(), WELCOME_TEXT_XS_LINE_HEIGHT),
        "{label}: the text-xs line is 16px: {rect:?}"
    );
}

#[test]
fn welcome_제목_글꼴과_요소_사이_간격과_보조문구_최근항목_머리와_행은_원본_수치와_색으로_그린다() {
    use taide_native_ui::font_families::{MEDIUM_FAMILY, SEMIBOLD_FAMILY};
    let content = WelcomeContent {
        recent: Some(vec![
            WelcomeRecent {
                id: ProjectId::new(),
                name: "alpha".into(),
                root: "/work/alpha".into(),
                root_missing: false,
            },
            WelcomeRecent {
                id: ProjectId::new(),
                name: "beta".into(),
                root: "/work/beta".into(),
                root_missing: true,
            },
        ]),
        ..welcome_shortcut_content()
    };
    let (snapshot, area) = welcome_snapshot(WelcomeUse::NoProjects, WELCOME_WIDE_WINDOW);
    let (_, _, output) = welcome_render(
        &welcome_context(),
        &snapshot,
        &content,
        WELCOME_WIDE_WINDOW,
        0.0,
        Vec::new(),
    );
    let measure = welcome_measure(&output, area);
    let column = area.center().x - WELCOME_COLUMN_WIDTH / 2.0;
    let (_, title) = welcome_text(&output, WELCOME_TITLE_TEXT, area).unwrap();
    let format = &title.job.sections[0].format;
    assert_eq!(
        format.font_id,
        egui::FontId::new(
            WELCOME_TITLE_FONT_SIZE,
            egui::FontFamily::Name(SEMIBOLD_FAMILY.into())
        ),
        "text-2xl font-semibold"
    );
    assert!(
        welcome_near(format.extra_letter_spacing, WELCOME_TITLE_LETTER_SPACING),
        "tracking-tight: {}",
        format.extra_letter_spacing
    );
    assert!(
        welcome_near(measure.title.height(), WELCOME_TITLE_LINE_HEIGHT),
        "{measure:#?}"
    );
    let (_, hint) = welcome_text(&output, "app.openFolderHint", area).unwrap();
    assert_eq!(hint.job.sections[0].format.color, WELCOME_MUTED);
    assert!(
        welcome_near(measure.hint.height(), WELCOME_BODY_LINE_HEIGHT)
            && welcome_near(
                measure.hint.top() - measure.title.bottom(),
                WELCOME_TITLE_GAP
            ),
        "gap-1 between the title and a 13px/1.5 hint: {measure:#?}"
    );
    assert!(
        welcome_near(
            measure.buttons[0].top() - measure.hint.bottom(),
            WELCOME_SECTION_GAP
        ),
        "gap-6 before the buttons: {measure:#?}"
    );
    let buttons_bottom = measure
        .buttons
        .iter()
        .map(Rect::bottom)
        .fold(f32::MIN, f32::max);
    let (file_hint, galley) = welcome_text(&output, "app.openFileHint", area).unwrap();
    assert_welcome_text_xs("app.openFileHint", file_hint, &galley, WELCOME_MUTED);
    assert!(
        welcome_near(file_hint.top() - buttons_bottom, WELCOME_GROUP_GAP),
        "gap-2 below the buttons: {file_hint:?} {measure:#?}"
    );
    let (heading, galley) = welcome_text(&output, "app.recentItems", area).unwrap();
    assert_eq!(
        galley.job.sections[0].format.font_id.family,
        egui::FontFamily::Name(MEDIUM_FAMILY.into()),
        "font-medium"
    );
    assert_welcome_text_xs("app.recentItems", heading, &galley, WELCOME_SECTION_HEADER);
    assert!(
        welcome_near(heading.top() - file_hint.bottom(), WELCOME_SECTION_GAP),
        "gap-6 before the recent list: {heading:?} {file_hint:?}"
    );
    let row = |label: &str| {
        access_node(&output, label)
            .unwrap_or_else(|| panic!("{label}"))
            .0
    };
    let alpha = row("alpha\n/work/alpha");
    let beta = row("beta\napp.recentProjectRootMissing /work/beta");
    let [padding_x, padding_y] = WELCOME_RECENT_ROW_PADDING;
    let row_height = padding_y * 2.0 + WELCOME_BODY_LINE_HEIGHT + WELCOME_TEXT_XS_LINE_HEIGHT;
    assert!(
        welcome_near(alpha.top() - heading.bottom(), WELCOME_GROUP_GAP)
            && welcome_near(alpha.left(), column)
            && welcome_near(alpha.width(), WELCOME_COLUMN_WIDTH)
            && welcome_near(alpha.height(), row_height)
            && welcome_near(beta.top(), alpha.bottom()),
        "gap-2 then w-full px-2 py-1 rows: {heading:?} {alpha:?} {beta:?}"
    );
    let (name, _) = welcome_text(&output, "alpha", area).unwrap();
    assert!(
        welcome_near(name.left() - alpha.left(), padding_x)
            && welcome_near(name.top() - alpha.top(), padding_y)
            && welcome_near(name.height(), WELCOME_BODY_LINE_HEIGHT),
        "{name:?} {alpha:?}"
    );
    let (root, galley) = welcome_text(&output, "/work/alpha", area).unwrap();
    assert_welcome_text_xs("/work/alpha", root, &galley, WELCOME_MUTED);
    assert!(
        welcome_near(measure.card.top() - beta.bottom(), WELCOME_SECTION_GAP),
        "gap-6 before the card: {beta:?} {measure:#?}"
    );

    let unavailable = WelcomeContent {
        recent: None,
        ..welcome_shortcut_content()
    };
    let (_, _, output) = welcome_render(
        &welcome_context(),
        &snapshot,
        &unavailable,
        WELCOME_WIDE_WINDOW,
        0.0,
        Vec::new(),
    );
    let measure = welcome_measure(&output, area);
    let (file_hint, _) = welcome_text(&output, "app.openFileHint", area).unwrap();
    let (notice, galley) = welcome_text(&output, "app.recentProjectsUnavailable", area).unwrap();
    assert_welcome_text_xs(
        "app.recentProjectsUnavailable",
        notice,
        &galley,
        WELCOME_MUTED,
    );
    assert!(
        welcome_near(notice.top() - file_hint.bottom(), WELCOME_SECTION_GAP)
            && welcome_near(measure.card.top() - notice.bottom(), WELCOME_SECTION_GAP),
        "gap-6 around the unavailable notice: {notice:?} {measure:#?}"
    );
}

#[test]
fn welcome_최근_항목은_hover에_둥근_배경을_깔고_root누락_항목은_반투명_배경과_not_allowed_커서를_보인다()
 {
    let content = WelcomeContent {
        recent: Some(vec![
            WelcomeRecent {
                id: ProjectId::new(),
                name: "alpha".into(),
                root: "/work/alpha".into(),
                root_missing: false,
            },
            WelcomeRecent {
                id: ProjectId::new(),
                name: "beta".into(),
                root: "/work/beta".into(),
                root_missing: true,
            },
        ]),
        ..welcome_shortcut_content()
    };
    let (snapshot, _) = welcome_snapshot(WelcomeUse::NoProjects, WELCOME_WIDE_WINDOW);
    let context = welcome_context();
    let mut time = 0.0;
    let mut hover = |position: Option<egui::Pos2>| {
        time += FRAME_SECONDS;
        let events = position
            .map(egui::Event::PointerMoved)
            .into_iter()
            .collect();
        welcome_render(
            &context,
            &snapshot,
            &content,
            WELCOME_WIDE_WINDOW,
            time,
            events,
        )
        .2
    };
    let output = hover(None);
    let alpha = access_node(&output, "alpha\n/work/alpha").unwrap().0;
    let beta = access_node(&output, "beta\napp.recentProjectRootMissing /work/beta")
        .unwrap()
        .0;
    let backgrounds = |output: &egui::FullOutput, row: Rect| {
        flat_shapes(output)
            .into_iter()
            .filter_map(|shape| match shape {
                egui::Shape::Rect(rect)
                    if rect.corner_radius == CornerRadius::same(CSS_RADIUS_MEDIUM)
                        && welcome_near(rect.rect.left(), row.left())
                        && welcome_near(rect.rect.top(), row.top())
                        && welcome_near(rect.rect.width(), row.width())
                        && welcome_near(rect.rect.height(), row.height()) =>
                {
                    Some(rect.fill)
                }
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    assert!(backgrounds(&output, alpha).is_empty());
    hover(Some(alpha.center()));
    let output = hover(Some(alpha.center()));
    assert_eq!(
        backgrounds(&output, alpha),
        vec![RAIL_HOVER],
        "hover:bg-app-sidebar-item-hover rounded-md"
    );
    assert_ne!(
        output.platform_output.cursor_icon,
        egui::CursorIcon::NotAllowed
    );
    hover(Some(beta.center()));
    let output = hover(Some(beta.center()));
    let fills = backgrounds(&output, beta);
    assert!(
        matches!(fills.as_slice(), [fill] if fill.a() < RAIL_HOVER.a() && fill.a() > 0),
        "aria-disabled:opacity-50 keeps the hover background at half opacity: {fills:?}"
    );
    assert_eq!(
        output.platform_output.cursor_icon,
        egui::CursorIcon::NotAllowed,
        "aria-disabled:cursor-not-allowed"
    );
}

#[test]
fn 탭바_하단선은_layout의_포커스_pane만_focus_border로_그린다() {
    const FOCUS: Color32 = Color32::from_rgb(1, 2, 3);
    const TAB_BORDER: Color32 = Color32::from_rgb(4, 5, 6);
    let mut snapshot = fixture();
    let project = snapshot.projects[0].id.clone();
    let layout = snapshot.layouts.get_mut(&project).unwrap();
    let PaneNode::Leaf { tabs, .. } = &layout.root else {
        panic!("expected leaf")
    };
    let moved = tabs[0].id.clone();
    let first = layout.focused_pane.clone();
    taide_layout::service::split(layout, &first, taide_model::layout::DropEdge::Right, &moved)
        .unwrap();
    let PaneNode::Split { children, .. } = &layout.root else {
        panic!("expected split")
    };
    let leaves = children
        .iter()
        .map(|child| match child {
            PaneNode::Leaf { id, .. } => id.clone(),
            PaneNode::Split { .. } => panic!("expected leaves"),
        })
        .collect::<Vec<_>>();
    let mut shell = shell(WindowScope::Main);
    shell.colors.focus_border = FOCUS;
    shell.colors.tab_border = TAB_BORDER;
    let lines = |snapshot: &ShellSnapshot| {
        let (surfaces, output) =
            frame(&egui::Context::default(), &shell, snapshot, 0.0, Vec::new());
        let lines = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::LineSegment { points, stroke } if points[0].y == points[1].y => {
                    Some((points[0], points[1], stroke.color))
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        (surfaces, lines)
    };
    for (index, focused) in leaves.iter().enumerate() {
        snapshot.layouts.get_mut(&project).unwrap().focused_pane = focused.clone();
        let (_, lines) = lines(&snapshot);
        let half = WINDOW_SIZE[0] / 2.0;
        let lines = lines
            .into_iter()
            .filter(|(start, _, _)| start.x < half && start.y >= TITLE_HEIGHT + SLOT_HEADER_HEIGHT)
            .collect::<Vec<_>>();
        let focus = lines
            .iter()
            .filter(|(_, _, color)| *color == FOCUS)
            .collect::<Vec<_>>();
        let plain = lines
            .iter()
            .filter(|(_, _, color)| *color == TAB_BORDER)
            .collect::<Vec<_>>();
        assert_eq!(focus.len(), 1, "{lines:?}");
        assert_eq!(plain.len(), 1, "{lines:?}");
        let sibling = plain
            .iter()
            .filter(|(start, _, _)| (start.y - focus[0].0.y).abs() < 0.01)
            .min_by(|left, right| {
                (left.0.x - focus[0].0.x)
                    .abs()
                    .total_cmp(&(right.0.x - focus[0].0.x).abs())
            })
            .unwrap();
        if index == 0 {
            assert!(focus[0].0.x < sibling.0.x);
        } else {
            assert!(focus[0].0.x > sibling.0.x);
        }
    }
    snapshot.shell.window_chrome.zen = true;
    let (_, lines) = lines(&snapshot);
    let body_lines = lines
        .iter()
        .filter(|(start, _, _)| start.y >= TITLE_HEIGHT)
        .collect::<Vec<_>>();
    assert!(
        body_lines
            .iter()
            .all(|(_, _, color)| *color != FOCUS && *color != TAB_BORDER),
        "{body_lines:?}"
    );
    assert!(
        lines
            .iter()
            .any(|(start, _, color)| start.y < TITLE_HEIGHT && *color == TAB_BORDER),
        "zen keeps the title bar and its tabBar.tabBorder bottom line: {lines:?}"
    );
}

fn tab_menu_frame(
    context: &egui::Context,
    snapshot: &ShellSnapshot,
    time: f64,
    events: Vec<egui::Event>,
) -> (Vec<ShellIntent>, egui::FullOutput) {
    welcome_frame(context, snapshot, &WelcomeContent::default(), time, events)
}

fn texts_of(output: &egui::FullOutput) -> Vec<String> {
    output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
            _ => None,
        })
        .collect()
}

const MENU_LABEL_TOLERANCE: f32 = 0.01;

fn assert_menu_items_without_icons(output: &egui::FullOutput, labels: &[&str]) {
    let rows = labels
        .iter()
        .map(|label| {
            output
                .shapes
                .iter()
                .filter_map(|clipped| match &clipped.shape {
                    egui::Shape::Text(text) if text.galley.text() == *label => {
                        Some(Rect::from_min_size(text.pos, text.galley.size()))
                    }
                    _ => None,
                })
                .next_back()
                .unwrap_or_else(|| panic!("{label}: {:?}", texts_of(output)))
        })
        .collect::<Vec<_>>();
    let left = rows[0].left();
    for (label, row) in labels.iter().zip(&rows) {
        assert!(
            (row.left() - left).abs() <= MENU_LABEL_TOLERANCE,
            "{label} starts at {} instead of {left}",
            row.left()
        );
    }
    let icon_span = taide_native_ui::ui_menu::ITEM_PADDING.x
        + taide_native_ui::ui_menu::ICON_SIZE
        + taide_native_ui::ui_menu::ITEM_GAP;
    let before_labels = Rect::from_x_y_ranges(
        left - icon_span..=left,
        rows.iter()
            .map(|row| row.top())
            .fold(f32::INFINITY, f32::min)
            ..=rows
                .iter()
                .map(|row| row.bottom())
                .fold(f32::NEG_INFINITY, f32::max),
    )
    .expand2(egui::vec2(
        MENU_LABEL_TOLERANCE,
        taide_native_ui::ui_menu::ITEM_PADDING.y,
    ));
    let is_menu_box = |shape: &egui::Shape| {
        matches!(shape, egui::Shape::Rect(shape) if shape.fill.a() > 0
            && rows.iter().all(|row| shape.rect.contains_rect(*row)))
    };
    let menu = output
        .shapes
        .iter()
        .rposition(|clipped| match &clipped.shape {
            egui::Shape::Vec(shapes) => shapes.iter().any(is_menu_box),
            shape => is_menu_box(shape),
        })
        .expect("the menu box under its labels");
    let icons = output.shapes[menu..]
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Mesh(mesh) => Some(mesh.calc_bounds()),
            _ => None,
        })
        .filter(|bounds| before_labels.contains_rect(*bounds))
        .collect::<Vec<_>>();
    assert!(icons.is_empty(), "icons before the menu labels: {icons:?}");
}

fn pointer(position: egui::Pos2, button: egui::PointerButton) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(position),
        egui::Event::PointerButton {
            pos: position,
            button,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        },
        egui::Event::PointerButton {
            pos: position,
            button,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}

#[test]
fn 탭_메뉴와_빈공간_메뉴는_원본_항목과_고정탭_제외_닫기와_분할을_요청한다() {
    let mut snapshot = fixture();
    let project = snapshot.projects[0].id.clone();
    snapshot.shell.tree = Some(ShellSlotTree::Leaf {
        slot_id: ShellSlotId::new(),
        project_id: project.clone(),
    });
    snapshot.layouts.retain(|id, _| id == &project);
    snapshot.projects.truncate(1);
    snapshot.projects[0].root = "/synthetic/root".into();
    let layout = snapshot.layouts.get_mut(&project).unwrap();
    let pane = layout.focused_pane.clone();
    let PaneNode::Leaf { tabs, active, .. } = &mut layout.root else {
        panic!("expected leaf")
    };
    let file = |title: &str, pinned: bool, dirty: bool, preview: bool| Tab {
        id: TabId::new(),
        kind: TabKind::File {
            path: format!("/synthetic/root/src/{title}"),
        },
        title: title.into(),
        pinned,
        preview,
        dirty,
        view_state: None,
    };
    tabs.clear();
    tabs.extend([
        file("pinned.rs", true, false, false),
        file("a.rs", false, true, false),
        file("b.rs", false, false, true),
        file("c.rs", false, false, false),
    ]);
    let ids = tabs.iter().map(|tab| tab.id.clone()).collect::<Vec<_>>();
    *active = Some(ids[2].clone());
    let context = egui::Context::default();
    let (_, output) = tab_menu_frame(&context, &snapshot, 0.0, Vec::new());
    let b_tab = welcome_text_rect(&output, "b.rs").unwrap();
    let mut time = FRAME_SECONDS;
    let (_, output) = tab_menu_frame(
        &context,
        &snapshot,
        time,
        pointer(b_tab.center(), egui::PointerButton::Secondary),
    );
    time += FRAME_SECONDS;
    let (_, output2) = tab_menu_frame(&context, &snapshot, time, Vec::new());
    let menu = texts_of(&output2);
    for key in [
        "tab.close",
        "tab.closeOthers",
        "tab.closeToRight",
        "tab.closeSaved",
        "tab.closeAll",
        "tab.pin",
        "tab.keepOpen",
        "explorer.copyPath",
        "tab.copyRelativePath",
        "explorer.revealInFinder",
        "tab.split",
    ] {
        assert!(menu.iter().any(|text| text == key), "{key}: {menu:?}");
    }
    assert_menu_items_without_icons(
        &output2,
        &[
            "tab.close",
            "tab.closeOthers",
            "tab.pin",
            "explorer.copyPath",
            "explorer.revealInFinder",
            "git.fileHistory",
            "tab.split",
            "tab.moveToNewWindow",
        ],
    );
    drop(output);
    let choose = |snapshot: &ShellSnapshot, key: &str, time: &mut f64| {
        tab_menu_frame(&context, snapshot, *time, Vec::new());
        *time += MENU_SETTLE_SECONDS;
        let (_, output) = tab_menu_frame(&context, snapshot, *time, Vec::new());
        let item = welcome_text_rect(&output, key).unwrap_or_else(|| panic!("{key}"));
        *time += FRAME_SECONDS;
        let (intents, _) = tab_menu_frame(
            &context,
            snapshot,
            *time,
            pointer(item.center(), egui::PointerButton::Primary),
        );
        *time += FRAME_SECONDS;
        intents
    };
    let intents = choose(&snapshot, "tab.closeOthers", &mut time);
    assert!(intents.iter().any(|intent| matches!(
        intent,
        ShellIntent::RequestCloseTabs(closing) if closing == &vec![ids[1].clone(), ids[3].clone()]
    )), "{intents:?}");
    let reopen = |time: &mut f64, target: Rect, button| {
        *time += 1.0;
        let _ = tab_menu_frame(&context, &snapshot, *time, Vec::new());
        *time += FRAME_SECONDS;
        let _ = tab_menu_frame(&context, &snapshot, *time, pointer(target.center(), button));
        *time += FRAME_SECONDS;
    };
    reopen(&mut time, b_tab, egui::PointerButton::Secondary);
    let intents = choose(&snapshot, "tab.closeToRight", &mut time);
    assert!(intents.iter().any(|intent| matches!(
        intent,
        ShellIntent::RequestCloseTabs(closing) if closing == &vec![ids[3].clone()]
    )));
    reopen(&mut time, b_tab, egui::PointerButton::Secondary);
    let intents = choose(&snapshot, "tab.closeSaved", &mut time);
    assert!(intents.iter().any(|intent| matches!(
        intent,
        ShellIntent::RequestCloseTabs(closing) if closing == &vec![ids[2].clone(), ids[3].clone()]
    )));
    reopen(&mut time, b_tab, egui::PointerButton::Secondary);
    let intents = choose(&snapshot, "tab.copyRelativePath", &mut time);
    assert!(intents.iter().any(|intent| matches!(
        intent,
        ShellIntent::CopyText(text) if text == "src/b.rs"
    )));
    reopen(&mut time, b_tab, egui::PointerButton::Secondary);
    let intents = choose(&snapshot, "tab.pin", &mut time);
    assert!(intents.iter().any(|intent| matches!(
        intent,
        ShellIntent::Mutate(ShellMutation::PinTab { tab, pinned: true }) if tab == &ids[2]
    )));
    reopen(&mut time, b_tab, egui::PointerButton::Secondary);
    tab_menu_frame(&context, &snapshot, time, Vec::new());
    time += MENU_SETTLE_SECONDS;
    let (_, output) = tab_menu_frame(&context, &snapshot, time, Vec::new());
    let split = welcome_text_rect(&output, "tab.split").unwrap();
    time += FRAME_SECONDS;
    let _ = tab_menu_frame(
        &context,
        &snapshot,
        time,
        vec![egui::Event::PointerMoved(split.center())],
    );
    time += FRAME_SECONDS;
    for _ in 0..WHEEL_SETTLE_FRAMES {
        let _ = tab_menu_frame(&context, &snapshot, time, Vec::new());
        time += FRAME_SECONDS;
    }
    let intents = choose(&snapshot, "editorArea.splitRight", &mut time);
    assert!(intents.iter().any(|intent| matches!(
        intent,
        ShellIntent::Mutate(ShellMutation::SplitTab { pane: target, edge: DropEdge::Right, tab })
            if target == &pane && tab == &ids[2]
    )), "{intents:?}");

    let (_, output) = tab_menu_frame(&context, &snapshot, time, Vec::new());
    let last = welcome_text_rect(&output, "c.rs").unwrap();
    let filler = pos2(last.right() + 60.0, last.center().y);
    time += FRAME_SECONDS;
    let (_, _) = tab_menu_frame(
        &context,
        &snapshot,
        time,
        pointer(filler, egui::PointerButton::Secondary),
    );
    time += FRAME_SECONDS;
    let (_, output) = tab_menu_frame(&context, &snapshot, time, Vec::new());
    let menu = texts_of(&output);
    for key in [
        "tab.newUntitledFile",
        "tab.newTerminal",
        "tab.closeSaved",
        "tab.closeAll",
        "tab.split",
        "tab.openWelcome",
    ] {
        assert!(menu.iter().any(|text| text == key), "{key}: {menu:?}");
    }
    assert_menu_items_without_icons(
        &output,
        &[
            "tab.newUntitledFile",
            "tab.newTerminal",
            "tab.closeSaved",
            "tab.split",
            "tab.openWelcome",
        ],
    );
    assert!(!menu.iter().any(|text| text == "keymap.reopenClosedTab"));
    let intents = choose(&snapshot, "tab.openWelcome", &mut time);
    assert!(intents.iter().any(|intent| matches!(
        intent,
        ShellIntent::OpenWelcome { project: owner, pane: target } if owner == &project && target == &pane
    )));
    time += 1.0;
    let _ = tab_menu_frame(
        &context,
        &snapshot,
        time,
        pointer(filler, egui::PointerButton::Primary),
    );
    time += FRAME_SECONDS;
    let (intents, _) = tab_menu_frame(
        &context,
        &snapshot,
        time,
        pointer(filler, egui::PointerButton::Primary),
    );
    assert!(
        intents.iter().any(|intent| matches!(
            intent,
            ShellIntent::Editor(taide_native_ui::intents::editor::Intent::NewUntitled { pane: target, .. }) if target == &pane
        )),
        "{intents:?}"
    );
}

fn scoped_frame(
    context: &egui::Context,
    scope: WindowScope,
    snapshot: &ShellSnapshot,
    mut surfaces: Surfaces,
    time: f64,
    events: Vec<egui::Event>,
) -> (Surfaces, Vec<ShellIntent>, egui::FullOutput) {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(
            pos2(0.0, 0.0),
            vec2(WINDOW_SIZE[0], WINDOW_SIZE[1]),
        )),
        time: Some(time),
        events,
        ..Default::default()
    };
    let shell = shell(scope);
    let mut intents = Vec::new();
    let mut output = context.run_ui(input, |ui| {
        intents = shell.show(ui, snapshot, &mut surfaces);
    });
    output.textures_delta.clear();
    (surfaces, intents, output)
}

struct MenuDriver {
    context: egui::Context,
    time: f64,
    surfaces: fn() -> Surfaces,
}

impl MenuDriver {
    fn step(
        &mut self,
        scope: &WindowScope,
        snapshot: &ShellSnapshot,
        events: Vec<egui::Event>,
    ) -> (Surfaces, Vec<ShellIntent>, egui::FullOutput) {
        self.time += 1.0;
        scoped_frame(
            &self.context,
            scope.clone(),
            snapshot,
            (self.surfaces)(),
            self.time,
            events,
        )
    }

    fn open_menu(
        &mut self,
        scope: &WindowScope,
        snapshot: &ShellSnapshot,
        title: &str,
    ) -> egui::FullOutput {
        let (_, _, output) = self.step(scope, snapshot, Vec::new());
        let tab = tab_title_rect(&output, title);
        let _ = self.step(
            scope,
            snapshot,
            pointer(tab.center(), egui::PointerButton::Secondary),
        );
        self.step(scope, snapshot, Vec::new());
        self.step(scope, snapshot, Vec::new()).2
    }

    fn dismiss(
        &mut self,
        scope: &WindowScope,
        snapshot: &ShellSnapshot,
        output: &egui::FullOutput,
    ) {
        let (_, outside) = text_shape(output, "test-only status").unwrap();
        let _ = self.step(
            scope,
            snapshot,
            pointer(outside.center(), egui::PointerButton::Primary),
        );
    }

    fn choose(
        &mut self,
        scope: &WindowScope,
        snapshot: &ShellSnapshot,
        output: &egui::FullOutput,
        key: &str,
    ) -> Vec<ShellIntent> {
        let item = welcome_text_rect(output, key).unwrap_or_else(|| panic!("{key}"));
        self.step(
            scope,
            snapshot,
            pointer(item.center(), egui::PointerButton::Primary),
        )
        .1
    }
}

fn single_slot_snapshot(tabs: Vec<Tab>) -> (ShellSnapshot, ProjectId, ShellSlotId) {
    let mut snapshot = fixture();
    let project = snapshot.projects[0].id.clone();
    let slot = ShellSlotId::new();
    snapshot.shell.tree = Some(ShellSlotTree::Leaf {
        slot_id: slot.clone(),
        project_id: project.clone(),
    });
    snapshot.shell.focused = Some(slot.clone());
    snapshot.layouts.retain(|id, _| id == &project);
    snapshot.projects.truncate(1);
    snapshot.projects[0].root = "/synthetic/root".into();
    let layout = snapshot.layouts.get_mut(&project).unwrap();
    let PaneNode::Leaf {
        tabs: leaf, active, ..
    } = &mut layout.root
    else {
        panic!("expected leaf")
    };
    *active = tabs.first().map(|tab| tab.id.clone());
    *leaf = tabs;
    (snapshot, project, slot)
}

fn synthetic_tab(title: &str, kind: TabKind) -> Tab {
    Tab {
        id: TabId::new(),
        kind,
        title: title.into(),
        pinned: false,
        preview: false,
        dirty: false,
        view_state: None,
    }
}

fn terminal_kind(session: &str) -> TabKind {
    TabKind::Terminal {
        session_id: session.into(),
        cwd: None,
    }
}

#[test]
fn 탭_아이콘은_에이전트가_감지된_터미널만_활동색과_세션_tooltip을_보인다() {
    let activities = [
        ("awaiting", AgentActivity::AwaitingInput, AGENT_AWAITING),
        ("working", AgentActivity::Working, AGENT_WORKING),
        ("idle", AgentActivity::Idle, AGENT_IDLE),
        ("unknown", AgentActivity::Unknown, AGENT_UNKNOWN),
    ];
    let mut tabs = activities
        .iter()
        .map(|(session, ..)| synthetic_tab(session, terminal_kind(session)))
        .collect::<Vec<_>>();
    tabs.extend([
        synthetic_tab("plain", terminal_kind("synthetic-plain")),
        synthetic_tab("fresh", terminal_kind("")),
        synthetic_tab(
            "main.rs",
            TabKind::File {
                path: "/synthetic/root/main.rs".into(),
            },
        ),
    ]);
    let (snapshot, project, _) = single_slot_snapshot(tabs.clone());
    let mut agents = activities
        .iter()
        .map(|(session, activity, _)| {
            let reason =
                (*activity == AgentActivity::AwaitingInput).then_some(BlockedReason::Question);
            rail_agent(session, "claude", *activity, reason)
        })
        .collect::<Vec<_>>();
    agents.push(rail_agent("", "ghost", AgentActivity::Working, None));
    agents.push(rail_agent("main.rs", "file", AgentActivity::Working, None));
    let surfaces = || Surfaces {
        agents: std::collections::HashMap::from([(project.clone(), agents.clone())]),
        ..Default::default()
    };
    let context = egui::Context::default();
    let (recorded, _, _) = scoped_frame(
        &context,
        WindowScope::Main,
        &snapshot,
        surfaces(),
        0.0,
        Vec::new(),
    );
    let agent_color = |tab: &Tab| {
        recorded
            .agent_tab_icons
            .iter()
            .find(|(id, _)| id == &tab.id)
            .unwrap_or_else(|| panic!("{}", tab.title))
            .1
    };
    for (tab, (_, _, color)) in tabs.iter().zip(&activities) {
        assert_eq!(agent_color(tab), Some(*color), "{}", tab.title);
    }
    for tab in &tabs[activities.len()..] {
        assert_eq!(agent_color(tab), None, "{}", tab.title);
    }
    let icon = |tab: &Tab| {
        recorded
            .tab_icons
            .iter()
            .find(|(id, ..)| id == &tab.id)
            .unwrap()
            .1
    };
    let tooltip = |icon: Rect, start: f64| {
        let _ = scoped_frame(
            &context,
            WindowScope::Main,
            &snapshot,
            surfaces(),
            start + TOOLTIP_HOVER_SECONDS,
            vec![egui::Event::PointerMoved(icon.center())],
        );
        let _ = scoped_frame(
            &context,
            WindowScope::Main,
            &snapshot,
            surfaces(),
            start + TOOLTIP_HOVER_SECONDS + TOOLTIP_SETTLE_SECONDS,
            Vec::new(),
        );
        scoped_frame(
            &context,
            WindowScope::Main,
            &snapshot,
            surfaces(),
            start + TOOLTIP_HOVER_SECONDS + TOOLTIP_SETTLE_SECONDS + TOOLTIP_FADE_SECONDS,
            Vec::new(),
        )
        .2
    };
    let output = tooltip(icon(&tabs[0]), 0.0);
    let expected = format!(
        "agent.sessionTooltip: {:?}",
        [("name", "claude"), ("status", "agent.blocked.question")]
    );
    let (_, text) = text_shape(&output, &expected).unwrap_or_else(|| panic!("{expected}"));
    assert!(text.top() >= icon(&tabs[0]).bottom(), "{text:?}");
    let plain = tooltip(icon(&tabs[activities.len()]), TOOLTIP_HOVER_SECONDS * 2.0);
    assert!(
        !texts_of(&plain)
            .iter()
            .any(|text| text.starts_with("agent.sessionTooltip")),
        "{:?}",
        texts_of(&plain)
    );
}

#[test]
fn 탭_메뉴는_주창_파일탭에_탐색기_reveal_rename과_미리보기파일_다시열기를_요청한다() {
    let image = synthetic_tab(
        "pic.png",
        TabKind::File {
            path: "/synthetic/root/assets/pic.png".into(),
        },
    );
    let source = synthetic_tab(
        "lib.rs",
        TabKind::File {
            path: "/synthetic/root/src/lib.rs".into(),
        },
    );
    let terminal = synthetic_tab("term-tab", terminal_kind("synthetic-shell"));
    let (mut snapshot, project, slot) = single_slot_snapshot(vec![image, source, terminal]);
    let mut driver = MenuDriver {
        context: egui::Context::default(),
        time: 0.0,
        surfaces: || Surfaces {
            reopen_with_extension: Some(".png"),
            ..Default::default()
        },
    };
    let main = WindowScope::Main;

    let menu = driver.open_menu(&main, &snapshot, "pic.png");
    let texts = texts_of(&menu);
    let position = |key: &str| {
        texts
            .iter()
            .position(|text| text == key)
            .unwrap_or_else(|| panic!("{key}: {texts:?}"))
    };
    assert!(position("explorer.revealInFinder") < position("tab.revealInExplorerView"));
    assert!(position("tab.revealInExplorerView") < position("tab.rename"));
    assert!(position("tab.rename") < position("tab.openChanges"));
    assert!(position("tab.openChanges") < position("git.fileHistory"));
    assert!(position("git.fileHistory") < position("tab.reopenEditorWith"));
    assert!(position("tab.reopenEditorWith") < position("tab.split"));
    let intents = driver.choose(&main, &snapshot, &menu, "git.fileHistory");
    assert!(
        intents.iter().any(|intent| matches!(
            intent,
            ShellIntent::Git(taide_native_ui::intents::git::Intent::OpenFileHistory { project: owner, path })
                if owner == &project && path == "/synthetic/root/assets/pic.png"
        )),
        "{intents:?}"
    );
    let menu = driver.open_menu(&main, &snapshot, "pic.png");
    let intents = driver.choose(&main, &snapshot, &menu, "tab.openChanges");
    assert!(
        intents.iter().any(|intent| matches!(
            intent,
            ShellIntent::Git(taide_native_ui::intents::git::Intent::OpenTabChanges { project: owner, path, title, window: None })
                if owner == &project && path == "/synthetic/root/assets/pic.png" && title == "pic.png (diff)"
        )),
        "{intents:?}"
    );
    let menu = driver.open_menu(&main, &snapshot, "pic.png");
    let intents = driver.choose(&main, &snapshot, &menu, "tab.revealInExplorerView");
    assert!(
        intents.iter().any(|intent| matches!(
            intent,
            ShellIntent::ExplorerSearch(explorer_search::Intent::RevealInExplorer { project: owner, slot: target, path, rename: false })
                if owner == &project && target == &slot && path == "/synthetic/root/assets/pic.png"
        )),
        "{intents:?}"
    );
    let menu = driver.open_menu(&main, &snapshot, "pic.png");
    let intents = driver.choose(&main, &snapshot, &menu, "tab.rename");
    assert!(
        intents.iter().any(|intent| matches!(
            intent,
            ShellIntent::ExplorerSearch(explorer_search::Intent::RevealInExplorer { project: owner, slot: target, path, rename: true })
                if owner == &project && target == &slot && path == "/synthetic/root/assets/pic.png"
        )),
        "{intents:?}"
    );
    for (key, expected_preview) in [
        ("explorer.openWithEditor", false),
        ("explorer.openWithPreview", true),
    ] {
        let menu = driver.open_menu(&main, &snapshot, "pic.png");
        let submenu = welcome_text_rect(&menu, "tab.reopenEditorWith").unwrap();
        let _ = driver.step(
            &main,
            &snapshot,
            vec![egui::Event::PointerMoved(submenu.center())],
        );
        let mut output = None;
        for _ in 0..WHEEL_SETTLE_FRAMES {
            output = Some(driver.step(&main, &snapshot, Vec::new()).2);
        }
        let intents = driver.choose(&main, &snapshot, &output.unwrap(), key);
        assert!(
            intents.iter().any(|intent| matches!(
                intent,
                ShellIntent::Preview(taide_native_ui::intents::preview::Intent::ReopenWith { path, preview })
                    if path == "/synthetic/root/assets/pic.png" && *preview == expected_preview
            )),
            "{key}: {intents:?}"
        );
    }

    let menu = driver.open_menu(&main, &snapshot, "lib.rs");
    let texts = texts_of(&menu);
    assert!(texts.iter().any(|text| text == "tab.rename"), "{texts:?}");
    assert!(
        !texts.iter().any(|text| text == "tab.reopenEditorWith"),
        "{texts:?}"
    );
    driver.dismiss(&main, &snapshot, &menu);
    let menu = driver.open_menu(&main, &snapshot, "term-tab");
    let texts = texts_of(&menu);
    assert!(texts.iter().any(|text| text == "tab.split"), "{texts:?}");
    for hidden in [
        "tab.revealInExplorerView",
        "tab.rename",
        "tab.reopenEditorWith",
    ] {
        assert!(!texts.iter().any(|text| text == hidden), "{hidden}");
    }
    driver.dismiss(&main, &snapshot, &menu);

    let layout = snapshot.layouts.get_mut(&project).unwrap();
    let auxiliary = layout.root.clone();
    layout.auxiliary_windows.push(AuxWindowLayout {
        slot: AUX_SLOT,
        root: auxiliary,
        focused_pane: layout.focused_pane.clone(),
    });
    let auxiliary = WindowScope::Auxiliary {
        project: project.clone(),
        slot: AUX_SLOT,
    };
    let menu = driver.open_menu(&auxiliary, &snapshot, "pic.png");
    let texts = texts_of(&menu);
    for shown in [
        "tab.reopenEditorWith",
        "tab.revealInExplorerView",
        "tab.rename",
    ] {
        assert!(texts.iter().any(|text| text == shown), "{shown}: {texts:?}");
    }
}

fn move_to_window_label(slot: u32) -> String {
    format!(
        "tab.moveToWindowNumbered: {:?}",
        [("slot", slot.to_string().as_str())]
    )
}

#[test]
fn 탭_메뉴는_새창_메인창_다른창_이동과_보조창_탐색기_reveal_rename을_요청한다() {
    const OTHER_AUX_SLOT: u32 = AUX_SLOT + 1;
    let source = synthetic_tab(
        "lib.rs",
        TabKind::File {
            path: "/synthetic/root/src/lib.rs".into(),
        },
    );
    let terminal = synthetic_tab("term-tab", terminal_kind("synthetic-shell"));
    let (mut snapshot, project, _) = single_slot_snapshot(vec![source.clone(), terminal]);
    let mut driver = MenuDriver {
        context: egui::Context::default(),
        time: 0.0,
        surfaces: Surfaces::default,
    };
    let main = WindowScope::Main;
    let moved = |intents: &[ShellIntent], expected: &TabWindowTarget| {
        intents.iter().any(|intent| {
            matches!(
                intent,
                ShellIntent::MoveTabToWindow { tab, target } if tab == &source.id && target == expected
            )
        })
    };

    let menu = driver.open_menu(&main, &snapshot, "lib.rs");
    let texts = texts_of(&menu);
    let position = |texts: &[String], key: &str| {
        texts
            .iter()
            .position(|text| text == key)
            .unwrap_or_else(|| panic!("{key}: {texts:?}"))
    };
    assert!(position(&texts, "tab.split") < position(&texts, "tab.moveToNewWindow"));
    assert!(!texts.iter().any(|text| text == "tab.moveToMainWindow"));
    assert!(
        !texts
            .iter()
            .any(|text| text.starts_with("tab.moveToWindowNumbered")),
        "{texts:?}"
    );
    let intents = driver.choose(&main, &snapshot, &menu, "tab.moveToNewWindow");
    assert!(
        moved(&intents, &TabWindowTarget::NewAuxiliary),
        "{intents:?}"
    );

    let layout = snapshot.layouts.get_mut(&project).unwrap();
    for slot in [AUX_SLOT, OTHER_AUX_SLOT] {
        let root = layout.root.clone();
        layout.auxiliary_windows.push(AuxWindowLayout {
            slot,
            root,
            focused_pane: layout.focused_pane.clone(),
        });
    }
    let menu = driver.open_menu(&main, &snapshot, "lib.rs");
    let texts = texts_of(&menu);
    assert!(
        position(&texts, "tab.moveToNewWindow") < position(&texts, &move_to_window_label(AUX_SLOT))
    );
    assert!(
        position(&texts, &move_to_window_label(AUX_SLOT))
            < position(&texts, &move_to_window_label(OTHER_AUX_SLOT))
    );
    assert!(!texts.iter().any(|text| text == "tab.moveToMainWindow"));
    let intents = driver.choose(
        &main,
        &snapshot,
        &menu,
        &move_to_window_label(OTHER_AUX_SLOT),
    );
    assert!(
        moved(
            &intents,
            &TabWindowTarget::Existing {
                slot: OTHER_AUX_SLOT
            }
        ),
        "{intents:?}"
    );

    let auxiliary = WindowScope::Auxiliary {
        project: project.clone(),
        slot: AUX_SLOT,
    };
    let menu = driver.open_menu(&auxiliary, &snapshot, "lib.rs");
    let texts = texts_of(&menu);
    assert!(
        position(&texts, "explorer.revealInFinder") < position(&texts, "tab.revealInExplorerView")
    );
    assert!(position(&texts, "tab.revealInExplorerView") < position(&texts, "tab.rename"));
    assert!(position(&texts, "tab.moveToNewWindow") < position(&texts, "tab.moveToMainWindow"));
    assert!(
        position(&texts, "tab.moveToMainWindow")
            < position(&texts, &move_to_window_label(OTHER_AUX_SLOT))
    );
    assert!(
        !texts
            .iter()
            .any(|text| text == &move_to_window_label(AUX_SLOT)),
        "{texts:?}"
    );
    let intents = driver.choose(&auxiliary, &snapshot, &menu, "tab.moveToMainWindow");
    assert!(moved(&intents, &TabWindowTarget::Main), "{intents:?}");
    for (key, expected_rename) in [("tab.revealInExplorerView", false), ("tab.rename", true)] {
        let menu = driver.open_menu(&auxiliary, &snapshot, "lib.rs");
        let intents = driver.choose(&auxiliary, &snapshot, &menu, key);
        assert!(
            intents.iter().any(|intent| matches!(
                intent,
                ShellIntent::ExplorerSearch(explorer_search::Intent::RevealInAuxiliaryExplorer { project: owner, slot, path, rename })
                    if owner == &project
                        && *slot == AUX_SLOT
                        && path == "/synthetic/root/src/lib.rs"
                        && *rename == expected_rename
            )),
            "{key}: {intents:?}"
        );
        assert!(
            !intents.iter().any(|intent| matches!(
                intent,
                ShellIntent::ExplorerSearch(explorer_search::Intent::RevealInExplorer { .. })
            )),
            "{key}: {intents:?}"
        );
    }

    let menu = driver.open_menu(&auxiliary, &snapshot, "term-tab");
    let texts = texts_of(&menu);
    for shown in ["tab.moveToNewWindow", "tab.moveToMainWindow"] {
        assert!(texts.iter().any(|text| text == shown), "{shown}: {texts:?}");
    }
    for hidden in ["tab.revealInExplorerView", "tab.rename"] {
        assert!(!texts.iter().any(|text| text == hidden), "{hidden}");
    }
}

fn title_frame(
    context: &egui::Context,
    scope: WindowScope,
    snapshot: &ShellSnapshot,
    width: f32,
) -> (Surfaces, egui::FullOutput) {
    let shell = shell(scope);
    let mut surfaces = Surfaces {
        branch: Some(SYNTHETIC_BRANCH),
        ..Default::default()
    };
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                pos2(0.0, 0.0),
                vec2(width, WINDOW_SIZE[1]),
            )),
            ..Default::default()
        },
        |ui| {
            shell.show(ui, snapshot, &mut surfaces);
        },
    );
    output.textures_delta.clear();
    (surfaces, output)
}

fn has_title(output: &egui::FullOutput, text: &str) -> bool {
    text_shape(output, text).is_some_and(|(_, rect)| rect.bottom() <= TITLE_HEIGHT)
}

#[test]
fn 제목줄은_branch를_아이콘과_보이고_창폭이_좁으면_branch와_프로젝트를_차례로_숨긴다() {
    const WIDE: f32 = 1100.0;
    const MEDIUM: f32 = 900.0;
    const NARROW: f32 = 700.0;
    let source = synthetic_tab(
        "lib.rs",
        TabKind::File {
            path: "/synthetic/root/src/lib.rs".into(),
        },
    );
    let (mut snapshot, project, _) = single_slot_snapshot(vec![source]);
    let name = snapshot.projects[0].name.clone();
    let layout = snapshot.layouts.get_mut(&project).unwrap();
    let root = layout.root.clone();
    layout.auxiliary_windows.push(AuxWindowLayout {
        slot: AUX_SLOT,
        root,
        focused_pane: layout.focused_pane.clone(),
    });
    let scopes = [
        WindowScope::Main,
        WindowScope::Auxiliary {
            project: project.clone(),
            slot: AUX_SLOT,
        },
    ];
    for scope in scopes {
        let context = egui::Context::default();
        let (wide, output) = title_frame(&context, scope.clone(), &snapshot, WIDE);
        let (_, title) =
            text_shape(&output, "lib.rs").unwrap_or_else(|| panic!("{:?}", texts_of(&output)));
        let (_, secondary) =
            text_shape(&output, &name).unwrap_or_else(|| panic!("{:?}", texts_of(&output)));
        let (_, branch) = text_shape(&output, SYNTHETIC_BRANCH)
            .unwrap_or_else(|| panic!("{:?}", texts_of(&output)));
        let [(icon, color)] = wide.title_branch_icons.as_slice() else {
            panic!("{:?}", wide.title_branch_icons)
        };
        assert_eq!(*color, COLOR);
        assert_eq!(
            icon.size(),
            vec2(TITLE_BRANCH_ICON_SIDE, TITLE_BRANCH_ICON_SIDE)
        );
        assert!(title.right() <= secondary.left(), "{title:?} {secondary:?}");
        assert!(secondary.right() <= icon.left(), "{secondary:?} {icon:?}");
        assert!(icon.right() <= branch.left(), "{icon:?} {branch:?}");
        assert!(
            icon.top() >= 0.0 && icon.bottom() <= TITLE_HEIGHT,
            "{icon:?}"
        );
        assert!(branch.bottom() <= TITLE_HEIGHT, "{branch:?}");
        let center = (title.left() + branch.right()) / 2.0;
        assert!(
            (center - WIDE / 2.0).abs() <= TITLE_CENTER_TOLERANCE,
            "{title:?} {branch:?}"
        );

        let (medium, output) = title_frame(&context, scope.clone(), &snapshot, MEDIUM);
        assert!(
            has_title(&output, &name) && has_title(&output, "window.titleSeparator"),
            "{:?}",
            texts_of(&output)
        );
        assert!(text_shape(&output, SYNTHETIC_BRANCH).is_none());
        assert!(medium.title_branch_icons.is_empty());

        let (narrow, output) = title_frame(&context, scope, &snapshot, NARROW);
        let texts = texts_of(&output);
        assert!(
            !has_title(&output, &name) && !has_title(&output, "window.titleSeparator"),
            "{texts:?}"
        );
        let (_, title) = text_shape(&output, "lib.rs").unwrap_or_else(|| panic!("{texts:?}"));
        assert!(title.bottom() <= TITLE_HEIGHT, "{title:?}");
        assert!(text_shape(&output, SYNTHETIC_BRANCH).is_none());
        assert!(narrow.title_branch_icons.is_empty());
    }
}

#[test]
fn 제목줄은_탭_제목이_비면_프로젝트_보조_텍스트를_붙이지_않는다() {
    const WIDE: f32 = 1100.0;
    let untitled = synthetic_tab(
        "",
        TabKind::File {
            path: "/synthetic/root/src/lib.rs".into(),
        },
    );
    let (snapshot, _, _) = single_slot_snapshot(vec![untitled]);
    let context = egui::Context::default();
    let (surfaces, output) = title_frame(&context, WindowScope::Main, &snapshot, WIDE);
    let texts = texts_of(&output);
    assert!(
        !texts
            .iter()
            .any(|text| text.contains("window.titleSeparator")),
        "{texts:?}"
    );
    let (_, branch) = text_shape(&output, SYNTHETIC_BRANCH).unwrap_or_else(|| panic!("{texts:?}"));
    let [(icon, _)] = surfaces.title_branch_icons.as_slice() else {
        panic!("{:?}", surfaces.title_branch_icons)
    };
    let center = (icon.left() + branch.right()) / 2.0;
    assert!(
        (center - WIDE / 2.0).abs() <= TITLE_CENTER_TOLERANCE,
        "{icon:?} {branch:?}"
    );
}

#[test]
fn rail_추가메뉴는_경로_finder_최근프로젝트와_root누락_비활성을_보인다() {
    let snapshot = fixture();
    let recent = vec![
        WelcomeRecent {
            id: ProjectId::new(),
            name: "gamma".into(),
            root: "/work/gamma".into(),
            root_missing: false,
        },
        WelcomeRecent {
            id: ProjectId::new(),
            name: "delta".into(),
            root: "/work/delta".into(),
            root_missing: true,
        },
    ];
    let shell = shell(WindowScope::Main);
    let context = egui::Context::default();
    context.enable_accesskit();
    let run = |time: f64, events: Vec<egui::Event>| {
        let mut surfaces = Surfaces {
            rail: recent.clone(),
            ..Default::default()
        };
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                pos2(0.0, 0.0),
                vec2(WINDOW_SIZE[0], WINDOW_SIZE[1]),
            )),
            time: Some(time),
            events,
            ..Default::default()
        };
        let mut intents = Vec::new();
        let mut output = context.run_ui(input, |ui| {
            intents = shell.show(ui, &snapshot, &mut surfaces);
        });
        output.textures_delta.clear();
        (intents, output)
    };
    let (_, output) = run(0.0, Vec::new());
    let add = output
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update.nodes.iter().find_map(|(_, node)| {
                (node.label() == Some("sidebar.addProjectMenu"))
                    .then(|| node.bounds())
                    .flatten()
            })
        })
        .map(|bounds| {
            Rect::from_min_max(
                pos2(bounds.x0 as f32, bounds.y0 as f32),
                pos2(bounds.x1 as f32, bounds.y1 as f32),
            )
        })
        .expect("add menu button is in the accessibility tree");
    let _ = run(
        FRAME_SECONDS,
        pointer(add.center(), egui::PointerButton::Primary),
    );
    run(FRAME_SECONDS * 2.0, Vec::new());
    let (_, output) = run(MENU_SETTLE_SECONDS + FRAME_SECONDS * 2.0, Vec::new());
    let texts = texts_of(&output);
    for key in [
        "sidebar.openByPath",
        "sidebar.openViaFinder",
        "app.recentItems",
    ] {
        assert!(texts.iter().any(|text| text == key), "{key}: {texts:?}");
    }
    assert_menu_items_without_icons(&output, &["sidebar.openByPath", "sidebar.openViaFinder"]);
    recent_row_lines(&output, "gamma", "/work/gamma");
    assert_root_missing_icon(
        &context,
        &output,
        "delta",
        "app.recentProjectRootMissing /work/delta",
    );
    let delta = welcome_text_rect(&output, "delta").unwrap();
    let (intents, _) = run(
        MENU_SETTLE_SECONDS + FRAME_SECONDS * 3.0,
        pointer(delta.center(), egui::PointerButton::Primary),
    );
    assert!(
        !intents
            .iter()
            .any(|intent| matches!(intent, ShellIntent::SelectRecentProject { .. }))
    );
    let (_, output) = run(MENU_SETTLE_SECONDS + FRAME_SECONDS * 4.0, Vec::new());
    let by_path = welcome_text_rect(&output, "sidebar.openByPath").unwrap();
    let (intents, _) = run(
        MENU_SETTLE_SECONDS + FRAME_SECONDS * 5.0,
        pointer(by_path.center(), egui::PointerButton::Primary),
    );
    assert!(
        intents
            .iter()
            .any(|intent| matches!(intent, ShellIntent::OpenProjectByPath))
    );
}

#[test]
fn rail_추가메뉴의_finder와_최근_프로젝트_항목은_폴더_선택과_그_root_열기를_요청한다() {
    let snapshot = fixture();
    let gamma = WelcomeRecent {
        id: ProjectId::new(),
        name: "gamma".into(),
        root: "/work/gamma".into(),
        root_missing: false,
    };
    let surfaces = || Surfaces {
        rail: vec![gamma.clone()],
        ..Default::default()
    };
    let choose = |text: &str| {
        let context = egui::Context::default();
        context.enable_accesskit();
        let (_, _, output) = rail_frame(&context, &snapshot, surfaces(), 0.0, Vec::new());
        let (add, _) = access_node(&output, "sidebar.addProjectMenu").expect("add menu button");
        rail_frame(
            &context,
            &snapshot,
            surfaces(),
            FRAME_SECONDS,
            pointer(add.center(), egui::PointerButton::Primary),
        );
        let (_, _, output) = rail_frame(
            &context,
            &snapshot,
            surfaces(),
            FRAME_SECONDS * 2.0,
            Vec::new(),
        );
        let item = welcome_text_rect(&output, text).unwrap_or_else(|| panic!("{text}"));
        rail_frame(
            &context,
            &snapshot,
            surfaces(),
            FRAME_SECONDS * 3.0,
            pointer(item.center(), egui::PointerButton::Primary),
        )
        .1
    };

    let intents = choose("sidebar.openViaFinder");
    assert!(
        intents
            .iter()
            .any(|intent| matches!(intent, ShellIntent::OpenFolder)),
        "{intents:?}"
    );
    let intents = choose("gamma");
    assert!(
        intents.iter().any(|intent| matches!(
            intent,
            ShellIntent::SelectRecentProject { project, root }
                if *project == gamma.id && root == "/work/gamma"
        )),
        "{intents:?}"
    );
}

#[test]
fn rail_추가메뉴의_최근_행은_원본_dropdown_menu_item처럼_px_2_py_1_5에_text_sm_이름과_text_xs_경로를_한줄로_말줄임하고_hover에만_menu_item_hover를_깐다()
 {
    const ITEM_PADDING: egui::Vec2 = vec2(8.0, 6.0);
    const NAME_FONT_SIZE: f32 = 14.0;
    const NAME_LINE_HEIGHT: f32 = 20.0;
    const DETAIL_FONT_SIZE: f32 = 12.0;
    const DETAIL_LINE_HEIGHT: f32 = 16.0;
    const ITEM_MAX_WIDTH: f32 = 288.0;
    const ITEM_RADIUS: u8 = 4;
    const LONG_REPEAT: usize = 40;
    const FADED_IN_SECONDS: f64 = 1.0;
    const NAME_COLOR: Color32 = Color32::from_rgb(0xcd, 0xd6, 0xf4);
    const DETAIL_COLOR: Color32 = Color32::from_rgb(0xa6, 0xad, 0xc8);
    let recent = vec![
        WelcomeRecent {
            id: ProjectId::new(),
            name: "gamma".into(),
            root: "/work/gamma".into(),
            root_missing: false,
        },
        WelcomeRecent {
            id: ProjectId::new(),
            name: "delta".into(),
            root: "/work/delta".into(),
            root_missing: true,
        },
        WelcomeRecent {
            id: ProjectId::new(),
            name: "long-project-name-".repeat(LONG_REPEAT),
            root: format!("/work/{}", "deep/".repeat(LONG_REPEAT)),
            root_missing: false,
        },
    ];
    let snapshot = fixture();
    let mut shell = shell(WindowScope::Main);
    shell.colors.foreground = NAME_COLOR;
    shell.colors.muted = DETAIL_COLOR;
    let context = egui::Context::default();
    context.enable_accesskit();
    let run = |time: f64, events: Vec<egui::Event>| {
        let mut surfaces = Surfaces {
            rail: recent.clone(),
            ..Default::default()
        };
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                pos2(0.0, 0.0),
                vec2(WINDOW_SIZE[0], WINDOW_SIZE[1]),
            )),
            time: Some(time),
            events,
            ..Default::default()
        };
        let mut output = context.run_ui(input, |ui| {
            shell.show(ui, &snapshot, &mut surfaces);
        });
        output.textures_delta.clear();
        output
    };
    let output = run(0.0, Vec::new());
    let (add, _) = access_node(&output, "sidebar.addProjectMenu").expect("add menu button");
    run(
        FRAME_SECONDS,
        pointer(add.center(), egui::PointerButton::Primary),
    );
    run(FRAME_SECONDS * 2.0, Vec::new());
    let output = run(MENU_SETTLE_SECONDS + FRAME_SECONDS * 2.0, Vec::new());
    let mut failures = Vec::new();
    let mut rows = Vec::new();
    for project in &recent {
        let detail = if project.root_missing {
            format!("app.recentProjectRootMissing {}", project.root)
        } else {
            project.root.clone()
        };
        let (Some((row, _)), Some((name_position, name)), Some((detail_position, path))) = (
            access_node(&output, &format!("{}\n{detail}", project.name)),
            text_galley(&output, &project.name),
            text_galley(&output, &detail),
        ) else {
            failures.push(format!("{}: row or lines missing", project.name));
            continue;
        };
        let name_rect = name.rect.translate(name_position.to_vec2());
        let detail_rect = path.rect.translate(detail_position.to_vec2());
        let name_format = &name.job.sections[0].format;
        let detail_format = &path.job.sections[0].format;
        let looks = (
            name_format.font_id.size,
            name_rect.height(),
            name_format.color,
            detail_format.font_id.size,
            detail_rect.height(),
            detail_format.color,
        );
        let expected = (
            NAME_FONT_SIZE,
            NAME_LINE_HEIGHT,
            NAME_COLOR,
            DETAIL_FONT_SIZE,
            DETAIL_LINE_HEIGHT,
            DETAIL_COLOR,
        );
        if looks != expected {
            failures.push(format!(
                "{}: (name size, line, color, path size, line, color) {looks:?}, expected {expected:?}",
                project.name
            ));
        }
        let near = |actual: f32, expected: f32| (actual - expected).abs() <= RECENT_ROW_TOLERANCE;
        if !(near(name_rect.left(), row.left() + ITEM_PADDING.x)
            && near(name_rect.top(), row.top() + ITEM_PADDING.y)
            && near(detail_rect.top(), name_rect.bottom())
            && near(row.bottom(), detail_rect.bottom() + ITEM_PADDING.y)
            && row.width() <= ITEM_MAX_WIDTH + RECENT_ROW_TOLERANCE
            && name_rect.right() <= row.right() - ITEM_PADDING.x + RECENT_ROW_TOLERANCE
            && detail_rect.right() <= row.right() - ITEM_PADDING.x + RECENT_ROW_TOLERANCE)
        {
            failures.push(format!(
                "{}: row {row:?}, name {name_rect:?}, path {detail_rect:?}",
                project.name
            ));
        }
        if project.name.len() > ITEM_MAX_WIDTH as usize && !(name.elided && path.elided) {
            failures.push(format!(
                "{}: name elided {}, path elided {}",
                project.name, name.elided, path.elided
            ));
        }
        rows.push((project.root_missing, row));
    }
    let hover = taide_native_ui::ui_tokens::Tokens::resolve(&context).menu_item_hover;
    for (index, (is_disabled, row)) in rows.iter().enumerate() {
        let time = FADED_IN_SECONDS + FRAME_SECONDS * (index * 2) as f64;
        run(time, vec![egui::Event::PointerMoved(row.center())]);
        let output = run(time + FRAME_SECONDS, Vec::new());
        let highlights = flat_shapes(&output)
            .into_iter()
            .filter_map(|shape| match shape {
                egui::Shape::Rect(rect)
                    if rect.fill == hover
                        && (rect.rect.min - row.min).length() <= RECENT_ROW_TOLERANCE
                        && (rect.rect.max - row.max).length() <= RECENT_ROW_TOLERANCE =>
                {
                    Some(rect.corner_radius)
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        let expected = if *is_disabled {
            Vec::new()
        } else {
            vec![CornerRadius::same(ITEM_RADIUS)]
        };
        if highlights != expected {
            let under = flat_shapes(&output)
                .into_iter()
                .filter_map(|shape| match shape {
                    egui::Shape::Rect(rect) if rect.rect.contains(row.center()) => {
                        Some((rect.rect, rect.fill))
                    }
                    _ => None,
                })
                .collect::<Vec<_>>();
            failures.push(format!(
                "row {index} {row:?} hovered: highlights {highlights:?}, expected {expected:?} ({hover:?}), fills under the pointer {under:?}"
            ));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn rail_설정_버튼은_추가메뉴_아래_40px_톱니_아이콘에_오른쪽_tooltip을_달고_클릭하면_설정을_연다() {
    const SETTINGS_ICON_SIDE: f32 = 20.0;
    const SETTINGS_LABEL: &str = "sidebar.settingsAriaLabel";
    let snapshot = fixture();
    let context = egui::Context::default();
    context.enable_accesskit();
    let (surfaces, _, output) =
        rail_frame(&context, &snapshot, Surfaces::default(), 0.0, Vec::new());
    let (button, _) = access_node(&output, SETTINGS_LABEL).expect("a named settings button");
    assert_eq!(button.size(), vec2(RAIL_BUTTON_SIDE, RAIL_BUTTON_SIDE));
    assert!(button.right() <= PROJECT_RAIL_WIDTH);
    let (add, _) = access_node(&output, "sidebar.addProjectMenu").unwrap();
    assert!(button.top() > add.bottom(), "{button:?} sits below {add:?}");
    let icons = lucide_rects(&context, &output, Lucide::Settings, SETTINGS_ICON_SIDE);
    let [icon] = icons.as_slice() else {
        panic!("one lucide Settings icon: {icons:?}")
    };
    assert_eq!(icon.size(), vec2(SETTINGS_ICON_SIDE, SETTINGS_ICON_SIDE));
    assert!((icon.center() - button.center()).length() <= PIXEL_SNAP_TOLERANCE);
    assert!(
        !texts_of(&output).iter().any(|text| text == SETTINGS_LABEL),
        "the label is the tooltip and the accessible name, not painted text"
    );
    let (_, side, lines) = surfaces
        .tooltips
        .iter()
        .find(|(rect, ..)| *rect == button)
        .expect("the settings button carries a tooltip");
    assert_eq!(*side, egui::RectAlign::RIGHT);
    assert_eq!(*lines, vec![TooltipLine::text(SETTINGS_LABEL)]);

    let (_, intents, _) = rail_frame(
        &context,
        &snapshot,
        Surfaces::default(),
        FRAME_SECONDS,
        pointer(button.center(), egui::PointerButton::Primary),
    );
    assert!(
        intents.iter().any(|intent| matches!(
            intent,
            ShellIntent::Settings(taide_native_ui::intents::settings::Intent::OpenSettings)
        )),
        "{intents:?}"
    );
}

fn group_descendant_labels(output: &egui::FullOutput, label: &str) -> Option<Vec<String>> {
    let update = output.platform_output.accesskit_update.as_ref()?;
    let nodes: std::collections::HashMap<_, _> =
        update.nodes.iter().map(|(id, node)| (*id, node)).collect();
    let (_, group) = update.nodes.iter().find(|(_, node)| {
        node.role() == egui::accesskit::Role::Group && node.label() == Some(label)
    })?;
    let mut pending = group.children().to_vec();
    let mut labels = Vec::new();
    while let Some(id) = pending.pop() {
        if let Some(node) = nodes.get(&id) {
            labels.extend(node.label().map(str::to_owned));
            pending.extend_from_slice(node.children());
        }
    }
    labels.sort();
    Some(labels)
}

fn rail_divider_rows(output: &egui::FullOutput) -> Vec<f32> {
    flat_shapes(output)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::LineSegment { points, stroke }
                if stroke.color == COLOR
                    && points[0].y == points[1].y
                    && points[0].x.abs() <= PIXEL_SNAP_TOLERANCE
                    && (points[1].x - PROJECT_RAIL_WIDTH).abs() <= PIXEL_SNAP_TOLERANCE =>
            {
                Some(points[0].y)
            }
            _ => None,
        })
        .collect()
}

#[test]
fn rail은_그룹마다_이름있는_group으로_묶고_그룹과_미분류가_함께일_때만_미분류_위에_구분선을_긋는다()
{
    const UNGROUPED_LABEL: &str = "projectGroup.ungrouped";
    const UNGROUPED_PADDING_TOP: f32 = 4.0;
    let mut snapshot = fixture();
    let template = snapshot.projects[0].clone();
    snapshot.projects.push(ProjectRef {
        id: ProjectId::new(),
        name: "third".into(),
        ..template
    });
    let names: Vec<String> = snapshot
        .projects
        .iter()
        .map(|project| project.name.clone())
        .collect();
    let sorted = |mut labels: Vec<String>| {
        labels.sort();
        labels
    };
    snapshot.groups = vec![ProjectGroup {
        id: ProjectGroupId::new(),
        name: "synthetic-group".into(),
        color: None,
        members: vec![snapshot.projects[0].id.clone()],
        collapsed: false,
    }];
    let context = egui::Context::default();
    context.enable_accesskit();
    let (_, _, output) = rail_frame(&context, &snapshot, Surfaces::default(), 0.0, Vec::new());
    assert_eq!(
        group_descendant_labels(&output, "synthetic-group"),
        Some(sorted(vec!["synthetic-group".into(), names[0].clone()]))
    );
    assert_eq!(
        group_descendant_labels(&output, UNGROUPED_LABEL),
        Some(sorted(vec![names[1].clone(), names[2].clone()]))
    );
    let member = rail_node(&output, &names[0]);
    let first_ungrouped = rail_node(&output, &names[1]);
    let rows = rail_divider_rows(&output);
    let [divider] = rows.as_slice() else {
        panic!("one divider above the ungrouped projects: {rows:?}")
    };
    assert!(*divider > member.bottom(), "{divider} {member:?}");
    assert!(
        (first_ungrouped.top() - divider - CSS_BORDER_WIDTH - UNGROUPED_PADDING_TOP).abs()
            <= PIXEL_SNAP_TOLERANCE,
        "border-t then pt-1: {divider} {first_ungrouped:?}"
    );

    snapshot.groups[0].members = snapshot
        .projects
        .iter()
        .map(|project| project.id.clone())
        .collect();
    let (_, _, output) = rail_frame(
        &context,
        &snapshot,
        Surfaces::default(),
        FRAME_SECONDS,
        Vec::new(),
    );
    assert!(rail_divider_rows(&output).is_empty());
    assert_eq!(
        group_descendant_labels(&output, UNGROUPED_LABEL),
        Some(Vec::new())
    );

    snapshot.groups.clear();
    let (_, _, output) = rail_frame(
        &context,
        &snapshot,
        Surfaces::default(),
        FRAME_SECONDS * 2.0,
        Vec::new(),
    );
    assert!(rail_divider_rows(&output).is_empty());
    assert_eq!(
        group_descendant_labels(&output, UNGROUPED_LABEL),
        Some(sorted(names.clone()))
    );
}

const RAIL_BORDER: Color32 = Color32::from_rgb(21, 22, 23);
const RETINA_PIXELS_PER_POINT: f32 = 2.0;

fn vertical_line_columns_after_pixel_snapping(
    x: f32,
    stroke: Stroke,
    pixels_per_point: f32,
) -> egui::Rangef {
    let mut center = x;
    stroke.round_center_to_pixel(pixels_per_point, &mut center);
    egui::Rangef::new(center - stroke.width / 2.0, center + stroke.width / 2.0)
}

#[test]
fn 프로젝트_rail_오른쪽_경계선은_원본_border_r처럼_rail_안_마지막_1px에_app_border로_그려_옆_탐색기_배경에_덮이지_않는다()
 {
    let mut shell = shell(WindowScope::Main);
    shell.colors.border = RAIL_BORDER;
    let context = egui::Context::default();
    let (_, output) = frame(&context, &shell, &fixture(), 0.0, Vec::new());
    assert!(context.tessellation_options(|options| options.round_line_segments_to_pixels));
    let shapes = flat_shapes(&output);
    let borders = shapes
        .iter()
        .enumerate()
        .filter_map(|(index, shape)| match shape {
            egui::Shape::LineSegment { points, stroke }
                if stroke.color == RAIL_BORDER
                    && points[0].x == points[1].x
                    && (points[0].x - PROJECT_RAIL_WIDTH).abs() <= CSS_BORDER_WIDTH =>
            {
                Some((index, *points, *stroke))
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    let [(index, points, stroke)] = borders.as_slice() else {
        panic!("one rail right border: {borders:?}")
    };
    assert_eq!(stroke.width, CSS_BORDER_WIDTH);
    let body = window_body();
    assert_eq!(
        egui::Rangef::new(points[0].y, points[1].y).as_positive(),
        body.y_range()
    );
    let inside = egui::Rangef::new(PROJECT_RAIL_WIDTH - CSS_BORDER_WIDTH, PROJECT_RAIL_WIDTH);
    let mut failures = Vec::new();
    for pixels_per_point in [1.0, RETINA_PIXELS_PER_POINT] {
        let columns =
            vertical_line_columns_after_pixel_snapping(points[0].x, *stroke, pixels_per_point);
        if columns != inside {
            failures.push(format!("ppp={pixels_per_point}: columns {columns:?}"));
        }
        let covering = shapes[index + 1..]
            .iter()
            .filter_map(|shape| match shape {
                egui::Shape::Rect(rect)
                    if rect.fill.a() > 0
                        && rect.rect.x_range().intersection(columns).span() > 0.0
                        && rect.rect.y_range().intersection(body.y_range()).span() > 0.0 =>
                {
                    Some(rect.rect)
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        if !covering.is_empty() {
            failures.push(format!("ppp={pixels_per_point}: covered by {covering:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

fn rail_frame(
    context: &egui::Context,
    snapshot: &ShellSnapshot,
    mut surfaces: Surfaces,
    time: f64,
    events: Vec<egui::Event>,
) -> (Surfaces, Vec<ShellIntent>, egui::FullOutput) {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(
            pos2(0.0, 0.0),
            vec2(WINDOW_SIZE[0], WINDOW_SIZE[1]),
        )),
        time: Some(time),
        events,
        ..Default::default()
    };
    let mut intents = Vec::new();
    let mut output = context.run_ui(input, |ui| {
        intents.extend(shell(WindowScope::Main).show(ui, snapshot, &mut surfaces));
    });
    output.textures_delta.clear();
    (surfaces, intents, output)
}

fn access_node(
    output: &egui::FullOutput,
    label: &str,
) -> Option<(Rect, Option<egui::accesskit::Toggled>)> {
    output
        .platform_output
        .accesskit_update
        .as_ref()?
        .nodes
        .iter()
        .find_map(|(_, node)| {
            (node.label() == Some(label)).then(|| {
                node.bounds().map(|bounds| {
                    (
                        Rect::from_min_max(
                            pos2(bounds.x0 as f32, bounds.y0 as f32),
                            pos2(bounds.x1 as f32, bounds.y1 as f32),
                        ),
                        node.toggled(),
                    )
                })
            })?
        })
}

fn text_shape<'a>(
    output: &'a egui::FullOutput,
    text: &str,
) -> Option<(&'a egui::epaint::TextShape, Rect)> {
    output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(shape) if shape.galley.text() == text => {
                Some((shape, shape.visual_bounding_rect()))
            }
            _ => None,
        })
}

fn glyph_color(text: &egui::epaint::TextShape) -> Color32 {
    text.override_text_color
        .or_else(|| {
            let baked = text.galley.job.sections.first()?.format.color;
            (baked != Color32::PLACEHOLDER).then_some(baked)
        })
        .unwrap_or(text.fallback_color)
}

fn tab_title_rect(output: &egui::FullOutput, title: &str) -> Rect {
    flat_shapes(output)
        .into_iter()
        .find_map(|shape| match shape {
            egui::Shape::Text(shape)
                if shape.galley.text() == title && shape.pos.y >= TITLE_HEIGHT =>
            {
                Some(shape.visual_bounding_rect())
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("{title}"))
}

fn rail_agent(
    session: &str,
    name: &str,
    activity: AgentActivity,
    reason: Option<BlockedReason>,
) -> DetectedAgent {
    DetectedAgent {
        session_id: session.into(),
        name: name.into(),
        pid: 1,
        activity,
        blocked_reason: reason,
    }
}

#[test]
fn 프로젝트_rail은_라벨_아이콘_기본_glyph와_사용자색_root누락_흐림을_원본처럼_그린다() {
    let mut snapshot = fixture();
    let template = snapshot.projects[0].clone();
    snapshot.projects.push(ProjectRef {
        id: ProjectId::new(),
        name: "gamma".into(),
        ..template
    });
    snapshot.projects[0].display = ProjectDisplay {
        icon: Some("rocket".into()),
        label: Some(" 가나다라마 ".into()),
        color: Some("lane3".into()),
    };
    snapshot.projects[0].root_missing = true;
    snapshot.projects[1].display = ProjectDisplay {
        icon: Some(" rocket ".into()),
        label: Some("  ".into()),
        color: Some("lane99".into()),
    };
    let context = egui::Context::default();
    context.enable_accesskit();
    let (surfaces, _, output) =
        rail_frame(&context, &snapshot, Surfaces::default(), 0.0, Vec::new());
    let names: Vec<_> = snapshot
        .projects
        .iter()
        .map(|project| project.name.clone())
        .collect();
    let buttons: Vec<_> = names
        .iter()
        .map(|name| access_node(&output, name).expect("rail project button is accessible"))
        .collect();
    assert_eq!(
        buttons
            .iter()
            .map(|(_, toggled)| *toggled)
            .collect::<Vec<_>>(),
        [
            Some(egui::accesskit::Toggled::False),
            Some(egui::accesskit::Toggled::True),
            Some(egui::accesskit::Toggled::False)
        ]
    );
    for (rect, _) in &buttons {
        assert_eq!(rect.size(), egui::Vec2::splat(RAIL_BUTTON_SIDE));
    }
    let (label, label_rect) =
        text_shape(&output, "가나다라").expect("label glyph replaces the icon");
    let format = &label.galley.job.sections[0].format;
    assert_eq!(format.font_id.size, 9.0);
    assert!(format.extra_letter_spacing < 0.0);
    assert_eq!(
        label.fallback_color,
        Color32::from_rgb(LANE_RED, 2, 0).gamma_multiply(ROOT_MISSING_OPACITY)
    );
    assert!(
        buttons[0]
            .0
            .expand(PIXEL_SNAP_TOLERANCE)
            .contains_rect(label_rect)
    );
    assert!(text_shape(&output, &names[0][..1]).is_none());
    let rail_icons: Vec<_> = surfaces
        .rail_icons
        .iter()
        .filter(|(_, rect, ..)| rect.right() <= PROJECT_RAIL_WIDTH)
        .collect();
    assert_eq!(rail_icons.len(), 2);
    let (icon, rect, color, opacity) = rail_icons[0];
    assert_eq!(icon, &format!("{:?}", RailIcon::Project(Some("rocket"))));
    assert_eq!(*color, COLOR);
    assert_eq!(*opacity, 1.0);
    assert_eq!(rect.size(), egui::Vec2::splat(RAIL_GLYPH_ICON_SIDE));
    assert!((rect.center() - buttons[1].0.center()).length() < PIXEL_SNAP_TOLERANCE);
    let (icon, rect, _, _) = rail_icons[1];
    assert_eq!(icon, &format!("{:?}", RailIcon::Project(None)));
    assert!((rect.center() - buttons[2].0.center()).length() < PIXEL_SNAP_TOLERANCE);
    let rects: Vec<_> = output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(shape) => Some((shape.rect, shape.fill, clipped.clip_rect)),
            _ => None,
        })
        .collect();
    assert!(rects.iter().any(|(rect, fill, _)| {
        *fill == RAIL_ACTIVE
            && (rect.min - buttons[1].0.min).length() < PIXEL_SNAP_TOLERANCE
            && rect.size() == buttons[1].0.size()
    }));
    let (indicator, _, clip) = rects
        .iter()
        .find(|(_, fill, _)| *fill == RAIL_ACCENT)
        .expect("active project draws the accent indicator");
    assert_eq!(indicator.size(), vec2(2.0, 20.0));
    assert!(indicator.right() < buttons[1].0.left());
    assert!(clip.contains_rect(*indicator));
    snapshot.projects[0].display.color = None;
    let (_, _, output) = rail_frame(
        &context,
        &snapshot,
        Surfaces::default(),
        FRAME_SECONDS,
        Vec::new(),
    );
    let (label, _) = text_shape(&output, "가나다라").unwrap();
    assert_eq!(
        label.fallback_color,
        COLOR.gamma_multiply(ROOT_MISSING_OPACITY)
    );
}

#[test]
fn 프로젝트_rail_에이전트_배지는_대표상태_모양과_설정_꺼짐_reduced_motion을_따른다() {
    let snapshot = fixture();
    let first = snapshot.projects[0].clone();
    let second = snapshot.projects[1].clone();
    let agents = std::collections::HashMap::from([
        (
            first.id.clone(),
            vec![
                rail_agent("idle", "codex", AgentActivity::Idle, None),
                rail_agent(
                    "blocked",
                    "claude",
                    AgentActivity::AwaitingInput,
                    Some(BlockedReason::Permission),
                ),
            ],
        ),
        (
            second.id.clone(),
            vec![rail_agent("busy", "claude", AgentActivity::Working, None)],
        ),
    ]);
    let surfaces = |is_badge_disabled: bool, is_reduced_motion: bool| Surfaces {
        agents: agents.clone(),
        is_badge_disabled,
        is_reduced_motion,
        ..Default::default()
    };
    let pulse_middle = 1.0;
    let context = egui::Context::default();
    context.enable_accesskit();
    let (_, _, output) = rail_frame(
        &context,
        &snapshot,
        surfaces(false, false),
        pulse_middle,
        Vec::new(),
    );
    let blocked_label = format!("{} — agent.blocked.permission", first.name);
    let working_label = format!("{} — agent.status.working", second.name);
    let (first_button, _) =
        access_node(&output, &blocked_label).expect("status joins the accessible name");
    let (second_button, _) = access_node(&output, &working_label).unwrap();
    let diamond = output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Path(path) if path.fill == AGENT_AWAITING => {
                Some((Rect::from_points(&path.points), clipped.clip_rect))
            }
            _ => None,
        })
        .expect("awaiting input draws the rotated square");
    let badge_center = first_button.right_bottom() - egui::Vec2::splat(6.0);
    assert!((diamond.0.center() - badge_center).length() < PIXEL_SNAP_TOLERANCE);
    assert!(diamond.0.right() > first_button.right());
    assert!(diamond.1.contains_rect(diamond.0));
    let circles = |output: &egui::FullOutput| -> Vec<egui::epaint::CircleShape> {
        output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Circle(circle) => Some(*circle),
                _ => None,
            })
            .collect()
    };
    let working = circles(&output)
        .into_iter()
        .find(|circle| circle.fill != Color32::TRANSPARENT && circle.radius == 5.0)
        .expect("working draws a filled dot");
    assert_eq!(working.fill, AGENT_WORKING.gamma_multiply(0.5));
    assert!(
        (working.center - (second_button.right_bottom() - egui::Vec2::splat(5.0))).length()
            < PIXEL_SNAP_TOLERANCE
    );
    let (_, _, output) = rail_frame(
        &context,
        &snapshot,
        surfaces(false, true),
        pulse_middle + FRAME_SECONDS,
        Vec::new(),
    );
    assert!(
        circles(&output)
            .iter()
            .any(|circle| circle.fill == AGENT_WORKING && circle.radius == 5.0)
    );
    let (_, _, output) = rail_frame(
        &context,
        &snapshot,
        surfaces(true, false),
        pulse_middle + FRAME_SECONDS * 2.0,
        Vec::new(),
    );
    assert!(access_node(&output, &first.name).is_some());
    assert!(access_node(&output, &second.name).is_some());
    assert!(access_node(&output, &blocked_label).is_none());
    assert!(
        !circles(&output)
            .iter()
            .any(|circle| circle.fill == AGENT_WORKING.gamma_multiply(0.5)
                || circle.fill == AGENT_WORKING)
    );
    assert!(!output.shapes.iter().any(
        |clipped| matches!(&clipped.shape, egui::Shape::Path(path) if path.fill == AGENT_AWAITING)
    ));
    let quiet = std::collections::HashMap::from([
        (
            first.id.clone(),
            vec![rail_agent(
                "unknown",
                "gemini",
                AgentActivity::Unknown,
                None,
            )],
        ),
        (
            second.id.clone(),
            vec![rail_agent("idle", "codex", AgentActivity::Idle, None)],
        ),
    ]);
    let (_, _, output) = rail_frame(
        &context,
        &snapshot,
        Surfaces {
            agents: quiet,
            ..Default::default()
        },
        pulse_middle + FRAME_SECONDS * 3.0,
        Vec::new(),
    );
    assert!(access_node(&output, &format!("{} — agent.status.unknown", first.name)).is_some());
    assert!(access_node(&output, &format!("{} — agent.status.idle", second.name)).is_some());
    for color in [AGENT_UNKNOWN, AGENT_IDLE] {
        assert!(circles(&output).iter().any(|circle| {
            circle.stroke.color == color
                && circle.stroke.width == 1.0
                && circle.fill == Color32::TRANSPARENT
        }));
    }
}

#[test]
fn 프로젝트_rail_tooltip은_이름_root누락_경로와_모든_에이전트_세션을_오른쪽에_보인다() {
    let mut snapshot = fixture();
    snapshot.projects[0].root_missing = true;
    let project = snapshot.projects[0].clone();
    let agents = std::collections::HashMap::from([(
        project.id.clone(),
        vec![
            rail_agent("busy", "claude", AgentActivity::Working, None),
            rail_agent(
                "asking",
                "codex",
                AgentActivity::AwaitingInput,
                Some(BlockedReason::Question),
            ),
        ],
    )]);
    let surfaces = || Surfaces {
        agents: agents.clone(),
        is_badge_disabled: true,
        ..Default::default()
    };
    let context = egui::Context::default();
    context.enable_accesskit();
    let (_, _, output) = rail_frame(&context, &snapshot, surfaces(), 0.0, Vec::new());
    let (button, _) = access_node(&output, &project.name).unwrap();
    let _ = rail_frame(
        &context,
        &snapshot,
        surfaces(),
        TOOLTIP_HOVER_SECONDS,
        vec![egui::Event::PointerMoved(button.center())],
    );
    let _ = rail_frame(
        &context,
        &snapshot,
        surfaces(),
        TOOLTIP_HOVER_SECONDS + TOOLTIP_SETTLE_SECONDS,
        Vec::new(),
    );
    let (surfaces, intents, output) = rail_frame(
        &context,
        &snapshot,
        surfaces(),
        TOOLTIP_HOVER_SECONDS + TOOLTIP_SETTLE_SECONDS + TOOLTIP_FADE_SECONDS,
        Vec::new(),
    );
    assert!(intents.is_empty());
    let texts = texts_of(&output);
    let expected = [
        "app.recentProjectRootMissing".to_owned(),
        "/synthetic".to_owned(),
        format!(
            "agent.sessionTooltip: {:?}",
            [("name", "claude"), ("status", "agent.status.working")]
        ),
        format!(
            "agent.sessionTooltip: {:?}",
            [("name", "codex"), ("status", "agent.blocked.question")]
        ),
    ];
    for text in &expected {
        assert!(texts.contains(text), "{text}: {texts:?}");
    }
    let (warning, warning_rect) = text_shape(&output, "app.recentProjectRootMissing").unwrap();
    assert!(warning_rect.left() >= button.right());
    let (root, _) = text_shape(&output, "/synthetic").unwrap();
    assert_eq!(
        warning.galley.job.sections[0].format.color,
        Color32::PLACEHOLDER
    );
    assert_eq!(
        root.galley.job.sections[0].format.color,
        context
            .global_style()
            .visuals
            .text_color()
            .gamma_multiply(TOOLTIP_SECONDARY_OPACITY)
    );
    let (icon, rect, _, opacity) = surfaces
        .rail_icons
        .iter()
        .find(|(icon, ..)| icon == &format!("{:?}", RailIcon::RootMissing))
        .expect("root missing tooltip line carries the warning glyph");
    assert_eq!(icon, "RootMissing");
    assert_eq!(rect.size(), egui::Vec2::splat(12.0));
    assert!(rect.right() < warning_rect.left());
    assert_eq!(*opacity, 1.0);
    let (_, rect, _, opacity) = surfaces
        .rail_icons
        .iter()
        .find(|(icon, ..)| icon == &format!("{:?}", RailIcon::Project(None)))
        .unwrap();
    assert!(button.contains_rect(*rect));
    assert_eq!(*opacity, ROOT_MISSING_OPACITY);
}

fn labeled_nodes(output: &egui::FullOutput, label: &str) -> usize {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .map_or(0, |update| {
            update
                .nodes
                .iter()
                .filter(|(_, node)| node.label() == Some(label))
                .count()
        })
}

#[test]
fn 슬롯_헤더는_여러_슬롯에서만_root누락_경고와_tooltip_흐린_작은_이름_닫기와_하단선을_보인다() {
    let mut snapshot = fixture();
    snapshot.projects[0].root_missing = true;
    let names: Vec<String> = snapshot
        .projects
        .iter()
        .map(|project| project.name.clone())
        .collect();
    let body = Rect::from_min_max(
        pos2(PROJECT_RAIL_WIDTH, TITLE_HEIGHT),
        pos2(WINDOW_SIZE[0], WINDOW_SIZE[1] - STATUS_HEIGHT),
    );
    let headers: Vec<Rect> =
        child_rects(body, SplitDir::Horizontal, &[50.0, 50.0], SPLIT_THICKNESS)
            .into_iter()
            .map(|region| Rect::from_min_size(region.min, vec2(region.width(), SLOT_HEADER_HEIGHT)))
            .collect();
    let shell = shell(WindowScope::Main);
    let context = egui::Context::default();
    context.enable_accesskit();
    let root_missing = format!("{:?}", RailIcon::RootMissing);
    let (surfaces, output) = frame(&context, &shell, &snapshot, 0.0, Vec::new());
    let warnings: Vec<_> = surfaces
        .rail_icons
        .iter()
        .filter(|(icon, ..)| icon == &root_missing)
        .collect();
    assert_eq!(warnings.len(), 1, "{:?}", surfaces.rail_icons);
    let (_, icon, color, opacity) = warnings[0];
    assert_eq!(icon.size(), egui::Vec2::splat(SLOT_HEADER_ICON_SIDE));
    assert!(headers[0].contains_rect(*icon));
    assert!(
        (icon.left() - (headers[0].left() + SLOT_HEADER_PADDING)).abs() <= PIXEL_SNAP_TOLERANCE
    );
    assert!((icon.center().y - headers[0].center().y).abs() <= PIXEL_SNAP_TOLERANCE);
    assert_eq!((*color, *opacity), (COLOR, 1.0));
    let (warning_node, _) = access_node(&output, "app.recentProjectRootMissing").unwrap();
    assert!((warning_node.center() - icon.center()).length() <= PIXEL_SNAP_TOLERANCE);
    let label = |output: &egui::FullOutput, index: usize| {
        output
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(shape)
                    if shape.galley.text() == names[index]
                        && headers[index].contains(shape.pos) =>
                {
                    Some(shape.clone())
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("slot header label {index}"))
    };
    for index in 0..names.len() {
        let format = &label(&output, index).galley.job.sections[0].format;
        assert_eq!(format.font_id.size, SLOT_HEADER_FONT_SIZE);
        assert_eq!(
            format.color,
            COLOR.gamma_multiply(SLOT_HEADER_LABEL_OPACITY)
        );
    }
    assert!(
        (label(&output, 0).pos.x - (icon.right() + SLOT_HEADER_GAP)).abs() <= PIXEL_SNAP_TOLERANCE
    );
    assert!(
        (label(&output, 1).pos.x - (headers[1].left() + SLOT_HEADER_PADDING)).abs()
            <= PIXEL_SNAP_TOLERANCE
    );
    assert_eq!(labeled_nodes(&output, "shellSlot.close"), headers.len());
    for header in &headers {
        assert!(output.shapes.iter().any(|clipped| matches!(&clipped.shape,
            egui::Shape::LineSegment { points, stroke }
                if stroke.color == COLOR
                    && (points[0].x - header.left()).abs() <= PIXEL_SNAP_TOLERANCE
                    && (points[1].x - header.right()).abs() <= PIXEL_SNAP_TOLERANCE
                    && (points[0].y - header.bottom()).abs() <= CSS_BORDER_WIDTH)));
    }

    let _ = frame(
        &context,
        &shell,
        &snapshot,
        TOOLTIP_HOVER_SECONDS,
        vec![egui::Event::PointerMoved(icon.center())],
    );
    let _ = frame(
        &context,
        &shell,
        &snapshot,
        TOOLTIP_HOVER_SECONDS + TOOLTIP_SETTLE_SECONDS,
        Vec::new(),
    );
    let (_, hovered) = frame(
        &context,
        &shell,
        &snapshot,
        TOOLTIP_HOVER_SECONDS + TOOLTIP_SETTLE_SECONDS + TOOLTIP_FADE_SECONDS,
        Vec::new(),
    );
    let (_, tooltip) = text_shape(&hovered, "app.recentProjectRootMissing")
        .expect("the warning carries its tooltip");
    assert!(tooltip.top() >= icon.bottom());

    let Some(ShellSlotTree::Split { children, .. }) = &snapshot.shell.tree else {
        panic!("fixture splits two slots")
    };
    let ShellSlotTree::Leaf { slot_id: first, .. } = &children[0] else {
        panic!("fixture leaf")
    };
    let name = label(&output, 0).visual_bounding_rect();
    let close = output
        .platform_output
        .accesskit_update
        .as_ref()
        .unwrap()
        .nodes
        .iter()
        .filter(|(_, node)| node.label() == Some("shellSlot.close"))
        .filter_map(|(_, node)| node.bounds())
        .map(|bounds| {
            Rect::from_min_max(
                pos2(bounds.x0 as f32, bounds.y0 as f32),
                pos2(bounds.x1 as f32, bounds.y1 as f32),
            )
        })
        .find(|rect| headers[0].contains_rect(*rect))
        .unwrap();
    let click = |position: egui::Pos2| {
        let context = egui::Context::default();
        let _ = rail_frame(&context, &snapshot, Surfaces::default(), 0.0, Vec::new());
        rail_frame(
            &context,
            &snapshot,
            Surfaces::default(),
            CLICK_INTERVAL_SECONDS,
            pointer(position, egui::PointerButton::Primary),
        )
        .1
    };
    let intents = click(name.center());
    assert!(
        intents.iter().any(|intent| matches!(intent,
            ShellIntent::Mutate(ShellMutation::FocusSlot(slot)) if slot == first)),
        "{intents:?}"
    );
    let intents = click(close.center());
    assert!(
        matches!(intents.as_slice(),
            [ShellIntent::Mutate(ShellMutation::CloseSlot(slot))] if slot == first),
        "{intents:?}"
    );

    let mut single = snapshot.clone();
    single.projects[1].root_missing = true;
    single.shell.tree = Some(ShellSlotTree::Leaf {
        slot_id: single.shell.focused.clone().unwrap(),
        project_id: single.projects[1].id.clone(),
    });
    let mut zen = snapshot.clone();
    zen.shell.window_chrome.zen = true;
    for hidden in [&single, &zen] {
        let context = egui::Context::default();
        context.enable_accesskit();
        let (surfaces, output) = frame(&context, &shell, hidden, 0.0, Vec::new());
        assert_eq!(labeled_nodes(&output, "shellSlot.close"), 0);
        assert_eq!(labeled_nodes(&output, "app.recentProjectRootMissing"), 0);
        assert!(
            !surfaces
                .rail_icons
                .iter()
                .any(|(icon, ..)| icon == &root_missing)
        );
    }
}

fn menu_step(
    context: &egui::Context,
    snapshot: &ShellSnapshot,
    time: &mut f64,
    events: Vec<egui::Event>,
) -> (Vec<ShellIntent>, egui::FullOutput) {
    *time += FRAME_SECONDS;
    let (_, intents, output) = rail_frame(context, snapshot, Surfaces::default(), *time, events);
    (intents, output)
}

/// The rightmost text with exactly `text`: a menu opens over or beside the rail, so a group name
/// shared with a rail header resolves to the menu entry.
fn menu_text_rect(output: &egui::FullOutput, text: &str) -> Option<Rect> {
    output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(shape) if shape.galley.text() == text => {
                Some(shape.visual_bounding_rect())
            }
            _ => None,
        })
        .max_by(|left, right| left.left().total_cmp(&right.left()))
}

fn menu_node_disabled(output: &egui::FullOutput, label: &str) -> Option<bool> {
    output
        .platform_output
        .accesskit_update
        .as_ref()?
        .nodes
        .iter()
        .filter(|(_, node)| node.label() == Some(label))
        .filter_map(|(_, node)| node.bounds().map(|bounds| (bounds.x0, node.is_disabled())))
        .max_by(|left, right| left.0.total_cmp(&right.0))
        .map(|(_, is_disabled)| is_disabled)
}

fn open_project_menu(
    context: &egui::Context,
    snapshot: &ShellSnapshot,
    time: &mut f64,
    name: &str,
) -> egui::FullOutput {
    *time += 1.0;
    let escape = [true, false]
        .map(|pressed| egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        })
        .to_vec();
    let _ = menu_step(context, snapshot, time, escape);
    let (_, output) = menu_step(context, snapshot, time, Vec::new());
    let (button, _) = access_node(&output, name).unwrap_or_else(|| panic!("{name}"));
    let _ = menu_step(
        context,
        snapshot,
        time,
        pointer(button.center(), egui::PointerButton::Secondary),
    );
    menu_step(context, snapshot, time, Vec::new()).1
}

fn choose_project_menu(
    context: &egui::Context,
    snapshot: &ShellSnapshot,
    time: &mut f64,
    name: &str,
    label: &str,
) -> Vec<ShellIntent> {
    let output = open_project_menu(context, snapshot, time, name);
    let item = menu_text_rect(&output, label).unwrap_or_else(|| panic!("{label}"));
    menu_step(
        context,
        snapshot,
        time,
        pointer(item.center(), egui::PointerButton::Primary),
    )
    .0
}

fn hover_group_submenu(
    context: &egui::Context,
    snapshot: &ShellSnapshot,
    time: &mut f64,
    name: &str,
) -> egui::FullOutput {
    let output = open_project_menu(context, snapshot, time, name);
    let trigger = menu_text_rect(&output, "projectGroup.addTo").expect("group submenu trigger");
    let _ = menu_step(
        context,
        snapshot,
        time,
        vec![egui::Event::PointerMoved(trigger.center())],
    );
    for _ in 0..WHEEL_SETTLE_FRAMES {
        let _ = menu_step(context, snapshot, time, Vec::new());
    }
    menu_step(context, snapshot, time, Vec::new()).1
}

#[test]
fn 프로젝트_rail_메뉴는_원본_순서의_닫기_슬롯열기_그룹_경로_표시_항목과_비활성_조건을_따른다() {
    let mut snapshot = fixture();
    let template = snapshot.projects[0].clone();
    snapshot.projects.push(ProjectRef {
        id: ProjectId::new(),
        ..template
    });
    for (project, (name, root)) in snapshot.projects.iter_mut().zip([
        ("alpha", "/work/alpha"),
        ("beta", "/work/beta"),
        ("gamma", "/work/gamma"),
    ]) {
        project.name = name.into();
        project.root = root.into();
    }
    snapshot.projects[0].display.label = Some("AL".into());
    let ids: Vec<_> = snapshot
        .projects
        .iter()
        .map(|project| project.id.clone())
        .collect();
    let group = |name: &str, members: Vec<ProjectId>| ProjectGroup {
        id: ProjectGroupId::new(),
        name: name.into(),
        color: None,
        members,
        collapsed: false,
    };
    snapshot.groups = vec![
        group("first-group", vec![ids[1].clone()]),
        group("second-group", vec![ids[0].clone(), ids[1].clone()]),
    ];
    let groups: Vec<_> = snapshot
        .groups
        .iter()
        .map(|group| group.id.clone())
        .collect();
    let Some(ShellSlotTree::Split { children, .. }) = &snapshot.shell.tree else {
        panic!("fixture splits two slots")
    };
    let Some(ShellSlotTree::Leaf { slot_id: first, .. }) = children.first() else {
        panic!("fixture leaf")
    };
    let first = first.clone();
    let focused = snapshot.shell.focused.clone().unwrap();
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut time = 0.0;

    let output = open_project_menu(&context, &snapshot, &mut time, "alpha");
    assert_menu_items_without_icons(
        &output,
        &[
            "project.close",
            "shellSlot.openToTheRight",
            "projectGroup.addTo",
            "project.copyPath",
        ],
    );
    let order = [
        "project.close",
        "shellSlot.openToTheRight",
        "shellSlot.openBelow",
        "shellSlot.openToTheLeft",
        "shellSlot.openAbove",
        "projectGroup.addTo",
        "projectGroup.removeFrom",
        "project.openInFileManager",
        "project.copyPath",
        "project.displayMenu",
        "project.displayReset",
    ];
    let tops: Vec<f32> = order
        .iter()
        .map(|key| {
            menu_text_rect(&output, key)
                .unwrap_or_else(|| panic!("{key}: {:?}", texts_of(&output)))
                .top()
        })
        .collect();
    assert!(tops.windows(2).all(|pair| pair[0] < pair[1]), "{tops:?}");
    for key in order.into_iter().filter(|key| *key != "projectGroup.addTo") {
        assert_eq!(menu_node_disabled(&output, key), Some(false), "{key}");
    }

    let intents = choose_project_menu(&context, &snapshot, &mut time, "alpha", "project.close");
    assert!(
        intents
            .iter()
            .any(|intent| matches!(intent, ShellIntent::CloseProject(id) if id == &ids[0])),
        "{intents:?}"
    );
    for (key, expected) in [
        ("shellSlot.openToTheRight", ShellSlotEdge::Right),
        ("shellSlot.openBelow", ShellSlotEdge::Bottom),
        ("shellSlot.openToTheLeft", ShellSlotEdge::Left),
        ("shellSlot.openAbove", ShellSlotEdge::Top),
    ] {
        let intents = choose_project_menu(&context, &snapshot, &mut time, "alpha", key);
        assert!(
            intents.iter().any(|intent| matches!(
                intent,
                ShellIntent::OpenProjectInSlot { project, slot, edge }
                    if project == &ids[0] && slot == &focused && *edge == expected
            )),
            "{key}: {intents:?}"
        );
    }
    let intents = choose_project_menu(
        &context,
        &snapshot,
        &mut time,
        "alpha",
        "projectGroup.removeFrom",
    );
    assert!(intents.iter().any(|intent| matches!(
        intent,
        ShellIntent::SetProjectGroupMembers { group, members }
            if group == &groups[1] && members == &vec![ids[1].clone()]
    )));
    for (key, path_intent) in [
        ("project.openInFileManager", true),
        ("project.copyPath", false),
    ] {
        let intents = choose_project_menu(&context, &snapshot, &mut time, "alpha", key);
        assert!(
            intents.iter().any(|intent| match intent {
                ShellIntent::OpenPath(path) => path_intent && path == "/work/alpha",
                ShellIntent::CopyText(text) => !path_intent && text == "/work/alpha",
                _ => false,
            }),
            "{key}: {intents:?}"
        );
    }
    let intents = choose_project_menu(
        &context,
        &snapshot,
        &mut time,
        "alpha",
        "project.displayMenu",
    );
    assert!(
        intents
            .iter()
            .any(|intent| matches!(intent, ShellIntent::EditProjectDisplay(id) if id == &ids[0]))
    );
    let intents = choose_project_menu(
        &context,
        &snapshot,
        &mut time,
        "alpha",
        "project.displayReset",
    );
    assert!(intents.iter().any(|intent| matches!(
        intent,
        ShellIntent::SetProjectDisplay { project, patch }
            if project == &ids[0]
                && [&patch.icon, &patch.label, &patch.color]
                    .iter()
                    .all(|axis| axis.as_deref() == Some(""))
    )));

    let output = hover_group_submenu(&context, &snapshot, &mut time, "alpha");
    let submenu = ["first-group", "second-group", "projectGroup.newGroup"]
        .map(|label| menu_text_rect(&output, label).unwrap_or_else(|| panic!("{label}")));
    assert!(submenu.windows(2).all(|pair| pair[0].top() < pair[1].top()));
    assert_eq!(menu_node_disabled(&output, "first-group"), Some(false));
    assert_eq!(
        menu_node_disabled(&output, "second-group"),
        Some(true),
        "the current group is not offered again"
    );
    let (intents, _) = menu_step(
        &context,
        &snapshot,
        &mut time,
        pointer(submenu[0].center(), egui::PointerButton::Primary),
    );
    assert!(
        intents.iter().any(|intent| matches!(
            intent,
            ShellIntent::SetProjectGroupMembers { group, members }
                if group == &groups[0] && members == &vec![ids[1].clone(), ids[0].clone()]
        )),
        "{intents:?}"
    );
    let output = hover_group_submenu(&context, &snapshot, &mut time, "alpha");
    let new_group = menu_text_rect(&output, "projectGroup.newGroup").unwrap();
    let (intents, _) = menu_step(
        &context,
        &snapshot,
        &mut time,
        pointer(new_group.center(), egui::PointerButton::Primary),
    );
    assert!(
        intents
            .iter()
            .any(|intent| matches!(intent, ShellIntent::NewProjectGroup(id) if id == &ids[0]))
    );

    let output = open_project_menu(&context, &snapshot, &mut time, "gamma");
    assert_eq!(
        menu_node_disabled(&output, "projectGroup.removeFrom"),
        Some(true)
    );
    assert_eq!(
        menu_node_disabled(&output, "project.displayReset"),
        Some(true)
    );
    let intents = choose_project_menu(
        &context,
        &snapshot,
        &mut time,
        "gamma",
        "projectGroup.removeFrom",
    );
    assert!(
        !intents
            .iter()
            .any(|intent| matches!(intent, ShellIntent::SetProjectGroupMembers { .. }))
    );

    snapshot.shell.focused = Some(ShellSlotId::new());
    let intents = choose_project_menu(
        &context,
        &snapshot,
        &mut time,
        "gamma",
        "shellSlot.openToTheRight",
    );
    assert!(
        intents.iter().any(|intent| matches!(
            intent,
            ShellIntent::OpenProjectInSlot { project, slot, .. }
                if project == &ids[2] && slot == &first
        )),
        "a stale focus falls back to the first slot: {intents:?}"
    );
    snapshot.shell.tree = None;
    snapshot.shell.focused = None;
    let output = open_project_menu(&context, &snapshot, &mut time, "gamma");
    for key in &order[1..5] {
        assert_eq!(menu_node_disabled(&output, key), Some(true), "{key}");
    }
    let intents = choose_project_menu(
        &context,
        &snapshot,
        &mut time,
        "gamma",
        "shellSlot.openToTheRight",
    );
    assert!(
        !intents
            .iter()
            .any(|intent| matches!(intent, ShellIntent::OpenProjectInSlot { .. }))
    );
}

/// The open-polyline chevron stroked inside `header`, with its stroke color.
fn group_chevron(output: &egui::FullOutput, header: Rect) -> (Vec<egui::Pos2>, Color32) {
    output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Path(path)
                if path.points.len() == GROUP_CHEVRON_POINTS
                    && !path.closed
                    && path.points.iter().all(|point| header.contains(*point)) =>
            {
                match path.stroke.color {
                    egui::epaint::ColorMode::Solid(color) => Some((path.points.clone(), color)),
                    egui::epaint::ColorMode::UV(_) => None,
                }
            }
            _ => None,
        })
        .expect("group header chevron")
}

#[test]
fn 프로젝트_그룹_헤더는_그룹색_tint와_접힘_chevron과_44px_말줄임과_그룹메뉴를_원본처럼_보인다() {
    let mut snapshot = fixture();
    let ids: Vec<_> = snapshot
        .projects
        .iter()
        .map(|project| project.id.clone())
        .collect();
    let tinted_name = "tinted group with a long name";
    snapshot.groups = vec![
        ProjectGroup {
            id: ProjectGroupId::new(),
            name: tinted_name.into(),
            color: Some("lane3".into()),
            members: vec![ids[0].clone()],
            collapsed: false,
        },
        ProjectGroup {
            id: ProjectGroupId::new(),
            name: "plain".into(),
            color: Some("lane99".into()),
            members: vec![ids[1].clone()],
            collapsed: true,
        },
    ];
    let groups: Vec<_> = snapshot
        .groups
        .iter()
        .map(|group| group.id.clone())
        .collect();
    let lane_three = Color32::from_rgb(LANE_RED, 2, 0);
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut time = 0.0;
    let (_, output) = menu_step(&context, &snapshot, &mut time, Vec::new());

    let (tinted, _) = access_node(&output, tinted_name).expect("tinted header is accessible");
    let (plain, _) = access_node(&output, "plain").expect("plain header is accessible");
    for header in [tinted, plain] {
        assert_eq!(
            header.size(),
            vec2(GROUP_HEADER_SIZE[0], GROUP_HEADER_SIZE[1])
        );
        assert!((header.center().x - PROJECT_RAIL_WIDTH / 2.0).abs() < PIXEL_SNAP_TOLERANCE);
    }
    assert!(tinted.bottom() <= plain.top());
    let (member, _) = access_node(&output, &snapshot.projects[0].name).unwrap();
    assert!(tinted.bottom() <= member.top() && member.bottom() <= plain.top());
    assert!(
        access_node(&output, &snapshot.projects[1].name).is_none(),
        "a collapsed group hides its members"
    );

    let (label, label_rect) = text_shape(&output, tinted_name).unwrap();
    let format = &label.galley.job.sections[0].format;
    assert_eq!(format.font_id.size, GROUP_NAME_FONT_SIZE);
    assert_eq!(format.color, lane_three);
    assert_eq!(label.fallback_color, lane_three);
    assert!(
        label_rect.width() <= GROUP_NAME_MAX_WIDTH + PIXEL_SNAP_TOLERANCE,
        "the name truncates beside the chevron: {label_rect:?}"
    );
    assert!(
        tinted
            .expand(PIXEL_SNAP_TOLERANCE)
            .contains_rect(label_rect)
    );
    let (label, _) = text_shape(&output, "plain").unwrap();
    assert_eq!(
        label.galley.job.sections[0].format.color, COLOR,
        "an unknown color token falls back to the default icon color"
    );
    let (points, color) = group_chevron(&output, tinted);
    assert_eq!(color, lane_three);
    assert!(
        points[1].y > points[0].y && points[2].x > points[1].x && points[2].y < points[1].y,
        "open: chevron down"
    );
    let (points, color) = group_chevron(&output, plain);
    assert_eq!(color, COLOR);
    assert!(
        points[1].x > points[0].x && points[2].x < points[1].x && points[2].y > points[1].y,
        "folded: chevron right"
    );
    let hover_fills = |output: &egui::FullOutput| {
        output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(shape)
                    if shape.fill == RAIL_HOVER
                        && (shape.rect.min - tinted.min).length() < PIXEL_SNAP_TOLERANCE
                        && (shape.rect.max - tinted.max).length() < PIXEL_SNAP_TOLERANCE =>
                {
                    Some(clipped.clip_rect)
                }
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    assert!(hover_fills(&output).is_empty());
    let _ = menu_step(
        &context,
        &snapshot,
        &mut time,
        vec![egui::Event::PointerMoved(tinted.center())],
    );
    let (_, output) = menu_step(&context, &snapshot, &mut time, Vec::new());
    let fills = hover_fills(&output);
    assert_eq!(fills.len(), 1);
    assert!(
        fills[0].contains_rect(tinted),
        "the 44px hover fill is not clipped to the narrower scroll content: {:?} vs {tinted:?}",
        fills[0]
    );

    for (name, group, collapsed) in [
        (tinted_name, &groups[0], true),
        ("plain", &groups[1], false),
    ] {
        time += 1.0;
        let (_, output) = menu_step(&context, &snapshot, &mut time, Vec::new());
        let (header, _) = access_node(&output, name).unwrap();
        let (intents, _) = menu_step(
            &context,
            &snapshot,
            &mut time,
            pointer(header.center(), egui::PointerButton::Primary),
        );
        assert!(
            intents.iter().any(|intent| matches!(
                intent,
                ShellIntent::Mutate(ShellMutation::SetGroupCollapsed { group: id, collapsed: value })
                    if id == group && *value == collapsed
            )),
            "{name}: {intents:?}"
        );
    }

    let output = open_project_menu(&context, &snapshot, &mut time, tinted_name);
    let order = [
        "projectGroup.open",
        "projectGroup.edit",
        "projectGroup.delete",
    ];
    assert_menu_items_without_icons(&output, &order);
    let tops: Vec<f32> = order
        .iter()
        .map(|key| {
            menu_text_rect(&output, key)
                .unwrap_or_else(|| panic!("{key}: {:?}", texts_of(&output)))
                .top()
        })
        .collect();
    assert!(tops.windows(2).all(|pair| pair[0] < pair[1]), "{tops:?}");
    for key in order {
        assert_eq!(menu_node_disabled(&output, key), Some(false), "{key}");
        let intents = choose_project_menu(&context, &snapshot, &mut time, tinted_name, key);
        assert!(
            intents.iter().any(|intent| match intent {
                ShellIntent::OpenProjectGroup(id) => key == order[0] && id == &groups[0],
                ShellIntent::EditProjectGroup(id) => key == order[1] && id == &groups[0],
                ShellIntent::DeleteProjectGroup(id) => key == order[2] && id == &groups[0],
                _ => false,
            }),
            "{key}: {intents:?}"
        );
        assert!(
            !intents.iter().any(|intent| matches!(
                intent,
                ShellIntent::Mutate(ShellMutation::SetGroupCollapsed { .. })
            )),
            "{key}: a menu choice does not fold the group: {intents:?}"
        );
    }
}

fn primary_button(position: egui::Pos2, pressed: bool) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(position),
        egui::Event::PointerButton {
            pos: position,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}

/// The rail button or header named `label`; a slot header also carries a project's name.
fn rail_node(output: &egui::FullOutput, label: &str) -> Rect {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("accesskit is enabled")
        .nodes
        .iter()
        .filter(|(_, node)| node.label() == Some(label))
        .filter_map(|(_, node)| node.bounds())
        .map(|bounds| {
            Rect::from_min_max(
                pos2(bounds.x0 as f32, bounds.y0 as f32),
                pos2(bounds.x1 as f32, bounds.y1 as f32),
            )
        })
        .find(|rect| rect.right() <= PROJECT_RAIL_WIDTH)
        .unwrap_or_else(|| panic!("{label}"))
}

fn rail_step(
    context: &egui::Context,
    snapshot: &ShellSnapshot,
    time: &mut f64,
    events: Vec<egui::Event>,
    intents: &mut Vec<ShellIntent>,
) -> (Surfaces, egui::FullOutput) {
    *time += FRAME_SECONDS;
    let (surfaces, frame_intents, output) =
        rail_frame(context, snapshot, Surfaces::default(), *time, events);
    intents.extend(frame_intents);
    (surfaces, output)
}

/// Presses at `from`, moves through `path` a frame at a time, holds until the entries it pushes
/// aside stop moving, sends `before_release`, then releases where the path ends. Returns every
/// frame's intents, the paint of the last held frame and whether the drag was active then.
fn drag_pointer(
    context: &egui::Context,
    snapshot: &ShellSnapshot,
    time: &mut f64,
    (from, path): (egui::Pos2, &[egui::Pos2]),
    (before_release, is_dragging): (Vec<egui::Event>, fn(&egui::Context) -> bool),
) -> (Vec<ShellIntent>, Surfaces, egui::FullOutput, bool) {
    let mut intents = Vec::new();
    rail_step(
        context,
        snapshot,
        time,
        primary_button(from, true),
        &mut intents,
    );
    for point in path {
        rail_step(
            context,
            snapshot,
            time,
            vec![egui::Event::PointerMoved(*point)],
            &mut intents,
        );
    }
    let held = (0..SORTING_SETTLE_FRAMES)
        .map(|_| rail_step(context, snapshot, time, Vec::new(), &mut intents))
        .last()
        .expect("the entries settle");
    let was_dragging = is_dragging(context);
    if !before_release.is_empty() {
        rail_step(context, snapshot, time, before_release, &mut intents);
    }
    let release = path.last().copied().unwrap_or(from);
    rail_step(
        context,
        snapshot,
        time,
        primary_button(release, false),
        &mut intents,
    );
    rail_step(context, snapshot, time, Vec::new(), &mut intents);
    assert!(!is_dragging(context), "a release always ends the drag");
    (intents, held.0, held.1, was_dragging)
}

fn drag_rail(
    context: &egui::Context,
    snapshot: &ShellSnapshot,
    time: &mut f64,
    gesture: (egui::Pos2, &[egui::Pos2]),
    before_release: Vec<egui::Event>,
) -> (Vec<ShellIntent>, Surfaces, egui::FullOutput, bool) {
    drag_pointer(
        context,
        snapshot,
        time,
        gesture,
        (before_release, is_dragging),
    )
}

fn drag_tab(
    context: &egui::Context,
    snapshot: &ShellSnapshot,
    time: &mut f64,
    gesture: (egui::Pos2, &[egui::Pos2]),
    before_release: Vec<egui::Event>,
) -> (Vec<ShellIntent>, Surfaces, egui::FullOutput, bool) {
    drag_pointer(
        context,
        snapshot,
        time,
        gesture,
        (before_release, tab_drag::is_dragging),
    )
}

fn is_activation(intent: &ShellIntent) -> bool {
    matches!(
        intent,
        ShellIntent::Mutate(ShellMutation::ActivateProject(_))
    )
}

fn is_reorder(intent: &ShellIntent) -> bool {
    matches!(
        intent,
        ShellIntent::ReorderProjects(_) | ShellIntent::ReorderProjectGroups(_)
    )
}

#[test]
fn 프로젝트_rail_drag는_4px을_넘어야_시작해_유령과_미리보기와_밀림을_보이고_전역순서를_재정렬한다()
{
    let mut snapshot = fixture();
    let template = snapshot.projects[0].clone();
    snapshot.projects.push(ProjectRef {
        id: ProjectId::new(),
        name: "third".into(),
        ..template
    });
    let ids: Vec<_> = snapshot
        .projects
        .iter()
        .map(|project| project.id.clone())
        .collect();
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut time = 0.0;
    let (_, output) = menu_step(&context, &snapshot, &mut time, Vec::new());
    let icons: Vec<Rect> = snapshot
        .projects
        .iter()
        .map(|project| rail_node(&output, &project.name))
        .collect();

    let (intents, _, _, was_dragging) = drag_rail(
        &context,
        &snapshot,
        &mut time,
        (
            icons[0].center(),
            &[icons[0].center() + vec2(BELOW_ACTIVATION_DISTANCE, 0.0)],
        ),
        Vec::new(),
    );
    assert!(!was_dragging, "within 4px the press is still pending");
    assert!(
        intents.iter().any(|intent| matches!(
            intent,
            ShellIntent::Mutate(ShellMutation::ActivateProject(id)) if id == &ids[0]
        )),
        "a press that never travels past 4px stays a click: {intents:?}"
    );
    assert!(!intents.iter().any(is_reorder), "{intents:?}");

    let (intents, _, _, was_dragging) = drag_rail(
        &context,
        &snapshot,
        &mut time,
        (
            icons[0].center(),
            &[icons[0].center() + vec2(0.0, ABOVE_ACTIVATION_DISTANCE)],
        ),
        Vec::new(),
    );
    assert!(was_dragging, "past 4px the press becomes a drag");
    assert!(
        !intents
            .iter()
            .any(|intent| is_activation(intent) || is_reorder(intent)),
        "a drag released on itself neither activates nor reorders: {intents:?}"
    );

    let (intents, surfaces, held, _) = drag_rail(
        &context,
        &snapshot,
        &mut time,
        (
            icons[0].center(),
            &[
                icons[0].center() + vec2(0.0, ABOVE_ACTIVATION_DISTANCE),
                icons[1].center(),
                icons[2].center(),
            ],
        ),
        Vec::new(),
    );
    assert!(
        intents.iter().any(|intent| matches!(
            intent,
            ShellIntent::ReorderProjects(order)
                if order == &vec![ids[1].clone(), ids[2].clone(), ids[0].clone()]
        )),
        "{intents:?}"
    );
    assert!(!intents.iter().any(is_activation), "{intents:?}");
    let glyphs: Vec<(egui::Pos2, f32)> = surfaces
        .rail_icons
        .iter()
        .map(|(_, rect, _, opacity)| (rect.center(), *opacity))
        .collect();
    let painted = |center: egui::Pos2, opacity: f32| {
        glyphs.iter().any(|(painted, painted_opacity)| {
            (*painted - center).length() < PIXEL_SNAP_TOLERANCE
                && (painted_opacity - opacity).abs() < f32::EPSILON
        })
    };
    assert_eq!(glyphs.len(), icons.len() + 1, "{glyphs:?}");
    assert!(
        painted(icons[2].center(), DRAG_PREVIEW_OPACITY),
        "the preview follows the pointer: {glyphs:?}"
    );
    assert!(
        painted(icons[2].center(), DRAGGING_OPACITY),
        "the faded source takes the place it would land in: {glyphs:?}"
    );
    assert!(
        painted(icons[0].center(), 1.0) && painted(icons[1].center(), 1.0),
        "the icons it passed move up one place: {glyphs:?}"
    );
    assert!(
        held.shapes.iter().any(|clipped| matches!(&clipped.shape,
            egui::Shape::Rect(shape)
                if shape.fill == RAIL_ACTIVE.gamma_multiply(DRAG_PREVIEW_OPACITY)
                    && (shape.rect.center() - icons[2].center()).length() < PIXEL_SNAP_TOLERANCE
                    && shape.rect.size() == icons[2].size())),
        "the preview is a 40px item-active tile"
    );
}

#[test]
fn 프로젝트를_슬롯_가장자리와_가운데에_떨구면_분할_교체하고_자기교체_헤더_esc는_무동작이다() {
    let snapshot = fixture();
    let ids: Vec<_> = snapshot
        .projects
        .iter()
        .map(|project| project.id.clone())
        .collect();
    let Some(ShellSlotTree::Split { children, .. }) = &snapshot.shell.tree else {
        panic!("fixture splits two slots")
    };
    let slots: Vec<ShellSlotId> = children
        .iter()
        .filter_map(|child| match child {
            ShellSlotTree::Leaf { slot_id, .. } => Some(slot_id.clone()),
            ShellSlotTree::Split { .. } => None,
        })
        .collect();
    let body = Rect::from_min_max(
        pos2(PROJECT_RAIL_WIDTH, TITLE_HEIGHT),
        pos2(WINDOW_SIZE[0], WINDOW_SIZE[1] - STATUS_HEIGHT),
    );
    let regions = child_rects(body, SplitDir::Horizontal, &[50.0, 50.0], SPLIT_THICKNESS);
    let slot_body = |index: usize| {
        let mut rect = regions[index];
        rect.min.y += SLOT_HEADER_HEIGHT;
        rect
    };
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut time = 0.0;
    let (_, output) = menu_step(&context, &snapshot, &mut time, Vec::new());
    let icons: Vec<Rect> = snapshot
        .projects
        .iter()
        .map(|project| rail_node(&output, &project.name))
        .collect();
    let start = |index: usize| icons[index].center() + vec2(ABOVE_ACTIVATION_DISTANCE, 0.0);
    let opened = |intents: &[ShellIntent]| {
        intents
            .iter()
            .filter_map(|intent| match intent {
                ShellIntent::OpenProjectInSlot {
                    project,
                    slot,
                    edge,
                } => Some((project.clone(), slot.clone(), *edge)),
                _ => None,
            })
            .collect::<Vec<_>>()
    };

    let right_zone = pos2(
        slot_body(1).right() - SLOT_EDGE_INSET,
        slot_body(1).center().y,
    );
    let (intents, _, held, _) = drag_rail(
        &context,
        &snapshot,
        &mut time,
        (icons[0].center(), &[start(0), right_zone]),
        Vec::new(),
    );
    assert_eq!(
        opened(&intents),
        vec![(ids[0].clone(), slots[1].clone(), ShellSlotEdge::Right)],
        "{intents:?}"
    );
    assert!(
        !intents
            .iter()
            .any(|intent| is_activation(intent) || is_reorder(intent))
    );
    let preview = slot_drop_preview(slot_body(1), DropEdge::Right);
    assert!(
        held.shapes.iter().any(|clipped| matches!(&clipped.shape,
            egui::Shape::Rect(shape)
                if shape.fill == DROP_TARGET.gamma_multiply(DROP_PREVIEW_FILL_OPACITY)
                    && shape.stroke == Stroke::new(CSS_BORDER_WIDTH, DROP_TARGET)
                    && (shape.rect.min - preview.min).length() < PIXEL_SNAP_TOLERANCE
                    && (shape.rect.max - preview.max).length() < PIXEL_SNAP_TOLERANCE)),
        "the right half of the hovered slot is previewed: {preview:?}"
    );

    let (intents, ..) = drag_rail(
        &context,
        &snapshot,
        &mut time,
        (icons[0].center(), &[start(0), slot_body(1).center()]),
        Vec::new(),
    );
    assert_eq!(
        opened(&intents),
        vec![(ids[0].clone(), slots[1].clone(), ShellSlotEdge::Replace)],
        "the centre replaces the slot's project"
    );

    let (intents, ..) = drag_rail(
        &context,
        &snapshot,
        &mut time,
        (icons[1].center(), &[start(1), slot_body(1).center()]),
        Vec::new(),
    );
    assert!(
        opened(&intents).is_empty(),
        "a project dropped on the centre of its own slot asks for nothing: {intents:?}"
    );

    let header = pos2(slot_body(1).center().x, TITLE_HEIGHT + SLOT_HEADER_PROBE);
    let (intents, _, held, _) = drag_rail(
        &context,
        &snapshot,
        &mut time,
        (icons[0].center(), &[start(0), header]),
        Vec::new(),
    );
    assert!(
        opened(&intents).is_empty() && !intents.iter().any(is_reorder),
        "a release outside the rail that misses every zone does nothing: {intents:?}"
    );
    assert!(
        !held.shapes.iter().any(|clipped| matches!(&clipped.shape,
            egui::Shape::Rect(shape) if shape.stroke.color == DROP_TARGET)),
        "no zone is previewed over a slot header"
    );

    let escape = [true, false]
        .map(|pressed| egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        })
        .to_vec();
    let (intents, ..) = drag_rail(
        &context,
        &snapshot,
        &mut time,
        (icons[0].center(), &[start(0), right_zone]),
        escape,
    );
    assert!(
        opened(&intents).is_empty() && !intents.iter().any(is_activation),
        "Escape cancels the drag: {intents:?}"
    );
}

#[test]
fn 그룹_헤더_drag는_헤더끼리만_재정렬하고_자리를_바꿔_보이며_아이콘_위_드롭은_무동작이다() {
    let mut snapshot = fixture();
    let ids: Vec<_> = snapshot
        .projects
        .iter()
        .map(|project| project.id.clone())
        .collect();
    snapshot.groups = vec![
        ProjectGroup {
            id: ProjectGroupId::new(),
            name: "first".into(),
            color: Some("lane3".into()),
            members: vec![ids[0].clone()],
            collapsed: false,
        },
        ProjectGroup {
            id: ProjectGroupId::new(),
            name: "second".into(),
            color: None,
            members: vec![ids[1].clone()],
            collapsed: false,
        },
    ];
    let groups: Vec<_> = snapshot
        .groups
        .iter()
        .map(|group| group.id.clone())
        .collect();
    let lane_three = Color32::from_rgb(LANE_RED, 2, 0);
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut time = 0.0;
    let (_, output) = menu_step(&context, &snapshot, &mut time, Vec::new());
    let first = rail_node(&output, "first");
    let second = rail_node(&output, "second");
    let member = rail_node(&output, &snapshot.projects[1].name);

    let (intents, _, held, _) = drag_rail(
        &context,
        &snapshot,
        &mut time,
        (
            second.center(),
            &[
                second.center() - vec2(0.0, ABOVE_ACTIVATION_DISTANCE),
                first.center(),
            ],
        ),
        Vec::new(),
    );
    assert!(
        intents.iter().any(|intent| matches!(
            intent,
            ShellIntent::ReorderProjectGroups(order)
                if order == &vec![groups[1].clone(), groups[0].clone()]
        )),
        "{intents:?}"
    );
    assert!(
        !intents.iter().any(|intent| matches!(
            intent,
            ShellIntent::ReorderProjects(_)
                | ShellIntent::Mutate(ShellMutation::SetGroupCollapsed { .. })
        )),
        "a header drag neither folds nor touches the project order: {intents:?}"
    );
    assert_eq!(
        group_chevron(&held, first).1,
        COLOR,
        "the held header takes the first header's place"
    );
    assert_eq!(
        group_chevron(&held, second).1,
        lane_three,
        "and the first header moves down to the second's"
    );
    assert!(
        !held.shapes.iter().any(|clipped| matches!(&clipped.shape,
            egui::Shape::Rect(shape) if shape.fill == RAIL_ACTIVE.gamma_multiply(DRAG_PREVIEW_OPACITY))),
        "only a project carries a preview"
    );

    let (intents, ..) = drag_rail(
        &context,
        &snapshot,
        &mut time,
        (
            first.center(),
            &[
                first.center() + vec2(0.0, ABOVE_ACTIVATION_DISTANCE),
                member.center(),
            ],
        ),
        Vec::new(),
    );
    assert!(
        !intents.iter().any(|intent| is_reorder(intent)
            || matches!(
                intent,
                ShellIntent::Mutate(ShellMutation::SetGroupCollapsed { .. })
            )),
        "a header dropped on an icon writes neither order: {intents:?}"
    );
}

/// The tab named `title`: an active tab's content repeats its title below the tab bar.
fn tab_node(output: &egui::FullOutput, title: &str) -> Rect {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("accesskit is enabled")
        .nodes
        .iter()
        .filter(|(_, node)| node.label() == Some(title))
        .filter_map(|(_, node)| node.bounds())
        .map(|bounds| {
            Rect::from_min_max(
                pos2(bounds.x0 as f32, bounds.y0 as f32),
                pos2(bounds.x1 as f32, bounds.y1 as f32),
            )
        })
        .min_by(|upper, lower| upper.top().total_cmp(&lower.top()))
        .unwrap_or_else(|| panic!("{title}"))
}

/// Every text painted as `text`, with its position and the opacity its opaque color was faded to.
fn painted_texts(output: &egui::FullOutput, text: &str) -> Vec<(egui::Pos2, f32)> {
    output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(shape) if shape.galley.text() == text => Some((
                shape.pos,
                f32::from(shape.fallback_color.a()) / f32::from(u8::MAX),
            )),
            _ => None,
        })
        .collect()
}

fn is_faded_to(opacity: f32, expected: f32) -> bool {
    (opacity - expected).abs() <= 1.0 / f32::from(u8::MAX)
}

fn tab_drops(intents: &[ShellIntent]) -> Vec<&ShellMutation> {
    intents
        .iter()
        .filter_map(|intent| match intent {
            ShellIntent::Mutate(
                mutation @ (ShellMutation::MoveTab { .. } | ShellMutation::SplitTab { .. }),
            ) => Some(mutation),
            _ => None,
        })
        .collect()
}

fn is_moved(intents: &[ShellIntent], tab: &TabId, pane: &PaneId, index: u32) -> bool {
    matches!(
        tab_drops(intents).as_slice(),
        [ShellMutation::MoveTab { tab: moved, pane: target, index: at }]
            if moved == tab && target == pane && *at == index
    )
}

fn is_split(intents: &[ShellIntent], tab: &TabId, pane: &PaneId, edge: DropEdge) -> bool {
    matches!(
        tab_drops(intents).as_slice(),
        [ShellMutation::SplitTab { tab: moved, pane: target, edge: at }]
            if moved == tab && target == pane && *at == edge
    )
}

fn is_tab_activated(intents: &[ShellIntent], tab: &TabId) -> bool {
    intents.iter().any(
        |intent| matches!(intent, ShellIntent::Mutate(ShellMutation::ActivateTab(id)) if id == tab),
    )
}

fn leaf_of(tabs: Vec<Tab>) -> PaneNode {
    PaneNode::Leaf {
        id: PaneId::new(),
        active: tabs.first().map(|tab| tab.id.clone()),
        tabs,
    }
}

fn leaf_id(node: &PaneNode) -> PaneId {
    match node {
        PaneNode::Leaf { id, .. } | PaneNode::Split { id, .. } => id.clone(),
    }
}

#[test]
fn 탭_drag는_4px을_넘어야_시작해_유령과_미리보기와_밀림을_보이고_고정경계를_지켜_재정렬한다() {
    let titles = ["pinned.rs", "a.rs", "b.rs", "c.rs"];
    let mut tabs: Vec<Tab> = titles
        .iter()
        .map(|title| synthetic_tab(title, TabKind::Settings))
        .collect();
    tabs[0].pinned = true;
    let ids: Vec<TabId> = tabs.iter().map(|tab| tab.id.clone()).collect();
    let (snapshot, project, _) = single_slot_snapshot(tabs);
    let pane = leaf_id(&snapshot.layouts[&project].root);
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut time = 0.0;
    let (_, output) = menu_step(&context, &snapshot, &mut time, Vec::new());
    let nodes: Vec<Rect> = titles
        .iter()
        .map(|title| tab_node(&output, title))
        .collect();
    let resting = |title: &str| painted_texts(&output, title)[0].0;
    let (b_text, c_text) = (resting("b.rs"), resting("c.rs"));
    let step = nodes[3].left() - nodes[2].left();
    let lift = |index: usize| nodes[index].center() + vec2(0.0, ABOVE_ACTIVATION_DISTANCE);

    let (intents, _, _, was_dragging) = drag_tab(
        &context,
        &snapshot,
        &mut time,
        (
            nodes[2].center(),
            &[nodes[2].center() + vec2(BELOW_ACTIVATION_DISTANCE, 0.0)],
        ),
        Vec::new(),
    );
    assert!(!was_dragging, "within 4px the press is still pending");
    assert!(is_tab_activated(&intents, &ids[2]), "{intents:?}");
    assert!(tab_drops(&intents).is_empty(), "{intents:?}");

    let (intents, _, _, was_dragging) = drag_tab(
        &context,
        &snapshot,
        &mut time,
        (nodes[2].center(), &[lift(2)]),
        Vec::new(),
    );
    assert!(was_dragging, "past 4px the press becomes a drag");
    assert!(
        !is_tab_activated(&intents, &ids[2]),
        "a drag never activates on release: {intents:?}"
    );
    assert!(
        is_moved(&intents, &ids[2], &pane, 2),
        "released on itself it keeps its index, as the original moveTab does: {intents:?}"
    );

    let pointer = nodes[3].center();
    let (intents, _, held, _) = drag_tab(
        &context,
        &snapshot,
        &mut time,
        (nodes[2].center(), &[lift(2), pointer]),
        Vec::new(),
    );
    assert!(is_moved(&intents, &ids[2], &pane, 3), "{intents:?}");
    assert!(!is_tab_activated(&intents, &ids[2]), "{intents:?}");
    let dragged = painted_texts(&held, "b.rs");
    let shown = |position: egui::Pos2, opacity: f32| {
        dragged.iter().any(|(painted, painted_opacity)| {
            (painted.x - position.x).abs() <= PIXEL_SNAP_TOLERANCE * 2.0
                && (painted.y - position.y).abs() <= PIXEL_SNAP_TOLERANCE * 2.0
                && is_faded_to(*painted_opacity, opacity)
        })
    };
    assert_eq!(dragged.len(), 2, "{dragged:?}");
    assert!(
        shown(b_text + vec2(step, 0.0), DRAGGING_OPACITY),
        "the faded source takes the place it would land in: {dragged:?}"
    );
    assert!(
        shown(b_text + (pointer - nodes[2].center()), DRAG_PREVIEW_OPACITY),
        "the preview follows the pointer: {dragged:?}"
    );
    assert!(
        painted_texts(&held, "c.rs")
            .iter()
            .any(|(painted, opacity)| (painted.x - (c_text.x - step)).abs()
                <= PIXEL_SNAP_TOLERANCE * 2.0
                && is_faded_to(*opacity, 1.0)),
        "the tab it passed moves back one place"
    );

    let (intents, ..) = drag_tab(
        &context,
        &snapshot,
        &mut time,
        (nodes[1].center(), &[lift(1), nodes[0].center()]),
        Vec::new(),
    );
    assert!(
        is_moved(&intents, &ids[1], &pane, 1),
        "an unpinned tab stops right after the pinned run: {intents:?}"
    );

    let (intents, _, held, _) = drag_tab(
        &context,
        &snapshot,
        &mut time,
        (nodes[0].center(), &[lift(0), nodes[3].center()]),
        Vec::new(),
    );
    assert!(
        is_moved(&intents, &ids[0], &pane, 1),
        "a pinned tab never leaves the pinned run: {intents:?}"
    );
    assert!(
        painted_texts(&held, "c.rs")
            .iter()
            .all(|(painted, _)| (painted.x - c_text.x).abs() <= PIXEL_SNAP_TOLERANCE),
        "the two runs are separate sortable lists, so nothing shifts"
    );

    let trailing_edge = pos2(
        nodes[2].left() + step - TAB_TRAILING_EDGE_PROBE,
        nodes[2].center().y,
    );
    let (intents, ..) = drag_tab(
        &context,
        &snapshot,
        &mut time,
        (nodes[1].center(), &[lift(1), trailing_edge]),
        Vec::new(),
    );
    assert!(
        is_moved(&intents, &ids[1], &pane, 2),
        "a tab's px-3 and border-r still drop on that tab, as the flush original tabs do: {intents:?}"
    );

    let filler = pos2(nodes[3].left() + step, nodes[3].center().y);
    let (intents, ..) = drag_tab(
        &context,
        &snapshot,
        &mut time,
        (nodes[2].center(), &[lift(2), filler]),
        Vec::new(),
    );
    assert!(
        is_moved(&intents, &ids[2], &pane, 4),
        "the tab bar's empty space appends: {intents:?}"
    );
}

#[test]
fn 탭을_pane_가장자리와_가운데와_다른_pane_탭에_떨구면_분할과_이동을_요청하고_esc는_취소한다() {
    let left = ["left.rs", "move.rs"].map(|title| synthetic_tab(title, TabKind::Settings));
    let right = ["right.rs", "other.rs"].map(|title| synthetic_tab(title, TabKind::Settings));
    let moving = left[1].id.clone();
    let (mut snapshot, project, _) = single_slot_snapshot(Vec::new());
    let layout = snapshot.layouts.get_mut(&project).unwrap();
    let children = vec![leaf_of(left.to_vec()), leaf_of(right.to_vec())];
    let panes: Vec<PaneId> = children.iter().map(leaf_id).collect();
    layout.root = PaneNode::Split {
        id: PaneId::new(),
        dir: SplitDir::Horizontal,
        children,
        sizes: vec![50.0, 50.0],
    };
    layout.focused_pane = panes[0].clone();
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut time = 0.0;
    let mut intents = Vec::new();
    let (surfaces, output) = rail_step(&context, &snapshot, &mut time, Vec::new(), &mut intents);
    let body = |pane: &PaneId| {
        surfaces
            .panes
            .iter()
            .find(|(_, owner, ..)| owner == pane)
            .map(|(.., rect)| *rect)
            .expect("both panes show their active tab")
    };
    let source = tab_node(&output, "move.rs");
    let resting_icon = surfaces
        .tab_icons
        .iter()
        .find(|(id, ..)| id == &moving)
        .map(|(_, rect, _)| *rect)
        .unwrap();
    let lifted = source.center() + vec2(0.0, ABOVE_ACTIVATION_DISTANCE);
    let drop_at = |target: egui::Pos2, time: &mut f64| {
        drag_tab(
            &context,
            &snapshot,
            time,
            (source.center(), &[lifted, target]),
            Vec::new(),
        )
    };

    let right_zone = pos2(
        body(&panes[1]).right() - SLOT_EDGE_INSET,
        body(&panes[1]).center().y,
    );
    let (intents, held_surfaces, held, was_dragging) = drop_at(right_zone, &mut time);
    assert!(was_dragging);
    assert!(
        is_split(&intents, &moving, &panes[1], DropEdge::Right),
        "{intents:?}"
    );
    let preview = slot_drop_preview(body(&panes[1]), DropEdge::Right);
    assert!(
        held.shapes.iter().any(|clipped| matches!(&clipped.shape,
            egui::Shape::Rect(shape)
                if shape.fill == DROP_TARGET.gamma_multiply(DROP_PREVIEW_FILL_OPACITY)
                    && shape.stroke == Stroke::new(CSS_BORDER_WIDTH, DROP_TARGET)
                    && (shape.rect.min - preview.min).length() < PIXEL_SNAP_TOLERANCE
                    && (shape.rect.max - preview.max).length() < PIXEL_SNAP_TOLERANCE)),
        "the right half of the hovered pane is previewed: {preview:?}"
    );
    let icons: Vec<Rect> = held_surfaces
        .tab_icons
        .iter()
        .filter(|(id, ..)| id == &moving)
        .map(|(_, rect, _)| *rect)
        .collect();
    let carried = resting_icon.translate(right_zone - source.center());
    assert_eq!(icons.len(), 2, "the source and its DragOverlay copy");
    assert!(
        (icons[1].min - carried.min).length() <= PIXEL_SNAP_TOLERANCE * 2.0,
        "the overlay tab follows the pointer: {icons:?} {carried:?}"
    );
    assert!(
        painted_texts(&held, "move.rs")
            .iter()
            .any(|(_, opacity)| is_faded_to(*opacity, DRAG_PREVIEW_OPACITY)),
        "the overlay is drawn at 90%"
    );

    let (intents, ..) = drop_at(body(&panes[1]).center(), &mut time);
    assert!(
        is_moved(&intents, &moving, &panes[1], 2),
        "the centre appends to that pane: {intents:?}"
    );

    let (intents, ..) = drop_at(tab_node(&output, "other.rs").center(), &mut time);
    assert!(
        is_moved(&intents, &moving, &panes[1], 1),
        "another pane's tab takes its index: {intents:?}"
    );

    let top_zone = pos2(
        body(&panes[0]).center().x,
        body(&panes[0]).top() + SLOT_EDGE_INSET,
    );
    let (intents, ..) = drop_at(top_zone, &mut time);
    assert!(
        is_split(&intents, &moving, &panes[0], DropEdge::Top),
        "its own pane splits too: {intents:?}"
    );

    let add_menu = output
        .platform_output
        .accesskit_update
        .as_ref()
        .unwrap()
        .nodes
        .iter()
        .filter(|(_, node)| node.label() == Some("tab.newTabMenu"))
        .filter_map(|(_, node)| node.bounds())
        .map(|bounds| pos2(bounds.x0 as f32, bounds.y0 as f32) + vec2(1.0, 1.0))
        .find(|corner| corner.x < body(&panes[0]).right())
        .unwrap();
    let (intents, _, held, _) = drop_at(add_menu, &mut time);
    assert!(
        tab_drops(&intents).is_empty(),
        "the + button takes no drop: {intents:?}"
    );
    assert!(
        !held.shapes.iter().any(|clipped| matches!(&clipped.shape,
            egui::Shape::Rect(shape) if shape.stroke.color == DROP_TARGET)),
        "nothing is previewed outside the zones"
    );

    let escape = [true, false]
        .map(|pressed| egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        })
        .to_vec();
    let (intents, ..) = drag_tab(
        &context,
        &snapshot,
        &mut time,
        (source.center(), &[lifted, right_zone]),
        escape,
    );
    assert!(
        tab_drops(&intents).is_empty() && !is_tab_activated(&intents, &moving),
        "Escape cancels the drag: {intents:?}"
    );
}

#[test]
fn 탭은_자기_슬롯의_editor_area_안에서만_떨어진다() {
    let mut snapshot = fixture();
    let projects: Vec<ProjectId> = snapshot
        .projects
        .iter()
        .map(|project| project.id.clone())
        .collect();
    let away = synthetic_tab("away.rs", TabKind::Settings);
    let layout = snapshot.layouts.get_mut(&projects[0]).unwrap();
    layout.root = leaf_of(vec![
        synthetic_tab("keep.rs", TabKind::Settings),
        away.clone(),
    ]);
    layout.focused_pane = leaf_id(&layout.root);
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut time = 0.0;
    let mut intents = Vec::new();
    let (surfaces, output) = rail_step(&context, &snapshot, &mut time, Vec::new(), &mut intents);
    let other_slot = surfaces
        .panes
        .iter()
        .find(|(owner, ..)| owner == &projects[1])
        .map(|(.., rect)| *rect)
        .unwrap();
    let source = tab_node(&output, "away.rs");
    let (intents, _, held, was_dragging) = drag_tab(
        &context,
        &snapshot,
        &mut time,
        (
            source.center(),
            &[
                source.center() + vec2(0.0, ABOVE_ACTIVATION_DISTANCE),
                other_slot.center(),
            ],
        ),
        Vec::new(),
    );
    assert!(was_dragging);
    assert!(
        tab_drops(&intents).is_empty(),
        "another slot's panes belong to another DndContext: {intents:?}"
    );
    assert!(
        !held.shapes.iter().any(|clipped| matches!(&clipped.shape,
            egui::Shape::Rect(shape) if shape.stroke.color == DROP_TARGET)),
        "and show no zone"
    );
}

#[test]
fn 넘친_탭바는_탭을_오른쪽_가장자리로_끌면_자동으로_스크롤하고_pane_영역에서는_멈춘다() {
    let tabs: Vec<Tab> = (0..OVERFLOWING_TAB_COUNT)
        .map(|index| synthetic_tab(&format!("synthetic-tab-{index}"), TabKind::Settings))
        .collect();
    let (snapshot, ..) = single_slot_snapshot(tabs);
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut time = 0.0;
    let (_, output) = menu_step(&context, &snapshot, &mut time, Vec::new());
    let first = |output: &egui::FullOutput| tab_node(output, "synthetic-tab-0").left();
    let resting = first(&output);
    let source = tab_node(&output, "synthetic-tab-1");
    let lifted = source.center() + vec2(0.0, ABOVE_ACTIVATION_DISTANCE);
    let add_menu = output
        .platform_output
        .accesskit_update
        .as_ref()
        .unwrap()
        .nodes
        .iter()
        .find(|(_, node)| node.label() == Some("tab.newTabMenu"))
        .and_then(|(_, node)| node.bounds())
        .unwrap();
    let near_edge = pos2(
        add_menu.x0 as f32 - AUTO_SCROLL_EDGE_PROBE,
        source.center().y,
    );
    let below_edge = near_edge + vec2(0.0, taide_native_ui::shell::TAB_HEIGHT * 2.0);
    let escape = [true, false]
        .map(|pressed| egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        })
        .to_vec();
    let held_at = |point: egui::Pos2| {
        std::iter::once(lifted)
            .chain(std::iter::repeat_n(point, AUTO_SCROLL_HOLD_FRAMES))
            .collect::<Vec<_>>()
    };

    let path = held_at(below_edge);
    let (_, _, held, _) = drag_tab(
        &context,
        &snapshot,
        &mut time,
        (source.center(), &path),
        escape.clone(),
    );
    assert_eq!(
        first(&held),
        resting,
        "a pane zone has no scrollable tab bar above it"
    );

    let path = held_at(near_edge);
    let (intents, _, held, _) = drag_tab(
        &context,
        &snapshot,
        &mut time,
        (source.center(), &path),
        escape,
    );
    assert!(
        first(&held) < resting,
        "the hovered tab bar scrolls toward the edge it is held at"
    );
    assert!(tab_drops(&intents).is_empty(), "{intents:?}");
}

fn auxiliary_snapshot() -> (ShellSnapshot, ProjectRef, Tab, PaneId) {
    let mut snapshot = fixture();
    let project = snapshot.projects[0].clone();
    let auxiliary = surface_layout();
    let PaneNode::Leaf { tabs, active, id } = &auxiliary.root else {
        panic!("expected leaf")
    };
    let tab = tabs
        .iter()
        .find(|tab| Some(&tab.id) == active.as_ref())
        .unwrap()
        .clone();
    let pane = id.clone();
    snapshot
        .layouts
        .get_mut(&project.id)
        .unwrap()
        .auxiliary_windows
        .push(AuxWindowLayout {
            slot: AUX_SLOT,
            root: auxiliary.root,
            focused_pane: auxiliary.focused_pane,
        });
    (snapshot, project, tab, pane)
}

#[test]
fn 보조창_셸은_제목줄과_보기전용_탐색기와_편집기만_그리고_접으면_분리선만_남고_편집기가_그_오른쪽에서_시작한다()
 {
    let (snapshot, project, tab, pane) = auxiliary_snapshot();
    let shell = shell(WindowScope::Auxiliary {
        project: project.id.clone(),
        slot: AUX_SLOT,
    });
    let run = |is_open: bool| {
        let context = egui::Context::default();
        let mut surfaces = Surfaces::default();
        let mut output = egui::FullOutput::default();
        for _ in 0..PANEL_SETTLE_FRAMES {
            surfaces = Surfaces {
                is_auxiliary_explorer_open: is_open,
                ..Default::default()
            };
            output = context.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        pos2(0.0, 0.0),
                        vec2(WINDOW_SIZE[0], WINDOW_SIZE[1]),
                    )),
                    ..Default::default()
                },
                |ui| {
                    shell.show(ui, &snapshot, &mut surfaces);
                },
            );
            output.textures_delta.clear();
        }
        let texts: Vec<String> = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                _ => None,
            })
            .collect();
        (surfaces, texts)
    };

    let (open, texts) = run(true);
    let [(owner, slot, explorer)] = open.auxiliary_explorers.as_slice() else {
        panic!("{:?}", open.auxiliary_explorers)
    };
    assert_eq!((owner, *slot), (&project.id, AUX_SLOT));
    assert_eq!(explorer.left(), 0.0);
    assert_eq!(explorer.top(), TITLE_HEIGHT);
    assert!(
        explorer.width() <= EXPLORER_DEFAULT_WIDTH
            && EXPLORER_DEFAULT_WIDTH - explorer.width() <= PANEL_SEPARATOR_WIDTH
            && EXPLORER_MIN_WIDTH < EXPLORER_DEFAULT_WIDTH
            && EXPLORER_DEFAULT_WIDTH < WINDOW_SIZE[0] * EXPLORER_MAX_FRACTION,
        "{explorer:?}"
    );
    let [(pane_project, shown_pane, shown_tab, content)] = open.panes.as_slice() else {
        panic!("{:?}", open.panes)
    };
    assert_eq!(
        (pane_project, shown_pane, shown_tab),
        (&project.id, &pane, &tab.id)
    );
    assert!(
        content.left() >= explorer.right(),
        "{content:?} {explorer:?}"
    );
    assert_eq!(content.top(), TITLE_HEIGHT + TAB_HEIGHT);
    assert!(open.explorers.is_empty());
    assert!(open.status_projects.is_empty());
    assert!(open.rail_icons.is_empty());
    assert!(open.problems.is_empty());
    assert!(
        texts.windows(3).any(|texts| texts
            == [
                tab.title.as_str(),
                "window.titleSeparator",
                project.name.as_str()
            ]),
        "{texts:?}"
    );

    let (collapsed, _) = run(false);
    assert!(collapsed.auxiliary_explorers.is_empty());
    let [(_, _, _, content)] = collapsed.panes.as_slice() else {
        panic!("{:?}", collapsed.panes)
    };
    assert!(
        (content.left() - SPLIT_THICKNESS).abs() <= GEOMETRY_EPSILON,
        "the collapsed explorer keeps its separator like the original collapsedSize 0 panel: {content:?}"
    );
}

#[test]
fn 탭_drag_상태는_viewport별이라_보조창_패스가_메인창_drag를_끊지_않는다() {
    let titles = ["a.rs", "b.rs", "c.rs"];
    let tabs: Vec<Tab> = titles
        .iter()
        .map(|title| synthetic_tab(title, TabKind::Settings))
        .collect();
    let dragged = tabs[1].id.clone();
    let (mut snapshot, project, _) = single_slot_snapshot(tabs);
    let pane = leaf_id(&snapshot.layouts[&project].root);
    let auxiliary = surface_layout();
    snapshot
        .layouts
        .get_mut(&project)
        .unwrap()
        .auxiliary_windows
        .push(AuxWindowLayout {
            slot: AUX_SLOT,
            root: auxiliary.root,
            focused_pane: auxiliary.focused_pane,
        });
    let main = shell(WindowScope::Main);
    let auxiliary = shell(WindowScope::Auxiliary {
        project: project.clone(),
        slot: AUX_SLOT,
    });
    let auxiliary_viewport = egui::ViewportId::from_hash_of("workbench-auxiliary");
    let auxiliary_passes = std::rc::Rc::new(std::cell::Cell::new(0_usize));
    let counted = auxiliary_passes.clone();
    egui::Context::set_immediate_viewport_renderer(move |context, mut viewport| {
        counted.set(counted.get() + 1);
        let mut output = context.run_ui(
            egui::RawInput {
                viewport_id: viewport.ids.this,
                viewports: std::iter::once((viewport.ids.this, Default::default())).collect(),
                screen_rect: Some(Rect::from_min_size(
                    pos2(0.0, 0.0),
                    vec2(WINDOW_SIZE[0], WINDOW_SIZE[1]),
                )),
                ..Default::default()
            },
            |ui| (viewport.viewport_ui_cb)(ui),
        );
        output.textures_delta.clear();
    });
    let context = egui::Context::default();
    context.enable_accesskit();
    context.set_embed_viewports(false);
    let mut time = 0.0;
    let mut step = |events: Vec<egui::Event>| {
        time += FRAME_SECONDS;
        let mut intents = Vec::new();
        let mut output = context.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    pos2(0.0, 0.0),
                    vec2(WINDOW_SIZE[0], WINDOW_SIZE[1]),
                )),
                time: Some(time),
                events,
                ..Default::default()
            },
            |ui| {
                intents = main.show(ui, &snapshot, &mut Surfaces::default());
                ui.ctx().show_viewport_immediate(
                    auxiliary_viewport,
                    egui::ViewportBuilder::default(),
                    |ui, class| {
                        assert!(class == egui::ViewportClass::Immediate);
                        auxiliary.show(ui, &snapshot, &mut Surfaces::default());
                    },
                );
            },
        );
        output.textures_delta.clear();
        (intents, output)
    };
    let (_, output) = step(Vec::new());
    let nodes: Vec<Rect> = titles
        .iter()
        .map(|title| tab_node(&output, title))
        .collect();
    let mut intents = Vec::new();
    for events in [
        primary_button(nodes[1].center(), true),
        vec![egui::Event::PointerMoved(
            nodes[1].center() + vec2(0.0, ABOVE_ACTIVATION_DISTANCE),
        )],
        vec![egui::Event::PointerMoved(nodes[2].center())],
    ] {
        intents.extend(step(events).0);
    }
    assert!(tab_drag::is_dragging(&context));
    intents.extend(step(primary_button(nodes[2].center(), false)).0);
    intents.extend(step(Vec::new()).0);
    assert!(!tab_drag::is_dragging(&context));
    assert!(auxiliary_passes.get() > titles.len());
    assert!(is_moved(&intents, &dragged, &pane, 2), "{intents:?}");
}

fn alert_node(output: &egui::FullOutput) -> Option<(Rect, bool)> {
    let update = output.platform_output.accesskit_update.as_ref()?;
    update.nodes.iter().find_map(|(id, node)| {
        (node.role() == egui::accesskit::Role::Alert).then(|| {
            let bounds = node.bounds()?;
            Some((
                Rect::from_min_max(
                    pos2(bounds.x0 as f32, bounds.y0 as f32),
                    pos2(bounds.x1 as f32, bounds.y1 as f32),
                ),
                update.focus == *id,
            ))
        })?
    })
}

fn has_text(output: &egui::FullOutput, text: &str) -> bool {
    texts_of(output).iter().any(|candidate| candidate == text)
}

fn assert_fallback(output: &egui::FullOutput, label: &str, region: Rect) {
    for key in [label, "errorBoundary.description", "common.retry"] {
        assert!(has_text(output, key), "{key}: {:?}", texts_of(output));
    }
    let (bounds, is_focused) = alert_node(output).expect("fallback is an alert");
    assert!(
        (bounds.min - region.min).length() < PIXEL_SNAP_TOLERANCE,
        "{bounds:?}"
    );
    assert!(
        (bounds.max - region.max).length() < PIXEL_SNAP_TOLERANCE,
        "{bounds:?}"
    );
    assert!(is_focused);
    let mut findings = button_audit::empty_state_findings(output, region);
    let is_column = label != Region::StatusBar.label_key();
    for text in [label, "errorBoundary.description"] {
        for (rect, rows) in text_rows_named(output, text) {
            if is_column && (rect.center().x - region.center().x).abs() > button_audit::TOLERANCE {
                findings.push(format!("{text} {rect:?} is off the items-center line"));
            }
            let is_one_word = rows.iter().all(|row| row.split_whitespace().count() <= 1);
            if !region.contains_rect(rect) && !is_one_word {
                findings.push(format!(
                    "{text} {rect:?} overflows {region:?} with a line it could break: {rows:?}"
                ));
            }
        }
    }
    for retry in node_rects(output, "common.retry")
        .into_iter()
        .filter(|rect| rect.intersects(region))
    {
        if is_column && (retry.center().x - region.center().x).abs() > button_audit::TOLERANCE {
            findings.push(format!("retry {retry:?} is off the items-center line"));
        }
    }
    assert!(findings.is_empty(), "{label}: {findings:#?}");
    let update = output.platform_output.accesskit_update.as_ref().unwrap();
    assert!(update.nodes.iter().any(|(_, node)| {
        node.role() == egui::accesskit::Role::Alert
            && node.label() == Some(label)
            && node.description() == Some("errorBoundary.description")
    }));
}

fn window_body() -> Rect {
    Rect::from_min_max(
        pos2(0.0, TITLE_HEIGHT),
        pos2(WINDOW_SIZE[0], WINDOW_SIZE[1] - STATUS_HEIGHT),
    )
}

fn discarded_frame_click(snapshot: &ShellSnapshot, position: egui::Pos2) -> Vec<ShellIntent> {
    let context = egui::Context::default();
    rail_frame(&context, snapshot, Surfaces::default(), 0.0, Vec::new());
    let passes = context.cumulative_pass_nr();
    let (_, intents, _) = rail_frame(
        &context,
        snapshot,
        Surfaces {
            is_first_pass_discarded: true,
            ..Default::default()
        },
        FRAME_SECONDS,
        pointer(position, egui::PointerButton::Primary),
    );
    assert_eq!(
        context.cumulative_pass_nr() - passes,
        DISCARDED_FRAME_PASSES
    );
    intents
}

#[test]
fn 상태표시줄_panic은_그_영역만_fallback으로_바꾸고_출력을_버리며_재시도로_새로_그린다() {
    let snapshot = fixture();
    let context = egui::Context::default();
    context.enable_accesskit();
    let status = Rect::from_min_max(
        pos2(0.0, WINDOW_SIZE[1] - STATUS_HEIGHT),
        pos2(WINDOW_SIZE[0], WINDOW_SIZE[1]),
    );
    let (surfaces, _, output) =
        rail_frame(&context, &snapshot, Surfaces::default(), 0.0, Vec::new());
    assert_eq!(surfaces.status_projects.len(), 1);
    assert!(alert_node(&output).is_none());
    let panicking = || Surfaces {
        is_status_panicking: true,
        ..Default::default()
    };
    let (surfaces, _, output) =
        rail_frame(&context, &snapshot, panicking(), FRAME_SECONDS, Vec::new());
    assert!(surfaces.status_projects.is_empty());
    assert_eq!(surfaces.status_discards, 1);
    assert!(!has_text(&output, "test-only status"));
    assert_fallback(&output, "errorBoundary.statusBar", status);
    assert!(!surfaces.panes.is_empty());
    for project in &snapshot.projects {
        assert!(access_node(&output, &project.name).is_some());
    }
    let (surfaces, _, output) = rail_frame(
        &context,
        &snapshot,
        panicking(),
        FRAME_SECONDS * 2.0,
        Vec::new(),
    );
    assert!(surfaces.status_projects.is_empty());
    assert_eq!(surfaces.status_discards, 0);
    assert_fallback(&output, "errorBoundary.statusBar", status);
    let (retry, _) = access_node(&output, "common.retry").expect("retry is a button");
    assert!(status.contains_rect(retry));
    rail_frame(
        &context,
        &snapshot,
        Surfaces::default(),
        FRAME_SECONDS * 3.0,
        pointer(retry.center(), egui::PointerButton::Primary),
    );
    let (surfaces, _, output) = rail_frame(
        &context,
        &snapshot,
        Surfaces::default(),
        FRAME_SECONDS * 4.0,
        Vec::new(),
    );
    assert_eq!(surfaces.status_projects.len(), 1);
    assert!(has_text(&output, "test-only status"));
    assert!(alert_node(&output).is_none());
}

#[test]
fn 액티비티바_panic은_rail만_fallback으로_바꾸고_그_pass_출력을_버리며_재시도로_새로_그린다() {
    let snapshot = fixture();
    let context = egui::Context::default();
    context.enable_accesskit();
    let body = window_body();
    let rail = Rect::from_min_max(body.min, pos2(PROJECT_RAIL_WIDTH, body.bottom()));
    let (_, _, output) = rail_frame(&context, &snapshot, Surfaces::default(), 0.0, Vec::new());
    let (project, _) = access_node(&output, &snapshot.projects[0].name).unwrap();
    let discarded = discarded_frame_click(&snapshot, project.center());
    assert!(discarded.iter().any(is_activation), "{discarded:?}");
    taide_native_ui::error_boundary::inject_panic(&context, Region::ActivityBar);
    let passes = context.cumulative_pass_nr();
    let (surfaces, intents, output) = rail_frame(
        &context,
        &snapshot,
        Surfaces::default(),
        FRAME_SECONDS,
        pointer(project.center(), egui::PointerButton::Primary),
    );
    assert_eq!(
        context.cumulative_pass_nr() - passes,
        DISCARDED_FRAME_PASSES
    );
    assert!(!intents.iter().any(is_activation), "{intents:?}");
    assert!(
        surfaces.rail_icon_passes.iter().all(|pass| *pass == 0),
        "{:?}",
        surfaces.rail_icon_passes
    );
    assert_fallback(&output, "errorBoundary.sidebar", rail);
    assert!(!surfaces.panes.is_empty());
    assert!(!surfaces.status_projects.is_empty());
    if cfg!(debug_assertions) {
        assert!(
            texts_of(&output)
                .iter()
                .any(|text| text.starts_with("panicked at ")
                    && text.contains("synthetic native error boundary panic in ActivityBar")),
            "{:?}",
            texts_of(&output)
        );
    }
    let (retry, _) = access_node(&output, "common.retry").unwrap();
    rail_frame(
        &context,
        &snapshot,
        Surfaces::default(),
        FRAME_SECONDS * 2.0,
        pointer(retry.center(), egui::PointerButton::Primary),
    );
    let (surfaces, _, output) = rail_frame(
        &context,
        &snapshot,
        Surfaces::default(),
        FRAME_SECONDS * 3.0,
        Vec::new(),
    );
    assert!(alert_node(&output).is_none());
    assert!(!surfaces.rail_icons.is_empty());
    let (add, _) = access_node(&output, "sidebar.addProjectMenu").unwrap();
    rail_frame(
        &context,
        &snapshot,
        Surfaces::default(),
        FRAME_SECONDS * 4.0,
        pointer(add.center(), egui::PointerButton::Primary),
    );
    let (_, _, output) = rail_frame(
        &context,
        &snapshot,
        Surfaces::default(),
        FRAME_SECONDS * 5.0,
        Vec::new(),
    );
    assert!(egui::Popup::is_any_open(&context));
    assert!(has_text(&output, "sidebar.openByPath"));
    taide_native_ui::error_boundary::inject_panic(&context, Region::ActivityBar);
    let (_, _, output) = rail_frame(
        &context,
        &snapshot,
        Surfaces::default(),
        FRAME_SECONDS * 6.0,
        Vec::new(),
    );
    assert!(!egui::Popup::is_any_open(&context));
    assert!(!has_text(&output, "sidebar.openByPath"));
    let (retry, _) = access_node(&output, "common.retry").unwrap();
    rail_frame(
        &context,
        &snapshot,
        Surfaces::default(),
        FRAME_SECONDS * 7.0,
        pointer(retry.center(), egui::PointerButton::Primary),
    );
    rail_frame(
        &context,
        &snapshot,
        Surfaces::default(),
        FRAME_SECONDS * 8.0,
        Vec::new(),
    );
    let (_, intents, output) = rail_frame(
        &context,
        &snapshot,
        Surfaces::default(),
        FRAME_SECONDS * 9.0,
        pointer(project.center(), egui::PointerButton::Primary),
    );
    assert!(!egui::Popup::is_any_open(&context));
    assert!(!has_text(&output, "sidebar.openByPath"));
    assert!(intents.iter().any(is_activation), "{intents:?}");
}

#[test]
fn welcome_panic은_welcome만_fallback으로_바꾸고_상태표시줄을_유지하며_재시도로_새로_그린다() {
    let mut snapshot = fixture();
    snapshot.projects.clear();
    snapshot.shell.tree = None;
    snapshot.shell.focused = None;
    snapshot.layouts.clear();
    let context = egui::Context::default();
    context.enable_accesskit();
    let (_, output) = welcome_frame(
        &context,
        &snapshot,
        &WelcomeContent::default(),
        0.0,
        Vec::new(),
    );
    let (open_folder, _) = access_node(&output, "app.openFolder").unwrap();
    let discarded = discarded_frame_click(&snapshot, open_folder.center());
    assert!(
        discarded
            .iter()
            .any(|intent| matches!(intent, ShellIntent::OpenFolder)),
        "{discarded:?}"
    );
    taide_native_ui::error_boundary::inject_panic(&context, Region::Welcome);
    let passes = context.cumulative_pass_nr();
    let (surfaces, intents, output) = rail_frame(
        &context,
        &snapshot,
        Surfaces::default(),
        FRAME_SECONDS,
        pointer(open_folder.center(), egui::PointerButton::Primary),
    );
    assert_eq!(
        context.cumulative_pass_nr() - passes,
        DISCARDED_FRAME_PASSES
    );
    assert!(
        !intents
            .iter()
            .any(|intent| matches!(intent, ShellIntent::OpenFolder)),
        "{intents:?}"
    );
    assert_fallback(&output, "errorBoundary.welcome", window_body());
    assert!(!has_text(&output, "app.openFolder"));
    assert!(has_text(&output, "test-only status"));
    assert!(!surfaces.status_projects.is_empty());
    let (retry, _) = access_node(&output, "common.retry").unwrap();
    rail_frame(
        &context,
        &snapshot,
        Surfaces::default(),
        FRAME_SECONDS * 2.0,
        pointer(retry.center(), egui::PointerButton::Primary),
    );
    welcome_frame(
        &context,
        &snapshot,
        &WelcomeContent::default(),
        FRAME_SECONDS * 3.0,
        Vec::new(),
    );
    let (intents, output) = welcome_frame(
        &context,
        &snapshot,
        &WelcomeContent::default(),
        FRAME_SECONDS * 4.0,
        pointer(open_folder.center(), egui::PointerButton::Primary),
    );
    assert!(alert_node(&output).is_none());
    assert!(
        intents
            .iter()
            .any(|intent| matches!(intent, ShellIntent::OpenFolder)),
        "{intents:?}"
    );
}

#[test]
fn welcome_fallback은_프로젝트가_생겨_사라졌다가_다시_0개가_되면_새_welcome으로_그린다() {
    let projects = fixture();
    let mut empty = projects.clone();
    empty.projects.clear();
    empty.shell.tree = None;
    empty.shell.focused = None;
    empty.layouts.clear();
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut time = 0.0;
    let mut frame = |snapshot: &ShellSnapshot| {
        time += FRAME_SECONDS;
        rail_frame(&context, snapshot, Surfaces::default(), time, Vec::new()).2
    };
    frame(&empty);
    taide_native_ui::error_boundary::inject_panic(&context, Region::Welcome);
    assert_fallback(&frame(&empty), "errorBoundary.welcome", window_body());
    let output = frame(&empty);
    assert!(has_text(&output, "errorBoundary.welcome"));
    assert!(!has_text(&output, "app.openFolder"));
    let output = frame(&projects);
    assert!(alert_node(&output).is_none());
    assert!(!has_text(&output, "errorBoundary.welcome"));
    let output = frame(&empty);
    assert!(alert_node(&output).is_none());
    assert!(!has_text(&output, "errorBoundary.welcome"));
    assert!(access_node(&output, "app.openFolder").is_some());
}

#[test]
fn 액티비티바와_상태표시줄_fallback은_숨겼다_다시_보이면_새로_그린다() {
    let snapshot = fixture();
    let mut zen = snapshot.clone();
    zen.shell.window_chrome.zen = true;
    let mut rail_collapsed = snapshot.clone();
    rail_collapsed.shell.window_chrome.sidebar_rail_collapsed = true;
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut time = 0.0;
    let mut frame = |snapshot: &ShellSnapshot| {
        time += FRAME_SECONDS;
        let (surfaces, _, output) =
            rail_frame(&context, snapshot, Surfaces::default(), time, Vec::new());
        (surfaces, output)
    };
    frame(&snapshot);
    taide_native_ui::error_boundary::inject_panic(&context, Region::ActivityBar);
    taide_native_ui::error_boundary::inject_panic(&context, Region::StatusBar);
    frame(&snapshot);
    let (surfaces, output) = frame(&snapshot);
    for label in ["errorBoundary.sidebar", "errorBoundary.statusBar"] {
        assert!(has_text(&output, label), "{label}: {:?}", texts_of(&output));
    }
    assert!(surfaces.status_projects.is_empty());
    assert!(surfaces.rail_icons.is_empty());
    let (surfaces, output) = frame(&zen);
    assert!(alert_node(&output).is_none());
    assert!(surfaces.status_projects.is_empty());
    let (surfaces, output) = frame(&snapshot);
    assert!(alert_node(&output).is_none());
    assert_eq!(surfaces.status_projects.len(), 1);
    assert!(has_text(&output, "test-only status"));
    assert!(!surfaces.rail_icons.is_empty());
    assert!(access_node(&output, &snapshot.projects[0].name).is_some());
    taide_native_ui::error_boundary::inject_panic(&context, Region::ActivityBar);
    let (_, output) = frame(&snapshot);
    assert!(has_text(&output, "errorBoundary.sidebar"));
    let (surfaces, output) = frame(&rail_collapsed);
    assert!(alert_node(&output).is_none());
    assert_eq!(surfaces.status_projects.len(), 1);
    let (surfaces, output) = frame(&snapshot);
    assert!(alert_node(&output).is_none());
    assert!(!surfaces.rail_icons.is_empty());
    assert!(access_node(&output, &snapshot.projects[0].name).is_some());
}

#[test]
fn 사이드바_패널_fallback은_원본처럼_접었다_펴도_남는다() {
    let snapshot = fixture();
    let slot = snapshot.shell.focused.clone().unwrap();
    let project =
        taide_native_ui::snapshot::slot_project(snapshot.shell.tree.as_ref().unwrap(), &slot)
            .unwrap()
            .clone();
    let mut collapsed = snapshot.clone();
    collapsed
        .layouts
        .get_mut(&project)
        .unwrap()
        .shell_view
        .sidebar_collapsed = true;
    let mut zen = snapshot.clone();
    zen.shell.window_chrome.zen = true;
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut time = 0.0;
    let mut frame = |snapshot: &ShellSnapshot| {
        time += FRAME_SECONDS;
        rail_frame(&context, snapshot, Surfaces::default(), time, Vec::new()).2
    };
    for _ in 0..PANEL_SETTLE_FRAMES {
        frame(&snapshot);
    }
    taide_native_ui::error_boundary::inject_instance_panic(
        &context,
        Region::SidebarPanel,
        egui::Id::new(&slot),
    );
    assert!(has_text(&frame(&snapshot), "errorBoundary.sidebarPanel"));
    for hidden in [&collapsed, &zen] {
        assert!(!has_text(&frame(hidden), "errorBoundary.sidebarPanel"));
        let output = frame(&snapshot);
        assert!(has_text(&output, "errorBoundary.sidebarPanel"));
        assert!(alert_node(&output).is_some());
    }
}

fn explorer_slots(surfaces: &Surfaces) -> Vec<ShellSlotId> {
    surfaces
        .explorers
        .iter()
        .map(|(_, slot)| slot.clone())
        .collect()
}

#[test]
fn 사이드바_패널_panic은_그_slot_패널만_fallback으로_바꾸고_그_pass_상태를_버리며_재시도로_새로_그린다()
 {
    let snapshot = fixture();
    let Some(ShellSlotTree::Split { children, .. }) = snapshot.shell.tree.as_ref() else {
        panic!("expected split")
    };
    let slots: Vec<ShellSlotId> = children
        .iter()
        .map(|child| match child {
            ShellSlotTree::Leaf { slot_id, .. } => slot_id.clone(),
            ShellSlotTree::Split { .. } => panic!("expected leaf"),
        })
        .collect();
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut time = 0.0;
    let mut frame = |surfaces: Surfaces, events: Vec<egui::Event>| {
        time += FRAME_SECONDS;
        rail_frame(&context, &snapshot, surfaces, time, events)
    };
    for _ in 0..PANEL_SETTLE_FRAMES {
        frame(Surfaces::default(), Vec::new());
    }
    let (settled, _, output) = frame(Surfaces::default(), Vec::new());
    assert_eq!(explorer_slots(&settled), slots);
    assert!(alert_node(&output).is_none());
    let panel = settled.explorer_rects[0];
    let panicking = || Surfaces {
        panicking_explorer: Some(slots[0].clone()),
        ..Default::default()
    };
    let (surfaces, _, output) = frame(panicking(), Vec::new());
    assert_eq!(
        surfaces.explorer_discards,
        vec![format!("{:?}", ExplorerMount::Slot(&slots[0]))]
    );
    assert!(!surfaces.explorers.is_empty());
    assert!(
        explorer_slots(&surfaces)
            .iter()
            .all(|slot| slot == &slots[1])
    );
    assert_eq!(
        texts_of(&output)
            .iter()
            .filter(|text| *text == "test-only explorer")
            .count(),
        1
    );
    assert_fallback(&output, "errorBoundary.sidebarPanel", panel);
    assert!(!surfaces.panes.is_empty());
    assert!(!surfaces.status_projects.is_empty());
    if cfg!(debug_assertions) {
        assert!(
            texts_of(&output)
                .iter()
                .any(|text| text.starts_with("panicked at ")
                    && text.contains("synthetic sidebar panel panic")),
            "{:?}",
            texts_of(&output)
        );
    }
    let (surfaces, _, output) = frame(panicking(), Vec::new());
    assert!(surfaces.explorer_discards.is_empty());
    assert_eq!(surfaces.explorer_begins, slots.len());
    assert_eq!(explorer_slots(&surfaces), vec![slots[1].clone()]);
    assert_fallback(&output, "errorBoundary.sidebarPanel", panel);
    let (retry, _) = access_node(&output, "common.retry").expect("retry is a button");
    assert!(panel.contains_rect(retry), "{retry:?} {panel:?}");
    frame(
        Surfaces::default(),
        pointer(retry.center(), egui::PointerButton::Primary),
    );
    let (surfaces, _, output) = frame(Surfaces::default(), Vec::new());
    assert!(alert_node(&output).is_none());
    assert_eq!(explorer_slots(&surfaces), slots);
    assert!(
        (surfaces.explorer_rects[0].min - panel.min).length() < PIXEL_SNAP_TOLERANCE
            && (surfaces.explorer_rects[0].max - panel.max).length() < PIXEL_SNAP_TOLERANCE,
        "{:?} {panel:?}",
        surfaces.explorer_rects
    );
}

#[test]
fn 보조창_사이드바_패널_panic은_탐색기만_fallback으로_바꾸고_편집기를_유지하며_재시도로_새로_그린다()
 {
    let (snapshot, project, _, _) = auxiliary_snapshot();
    let shell = shell(WindowScope::Auxiliary {
        project: project.id.clone(),
        slot: AUX_SLOT,
    });
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut time = 0.0;
    let mut frame = |events: Vec<egui::Event>| {
        time += FRAME_SECONDS;
        let mut surfaces = Surfaces {
            is_auxiliary_explorer_open: true,
            ..Default::default()
        };
        let mut output = context.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    pos2(0.0, 0.0),
                    vec2(WINDOW_SIZE[0], WINDOW_SIZE[1]),
                )),
                time: Some(time),
                events,
                ..Default::default()
            },
            |ui| {
                shell.show(ui, &snapshot, &mut surfaces);
            },
        );
        output.textures_delta.clear();
        (surfaces, output)
    };
    for _ in 0..PANEL_SETTLE_FRAMES {
        frame(Vec::new());
    }
    let (settled, output) = frame(Vec::new());
    let [(_, _, panel)] = settled.auxiliary_explorers.as_slice() else {
        panic!("{:?}", settled.auxiliary_explorers)
    };
    let panel = *panel;
    assert!(alert_node(&output).is_none());
    taide_native_ui::error_boundary::inject_instance_panic(
        &context,
        Region::SidebarPanel,
        egui::Id::new((&project.id, AUX_SLOT)),
    );
    let (surfaces, output) = frame(Vec::new());
    assert!(surfaces.auxiliary_explorers.is_empty());
    assert_eq!(
        surfaces.explorer_discards,
        vec![format!("{:?}", ExplorerMount::Auxiliary(AUX_SLOT))]
    );
    assert_fallback(&output, "errorBoundary.sidebarPanel", panel);
    assert!(!has_text(&output, "test-only auxiliary explorer"));
    assert!(!surfaces.panes.is_empty());
    let (retry, _) = access_node(&output, "common.retry").expect("retry is a button");
    frame(pointer(retry.center(), egui::PointerButton::Primary));
    let (surfaces, output) = frame(Vec::new());
    assert!(alert_node(&output).is_none());
    assert_eq!(surfaces.auxiliary_explorers.len(), 1);
    assert!(has_text(&output, "test-only auxiliary explorer"));
}

fn editor_area_frame(
    context: &egui::Context,
    shell: &NativeShell,
    snapshot: &ShellSnapshot,
    time: f64,
    events: Vec<egui::Event>,
) -> (Surfaces, egui::FullOutput) {
    let mut surfaces = Surfaces {
        is_editor_bounded: true,
        is_auxiliary_explorer_open: true,
        ..Default::default()
    };
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                pos2(0.0, 0.0),
                vec2(WINDOW_SIZE[0], WINDOW_SIZE[1]),
            )),
            time: Some(time),
            events,
            ..Default::default()
        },
        |ui| {
            shell.show(ui, snapshot, &mut surfaces);
        },
    );
    output.textures_delta.clear();
    (surfaces, output)
}

fn editor_region_calls(surfaces: &Surfaces, pane: &PaneId) -> Vec<&'static str> {
    surfaces
        .editor_regions
        .iter()
        .filter(|(_, candidate, instance)| {
            assert_eq!(*instance, egui::Id::new(candidate));
            candidate == pane
        })
        .map(|(call, _, _)| *call)
        .collect()
}

fn is_painted_within(output: &egui::FullOutput, text: &str, rect: Rect) -> bool {
    painted_texts(output, text)
        .iter()
        .any(|(position, _)| rect.contains(*position))
}

fn tab_bar_above(content: Rect) -> Rect {
    Rect::from_min_max(
        pos2(content.left(), content.top() - TAB_HEIGHT),
        pos2(content.right(), content.top()),
    )
}

fn tab_title(snapshot: &ShellSnapshot, tab: &TabId) -> String {
    snapshot
        .layouts
        .values()
        .find_map(|layout| match &layout.root {
            PaneNode::Leaf { tabs, .. } => tabs
                .iter()
                .find(|candidate| &candidate.id == tab)
                .map(|candidate| candidate.title.clone()),
            PaneNode::Split { .. } => None,
        })
        .expect("tab of a leaf layout")
}

#[test]
fn 편집기_영역_panic은_그_pane_내용만_fallback으로_바꾸고_탭바와_다른_slot을_유지하며_재시도로_새로_그린다()
 {
    let snapshot = fixture();
    let shell = shell(WindowScope::Main);
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut time = 0.0;
    let mut frame = |events: Vec<egui::Event>| {
        time += FRAME_SECONDS;
        editor_area_frame(&context, &shell, &snapshot, time, events)
    };
    for _ in 0..PANEL_SETTLE_FRAMES {
        frame(Vec::new());
    }
    let (settled, output) = frame(Vec::new());
    let [(_, first, tab, first_rect), (_, second, _, second_rect)] = settled.panes.as_slice()
    else {
        panic!("{:?}", settled.panes)
    };
    let (first, second, first_rect, second_rect) =
        (first.clone(), second.clone(), *first_rect, *second_rect);
    let title = tab_title(&snapshot, tab);
    assert!(alert_node(&output).is_none());
    assert!(is_painted_within(&output, &title, first_rect));
    assert_eq!(editor_region_calls(&settled, &first), ["begin", "finish"]);
    taide_native_ui::error_boundary::inject_instance_panic(
        &context,
        Region::EditorArea,
        egui::Id::new(&first),
    );
    let (surfaces, output) = frame(Vec::new());
    assert_eq!(editor_region_calls(&surfaces, &first), ["begin", "discard"]);
    assert!(
        editor_region_calls(&surfaces, &second)
            .iter()
            .all(|call| *call != "discard")
    );
    assert_fallback(&output, "errorBoundary.editorArea", first_rect);
    assert!(!is_painted_within(&output, &title, first_rect));
    assert!(is_painted_within(
        &output,
        &title,
        tab_bar_above(first_rect)
    ));
    assert!(is_painted_within(&output, &title, second_rect));
    let (surfaces, output) = frame(Vec::new());
    assert!(surfaces.panes.iter().all(|(_, pane, _, _)| pane != &first));
    assert!(editor_region_calls(&surfaces, &first).is_empty());
    assert_eq!(editor_region_calls(&surfaces, &second), ["begin", "finish"]);
    assert_fallback(&output, "errorBoundary.editorArea", first_rect);
    assert!(is_painted_within(
        &output,
        &title,
        tab_bar_above(first_rect)
    ));
    assert!(is_painted_within(&output, &title, second_rect));
    let (retry, _) = access_node(&output, "common.retry").expect("retry is a button");
    frame(pointer(retry.center(), egui::PointerButton::Primary));
    let (surfaces, output) = frame(Vec::new());
    assert!(alert_node(&output).is_none());
    assert_eq!(editor_region_calls(&surfaces, &first), ["begin", "finish"]);
    assert!(is_painted_within(&output, &title, first_rect));
}

#[test]
fn 보조창_편집기_영역_panic은_편집기만_fallback으로_바꾸고_탐색기와_탭바를_유지하며_재시도로_새로_그린다()
 {
    let (snapshot, project, tab, pane) = auxiliary_snapshot();
    let shell = shell(WindowScope::Auxiliary {
        project: project.id.clone(),
        slot: AUX_SLOT,
    });
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut time = 0.0;
    let mut frame = |events: Vec<egui::Event>| {
        time += FRAME_SECONDS;
        editor_area_frame(&context, &shell, &snapshot, time, events)
    };
    for _ in 0..PANEL_SETTLE_FRAMES {
        frame(Vec::new());
    }
    let (settled, output) = frame(Vec::new());
    let [(_, shown, shown_tab, content)] = settled.panes.as_slice() else {
        panic!("{:?}", settled.panes)
    };
    assert_eq!((shown, shown_tab), (&pane, &tab.id));
    let content = *content;
    assert!(is_painted_within(&output, &tab.title, content));
    taide_native_ui::error_boundary::inject_instance_panic(
        &context,
        Region::EditorArea,
        egui::Id::new(&pane),
    );
    let (surfaces, output) = frame(Vec::new());
    assert_eq!(editor_region_calls(&surfaces, &pane), ["begin", "discard"]);
    assert_fallback(&output, "errorBoundary.editorArea", content);
    assert!(!is_painted_within(&output, &tab.title, content));
    assert!(is_painted_within(
        &output,
        &tab.title,
        tab_bar_above(content)
    ));
    assert!(!surfaces.auxiliary_explorers.is_empty());
    assert!(has_text(&output, "test-only auxiliary explorer"));
    let (surfaces, output) = frame(Vec::new());
    assert!(surfaces.panes.is_empty());
    assert_fallback(&output, "errorBoundary.editorArea", content);
    let (retry, _) = access_node(&output, "common.retry").expect("retry is a button");
    frame(pointer(retry.center(), egui::PointerButton::Primary));
    let (surfaces, output) = frame(Vec::new());
    assert!(alert_node(&output).is_none());
    assert_eq!(editor_region_calls(&surfaces, &pane), ["begin", "finish"]);
    assert!(is_painted_within(&output, &tab.title, content));
}

fn node_within(output: &egui::FullOutput, label: &str, region: Rect) -> Option<Rect> {
    output
        .platform_output
        .accesskit_update
        .as_ref()?
        .nodes
        .iter()
        .filter(|(_, node)| node.label() == Some(label))
        .filter_map(|(_, node)| node.bounds())
        .map(|bounds| {
            Rect::from_min_max(
                pos2(bounds.x0 as f32, bounds.y0 as f32),
                pos2(bounds.x1 as f32, bounds.y1 as f32),
            )
        })
        .find(|rect| region.contains(rect.center()))
}

fn area_calls(surfaces: &Surfaces, slot: Option<&ShellSlotId>) -> Vec<&'static str> {
    surfaces
        .editor_areas
        .iter()
        .filter(|(_, candidate)| candidate.as_ref() == slot)
        .map(|(call, _)| *call)
        .collect()
}

#[test]
fn 프로젝트_편집기_영역_panic은_탭바와_pane과_문제패널을_그_slot만_fallback으로_바꾸고_사이드바와_상태표시줄과_다른_slot을_유지하며_재시도로_새로_그린다()
 {
    let snapshot = fixture();
    let slot = match snapshot.shell.tree.as_ref() {
        Some(ShellSlotTree::Split { children, .. }) => match &children[0] {
            ShellSlotTree::Leaf { slot_id, .. } => slot_id.clone(),
            ShellSlotTree::Split { .. } => panic!("first slot is a leaf"),
        },
        _ => panic!("two slots"),
    };
    let surfaces = || Surfaces {
        problems_open: std::collections::HashSet::from([slot.clone()]),
        ..Default::default()
    };
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut time = 0.0;
    let mut step = |events: Vec<egui::Event>| {
        time += FRAME_SECONDS;
        rail_frame(&context, &snapshot, surfaces(), time, events)
    };
    for _ in 0..PANEL_SETTLE_FRAMES {
        step(Vec::new());
    }
    let (settled, _, output) = step(Vec::new());
    let [(_, _, tab, first), (_, _, _, second)] = settled.panes.as_slice() else {
        panic!("{:?}", settled.panes)
    };
    let (tab, first, second) = (tab.clone(), *first, *second);
    let title = tab_title(&snapshot, &tab);
    let area = Rect::from_min_max(
        pos2(first.left(), first.top() - TAB_HEIGHT),
        pos2(first.right(), WINDOW_SIZE[1] - STATUS_HEIGHT),
    );
    assert_eq!(area_calls(&settled, Some(&slot)), ["finish"]);
    assert!(has_text(&output, "test-only problems"));
    let tab_rect = node_within(&output, &title, tab_bar_above(first)).expect("first slot tab");
    let clicked = discarded_frame_click(&snapshot, tab_rect.center());
    assert!(is_tab_activated(&clicked, &tab), "{clicked:?}");
    taide_native_ui::error_boundary::inject_paint_panic(
        &context,
        Region::EditorArea,
        egui::Id::new(&slot),
    );
    let passes = context.cumulative_pass_nr();
    let (surfaces, intents, output) =
        step(pointer(tab_rect.center(), egui::PointerButton::Primary));
    assert_eq!(
        context.cumulative_pass_nr() - passes,
        DISCARDED_FRAME_PASSES
    );
    assert!(!is_tab_activated(&intents, &tab), "{intents:?}");
    assert_eq!(area_calls(&surfaces, Some(&slot)), ["discard"]);
    assert_fallback(&output, "errorBoundary.editorArea", area);
    assert_eq!(alert_count(&output), 1);
    assert!(!is_painted_within(&output, &title, tab_bar_above(first)));
    assert!(!has_text(&output, "test-only problems"));
    assert!(is_painted_within(&output, &title, tab_bar_above(second)));
    assert!(is_painted_within(&output, &title, second));
    assert!(has_text(&output, "test-only status"));
    let explorers = explorer_slots(&surfaces);
    assert!(explorers.contains(&slot), "{explorers:?}");
    assert_eq!(
        explorers
            .iter()
            .collect::<std::collections::HashSet<_>>()
            .len(),
        snapshot.projects.len()
    );
    if cfg!(debug_assertions) {
        assert!(
            texts_of(&output)
                .iter()
                .any(|text| text.contains("synthetic native error boundary paint panic")),
            "{:?}",
            texts_of(&output)
        );
    }
    let (surfaces, _, output) = step(Vec::new());
    assert_eq!(surfaces.panes.len(), 1);
    assert!(surfaces.problems.is_empty());
    assert!(area_calls(&surfaces, Some(&slot)).is_empty());
    assert_fallback(&output, "errorBoundary.editorArea", area);
    let (retry, _) = access_node(&output, "common.retry").expect("retry is a button");
    assert!(area.contains(retry.center()));
    step(pointer(retry.center(), egui::PointerButton::Primary));
    let (surfaces, _, output) = step(Vec::new());
    assert!(alert_node(&output).is_none());
    assert_eq!(surfaces.panes.len(), snapshot.projects.len());
    assert_eq!(area_calls(&surfaces, Some(&slot)), ["finish"]);
    assert!(has_text(&output, "test-only problems"));
    assert!(is_painted_within(&output, &title, first));
}

#[test]
fn 보조창_프로젝트_편집기_영역_panic은_탭바와_pane을_fallback으로_바꾸고_탐색기를_유지하며_재시도로_새로_그린다()
 {
    let (snapshot, project, tab, _) = auxiliary_snapshot();
    let shell = shell(WindowScope::Auxiliary {
        project: project.id.clone(),
        slot: AUX_SLOT,
    });
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut time = 0.0;
    let mut frame = |events: Vec<egui::Event>| {
        time += FRAME_SECONDS;
        editor_area_frame(&context, &shell, &snapshot, time, events)
    };
    for _ in 0..PANEL_SETTLE_FRAMES {
        frame(Vec::new());
    }
    let (settled, _) = frame(Vec::new());
    let [(_, _, _, content)] = settled.panes.as_slice() else {
        panic!("{:?}", settled.panes)
    };
    let content = *content;
    let area = content.union(tab_bar_above(content));
    assert_eq!(area_calls(&settled, None), ["finish"]);
    taide_native_ui::error_boundary::inject_paint_panic(
        &context,
        Region::EditorArea,
        egui::Id::new((&project.id, AUX_SLOT)),
    );
    let (surfaces, output) = frame(Vec::new());
    assert_eq!(area_calls(&surfaces, None), ["discard"]);
    assert_fallback(&output, "errorBoundary.editorArea", area);
    assert!(!is_painted_within(&output, &tab.title, area));
    assert!(!surfaces.auxiliary_explorers.is_empty());
    assert!(has_text(&output, "test-only auxiliary explorer"));
    let (surfaces, output) = frame(Vec::new());
    assert!(surfaces.panes.is_empty());
    assert_fallback(&output, "errorBoundary.editorArea", area);
    let (retry, _) = access_node(&output, "common.retry").expect("retry is a button");
    frame(pointer(retry.center(), egui::PointerButton::Primary));
    let (surfaces, output) = frame(Vec::new());
    assert!(alert_node(&output).is_none());
    assert_eq!(area_calls(&surfaces, None), ["finish"]);
    assert!(is_painted_within(&output, &tab.title, content));
}

#[test]
fn 상태표시줄_준비와_문제패널과_탐색기_지연_그림의_panic은_각_영역이_잡고_전파하지_않는다() {
    let snapshot = fixture();
    let focused = snapshot.shell.focused.clone().unwrap();
    let run = |surfaces: Surfaces| {
        let context = egui::Context::default();
        context.enable_accesskit();
        let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            rail_frame(&context, &snapshot, surfaces, 0.0, Vec::new())
        }));
        let (surfaces, _, output) = caught.expect("a region boundary catches the paint panic");
        assert!(!has_text(&output, "errorBoundary.app"));
        (surfaces, output)
    };
    let (surfaces, output) = run(Surfaces {
        is_status_prepare_panicking: true,
        ..Default::default()
    });
    assert_eq!(surfaces.status_discards, 1);
    assert!(surfaces.status_projects.is_empty());
    assert!(has_text(&output, "errorBoundary.statusBar"));
    assert_eq!(alert_count(&output), 1);
    let (surfaces, output) = run(Surfaces {
        is_problems_panicking: true,
        problems_open: std::collections::HashSet::from([focused.clone()]),
        ..Default::default()
    });
    assert_eq!(area_calls(&surfaces, Some(&focused)), ["discard"]);
    assert!(has_text(&output, "errorBoundary.editorArea"));
    assert!(has_text(&output, "test-only status"));
    assert_eq!(alert_count(&output), 1);
    let (surfaces, output) = run(Surfaces {
        is_deferred_explorer_panicking: true,
        ..Default::default()
    });
    assert!(surfaces.deferred_explorers > 0);
    assert_eq!(surfaces.explorer_discards.len(), snapshot.projects.len());
    assert!(surfaces.explorers.is_empty());
    assert!(has_text(&output, "errorBoundary.sidebarPanel"));
    assert!(has_text(&output, "test-only status"));
    assert_eq!(alert_count(&output), snapshot.projects.len());
}

#[test]
fn 액티비티바의_지연_아이콘과_tooltip_panic은_rail_경계가_잡고_창_전체로_번지지_않는다() {
    let snapshot = fixture();
    let body = window_body();
    let rail = Rect::from_min_max(body.min, pos2(PROJECT_RAIL_WIDTH, body.bottom()));
    let run = |surfaces: Surfaces| {
        let context = egui::Context::default();
        context.enable_accesskit();
        let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            rail_frame(&context, &snapshot, surfaces, 0.0, Vec::new())
        }));
        let (surfaces, _, output) = caught.expect("the activity bar boundary catches the panic");
        assert!(!has_text(&output, "errorBoundary.app"));
        assert_fallback(&output, "errorBoundary.sidebar", rail);
        assert_eq!(alert_count(&output), 1);
        assert!(!surfaces.panes.is_empty());
        assert!(has_text(&output, "test-only status"));
        surfaces
    };
    let surfaces = run(Surfaces {
        is_rail_icon_panicking: true,
        ..Default::default()
    });
    assert!(surfaces.rail_icons.is_empty());
    let surfaces = run(Surfaces {
        is_rail_tooltip_panicking: true,
        ..Default::default()
    });
    assert!(
        !surfaces
            .tooltips
            .iter()
            .any(|(rect, _, _)| rect.right() <= PROJECT_RAIL_WIDTH)
    );
}

fn whole_window() -> Rect {
    Rect::from_min_size(pos2(0.0, 0.0), vec2(WINDOW_SIZE[0], WINDOW_SIZE[1]))
}

fn alert_count(output: &egui::FullOutput) -> usize {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .map_or(0, |update| {
            update
                .nodes
                .iter()
                .filter(|(_, node)| node.role() == egui::accesskit::Role::Alert)
                .count()
        })
}

fn is_window_reload(intents: &[ShellIntent]) -> bool {
    matches!(
        intents,
        [ShellIntent::Commands(
            taide_native_ui::intents::commands::Intent::ReloadWindow
        )]
    )
}

#[test]
fn 루트_panic은_창_전체를_fallback으로_바꾸고_그_pass_intent를_버리며_재시도는_창을_다시_적재한다()
{
    let snapshot = fixture();
    let context = egui::Context::default();
    context.enable_accesskit();
    let (_, _, output) = rail_frame(&context, &snapshot, Surfaces::default(), 0.0, Vec::new());
    assert!(alert_node(&output).is_none());
    let (project, _) = access_node(&output, &snapshot.projects[0].name).unwrap();
    let discarded = discarded_frame_click(&snapshot, project.center());
    assert!(discarded.iter().any(is_activation), "{discarded:?}");
    taide_native_ui::error_boundary::inject_panic(&context, Region::App);
    let passes = context.cumulative_pass_nr();
    let (surfaces, intents, output) = rail_frame(
        &context,
        &snapshot,
        Surfaces::default(),
        FRAME_SECONDS,
        pointer(project.center(), egui::PointerButton::Primary),
    );
    assert_eq!(
        context.cumulative_pass_nr() - passes,
        DISCARDED_FRAME_PASSES
    );
    assert!(intents.is_empty(), "{intents:?}");
    assert!(!surfaces.panes.is_empty());
    assert_fallback(&output, "errorBoundary.app", whole_window());
    assert_eq!(alert_count(&output), 1);
    assert!(access_node(&output, &snapshot.projects[0].name).is_none());
    assert!(!has_text(&output, "test-only status"));
    assert!(!has_text(&output, "test-only explorer"));
    if cfg!(debug_assertions) {
        assert!(
            texts_of(&output)
                .iter()
                .any(|text| text.contains("synthetic native error boundary panic in App")),
            "{:?}",
            texts_of(&output)
        );
    }
    let (surfaces, intents, output) = rail_frame(
        &context,
        &snapshot,
        Surfaces::default(),
        FRAME_SECONDS * 2.0,
        Vec::new(),
    );
    assert!(intents.is_empty(), "{intents:?}");
    assert!(surfaces.panes.is_empty());
    assert_eq!(surfaces.explorer_begins, 0);
    assert!(surfaces.status_projects.is_empty());
    assert!(surfaces.tab_icons.is_empty());
    assert!(surfaces.tooltips.is_empty());
    assert_fallback(&output, "errorBoundary.app", whole_window());
    let (retry, _) = access_node(&output, "common.retry").expect("retry is a button");
    let (_, intents, _) = rail_frame(
        &context,
        &snapshot,
        Surfaces::default(),
        FRAME_SECONDS * 3.0,
        pointer(retry.center(), egui::PointerButton::Primary),
    );
    assert!(is_window_reload(&intents), "{intents:?}");
    let (surfaces, intents, output) = rail_frame(
        &context,
        &snapshot,
        Surfaces::default(),
        FRAME_SECONDS * 4.0,
        Vec::new(),
    );
    assert!(intents.is_empty(), "{intents:?}");
    assert!(alert_node(&output).is_none());
    assert!(!surfaces.panes.is_empty());
    assert!(has_text(&output, "test-only status"));
    assert!(access_node(&output, &snapshot.projects[0].name).is_some());
}

#[test]
fn 루트는_슬롯_헤더_렌더의_panic을_창_fallback으로_잡고_탭바_panic은_편집기_영역이_잡으며_경계_밖_호스트_작업의_panic은_그대로_전파한다()
 {
    let snapshot = fixture();
    let context = egui::Context::default();
    context.enable_accesskit();
    let (surfaces, intents, output) = rail_frame(
        &context,
        &snapshot,
        Surfaces {
            panicking_text: Some("shellSlot.close"),
            ..Default::default()
        },
        0.0,
        Vec::new(),
    );
    assert!(intents.is_empty(), "{intents:?}");
    assert!(surfaces.explorers.is_empty());
    assert_fallback(&output, "errorBoundary.app", whole_window());
    assert_eq!(alert_count(&output), 1);
    if cfg!(debug_assertions) {
        assert!(
            texts_of(&output)
                .iter()
                .any(|text| text.contains("synthetic shell text panic for shellSlot.close")),
            "{:?}",
            texts_of(&output)
        );
    }
    let tab_bars = egui::Context::default();
    tab_bars.enable_accesskit();
    let (surfaces, _, output) = rail_frame(
        &tab_bars,
        &snapshot,
        Surfaces {
            panicking_text: Some("tab.newTabMenu"),
            ..Default::default()
        },
        0.0,
        Vec::new(),
    );
    assert!(!has_text(&output, "errorBoundary.app"));
    assert_eq!(alert_count(&output), snapshot.projects.len());
    assert!(has_text(&output, "errorBoundary.editorArea"));
    assert!(has_text(&output, "test-only status"));
    assert!(has_text(&output, "test-only explorer"));
    assert!(
        surfaces
            .editor_areas
            .iter()
            .all(|(call, _)| *call == "discard"),
        "{:?}",
        surfaces.editor_areas
    );
    let isolated = egui::Context::default();
    let escaped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        rail_frame(
            &isolated,
            &snapshot,
            Surfaces {
                is_tab_content_panicking: true,
                ..Default::default()
            },
            0.0,
            Vec::new(),
        )
    }));
    assert!(escaped.is_err());
    let regional = egui::Context::default();
    regional.enable_accesskit();
    let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        rail_frame(
            &regional,
            &snapshot,
            Surfaces {
                is_status_panicking: true,
                ..Default::default()
            },
            0.0,
            Vec::new(),
        )
    }));
    let (_, _, output) = caught.expect("a region boundary inside the root keeps its catch");
    assert!(alert_node(&output).is_some());
    assert!(!has_text(&output, "errorBoundary.app"));
}

fn root_panic_while_dragging(
    snapshot: &ShellSnapshot,
    (from, over): (egui::Pos2, egui::Pos2),
    is_dragging: fn(&egui::Context) -> bool,
) -> Vec<ShellIntent> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut time = 0.0;
    let mut ignored = Vec::new();
    rail_step(&context, snapshot, &mut time, Vec::new(), &mut ignored);
    rail_step(
        &context,
        snapshot,
        &mut time,
        primary_button(from, true),
        &mut ignored,
    );
    for point in [from + vec2(0.0, ABOVE_ACTIVATION_DISTANCE), over] {
        rail_step(
            &context,
            snapshot,
            &mut time,
            vec![egui::Event::PointerMoved(point)],
            &mut ignored,
        );
    }
    assert!(is_dragging(&context));
    taide_native_ui::error_boundary::inject_panic(&context, Region::App);
    let mut intents = Vec::new();
    rail_step(
        &context,
        snapshot,
        &mut time,
        vec![egui::Event::PointerMoved(over)],
        &mut intents,
    );
    let (_, output) = rail_step(
        &context,
        snapshot,
        &mut time,
        primary_button(over, false),
        &mut intents,
    );
    assert!(intents.is_empty(), "{intents:?}");
    assert_fallback(&output, "errorBoundary.app", whole_window());
    let (retry, _) = access_node(&output, "common.retry").expect("retry is a button");
    rail_step(
        &context,
        snapshot,
        &mut time,
        pointer(retry.center(), egui::PointerButton::Primary),
        &mut intents,
    );
    assert!(is_window_reload(&intents), "{intents:?}");
    intents.clear();
    let (_, output) = rail_step(
        &context,
        snapshot,
        &mut time,
        vec![egui::Event::PointerMoved(over)],
        &mut intents,
    );
    assert!(alert_node(&output).is_none());
    assert!(!is_dragging(&context));
    intents
}

#[test]
fn 루트_fallback은_진행_중인_탭과_프로젝트_drag를_버려_재시도_뒤에_떨구지_않는다() {
    let left = ["left.rs", "move.rs"].map(|title| synthetic_tab(title, TabKind::Settings));
    let right = ["right.rs", "other.rs"].map(|title| synthetic_tab(title, TabKind::Settings));
    let (mut snapshot, project, _) = single_slot_snapshot(Vec::new());
    let layout = snapshot.layouts.get_mut(&project).unwrap();
    let children = vec![leaf_of(left.to_vec()), leaf_of(right.to_vec())];
    let panes: Vec<PaneId> = children.iter().map(leaf_id).collect();
    layout.root = PaneNode::Split {
        id: PaneId::new(),
        dir: SplitDir::Horizontal,
        children,
        sizes: vec![50.0, 50.0],
    };
    layout.focused_pane = panes[0].clone();
    let context = egui::Context::default();
    context.enable_accesskit();
    let (surfaces, _, output) =
        rail_frame(&context, &snapshot, Surfaces::default(), 0.0, Vec::new());
    let target = surfaces
        .panes
        .iter()
        .find(|(_, owner, ..)| owner == &panes[1])
        .map(|(.., rect)| *rect)
        .expect("the right pane shows its active tab");
    let right_zone = pos2(target.right() - SLOT_EDGE_INSET, target.center().y);
    let intents = root_panic_while_dragging(
        &snapshot,
        (tab_node(&output, "move.rs").center(), right_zone),
        tab_drag::is_dragging,
    );
    assert!(tab_drops(&intents).is_empty(), "{intents:?}");

    let snapshot = fixture();
    let context = egui::Context::default();
    context.enable_accesskit();
    let (_, _, output) = rail_frame(&context, &snapshot, Surfaces::default(), 0.0, Vec::new());
    let icons: Vec<Rect> = snapshot
        .projects
        .iter()
        .map(|project| rail_node(&output, &project.name))
        .collect();
    let intents = root_panic_while_dragging(
        &snapshot,
        (icons[0].center(), icons[1].center()),
        is_dragging,
    );
    assert!(!intents.iter().any(is_reorder), "{intents:?}");
}

#[test]
fn 셸_tooltip은_모두_공통_채널에_원본_방향과_줄을_매_프레임_넘긴다() {
    let mut snapshot = fixture();
    snapshot.projects[0].root_missing = true;
    let project = snapshot.projects[0].clone();
    let terminal = synthetic_tab("busy", terminal_kind("busy"));
    let PaneNode::Leaf { tabs, active, .. } =
        &mut snapshot.layouts.get_mut(&project.id).unwrap().root
    else {
        panic!("expected leaf")
    };
    tabs.push(terminal.clone());
    *active = Some(terminal.id.clone());
    let agents = std::collections::HashMap::from([(
        project.id.clone(),
        vec![rail_agent("busy", "claude", AgentActivity::Working, None)],
    )]);
    let context = egui::Context::default();
    let (surfaces, _, _) = scoped_frame(
        &context,
        WindowScope::Main,
        &snapshot,
        Surfaces {
            agents,
            ..Default::default()
        },
        0.0,
        Vec::new(),
    );
    let calls = |text: &str| {
        surfaces
            .tooltips
            .iter()
            .filter(|(_, _, lines)| lines.iter().any(|line| line.text == text))
            .collect::<Vec<_>>()
    };
    let session = format!(
        "agent.sessionTooltip: {:?}",
        [("name", "claude"), ("status", "agent.status.working")]
    );
    let rail = calls(&project.name)
        .into_iter()
        .find(|(rect, ..)| rect.right() <= PROJECT_RAIL_WIDTH)
        .expect("the rail button's tooltip");
    assert_eq!(rail.1, egui::RectAlign::RIGHT);
    assert_eq!(
        rail.2,
        vec![
            TooltipLine::text(project.name.clone()),
            TooltipLine {
                icon: Some(RailIcon::RootMissing),
                ..TooltipLine::text("app.recentProjectRootMissing")
            },
            TooltipLine {
                opacity: TOOLTIP_SECONDARY_OPACITY,
                ..TooltipLine::text("/synthetic")
            },
            TooltipLine {
                opacity: TOOLTIP_SECONDARY_OPACITY,
                ..TooltipLine::text(session.clone())
            },
        ]
    );
    let only = |text: &str, align: egui::RectAlign| {
        let found = surfaces
            .tooltips
            .iter()
            .filter(|(_, _, lines)| lines == &vec![TooltipLine::text(text)])
            .collect::<Vec<_>>();
        assert!(!found.is_empty(), "{text}");
        assert!(found.iter().all(|(_, side, _)| *side == align), "{text}");
        found
            .into_iter()
            .map(|(rect, ..)| *rect)
            .collect::<Vec<_>>()
    };
    let add = only("sidebar.addProjectMenu", egui::RectAlign::RIGHT);
    assert!(add.iter().all(|rect| rect.right() <= PROJECT_RAIL_WIDTH));
    let warning = only("app.recentProjectRootMissing", egui::RectAlign::BOTTOM);
    assert_eq!(warning.len(), 1, "only the root-missing slot header warns");
    assert_eq!(
        warning[0].size(),
        vec2(TOOLTIP_ICON_SIZE, TOOLTIP_ICON_SIZE)
    );
    assert_eq!(
        only("shellSlot.close", egui::RectAlign::BOTTOM).len(),
        snapshot.projects.len()
    );
    assert_eq!(
        only("tab.newTabMenu", egui::RectAlign::BOTTOM).len(),
        snapshot.projects.len()
    );
    only(
        &format!("tab.closeAriaLabel: {:?}", [("title", "busy")]),
        egui::RectAlign::BOTTOM,
    );
    let agent = only(&session, egui::RectAlign::BOTTOM);
    assert_eq!(agent.len(), 1);
    assert_eq!(agent[0].size(), vec2(TAB_ICON_SIDE, TAB_ICON_SIDE));
}

const ORIGINAL_EXPLORER_DEFAULT_PX: f32 = 240.0;
const ORIGINAL_EXPLORER_MIN_PX: f32 = 180.0;
const ORIGINAL_EXPLORER_MAX_FRACTION: f32 = 0.4;
const ORIGINAL_TRAFFIC_LIGHT_INSET_PX: f32 = 78.0;
const ORIGINAL_TITLE_CENTER_PADDING_PX: f32 = 8.0;
const ORIGINAL_TAB_ACTION_ICON_PX: f32 = 12.0;
const ORIGINAL_DIRTY_DOT_RADIUS_PX: f32 = 4.0;
const ORIGINAL_MENU_ICON_PX: f32 = 16.0;
const ORIGINAL_TAB_PADDING_X_PX: f32 = 12.0;
const ORIGINAL_TAB_GAP_PX: f32 = 6.0;
const ORIGINAL_TAB_ACTIVE_INDICATOR_PX: f32 = 2.0;
const ORIGINAL_SEPARATOR_KEYBOARD_PERCENT: f32 = 5.0;
const CLICK_COUNT_RESET_FRAMES: usize = 40;
const PERCENT_TOTAL: f32 = 100.0;
const EQUAL_HALF_PERCENT: f32 = 50.0;
const PERCENT_TOLERANCE: f32 = 0.001;
const EXPLORER_DRAG_DISTANCE: f32 = 800.0;
const EXPLORER_SNAP_PROBE: f32 = 10.0;
const LONG_TITLE_REPEAT: usize = 120;
const CONTENT_PROBE: f32 = 40.0;

fn rail_entries(output: &egui::FullOutput, label: &str) -> usize {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .map_or(0, |update| {
            update
                .nodes
                .iter()
                .filter(|(_, node)| {
                    node.label() == Some(label)
                        && node
                            .bounds()
                            .is_some_and(|bounds| bounds.x1 as f32 <= PROJECT_RAIL_WIDTH)
                })
                .count()
        })
}

fn click_at(
    context: &egui::Context,
    snapshot: &ShellSnapshot,
    time: &mut f64,
    position: egui::Pos2,
    button: egui::PointerButton,
) -> Vec<ShellIntent> {
    *time += 1.0;
    let mut intents = Vec::new();
    rail_step(
        context,
        snapshot,
        time,
        pointer(position, button),
        &mut intents,
    );
    intents
}

fn key_press(key: egui::Key) -> Vec<egui::Event> {
    vec![egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }]
}

fn slot_resizes(intents: &[ShellIntent]) -> Vec<(&Vec<u32>, &Vec<f32>)> {
    intents
        .iter()
        .filter_map(|intent| match intent {
            ShellIntent::Mutate(ShellMutation::ResizeSlots { path, sizes }) => Some((path, sizes)),
            _ => None,
        })
        .collect()
}

fn pane_resizes(intents: &[ShellIntent]) -> Vec<(&PaneId, &Vec<f32>)> {
    intents
        .iter()
        .filter_map(|intent| match intent {
            ShellIntent::Mutate(ShellMutation::ResizePane { pane, sizes }) => Some((pane, sizes)),
            _ => None,
        })
        .collect()
}

fn pane_focuses(intents: &[ShellIntent]) -> Vec<&PaneId> {
    intents
        .iter()
        .filter_map(|intent| match intent {
            ShellIntent::Mutate(ShellMutation::FocusPane(pane)) => Some(pane),
            _ => None,
        })
        .collect()
}

fn is_split_of(sizes: &[f32], first: f32) -> bool {
    matches!(sizes, [left, right]
        if (left - first).abs() < PERCENT_TOLERANCE
            && (right - (PERCENT_TOTAL - first)).abs() < PERCENT_TOLERANCE)
}

fn closes(intents: &[ShellIntent]) -> Vec<&TabId> {
    intents
        .iter()
        .flat_map(|intent| match intent {
            ShellIntent::RequestCloseTab(tab) => vec![tab],
            ShellIntent::RequestCloseTabs(tabs) => tabs.iter().collect(),
            _ => Vec::new(),
        })
        .collect()
}

fn unpins(intents: &[ShellIntent]) -> Vec<&TabId> {
    intents
        .iter()
        .filter_map(|intent| match intent {
            ShellIntent::Mutate(ShellMutation::PinTab { tab, pinned: false }) => Some(tab),
            _ => None,
        })
        .collect()
}

fn trailing_label(key: &str, title: &str) -> String {
    format!("{key}: {:?}", [("title", title)])
}

#[test]
fn rail_접힘은_zen이_아니어도_rail만_숨겨_슬롯이_창_왼쪽부터_시작하고_슬롯헤더와_상태바는_남긴다() {
    let mut snapshot = fixture();
    let shell = shell(WindowScope::Main);
    let context = egui::Context::default();
    context.enable_accesskit();
    let rail_labels = ["sidebar.addProjectMenu", "sidebar.settingsAriaLabel"];
    let names: Vec<String> = snapshot
        .projects
        .iter()
        .map(|project| project.name.clone())
        .collect();
    let leftmost = |surfaces: &Surfaces| {
        surfaces
            .explorer_rects
            .iter()
            .map(|rect| rect.left())
            .fold(f32::INFINITY, f32::min)
    };

    let (shown, output) = frame(&context, &shell, &snapshot, 0.0, Vec::new());
    for label in rail_labels {
        assert_eq!(labeled_nodes(&output, label), 1, "{label}");
    }
    for name in &names {
        assert_eq!(rail_entries(&output, name), 1, "{name}");
    }
    assert!(
        (leftmost(&shown) - PROJECT_RAIL_WIDTH).abs() <= PIXEL_SNAP_TOLERANCE,
        "{:?}",
        shown.explorer_rects
    );

    snapshot.shell.window_chrome.sidebar_rail_collapsed = true;
    let (collapsed, output) = frame(&context, &shell, &snapshot, FRAME_SECONDS, Vec::new());
    for label in rail_labels {
        assert_eq!(labeled_nodes(&output, label), 0, "{label}");
    }
    for name in &names {
        assert_eq!(rail_entries(&output, name), 0, "{name}");
    }
    assert!(
        collapsed.rail_icons.is_empty(),
        "{:?}",
        collapsed.rail_icons
    );
    assert!(
        leftmost(&collapsed).abs() <= PIXEL_SNAP_TOLERANCE,
        "{:?}",
        collapsed.explorer_rects
    );
    assert_eq!(labeled_nodes(&output, "shellSlot.close"), 2);
    assert_eq!(collapsed.panes.len(), 2);
    assert_eq!(collapsed.explorers.len(), 2);
    assert_eq!(
        collapsed.status_projects,
        vec![snapshot.focused_project().cloned()]
    );
}

#[test]
fn 슬롯_분할선은_끄는_동안_크기만_바꾸고_놓을때와_화살표키에_그_경로의_퍼센트를_저장_요청한다() {
    let snapshot = fixture();
    let context = egui::Context::default();
    let root: &[u32] = &[];
    let divider = egui::Id::new(("shell-split", root)).with(0usize);
    let extent = WINDOW_SIZE[0] - PROJECT_RAIL_WIDTH - SPLIT_THICKNESS;
    let right_slot_left = |surfaces: &Surfaces| {
        surfaces
            .explorers
            .iter()
            .zip(&surfaces.explorer_rects)
            .find(|((project, _), _)| project == &snapshot.projects[1].id)
            .map(|(_, rect)| rect.left())
            .expect("the right slot's explorer")
    };
    let mut time = 0.0;
    let mut intents = Vec::new();
    let (resting, _) = rail_step(&context, &snapshot, &mut time, Vec::new(), &mut intents);
    let start = context
        .read_response(divider)
        .expect("the slot divider")
        .rect
        .center();
    let moved = start + vec2(RESIZE_DELTA, 0.0);
    rail_step(
        &context,
        &snapshot,
        &mut time,
        primary_button(start, true),
        &mut intents,
    );
    let (held, _) = rail_step(
        &context,
        &snapshot,
        &mut time,
        vec![egui::Event::PointerMoved(moved)],
        &mut intents,
    );
    assert!(
        (right_slot_left(&held) - right_slot_left(&resting) - RESIZE_DELTA).abs()
            <= PIXEL_SNAP_TOLERANCE
    );
    assert!(slot_resizes(&intents).is_empty(), "{intents:?}");
    rail_step(
        &context,
        &snapshot,
        &mut time,
        primary_button(moved, false),
        &mut intents,
    );
    let resized = slot_resizes(&intents);
    let [(path, sizes)] = resized.as_slice() else {
        panic!("{intents:?}")
    };
    assert!(path.is_empty());
    assert!(
        is_split_of(
            sizes,
            EQUAL_HALF_PERCENT + RESIZE_DELTA / extent * PERCENT_TOTAL
        ),
        "{sizes:?}"
    );
    assert!(pane_focuses(&intents).is_empty(), "{intents:?}");

    context.memory_mut(|memory| memory.request_focus(divider));
    rail_step(&context, &snapshot, &mut time, Vec::new(), &mut intents);
    intents.clear();
    rail_step(
        &context,
        &snapshot,
        &mut time,
        key_press(egui::Key::ArrowLeft),
        &mut intents,
    );
    let resized = slot_resizes(&intents);
    let [(path, sizes)] = resized.as_slice() else {
        panic!("{intents:?}")
    };
    assert!(path.is_empty());
    assert!(
        is_split_of(
            sizes,
            EQUAL_HALF_PERCENT + RESIZE_DELTA / extent * PERCENT_TOTAL
                - ORIGINAL_SEPARATOR_KEYBOARD_PERCENT
        ),
        "the arrow continues from the released sizes the snapshot has not caught up with: \
         {sizes:?}"
    );
}

fn split_pane_snapshot() -> (ShellSnapshot, ProjectId, PaneId, [PaneId; 2]) {
    let left = synthetic_tab("left.rs", TabKind::Settings);
    let right = synthetic_tab("right.rs", TabKind::Settings);
    let (mut snapshot, project, _) = single_slot_snapshot(Vec::new());
    let layout = snapshot.layouts.get_mut(&project).unwrap();
    let children = vec![leaf_of(vec![left]), leaf_of(vec![right])];
    let panes = [leaf_id(&children[0]), leaf_id(&children[1])];
    let split = PaneId::new();
    layout.root = PaneNode::Split {
        id: split.clone(),
        dir: SplitDir::Horizontal,
        children,
        sizes: vec![EQUAL_HALF_PERCENT, EQUAL_HALF_PERCENT],
    };
    layout.focused_pane = panes[0].clone();
    (snapshot, project, split, panes)
}

#[test]
fn pane_분할선은_놓을때_그_분할의_퍼센트를_요청하고_포인터는_포커스가_아닌_pane에서만_포커스를_옮긴다()
 {
    let (snapshot, project, split, panes) = split_pane_snapshot();
    let context = egui::Context::default();
    let divider = egui::Id::new(("pane-split", &project, &split)).with(0usize);
    let body = |surfaces: &Surfaces, pane: &PaneId| {
        surfaces
            .panes
            .iter()
            .find(|(_, owner, ..)| owner == pane)
            .map(|(.., rect)| *rect)
            .expect("both panes show their active tab")
    };
    let mut time = 0.0;
    let mut intents = Vec::new();
    let (resting, _) = rail_step(&context, &snapshot, &mut time, Vec::new(), &mut intents);
    let extent =
        body(&resting, &panes[1]).right() - body(&resting, &panes[0]).left() - SPLIT_THICKNESS;
    let start = context
        .read_response(divider)
        .expect("the pane divider")
        .rect
        .center();
    let moved = start + vec2(RESIZE_DELTA, 0.0);
    rail_step(
        &context,
        &snapshot,
        &mut time,
        primary_button(start, true),
        &mut intents,
    );
    let (held, _) = rail_step(
        &context,
        &snapshot,
        &mut time,
        vec![egui::Event::PointerMoved(moved)],
        &mut intents,
    );
    assert!(
        (body(&held, &panes[1]).left() - body(&resting, &panes[1]).left() - RESIZE_DELTA).abs()
            <= PIXEL_SNAP_TOLERANCE
    );
    assert!(pane_resizes(&intents).is_empty(), "{intents:?}");
    rail_step(
        &context,
        &snapshot,
        &mut time,
        primary_button(moved, false),
        &mut intents,
    );
    let resized = pane_resizes(&intents);
    let [(resized_split, sizes)] = resized.as_slice() else {
        panic!("{intents:?}")
    };
    assert_eq!(*resized_split, &split);
    assert!(
        is_split_of(
            sizes,
            EQUAL_HALF_PERCENT + RESIZE_DELTA / extent * PERCENT_TOTAL
        ),
        "{sizes:?}"
    );
    assert!(pane_focuses(&intents).is_empty(), "{intents:?}");

    let (settled, _) = rail_step(&context, &snapshot, &mut time, Vec::new(), &mut intents);
    let focused = click_at(
        &context,
        &snapshot,
        &mut time,
        body(&settled, &panes[0]).center(),
        egui::PointerButton::Primary,
    );
    assert!(pane_focuses(&focused).is_empty(), "{focused:?}");
    let other = click_at(
        &context,
        &snapshot,
        &mut time,
        body(&settled, &panes[1]).left_top() + vec2(CONTENT_PROBE, CONTENT_PROBE),
        egui::PointerButton::Primary,
    );
    assert_eq!(pane_focuses(&other), vec![&panes[1]], "{other:?}");
    assert!(
        !other
            .iter()
            .any(|intent| matches!(intent, ShellIntent::Mutate(ShellMutation::ActivateTab(_)))),
        "{other:?}"
    );
}

const DIVIDER_BORDER: Color32 = Color32::from_rgb(81, 82, 83);
const DIVIDER_RING: Color32 = Color32::from_rgb(91, 92, 93);
const DIVIDER_GRIP_OFFSET: f32 = 3.0;
const DIVIDER_EDGE_PROBE: f32 = 2.0;
const DIVIDER_TAB_PROBE: f32 = 24.0;
const DIVIDER_LINE_TOLERANCE: f32 = 0.01;
const _: () = assert!(DIVIDER_GRIP_OFFSET < taide_native_ui::split::RESIZE_HIT_SIZE / 2.0);

fn divider_line_colors(output: &egui::FullOutput, dir: SplitDir, at: f32) -> Vec<Color32> {
    flat_shapes(output)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::LineSegment { points, stroke }
                if [DIVIDER_BORDER, DIVIDER_RING].contains(&stroke.color)
                    && match dir {
                        SplitDir::Horizontal => {
                            points[0].x == points[1].x
                                && (points[0].x - at).abs() <= DIVIDER_LINE_TOLERANCE
                        }
                        SplitDir::Vertical => {
                            points[0].y == points[1].y
                                && (points[0].y - at).abs() <= DIVIDER_LINE_TOLERANCE
                        }
                    } =>
            {
                Some(stroke.color)
            }
            _ => None,
        })
        .collect()
}

fn divider_findings(
    snapshot: &ShellSnapshot,
    divider: egui::Id,
    dir: SplitDir,
    grip: impl Fn(Rect) -> egui::Pos2,
) -> Vec<String> {
    let mut shell = shell(WindowScope::Main);
    shell.colors.border = DIVIDER_BORDER;
    shell.colors.focus_border = DIVIDER_RING;
    let context = egui::Context::default();
    let mut time = 0.0;
    let mut step = |events: Vec<egui::Event>| {
        time += FRAME_SECONDS;
        frame(&context, &shell, snapshot, time, events).1
    };
    let settled = |step: &mut dyn FnMut(Vec<egui::Event>) -> egui::FullOutput| {
        (0..DIVIDER_COLOR_SETTLE_FRAMES)
            .map(|_| step(Vec::new()))
            .last()
            .expect("the color settles")
    };
    let axis = |rect: Rect| match dir {
        SplitDir::Horizontal => rect.center().x,
        SplitDir::Vertical => rect.center().y,
    };
    let expected = match dir {
        SplitDir::Horizontal => egui::CursorIcon::ResizeColumn,
        SplitDir::Vertical => egui::CursorIcon::ResizeRow,
    };
    step(Vec::new());
    let mut findings = Vec::new();
    let resting = step(vec![egui::Event::PointerMoved(pos2(
        WINDOW_SIZE[0] / 2.0,
        TITLE_HEIGHT / 2.0,
    ))]);
    let target = context.read_response(divider).expect("the divider").rect;
    let line = divider_line_colors(&resting, dir, axis(target));
    if line != [DIVIDER_BORDER] {
        findings.push(format!("resting line {line:?}"));
    }
    for (label, position, color) in [
        ("center", target.center(), DIVIDER_RING),
        ("grip", grip(target), DIVIDER_BORDER),
    ] {
        assert!(
            target.contains(position),
            "{label} {position:?} in {target:?}"
        );
        step(vec![egui::Event::PointerMoved(position)]);
        let hovered = settled(&mut step);
        let cursor = hovered.platform_output.cursor_icon;
        if cursor != expected {
            findings.push(format!("{label} hover cursor {cursor:?}"));
        }
        let line = divider_line_colors(&hovered, dir, axis(target));
        if line != [color] {
            findings.push(format!("{label} hover line {line:?}"));
        }
    }
    let start = grip(target);
    let leave = match dir {
        SplitDir::Horizontal => pos2(WINDOW_SIZE[0] - DIVIDER_EDGE_PROBE, start.y),
        SplitDir::Vertical => pos2(start.x, WINDOW_SIZE[1] - STATUS_HEIGHT - DIVIDER_EDGE_PROBE),
    };
    step(primary_button(start, true));
    step(vec![egui::Event::PointerMoved(leave)]);
    let held = settled(&mut step);
    if is_dragging(&context) || tab_drag::is_dragging(&context) {
        findings.push("grip press also drags the neighbor's header or tab".to_owned());
    }
    step(Vec::new());
    let moved = context.read_response(divider).expect("the divider").rect;
    assert!(
        axis(moved) != axis(target) && !moved.contains(leave),
        "the divider moves and stops short of the pointer: {target:?} -> {moved:?}, pointer {leave:?}"
    );
    let cursor = held.platform_output.cursor_icon;
    if cursor != expected {
        findings.push(format!("dragged outside cursor {cursor:?}"));
    }
    let line = divider_line_colors(&held, dir, axis(moved));
    if line != [DIVIDER_RING] {
        findings.push(format!("dragged outside line {line:?}"));
    }
    step(primary_button(leave, false));
    let released = settled(&mut step);
    let after = step(Vec::new());
    for (label, output) in [
        ("released outside", &released),
        ("after the release", &after),
    ] {
        let line = divider_line_colors(output, dir, axis(moved));
        if line != [DIVIDER_BORDER] {
            findings.push(format!("{label} line {line:?}"));
        }
    }
    if !context.memory(|memory| memory.has_focus(divider)) {
        findings.push("the press left the divider unfocused".to_owned());
    }
    findings
}

fn with_slot_dir(mut snapshot: ShellSnapshot, dir: SplitDir) -> ShellSnapshot {
    if let Some(ShellSlotTree::Split { dir: tree_dir, .. }) = &mut snapshot.shell.tree {
        *tree_dir = dir;
    }
    snapshot
}

#[test]
fn 슬롯_분할선은_좌우면_col_resize_위아래면_row_resize_커서와_ring_색을_hover와_끄는_동안_분할선을_벗어나도_낸다()
 {
    let root: &[u32] = &[];
    let divider = egui::Id::new(("shell-split", root)).with(0usize);
    let side_by_side = divider_findings(
        &with_slot_dir(fixture(), SplitDir::Horizontal),
        divider,
        SplitDir::Horizontal,
        |target| {
            pos2(
                target.center().x + DIVIDER_GRIP_OFFSET,
                target.top() + SLOT_HEADER_HEIGHT / 2.0,
            )
        },
    );
    let stacked = divider_findings(
        &with_slot_dir(fixture(), SplitDir::Vertical),
        divider,
        SplitDir::Vertical,
        |target| pos2(target.center().x, target.center().y + DIVIDER_GRIP_OFFSET),
    );
    assert!(
        side_by_side.is_empty() && stacked.is_empty(),
        "side by side {side_by_side:#?}, stacked {stacked:#?}"
    );
}

#[test]
fn pane_분할선은_좌우면_col_resize_위아래면_row_resize_커서와_ring_색을_옆_pane_탭_위_누름영역과_끄는_동안에도_낸다()
 {
    let (snapshot, project, split, _) = split_pane_snapshot();
    let divider = egui::Id::new(("pane-split", &project, &split)).with(0usize);
    let side_by_side = divider_findings(&snapshot, divider, SplitDir::Horizontal, |target| {
        pos2(
            target.center().x + DIVIDER_GRIP_OFFSET,
            target.top() + TAB_HEIGHT / 2.0,
        )
    });
    let mut stacked_snapshot = snapshot;
    if let Some(PaneNode::Split { dir, .. }) = stacked_snapshot
        .layouts
        .get_mut(&project)
        .map(|layout| &mut layout.root)
    {
        *dir = SplitDir::Vertical;
    }
    let stacked = divider_findings(&stacked_snapshot, divider, SplitDir::Vertical, |target| {
        pos2(
            target.left() + DIVIDER_TAB_PROBE,
            target.center().y + DIVIDER_GRIP_OFFSET,
        )
    });
    assert!(
        side_by_side.is_empty() && stacked.is_empty(),
        "side by side {side_by_side:#?}, stacked {stacked:#?}"
    );
}

#[test]
fn problems_분리선은_원본_세로_분할의_row_resize_커서를_hover와_끄는_동안_분리선을_벗어나도_낸다() {
    let snapshot = fixture();
    let slot = snapshot.shell.focused.clone().unwrap();
    let divider = egui::Id::new(("problems-divider", &slot));
    let context = egui::Context::default();
    let mut time = 0.0;
    let mut cursor = |events: Vec<egui::Event>| {
        time += FRAME_SECONDS;
        let surfaces = Surfaces {
            problems_open: std::collections::HashSet::from([slot.clone()]),
            ..Default::default()
        };
        rail_frame(&context, &snapshot, surfaces, time, events)
            .2
            .platform_output
            .cursor_icon
    };
    cursor(Vec::new());
    cursor(Vec::new());
    let target = context
        .read_response(divider)
        .expect("the problems divider")
        .rect;
    cursor(vec![egui::Event::PointerMoved(target.center())]);
    let hovered = cursor(Vec::new());
    let leave = pos2(
        target.center().x,
        WINDOW_SIZE[1] - STATUS_HEIGHT - DIVIDER_EDGE_PROBE,
    );
    cursor(primary_button(target.center(), true));
    cursor(vec![egui::Event::PointerMoved(leave)]);
    let held = cursor(Vec::new());
    cursor(Vec::new());
    let moved = context.read_response(divider).unwrap().rect;
    cursor(primary_button(leave, false));
    assert!(
        moved.center().y > target.center().y && !moved.contains(leave),
        "{target:?} -> {moved:?}, pointer {leave:?}"
    );
    assert_eq!(
        [hovered, held],
        [egui::CursorIcon::ResizeRow, egui::CursorIcon::ResizeRow]
    );
}

#[test]
fn 슬롯_탐색기는_기본_240px이고_끌면_180px과_슬롯의_40퍼센트_사이에서_멈춘다() {
    assert_eq!(EXPLORER_DEFAULT_WIDTH, ORIGINAL_EXPLORER_DEFAULT_PX);
    assert_eq!(EXPLORER_MIN_WIDTH, ORIGINAL_EXPLORER_MIN_PX);
    assert_eq!(EXPLORER_MAX_FRACTION, ORIGINAL_EXPLORER_MAX_FRACTION);
    let (snapshot, ..) = single_slot_snapshot(vec![synthetic_tab("only.rs", TabKind::Settings)]);
    let context = egui::Context::default();
    let mut time = 0.0;
    let mut explorer = |events: Vec<egui::Event>| {
        time += FRAME_SECONDS;
        let filling = Surfaces {
            is_explorer_filling: true,
            ..Default::default()
        };
        let (surfaces, _, _) = rail_frame(&context, &snapshot, filling, time, events);
        let [rect] = surfaces.explorer_rects.as_slice() else {
            panic!("{:?}", surfaces.explorer_rects)
        };
        *rect
    };
    let settle = |explorer: &mut dyn FnMut(Vec<egui::Event>) -> Rect| {
        (0..PANEL_SETTLE_FRAMES)
            .map(|_| explorer(Vec::new()))
            .last()
            .unwrap()
    };
    let is_width = |rect: Rect, width: f32| {
        rect.width() <= width + GEOMETRY_EPSILON
            && width - rect.width() <= PANEL_SEPARATOR_WIDTH + GEOMETRY_EPSILON
    };
    let resting = settle(&mut explorer);
    assert!(
        is_width(resting, ORIGINAL_EXPLORER_DEFAULT_PX),
        "{resting:?}"
    );
    assert!((resting.left() - PROJECT_RAIL_WIDTH).abs() <= PIXEL_SNAP_TOLERANCE);
    let drag_edge = |explorer: &mut dyn FnMut(Vec<egui::Event>) -> Rect, from: Rect, by: f32| {
        let edge = pos2(from.right(), from.center().y);
        let target = edge + vec2(by, 0.0);
        explorer(primary_button(edge, true));
        explorer(vec![egui::Event::PointerMoved(target)]);
        explorer(primary_button(target, false));
        settle(explorer)
    };
    let above_collapse =
        ORIGINAL_EXPLORER_MIN_PX / 2.0 + EXPLORER_SNAP_PROBE - ORIGINAL_EXPLORER_DEFAULT_PX;
    let narrowest = drag_edge(&mut explorer, resting, above_collapse);
    assert!(
        is_width(narrowest, ORIGINAL_EXPLORER_MIN_PX),
        "{narrowest:?}"
    );
    let widest = drag_edge(&mut explorer, narrowest, EXPLORER_DRAG_DISTANCE);
    let slot_width = WINDOW_SIZE[0] - PROJECT_RAIL_WIDTH;
    assert!(
        is_width(widest, slot_width * ORIGINAL_EXPLORER_MAX_FRACTION),
        "{widest:?}"
    );
}

fn sidebar_collapses(intents: &[ShellIntent], project: &ProjectId) -> Vec<bool> {
    intents
        .iter()
        .filter_map(|intent| match intent {
            ShellIntent::Mutate(ShellMutation::SetSidebarCollapsed {
                project: target,
                collapsed,
            }) if target == project => Some(*collapsed),
            _ => None,
        })
        .collect()
}

#[test]
fn 탐색기_분리선을_최소폭_절반_아래로_끌면_접혀_놓을때_기록을_요청하고_접힌_분리선을_절반_넘게_끌면_최소폭으로_펼친다()
 {
    let (mut snapshot, project, _) =
        single_slot_snapshot(vec![synthetic_tab("only.rs", TabKind::Settings)]);
    let context = egui::Context::default();
    let mut time = 0.0;
    let mut step = |snapshot: &ShellSnapshot, events: Vec<egui::Event>| {
        time += FRAME_SECONDS;
        let filling = Surfaces {
            is_explorer_filling: true,
            ..Default::default()
        };
        let (surfaces, intents, _) = rail_frame(&context, snapshot, filling, time, events);
        let content = surfaces
            .panes
            .iter()
            .find(|pane| pane.0 == project)
            .unwrap()
            .3;
        (
            surfaces.explorer_rects.first().copied(),
            content,
            sidebar_collapses(&intents, &project),
        )
    };
    let is_min_width = |explorer: Option<Rect>| {
        explorer
            .is_some_and(|rect| (rect.width() - ORIGINAL_EXPLORER_MIN_PX).abs() <= GEOMETRY_EPSILON)
    };
    let collapsed_editor_left = PROJECT_RAIL_WIDTH + SPLIT_THICKNESS;
    let half = ORIGINAL_EXPLORER_MIN_PX / 2.0;

    let (explorer, ..) = (0..PANEL_SETTLE_FRAMES)
        .map(|_| step(&snapshot, Vec::new()))
        .last()
        .unwrap();
    let explorer = explorer.expect("an open explorer");
    assert!((explorer.width() - ORIGINAL_EXPLORER_DEFAULT_PX).abs() <= GEOMETRY_EPSILON);
    let edge = pos2(explorer.right(), explorer.center().y);
    let below_half = edge - vec2(explorer.width() - (half - EXPLORER_SNAP_PROBE), 0.0);
    let above_half = edge - vec2(explorer.width() - (half + EXPLORER_SNAP_PROBE), 0.0);

    step(&snapshot, primary_button(edge, true));
    let (dragging, content, recorded) =
        step(&snapshot, vec![egui::Event::PointerMoved(below_half)]);
    assert_eq!(
        dragging, None,
        "below half the minimum it collapses while dragging"
    );
    assert!(
        (content.left() - collapsed_editor_left).abs() <= GEOMETRY_EPSILON,
        "{content:?}"
    );
    assert!(recorded.is_empty(), "{recorded:?}");
    let (dragging, _, recorded) = step(&snapshot, vec![egui::Event::PointerMoved(above_half)]);
    assert!(
        is_min_width(dragging),
        "the same drag reopens at the minimum: {dragging:?}"
    );
    assert!(recorded.is_empty(), "{recorded:?}");
    step(&snapshot, vec![egui::Event::PointerMoved(below_half)]);
    let (released, _, recorded) = step(&snapshot, primary_button(below_half, false));
    assert_eq!(released, None);
    assert_eq!(
        recorded,
        vec![true],
        "the release records the crossing once"
    );
    let (pending, _, recorded) = step(&snapshot, Vec::new());
    assert_eq!(
        pending, None,
        "the panel stays collapsed until the record arrives"
    );
    assert!(recorded.is_empty(), "{recorded:?}");

    snapshot
        .layouts
        .get_mut(&project)
        .unwrap()
        .shell_view
        .sidebar_collapsed = true;
    let (explorer, content, recorded) = step(&snapshot, Vec::new());
    assert_eq!(explorer, None);
    assert!(recorded.is_empty(), "{recorded:?}");
    let separator = pos2(content.left() - SPLIT_THICKNESS / 2.0, content.center().y);
    let short_pull = separator + vec2(half - EXPLORER_SNAP_PROBE, 0.0);
    step(&snapshot, vec![egui::Event::PointerMoved(separator)]);
    step(&snapshot, primary_button(separator, true));
    let (dragging, ..) = step(&snapshot, vec![egui::Event::PointerMoved(short_pull)]);
    assert_eq!(dragging, None, "within half the minimum it stays collapsed");
    let (released, _, recorded) = step(&snapshot, primary_button(short_pull, false));
    assert_eq!(released, None);
    assert!(recorded.is_empty(), "nothing crossed: {recorded:?}");

    let long_pull = separator + vec2(half + EXPLORER_SNAP_PROBE, 0.0);
    step(&snapshot, vec![egui::Event::PointerMoved(separator)]);
    step(&snapshot, primary_button(separator, true));
    let (dragging, ..) = step(&snapshot, vec![egui::Event::PointerMoved(long_pull)]);
    assert!(
        is_min_width(dragging),
        "past half the minimum it opens at the minimum: {dragging:?}"
    );
    let (released, _, recorded) = step(&snapshot, primary_button(long_pull, false));
    assert!(is_min_width(released), "{released:?}");
    assert_eq!(recorded, vec![false]);
    let (pending, ..) = step(&snapshot, Vec::new());
    assert!(is_min_width(pending), "{pending:?}");

    let shell_view = &mut snapshot.layouts.get_mut(&project).unwrap().shell_view;
    shell_view.sidebar_collapsed = false;
    let (explorer, ..) = step(&snapshot, Vec::new());
    assert!(is_min_width(explorer), "{explorer:?}");
    snapshot
        .layouts
        .get_mut(&project)
        .unwrap()
        .shell_view
        .sidebar_collapsed = true;
    let (explorer, ..) = step(&snapshot, Vec::new());
    assert_eq!(
        explorer, None,
        "a recorded collapse from elsewhere collapses the panel"
    );
    snapshot
        .layouts
        .get_mut(&project)
        .unwrap()
        .shell_view
        .sidebar_collapsed = false;
    let (explorer, _, recorded) = step(&snapshot, Vec::new());
    assert!(
        is_min_width(explorer),
        "and expanding restores the last width: {explorer:?}"
    );
    assert!(recorded.is_empty(), "{recorded:?}");
}

#[test]
fn 탐색기_분리선은_초점에서_화살표_5퍼센트와_home_접기_end_최대_enter_토글을_하고_더블클릭은_기본폭이며_접힘이_바뀔때만_기록한다()
 {
    let (mut snapshot, project, slot) =
        single_slot_snapshot(vec![synthetic_tab("only.rs", TabKind::Settings)]);
    let separator = egui::Id::new(("explorer-separator", &slot));
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut time = 0.0;
    let mut step = |snapshot: &ShellSnapshot, events: Vec<egui::Event>| {
        time += FRAME_SECONDS;
        let filling = Surfaces {
            is_explorer_filling: true,
            ..Default::default()
        };
        let (surfaces, intents, output) = rail_frame(&context, snapshot, filling, time, events);
        (
            surfaces.explorer_rects.first().copied(),
            sidebar_collapses(&intents, &project),
            output,
        )
    };
    let set_collapsed = |snapshot: &mut ShellSnapshot, collapsed: bool| {
        snapshot
            .layouts
            .get_mut(&project)
            .unwrap()
            .shell_view
            .sidebar_collapsed = collapsed;
    };
    let is_width = |explorer: Option<Rect>, width: f32| {
        explorer.is_some_and(|rect| (rect.width() - width).abs() <= PIXEL_SNAP_TOLERANCE)
    };
    let extent = WINDOW_SIZE[0] - PROJECT_RAIL_WIDTH - SPLIT_THICKNESS;
    let key_step = extent * ORIGINAL_SEPARATOR_KEYBOARD_PERCENT / PERCENT_TOTAL;
    let maximum = extent * ORIGINAL_EXPLORER_MAX_FRACTION;
    assert!(
        ORIGINAL_EXPLORER_DEFAULT_PX - key_step < ORIGINAL_EXPLORER_MIN_PX
            && ORIGINAL_EXPLORER_DEFAULT_PX - key_step >= ORIGINAL_EXPLORER_MIN_PX / 2.0
    );

    for _ in 0..PANEL_SETTLE_FRAMES {
        step(&snapshot, Vec::new());
    }
    context.memory_mut(|memory| memory.request_focus(separator));
    let (explorer, _, output) = step(&snapshot, Vec::new());
    assert!(
        is_width(explorer, ORIGINAL_EXPLORER_DEFAULT_PX),
        "{explorer:?}"
    );
    let access = output.platform_output.accesskit_update.as_ref().unwrap();
    let node = &access
        .nodes
        .iter()
        .find(|(id, _)| *id == separator.accesskit_id())
        .unwrap()
        .1;
    assert_eq!(node.role(), egui::accesskit::Role::Splitter);
    assert_eq!(
        node.orientation(),
        Some(egui::accesskit::Orientation::Vertical)
    );
    let percent = |width: f32| f64::from(width / extent * PERCENT_TOTAL);
    assert!(
        (node.numeric_value().unwrap() - percent(ORIGINAL_EXPLORER_DEFAULT_PX)).abs()
            < f64::from(PERCENT_TOLERANCE)
    );
    assert_eq!(node.min_numeric_value(), Some(0.0));
    assert!(
        (node.max_numeric_value().unwrap() - percent(maximum)).abs() < f64::from(PERCENT_TOLERANCE)
    );
    let controlled = access
        .nodes
        .iter()
        .find(|(id, _)| *id == node.controls()[0])
        .unwrap()
        .1
        .bounds()
        .unwrap();
    let explorer = explorer.unwrap();
    assert!((controlled.x0 as f32 - explorer.left()).abs() <= GEOMETRY_EPSILON);
    assert!((controlled.x1 as f32 - explorer.right()).abs() <= GEOMETRY_EPSILON);

    type Step<'a> = dyn FnMut(&ShellSnapshot, Vec<egui::Event>) -> (Option<Rect>, Vec<bool>, egui::FullOutput)
        + 'a;
    let settle_after =
        |step: &mut Step<'_>, snapshot: &ShellSnapshot, events: Vec<Vec<egui::Event>>| {
            let recorded: Vec<bool> = events
                .into_iter()
                .flat_map(|events| step(snapshot, events).1)
                .collect();
            let (explorer, settled, _) = step(snapshot, Vec::new());
            assert!(settled.is_empty(), "{settled:?}");
            (explorer, recorded)
        };
    let press = |step: &mut Step<'_>, snapshot: &ShellSnapshot, key: egui::Key| {
        settle_after(step, snapshot, vec![key_press(key)])
    };
    let double_click = |step: &mut Step<'_>, snapshot: &ShellSnapshot| {
        for _ in 0..CLICK_COUNT_RESET_FRAMES {
            assert!(step(snapshot, Vec::new()).1.is_empty());
        }
        let center = context.read_response(separator).unwrap().rect.center();
        let clicks = [true, false, true, false]
            .into_iter()
            .map(|pressed| primary_button(center, pressed))
            .collect();
        settle_after(step, snapshot, clicks)
    };
    let (explorer, recorded) = press(&mut step, &snapshot, egui::Key::ArrowRight);
    assert!(
        is_width(explorer, ORIGINAL_EXPLORER_DEFAULT_PX + key_step),
        "{explorer:?}"
    );
    assert!(recorded.is_empty(), "{recorded:?}");
    let (explorer, _) = press(&mut step, &snapshot, egui::Key::ArrowLeft);
    assert!(
        is_width(explorer, ORIGINAL_EXPLORER_DEFAULT_PX),
        "{explorer:?}"
    );
    let (explorer, recorded) = press(&mut step, &snapshot, egui::Key::ArrowLeft);
    assert!(
        is_width(explorer, ORIGINAL_EXPLORER_MIN_PX),
        "a step below the minimum stops at the minimum: {explorer:?}"
    );
    assert!(recorded.is_empty(), "{recorded:?}");
    let (explorer, recorded) = press(&mut step, &snapshot, egui::Key::ArrowLeft);
    assert_eq!(explorer, None, "a step from the minimum collapses");
    assert_eq!(recorded, vec![true]);
    set_collapsed(&mut snapshot, true);
    let (explorer, recorded) = press(&mut step, &snapshot, egui::Key::ArrowRight);
    assert!(
        is_width(explorer, ORIGINAL_EXPLORER_MIN_PX),
        "a step from collapsed opens at the minimum: {explorer:?}"
    );
    assert_eq!(recorded, vec![false]);
    set_collapsed(&mut snapshot, false);
    let (explorer, recorded) = press(&mut step, &snapshot, egui::Key::End);
    assert!(is_width(explorer, maximum), "{explorer:?}");
    assert!(recorded.is_empty(), "{recorded:?}");
    let (explorer, recorded) = press(&mut step, &snapshot, egui::Key::Home);
    assert_eq!(explorer, None, "Home collapses the collapsible panel");
    assert_eq!(recorded, vec![true]);
    set_collapsed(&mut snapshot, true);
    let (explorer, recorded) = press(&mut step, &snapshot, egui::Key::Enter);
    assert!(
        is_width(explorer, maximum),
        "Enter reopens at the last width: {explorer:?}"
    );
    assert_eq!(recorded, vec![false]);
    set_collapsed(&mut snapshot, false);
    for key in [egui::Key::ArrowUp, egui::Key::ArrowDown] {
        let (explorer, recorded) = press(&mut step, &snapshot, key);
        assert!(is_width(explorer, maximum), "{key:?}: {explorer:?}");
        assert!(recorded.is_empty(), "{recorded:?}");
    }
    for modifiers in [egui::Modifiers::NONE, egui::Modifiers::SHIFT] {
        step(
            &snapshot,
            vec![egui::Event::Key {
                key: egui::Key::F6,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            }],
        );
        assert_eq!(context.memory(|memory| memory.focused()), Some(separator));
        assert!(!context.input(|input| input.key_pressed(egui::Key::F6)));
    }

    let (explorer, recorded) = double_click(&mut step, &snapshot);
    assert!(
        is_width(explorer, ORIGINAL_EXPLORER_DEFAULT_PX),
        "a double-click resets to the default width: {explorer:?}"
    );
    assert!(recorded.is_empty(), "nothing crossed: {recorded:?}");
    let (explorer, recorded) = press(&mut step, &snapshot, egui::Key::Enter);
    assert_eq!(explorer, None);
    assert_eq!(recorded, vec![true]);
    set_collapsed(&mut snapshot, true);
    let (explorer, recorded) = double_click(&mut step, &snapshot);
    assert!(
        is_width(explorer, ORIGINAL_EXPLORER_DEFAULT_PX),
        "a double-click on the collapsed separator opens at the default width: {explorer:?}"
    );
    assert_eq!(recorded, vec![false]);
}

#[test]
fn 제목줄_글자는_양쪽_신호등_자리_78px과_가운데_여백_8px_안에서만_그리고_넘치면_자른다() {
    const WIDE: f32 = 1100.0;
    const LONG_TITLE_PREFIX: &str = "synthetic-title";
    const TRUNCATION_SLACK: f32 = 16.0;
    let title = format!("{LONG_TITLE_PREFIX}-{}", "w".repeat(LONG_TITLE_REPEAT));
    let (snapshot, ..) = single_slot_snapshot(vec![synthetic_tab(
        &title,
        TabKind::File {
            path: "/synthetic/root/src/long.rs".into(),
        },
    )]);
    let context = egui::Context::default();
    let (surfaces, output) = title_frame(&context, WindowScope::Main, &snapshot, WIDE);
    let title_texts: Vec<Rect> = output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text)
                if text.visual_bounding_rect().bottom() <= TITLE_HEIGHT
                    && (text.galley.text().starts_with(LONG_TITLE_PREFIX)
                        || text.galley.text() == SYNTHETIC_BRANCH) =>
            {
                Some(text.visual_bounding_rect())
            }
            _ => None,
        })
        .collect();
    assert_eq!(title_texts.len(), 2, "{:?}", texts_of(&output));
    let [(icon, _)] = surfaces.title_branch_icons.as_slice() else {
        panic!("{:?}", surfaces.title_branch_icons)
    };
    let inset = ORIGINAL_TRAFFIC_LIGHT_INSET_PX + ORIGINAL_TITLE_CENTER_PADDING_PX;
    for rect in title_texts.iter().chain([icon]) {
        assert!(
            rect.left() >= inset - PIXEL_SNAP_TOLERANCE
                && rect.right() <= WIDE - inset + PIXEL_SNAP_TOLERANCE,
            "{rect:?}"
        );
    }
    let spanned = title_texts
        .iter()
        .chain([icon])
        .fold(Rect::NOTHING, |spanned, rect| spanned.union(*rect));
    assert!(
        spanned.width() >= WIDE - 2.0 * inset - TRUNCATION_SLACK,
        "{spanned:?}"
    );

    let snapshot = fixture();
    let starts_drag_at = |position: egui::Pos2| {
        let context = egui::Context::default();
        let shell = shell(WindowScope::Main);
        frame(&context, &shell, &snapshot, 0.0, Vec::new());
        frame(
            &context,
            &shell,
            &snapshot,
            CLICK_INTERVAL_SECONDS,
            vec![
                egui::Event::PointerMoved(position),
                egui::Event::PointerButton {
                    pos: position,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        let (_, dragged) = frame(
            &context,
            &shell,
            &snapshot,
            CLICK_INTERVAL_SECONDS * 2.0,
            vec![egui::Event::PointerMoved(
                position + vec2(0.0, DRAG_DISTANCE),
            )],
        );
        dragged
            .viewport_output
            .values()
            .flat_map(|viewport| &viewport.commands)
            .any(|command| matches!(command, egui::ViewportCommand::StartDrag))
    };
    let middle = TITLE_HEIGHT / 2.0;
    for x in [
        ORIGINAL_TRAFFIC_LIGHT_INSET_PX / 2.0,
        WINDOW_SIZE[0] - ORIGINAL_TRAFFIC_LIGHT_INSET_PX / 2.0,
    ] {
        assert!(starts_drag_at(pos2(x, middle)), "{x}");
    }
}

#[test]
fn 탭은_미리보기를_기울이고_긴_제목을_최대폭에서_자르며_dirty_점은_탭_hover에_닫기로_바뀌고_고정탭은_pin을_그린다()
 {
    const LONG_TITLE_PREFIX: &str = "synthetic-long-tab";
    let mut pinned = synthetic_tab("pinned.rs", TabKind::Settings);
    pinned.pinned = true;
    let mut dirty = synthetic_tab("dirty.rs", TabKind::Settings);
    dirty.dirty = true;
    let mut preview = synthetic_tab("preview.rs", TabKind::Settings);
    preview.preview = true;
    let long = synthetic_tab(
        &format!("{LONG_TITLE_PREFIX}-{}", "x".repeat(LONG_TITLE_REPEAT)),
        TabKind::Settings,
    );
    let (snapshot, ..) = single_slot_snapshot(vec![
        pinned.clone(),
        dirty.clone(),
        preview.clone(),
        long.clone(),
    ]);
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut time = 0.0;
    let mut intents = Vec::new();
    let (surfaces, output) = rail_step(&context, &snapshot, &mut time, Vec::new(), &mut intents);
    let button = |output: &egui::FullOutput, key: &str, tab: &Tab| {
        access_node(output, &trailing_label(key, &tab.title))
            .unwrap_or_else(|| panic!("{key} {}", tab.title))
            .0
    };
    let centered_in = |rects: &[Rect], button: Rect| {
        rects.iter().any(|rect| {
            (rect.center() - button.center()).length() <= PIXEL_SNAP_TOLERANCE
                && (rect.width() - ORIGINAL_TAB_ACTION_ICON_PX).abs() <= PIXEL_SNAP_TOLERANCE
        })
    };
    let dots = |output: &egui::FullOutput| {
        flat_shapes(output)
            .into_iter()
            .filter_map(|shape| match shape {
                egui::Shape::Circle(circle) if circle.radius == ORIGINAL_DIRTY_DOT_RADIUS_PX => {
                    Some(circle.center)
                }
                _ => None,
            })
            .collect::<Vec<_>>()
    };

    let italic = |output: &egui::FullOutput, title: &str| {
        text_shape(output, title)
            .unwrap_or_else(|| panic!("{title}"))
            .0
            .galley
            .job
            .sections
            .iter()
            .all(|section| section.format.italics)
    };
    assert!(italic(&output, &preview.title));
    assert!(!italic(&output, &dirty.title));

    let pins = lucide_rects(&context, &output, Lucide::Pin, ORIGINAL_TAB_ACTION_ICON_PX);
    let crosses = lucide_rects(&context, &output, Lucide::X, ORIGINAL_TAB_ACTION_ICON_PX);
    assert_eq!(pins.len(), 1, "{pins:?}");
    assert!(centered_in(
        &pins,
        button(&output, "tab.unpinAriaLabel", &pinned)
    ));
    assert_eq!(crosses.len(), 2, "{crosses:?}");
    for tab in [&preview, &long] {
        assert!(
            centered_in(&crosses, button(&output, "tab.closeAriaLabel", tab)),
            "{}",
            tab.title
        );
    }
    let dirty_button = button(&output, "tab.closeAriaLabel", &dirty);
    assert_eq!(dots(&output), vec![dirty_button.center()]);

    let long_button = button(&output, "tab.closeAriaLabel", &long);
    let long_title = welcome_text_rect(&output, LONG_TITLE_PREFIX).expect("the long tab title");
    let long_icon = surfaces
        .tab_icons
        .iter()
        .find(|(id, ..)| id == &long.id)
        .map(|(_, rect, _)| *rect)
        .unwrap();
    assert!(
        long_title.right() <= long_button.left(),
        "{long_title:?} {long_button:?}"
    );
    assert!(
        long_button.right() - long_icon.left()
            <= taide_native_ui::shell::TAB_MAX_WIDTH + PIXEL_SNAP_TOLERANCE,
        "{long_icon:?} {long_button:?}"
    );

    let hover = tab_node(&output, &dirty.title).center();
    rail_step(
        &context,
        &snapshot,
        &mut time,
        vec![egui::Event::PointerMoved(hover)],
        &mut intents,
    );
    let (_, hovered) = rail_step(&context, &snapshot, &mut time, Vec::new(), &mut intents);
    assert!(dots(&hovered).is_empty());
    let crosses = lucide_rects(&context, &hovered, Lucide::X, ORIGINAL_TAB_ACTION_ICON_PX);
    assert_eq!(crosses.len(), 3, "{crosses:?}");
    assert!(centered_in(
        &crosses,
        button(&hovered, "tab.closeAriaLabel", &dirty)
    ));
}

#[test]
fn 탭_제목과_dirty_점과_닫기_글리프는_원본_탭바_색을_쓰고_탭과_버튼_hover에_바뀐다() {
    const GLYPH_MUTED: Color32 = Color32::from_rgb(31, 32, 33);
    let active = synthetic_tab("active.rs", TabKind::Settings);
    let mut pinned = synthetic_tab("pinned.rs", TabKind::Settings);
    pinned.pinned = true;
    let mut dirty = synthetic_tab("dirty.rs", TabKind::Settings);
    dirty.dirty = true;
    let mut preview = synthetic_tab("preview.rs", TabKind::Settings);
    preview.preview = true;
    let (snapshot, ..) = single_slot_snapshot(vec![
        active.clone(),
        pinned.clone(),
        dirty.clone(),
        preview.clone(),
    ]);
    let fixture_shell = shell(WindowScope::Main);
    let tinted = NativeShell {
        colors: ShellColors {
            muted: GLYPH_MUTED,
            ..fixture_shell.colors
        },
        ..fixture_shell
    };
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut time = 0.0;
    let mut step = |events: Vec<egui::Event>| {
        time += FRAME_SECONDS;
        frame(&context, &tinted, &snapshot, time, events).1
    };
    let title_color = |output: &egui::FullOutput, title: &str| {
        output
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text)
                    if text.galley.text() == title && text.pos.y >= TITLE_HEIGHT =>
                {
                    Some(glyph_color(text))
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("{title}"))
    };
    let glyph_tints = |output: &egui::FullOutput, icon: Lucide| {
        let texture = lucide_icons::texture(&context, icon, ORIGINAL_TAB_ACTION_ICON_PX)
            .expect("lucide raster");
        flat_shapes(output)
            .into_iter()
            .filter_map(|shape| match shape {
                egui::Shape::Rect(rect)
                    if rect
                        .brush
                        .as_ref()
                        .is_some_and(|brush| brush.fill_texture_id == texture) =>
                {
                    Some(rect.fill)
                }
                egui::Shape::Mesh(mesh) if mesh.texture_id == texture => {
                    mesh.vertices.first().map(|vertex| vertex.color)
                }
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let dot_fills = |output: &egui::FullOutput| {
        flat_shapes(output)
            .into_iter()
            .filter_map(|shape| match shape {
                egui::Shape::Circle(circle) if circle.radius == ORIGINAL_DIRTY_DOT_RADIUS_PX => {
                    Some(circle.fill)
                }
                _ => None,
            })
            .collect::<Vec<_>>()
    };

    let resting = step(Vec::new());
    assert_eq!(title_color(&resting, &active.title), TAB_ACTIVE_TEXT);
    for tab in [&pinned, &dirty] {
        assert_eq!(
            title_color(&resting, &tab.title),
            TAB_INACTIVE_TEXT,
            "{}",
            tab.title
        );
    }
    assert_eq!(title_color(&resting, &preview.title), TAB_PREVIEW_TEXT);
    assert_eq!(dot_fills(&resting), vec![TAB_DIRTY_DOT]);
    assert_eq!(glyph_tints(&resting, Lucide::Pin), vec![GLYPH_MUTED]);
    assert_eq!(glyph_tints(&resting, Lucide::X), vec![GLYPH_MUTED; 2]);

    step(vec![egui::Event::PointerMoved(
        tab_node(&resting, &dirty.title).center(),
    )]);
    let tab_hovered = step(Vec::new());
    assert_eq!(title_color(&tab_hovered, &dirty.title), TAB_ACTIVE_TEXT);
    assert_eq!(title_color(&tab_hovered, &pinned.title), TAB_INACTIVE_TEXT);
    assert!(dot_fills(&tab_hovered).is_empty());
    assert_eq!(glyph_tints(&tab_hovered, Lucide::X), vec![GLYPH_MUTED; 3]);

    let preview_close = access_node(
        &tab_hovered,
        &trailing_label("tab.closeAriaLabel", &preview.title),
    )
    .expect("the preview tab's close button")
    .0
    .center();
    step(vec![egui::Event::PointerMoved(preview_close)]);
    let button_hovered = step(Vec::new());
    assert_eq!(
        title_color(&button_hovered, &preview.title),
        TAB_PREVIEW_TEXT
    );
    assert_eq!(dot_fills(&button_hovered), vec![TAB_DIRTY_DOT]);
    assert_eq!(
        glyph_tints(&button_hovered, Lucide::X),
        vec![GLYPH_MUTED, COLOR]
    );
}

#[test]
fn 탭_클릭은_활성화하고_가운데_클릭과_닫기_버튼은_고정되지_않은_탭만_닫으며_고정탭의_버튼과_메뉴는_고정을_푼다()
 {
    let mut pinned = synthetic_tab("pinned.rs", TabKind::Settings);
    pinned.pinned = true;
    let plain = synthetic_tab("plain.rs", TabKind::Settings);
    let short = synthetic_tab("q", TabKind::Settings);
    let other = synthetic_tab("other.rs", TabKind::Settings);
    let (snapshot, ..) = single_slot_snapshot(vec![
        pinned.clone(),
        plain.clone(),
        short.clone(),
        other.clone(),
    ]);
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut time = 0.0;
    let mut intents = Vec::new();
    let (surfaces, output) = rail_step(&context, &snapshot, &mut time, Vec::new(), &mut intents);
    let title = |tab: &Tab| tab_node(&output, &tab.title).center();
    let icon = |tab: &Tab| {
        surfaces
            .tab_icons
            .iter()
            .find(|(id, ..)| id == &tab.id)
            .map(|(_, rect, _)| *rect)
            .unwrap_or_else(|| panic!("{}", tab.title))
    };
    let button = |key: &str, tab: &Tab| {
        access_node(&output, &trailing_label(key, &tab.title))
            .unwrap_or_else(|| panic!("{key} {}", tab.title))
            .0
            .center()
    };

    let activated = click_at(
        &context,
        &snapshot,
        &mut time,
        title(&other),
        egui::PointerButton::Primary,
    );
    assert!(is_tab_activated(&activated, &other.id), "{activated:?}");
    assert!(closes(&activated).is_empty(), "{activated:?}");

    let middle = click_at(
        &context,
        &snapshot,
        &mut time,
        title(&plain),
        egui::PointerButton::Middle,
    );
    assert_eq!(closes(&middle), vec![&plain.id], "{middle:?}");
    assert!(!is_tab_activated(&middle, &plain.id), "{middle:?}");

    let pinned_middle = click_at(
        &context,
        &snapshot,
        &mut time,
        title(&pinned),
        egui::PointerButton::Middle,
    );
    assert!(closes(&pinned_middle).is_empty(), "{pinned_middle:?}");
    assert!(unpins(&pinned_middle).is_empty(), "{pinned_middle:?}");

    let closed = click_at(
        &context,
        &snapshot,
        &mut time,
        button("tab.closeAriaLabel", &plain),
        egui::PointerButton::Primary,
    );
    assert_eq!(closes(&closed), vec![&plain.id], "{closed:?}");

    let unpinned = click_at(
        &context,
        &snapshot,
        &mut time,
        button("tab.unpinAriaLabel", &pinned),
        egui::PointerButton::Primary,
    );
    assert_eq!(unpins(&unpinned), vec![&pinned.id], "{unpinned:?}");
    assert!(closes(&unpinned).is_empty(), "{unpinned:?}");

    let short_button = access_node(&output, &trailing_label("tab.closeAriaLabel", &short.title))
        .expect("the short tab's close button")
        .0;
    let blank = pos2(
        (short_button.right() + icon(&other).left()) / 2.0,
        short_button.center().y,
    );
    for (position, tab) in [(icon(&other).center(), &other), (blank, &short)] {
        let activated = click_at(
            &context,
            &snapshot,
            &mut time,
            position,
            egui::PointerButton::Primary,
        );
        assert!(
            is_tab_activated(&activated, &tab.id),
            "{position:?} {activated:?}"
        );
        assert!(closes(&activated).is_empty(), "{activated:?}");
    }
    for position in [icon(&plain).center(), button("tab.closeAriaLabel", &plain)] {
        let middle = click_at(
            &context,
            &snapshot,
            &mut time,
            position,
            egui::PointerButton::Middle,
        );
        assert_eq!(closes(&middle), vec![&plain.id], "{position:?} {middle:?}");
        assert!(!is_tab_activated(&middle, &plain.id), "{middle:?}");
    }
    let pinned_icon_middle = click_at(
        &context,
        &snapshot,
        &mut time,
        icon(&pinned).center(),
        egui::PointerButton::Middle,
    );
    assert!(
        closes(&pinned_icon_middle).is_empty() && unpins(&pinned_icon_middle).is_empty(),
        "{pinned_icon_middle:?}"
    );
    click_at(
        &context,
        &snapshot,
        &mut time,
        icon(&pinned).center(),
        egui::PointerButton::Secondary,
    );
    let (_, icon_menu) = rail_step(&context, &snapshot, &mut time, Vec::new(), &mut intents);
    let texts = texts_of(&icon_menu);
    assert!(texts.iter().any(|text| text == "tab.unpin"), "{texts:?}");

    let scope = WindowScope::Main;
    let mut driver = MenuDriver {
        context: egui::Context::default(),
        time: 0.0,
        surfaces: Surfaces::default,
    };
    let menu = driver.open_menu(&scope, &snapshot, &pinned.title);
    let texts = texts_of(&menu);
    assert!(texts.iter().any(|text| text == "tab.unpin"), "{texts:?}");
    assert!(!texts.iter().any(|text| text == "tab.pin"), "{texts:?}");
    let chosen = driver.choose(&scope, &snapshot, &menu, "tab.unpin");
    assert_eq!(unpins(&chosen), vec![&pinned.id], "{chosen:?}");
}

#[test]
fn 탭바_더하기_버튼은_원본_순서의_새_파일과_새_터미널_두_항목만_열고_그_pane에_만들기를_요청한다() {
    let (snapshot, project, _) =
        single_slot_snapshot(vec![synthetic_tab("only.rs", TabKind::Settings)]);
    let pane = snapshot.layouts[&project].focused_pane.clone();
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut time = 0.0;
    let open_menu = |time: &mut f64| {
        let mut intents = Vec::new();
        let (_, output) = rail_step(&context, &snapshot, time, Vec::new(), &mut intents);
        let add = access_node(&output, "tab.newTabMenu")
            .expect("the tab bar's add menu")
            .0;
        click_at(
            &context,
            &snapshot,
            time,
            add.center(),
            egui::PointerButton::Primary,
        );
        rail_step(&context, &snapshot, time, Vec::new(), &mut intents).1
    };
    let choose = |time: &mut f64, menu: &egui::FullOutput, key: &str| {
        let item = welcome_text_rect(menu, key).unwrap_or_else(|| panic!("{key}"));
        click_at(
            &context,
            &snapshot,
            time,
            item.center(),
            egui::PointerButton::Primary,
        )
    };

    let menu = open_menu(&mut time);
    let file = welcome_text_rect(&menu, "tab.newUntitledFile").expect("new file entry");
    let terminal = welcome_text_rect(&menu, "tab.newTerminal").expect("new terminal entry");
    assert!(file.top() < terminal.top(), "{file:?} {terminal:?}");
    assert_menu_items_without_icons(&menu, &["tab.newUntitledFile", "tab.newTerminal"]);
    for absent in [
        "keymap.reopenClosedTab",
        "tab.closeSaved",
        "tab.closeAll",
        "tab.split",
        "tab.openWelcome",
    ] {
        assert!(welcome_text_rect(&menu, absent).is_none(), "{absent}");
    }
    let icons = lucide_rects(&context, &menu, Lucide::Terminal, ORIGINAL_MENU_ICON_PX);
    assert!(
        !icons
            .iter()
            .any(|rect| rect.y_range().contains(terminal.center().y)
                && rect.right() <= terminal.left()),
        "{icons:?} {terminal:?}"
    );
    let created = choose(&mut time, &menu, "tab.newUntitledFile");
    assert!(
        created.iter().any(|intent| matches!(
            intent,
            ShellIntent::Editor(taide_native_ui::intents::editor::Intent::NewUntitled {
                project: owner,
                pane: target,
            }) if owner == &project && target == &pane
        )),
        "{created:?}"
    );

    let menu = open_menu(&mut time);
    let created = choose(&mut time, &menu, "tab.newTerminal");
    assert!(
        created.iter().any(|intent| matches!(
            intent,
            ShellIntent::TerminalAgent(
                taide_native_ui::intents::terminal_agent::Intent::NewTerminal {
                    project: owner,
                    pane: target,
                }
            ) if owner == &project && target == &pane
        )),
        "{created:?}"
    );
}

const EXPLORER_GRIP_OFFSET: f32 = 3.0;
const EXPLORER_PULL: f32 = 40.0;

fn auxiliary_explorer_opens(intents: &[ShellIntent], project: &ProjectId) -> Vec<bool> {
    intents
        .iter()
        .filter_map(|intent| match intent {
            ShellIntent::ExplorerSearch(explorer_search::Intent::SetAuxiliaryExplorerOpen {
                project: owner,
                slot: AUX_SLOT,
                is_open,
            }) if owner == project => Some(*is_open),
            _ => None,
        })
        .collect()
}

#[test]
fn 보조창_탐색기_분리선을_최소폭_절반_아래로_끌면_접혀_놓을때_그_창에_기록하고_접혀도_남은_분리선을_끌어_최소폭으로_펼친다()
 {
    let (snapshot, project, _, _) = auxiliary_snapshot();
    let shell = shell(WindowScope::Auxiliary {
        project: project.id.clone(),
        slot: AUX_SLOT,
    });
    let context = egui::Context::default();
    let mut time = 0.0;
    let mut step = |is_open: bool, events: Vec<egui::Event>| {
        time += FRAME_SECONDS;
        let mut surfaces = Surfaces {
            is_auxiliary_explorer_open: is_open,
            ..Default::default()
        };
        let mut intents = Vec::new();
        let mut output = context.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    pos2(0.0, 0.0),
                    vec2(WINDOW_SIZE[0], WINDOW_SIZE[1]),
                )),
                time: Some(time),
                events,
                ..Default::default()
            },
            |ui| intents.extend(shell.show(ui, &snapshot, &mut surfaces)),
        );
        output.textures_delta.clear();
        let content = surfaces.panes.first().expect("the auxiliary pane").3;
        (
            surfaces
                .auxiliary_explorers
                .first()
                .map(|explorer| explorer.2),
            content,
            auxiliary_explorer_opens(&intents, &project.id),
        )
    };
    let is_min_width = |explorer: Option<Rect>| {
        explorer
            .is_some_and(|rect| (rect.width() - ORIGINAL_EXPLORER_MIN_PX).abs() <= GEOMETRY_EPSILON)
    };
    let half = ORIGINAL_EXPLORER_MIN_PX / 2.0;

    let (explorer, ..) = (0..PANEL_SETTLE_FRAMES)
        .map(|_| step(true, Vec::new()))
        .last()
        .unwrap();
    let explorer = explorer.expect("an open auxiliary explorer");
    assert!(
        (explorer.width() - ORIGINAL_EXPLORER_DEFAULT_PX).abs() <= GEOMETRY_EPSILON,
        "{explorer:?}"
    );
    let edge = pos2(explorer.right(), explorer.center().y);
    let below_half = edge - vec2(explorer.width() - (half - EXPLORER_SNAP_PROBE), 0.0);

    step(true, vec![egui::Event::PointerMoved(edge)]);
    step(true, primary_button(edge, true));
    let (dragging, content, recorded) = step(true, vec![egui::Event::PointerMoved(below_half)]);
    assert_eq!(
        dragging, None,
        "below half the minimum it collapses while dragging"
    );
    assert!(
        (content.left() - SPLIT_THICKNESS).abs() <= GEOMETRY_EPSILON,
        "{content:?}"
    );
    assert!(recorded.is_empty(), "{recorded:?}");
    let (released, _, recorded) = step(true, primary_button(below_half, false));
    assert_eq!(released, None);
    assert_eq!(
        recorded,
        vec![false],
        "the release records the collapse in that window once"
    );

    let (collapsed, content, recorded) = step(false, Vec::new());
    assert_eq!(collapsed, None);
    assert!(recorded.is_empty(), "{recorded:?}");
    assert!(
        (content.left() - SPLIT_THICKNESS).abs() <= GEOMETRY_EPSILON,
        "the collapsed explorer keeps its separator: {content:?}"
    );
    let separator = pos2(content.left() - SPLIT_THICKNESS / 2.0, content.center().y);
    let long_pull = separator + vec2(half + EXPLORER_SNAP_PROBE, 0.0);
    step(false, vec![egui::Event::PointerMoved(separator)]);
    step(false, primary_button(separator, true));
    let (dragging, ..) = step(false, vec![egui::Event::PointerMoved(long_pull)]);
    assert!(
        is_min_width(dragging),
        "past half the minimum it opens at the minimum: {dragging:?}"
    );
    let (released, _, recorded) = step(false, primary_button(long_pull, false));
    assert!(is_min_width(released), "{released:?}");
    assert_eq!(recorded, vec![true]);
    let (reopened, _, recorded) = step(true, Vec::new());
    assert!(is_min_width(reopened), "{reopened:?}");
    assert!(recorded.is_empty(), "{recorded:?}");
}

#[test]
fn 탐색기_분리선_끌기가_놓임을_보지_못하고_끝나면_다음_끌기는_새로_누른_자리를_시작점으로_쓴다() {
    let (mut snapshot, _, _) =
        single_slot_snapshot(vec![synthetic_tab("only.rs", TabKind::Settings)]);
    let context = egui::Context::default();
    let mut time = 0.0;
    let mut step = |snapshot: &ShellSnapshot, events: Vec<egui::Event>| {
        time += FRAME_SECONDS;
        let filling = Surfaces {
            is_explorer_filling: true,
            ..Default::default()
        };
        let (surfaces, ..) = rail_frame(&context, snapshot, filling, time, events);
        surfaces.explorer_rects.first().copied()
    };
    const { assert!(EXPLORER_GRIP_OFFSET < taide_native_ui::split::RESIZE_HIT_SIZE / 2.0) };
    let explorer = (0..PANEL_SETTLE_FRAMES)
        .map(|_| step(&snapshot, Vec::new()))
        .last()
        .unwrap()
        .expect("an open explorer");
    let right_grip = pos2(explorer.right() + EXPLORER_GRIP_OFFSET, explorer.center().y);
    let pulled = right_grip + vec2(EXPLORER_PULL, 0.0);
    step(&snapshot, vec![egui::Event::PointerMoved(right_grip)]);
    step(&snapshot, primary_button(right_grip, true));
    let dragged = step(&snapshot, vec![egui::Event::PointerMoved(pulled)])
        .expect("the explorer widens while dragging");
    assert!(
        (dragged.width() - (explorer.width() + EXPLORER_PULL)).abs() <= GEOMETRY_EPSILON,
        "{dragged:?}"
    );

    snapshot.shell.window_chrome.zen = true;
    step(&snapshot, Vec::new());
    assert_eq!(
        step(&snapshot, primary_button(pulled, false)),
        None,
        "the separator is gone while the drag ends"
    );
    snapshot.shell.window_chrome.zen = false;
    let restored = step(&snapshot, Vec::new()).expect("the explorer returns after zen");
    assert!(
        (restored.width() - dragged.width()).abs() <= GEOMETRY_EPSILON,
        "{restored:?}"
    );

    let left_grip = pos2(restored.right() - EXPLORER_GRIP_OFFSET, restored.center().y);
    let target = left_grip + vec2(EXPLORER_PULL, 0.0);
    step(&snapshot, vec![egui::Event::PointerMoved(left_grip)]);
    step(&snapshot, primary_button(left_grip, true));
    let next = step(&snapshot, vec![egui::Event::PointerMoved(target)])
        .expect("the explorer widens again");
    assert!(
        (next.width() - (restored.width() + EXPLORER_PULL)).abs() <= GEOMETRY_EPSILON,
        "the second drag measures from its own press, not the unfinished one: {next:?} {restored:?}"
    );
    step(&snapshot, primary_button(target, false));
}

const ORIGINAL_ICON_BUTTON_RADIUS: u8 = 4;
const ORIGINAL_ICON_BUTTON_PX: f32 = 16.0;
const ORIGINAL_TITLE_BAR_PX: f32 = 28.0;
const ORIGINAL_STATUS_BAR_PX: f32 = 24.0;
const ORIGINAL_STATUS_BAR_PADDING_X: f32 = 8.0;
const ORIGINAL_SLOT_HEADER_PX: f32 = 24.0;
const ORIGINAL_SLOT_HEADER_PADDING_X: f32 = 8.0;
const TITLE_BORDER: Color32 = Color32::from_rgb(61, 62, 63);
const STATUS_BORDER: Color32 = Color32::from_rgb(71, 72, 73);
const TITLE_PROBE: &str = "title-probe.rs";

fn themed_context() -> egui::Context {
    let directory =
        std::env::temp_dir().join(format!("taide-native-shell-visuals-{}", ProjectId::new()));
    let state = AppState::new(AppPaths::new(directory.clone()));
    let theme = theme_actions::theme_get(&state, "taide-dark".into()).unwrap();
    let _ = std::fs::remove_dir_all(directory);
    let context = egui::Context::default();
    apply_visuals(&context, &visuals(&theme).unwrap());
    context.enable_accesskit();
    context
}

fn painted_boxes_within(
    output: &egui::FullOutput,
    area: Rect,
) -> Vec<(Rect, Color32, CornerRadius)> {
    flat_shapes(output)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Rect(rect)
                if rect.brush.is_none()
                    && (rect.fill.a() > 0
                        || (rect.stroke.width > 0.0 && rect.stroke.color.a() > 0))
                    && area.expand(PIXEL_SNAP_TOLERANCE).contains_rect(rect.rect) =>
            {
                Some((rect.rect, rect.fill, rect.corner_radius))
            }
            _ => None,
        })
        .collect()
}

fn node_rects(output: &egui::FullOutput, label: &str) -> Vec<Rect> {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .map(|update| {
            update
                .nodes
                .iter()
                .filter(|(_, node)| node.label() == Some(label))
                .filter_map(|(_, node)| node.bounds())
                .map(|bounds| {
                    Rect::from_min_max(
                        pos2(bounds.x0 as f32, bounds.y0 as f32),
                        pos2(bounds.x1 as f32, bounds.y1 as f32),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

fn assert_only_hover_box(
    output: &egui::FullOutput,
    buttons: &[Rect],
    hovered: Option<usize>,
    fill: Color32,
) {
    let mut failures = Vec::new();
    for (index, button) in buttons.iter().enumerate() {
        let boxes = painted_boxes_within(output, *button);
        let is_expected = if hovered == Some(index) {
            matches!(boxes.as_slice(), [(rect, color, radius)]
                if (rect.min - button.min).length() <= PIXEL_SNAP_TOLERANCE
                    && (rect.max - button.max).length() <= PIXEL_SNAP_TOLERANCE
                    && *color == fill
                    && *radius == CornerRadius::same(ORIGINAL_ICON_BUTTON_RADIUS))
        } else {
            boxes.is_empty()
        };
        if !is_expected {
            failures.push(format!("button {index} {button:?}: {boxes:?}"));
        }
    }
    assert!(failures.is_empty(), "hovered={hovered:?}: {failures:#?}");
}

fn assert_original_icon_button_size(buttons: &[Rect]) {
    let wrong = buttons
        .iter()
        .filter(|button| {
            (button.size() - egui::Vec2::splat(ORIGINAL_ICON_BUTTON_PX)).length() > GEOMETRY_EPSILON
        })
        .collect::<Vec<_>>();
    assert!(wrong.is_empty(), "size-4 icon buttons: {wrong:?}");
}

#[test]
fn 탭_닫기_버튼은_원본_icon_button처럼_평소와_탭_hover에는_배경이_없고_버튼_hover에만_list_hover_4px_둥근_배경을_그린다()
 {
    let plain = synthetic_tab("plain.rs", TabKind::Settings);
    let mut dirty = synthetic_tab("dirty.rs", TabKind::Settings);
    dirty.dirty = true;
    let mut pinned = synthetic_tab("pinned.rs", TabKind::Settings);
    pinned.pinned = true;
    let (snapshot, ..) = single_slot_snapshot(vec![plain.clone(), dirty.clone(), pinned.clone()]);
    let shell = shell(WindowScope::Main);
    let context = themed_context();
    let mut time = 0.0;
    let mut step = |events: Vec<egui::Event>| {
        time += FRAME_SECONDS;
        frame(&context, &shell, &snapshot, time, events).1
    };
    step(Vec::new());
    let resting = step(Vec::new());
    let buttons = [
        ("tab.closeAriaLabel", &plain),
        ("tab.closeAriaLabel", &dirty),
        ("tab.unpinAriaLabel", &pinned),
    ]
    .map(|(key, tab)| {
        access_node(&resting, &trailing_label(key, &tab.title))
            .unwrap_or_else(|| panic!("{key} {}", tab.title))
            .0
    });
    assert_original_icon_button_size(&buttons);
    assert_only_hover_box(&resting, &buttons, None, LIST_HOVER);

    step(vec![egui::Event::PointerMoved(
        tab_node(&resting, &plain.title).center(),
    )]);
    let tab_hovered = step(Vec::new());
    assert_only_hover_box(&tab_hovered, &buttons, None, LIST_HOVER);

    for (index, button) in buttons.iter().enumerate() {
        step(vec![egui::Event::PointerMoved(button.center())]);
        let hovered = step(Vec::new());
        assert_only_hover_box(&hovered, &buttons, Some(index), LIST_HOVER);
    }
}

#[test]
fn 슬롯_헤더_닫기_버튼은_원본처럼_평소에_배경이_없고_hover에만_app_sidebar_item_hover_4px_둥근_배경을_그린다()
 {
    let snapshot = fixture();
    let shell = shell(WindowScope::Main);
    let context = themed_context();
    let mut time = 0.0;
    let mut step = |events: Vec<egui::Event>| {
        time += FRAME_SECONDS;
        frame(&context, &shell, &snapshot, time, events).1
    };
    step(Vec::new());
    let resting = step(Vec::new());
    let closes = node_rects(&resting, "shellSlot.close");
    assert_eq!(closes.len(), 2, "{closes:?}");
    assert_original_icon_button_size(&closes);
    assert_only_hover_box(&resting, &closes, None, RAIL_HOVER);
    for (index, close) in closes.iter().enumerate() {
        step(vec![egui::Event::PointerMoved(close.center())]);
        let hovered = step(Vec::new());
        assert_only_hover_box(&hovered, &closes, Some(index), RAIL_HOVER);
    }
}

const ORIGINAL_SLOT_CLOSE_ICON_PX: f32 = 12.0;

#[test]
fn 슬롯_헤더_닫기_글리프는_원본_lucide_x_size_3처럼_16px_버튼_가운데의_12px_lucide_x이고_직접_그린_선이_없다()
 {
    let snapshot = fixture();
    let shell = shell(WindowScope::Main);
    let context = themed_context();
    let mut time = 0.0;
    let mut step = |events: Vec<egui::Event>| {
        time += FRAME_SECONDS;
        frame(&context, &shell, &snapshot, time, events).1
    };
    step(Vec::new());
    let output = step(Vec::new());
    let closes = node_rects(&output, "shellSlot.close");
    assert_eq!(closes.len(), 2, "{closes:?}");
    let texture = lucide_icons::texture(&context, Lucide::X, ORIGINAL_SLOT_CLOSE_ICON_PX)
        .expect("lucide raster");
    let mut failures = Vec::new();
    for close in &closes {
        let glyphs = flat_shapes(&output)
            .into_iter()
            .filter_map(|shape| match shape {
                egui::Shape::Mesh(mesh) if mesh.texture_id == texture => Some((
                    mesh.calc_bounds(),
                    mesh.vertices.first().map(|vertex| vertex.color),
                )),
                _ => None,
            })
            .filter(|(rect, _)| close.contains_rect(*rect))
            .collect::<Vec<_>>();
        let expected = Rect::from_center_size(
            close.center(),
            egui::Vec2::splat(ORIGINAL_SLOT_CLOSE_ICON_PX),
        );
        match glyphs.as_slice() {
            [(rect, tint)]
                if (rect.min - expected.min).abs().max_elem() <= PIXEL_SNAP_TOLERANCE
                    && rect.size() == expected.size()
                    && *tint == Some(shell.colors.foreground) => {}
            _ => failures.push(format!(
                "close {close:?}: lucide X glyphs {glyphs:?}, expected {expected:?} in {:?}",
                shell.colors.foreground
            )),
        }
        let strokes = flat_shapes(&output)
            .into_iter()
            .filter(|shape| match shape {
                egui::Shape::LineSegment { points, .. } => {
                    points.iter().all(|point| close.contains(*point))
                }
                _ => false,
            })
            .count();
        if strokes > 0 {
            failures.push(format!(
                "close {close:?}: {strokes} hand-drawn line segments"
            ));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

fn clipped_flat_shapes(output: &egui::FullOutput) -> Vec<(Rect, &egui::Shape)> {
    output
        .shapes
        .iter()
        .flat_map(|clipped| match &clipped.shape {
            egui::Shape::Vec(shapes) => shapes
                .iter()
                .map(|shape| (clipped.clip_rect, shape))
                .collect::<Vec<_>>(),
            shape => vec![(clipped.clip_rect, shape)],
        })
        .collect()
}

fn full_width_line_rows(
    output: &egui::FullOutput,
    color: Color32,
    near: f32,
    pixels_per_point: f32,
) -> Vec<String> {
    let shapes = clipped_flat_shapes(output);
    let lines = shapes
        .iter()
        .enumerate()
        .filter_map(|(index, (clip, shape))| match shape {
            egui::Shape::LineSegment { points, stroke }
                if points[0].y == points[1].y
                    && (points[0].y - near).abs() <= CSS_BORDER_WIDTH
                    && points[0].x.min(points[1].x).abs() <= PIXEL_SNAP_TOLERANCE
                    && (points[0].x.max(points[1].x) - WINDOW_SIZE[0]).abs()
                        <= PIXEL_SNAP_TOLERANCE =>
            {
                Some((index, *clip, points[0].y, *stroke))
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    let [(index, clip, y, stroke)] = lines.as_slice() else {
        return vec![format!("one full-width line near y={near}: {lines:?}")];
    };
    let mut findings = Vec::new();
    if stroke.color != color || stroke.width != CSS_BORDER_WIDTH {
        findings.push(format!("stroke {stroke:?}"));
    }
    let mut center = *y;
    stroke.round_center_to_pixel(pixels_per_point, &mut center);
    let rows = egui::Rangef::new(center - stroke.width / 2.0, center + stroke.width / 2.0)
        .intersection(clip.y_range());
    findings.push(format!("rows {rows:?}"));
    let covering = shapes[index + 1..]
        .iter()
        .filter_map(|(clip, shape)| match shape {
            egui::Shape::Rect(rect)
                if rect.fill.a() > 0
                    && rect
                        .rect
                        .intersect(*clip)
                        .y_range()
                        .intersection(rows)
                        .span()
                        > 0.0 =>
            {
                Some(rect.rect)
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    if !covering.is_empty() {
        findings.push(format!("covered by {covering:?}"));
    }
    findings
}

#[test]
fn 제목줄_하단선은_원본_border_b처럼_28px_제목_아래_1px에_tab_bar_tab_border로_그리고_본문은_그_아래에서_시작해_선을_덮지_않는다()
 {
    let (snapshot, ..) = single_slot_snapshot(vec![synthetic_tab(TITLE_PROBE, TabKind::Settings)]);
    let mut shell = shell(WindowScope::Main);
    shell.colors.tab_border = TITLE_BORDER;
    let context = egui::Context::default();
    let (_, output) = frame(&context, &shell, &snapshot, 0.0, Vec::new());
    assert!(context.tessellation_options(|options| options.round_line_segments_to_pixels));
    let inside = egui::Rangef::new(
        ORIGINAL_TITLE_BAR_PX,
        ORIGINAL_TITLE_BAR_PX + CSS_BORDER_WIDTH,
    );
    let mut failures = Vec::new();
    for pixels_per_point in [1.0, RETINA_PIXELS_PER_POINT] {
        let findings = full_width_line_rows(
            &output,
            TITLE_BORDER,
            ORIGINAL_TITLE_BAR_PX,
            pixels_per_point,
        );
        if findings != [format!("rows {inside:?}")] {
            failures.push(format!("ppp={pixels_per_point}: {findings:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
    assert_eq!(TITLE_HEIGHT, ORIGINAL_TITLE_BAR_PX + CSS_BORDER_WIDTH);
    let title = flat_shapes(&output)
        .into_iter()
        .find_map(|shape| match shape {
            egui::Shape::Text(text)
                if text.galley.text().starts_with(TITLE_PROBE)
                    && text.pos.y < ORIGINAL_TITLE_BAR_PX =>
            {
                Some(text.galley.rect.translate(text.pos.to_vec2()))
            }
            _ => None,
        })
        .expect("the title bar shows the focused tab");
    assert!(
        (title.center().y - ORIGINAL_TITLE_BAR_PX / 2.0).abs() <= PIXEL_SNAP_TOLERANCE,
        "{title:?}"
    );
}

#[test]
fn 상태바_상단선은_원본_h_6_border_t처럼_상태바_안_첫_1px에_app_border로_그려_배율_2에서도_본문_배경에_덮이지_않는다()
 {
    let mut shell = shell(WindowScope::Main);
    shell.colors.border = STATUS_BORDER;
    let context = egui::Context::default();
    let (_, output) = frame(&context, &shell, &fixture(), 0.0, Vec::new());
    assert!(context.tessellation_options(|options| options.round_line_segments_to_pixels));
    let top = WINDOW_SIZE[1] - ORIGINAL_STATUS_BAR_PX;
    let inside = egui::Rangef::new(top, top + CSS_BORDER_WIDTH);
    let mut failures = Vec::new();
    for pixels_per_point in [1.0, RETINA_PIXELS_PER_POINT] {
        let findings = full_width_line_rows(&output, STATUS_BORDER, top, pixels_per_point);
        if findings != [format!("rows {inside:?}")] {
            failures.push(format!("ppp={pixels_per_point}: {findings:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

fn text_rows_named(output: &egui::FullOutput, value: &str) -> Vec<(Rect, Vec<String>)> {
    flat_shapes(output)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Text(text) if text.galley.text() == value => Some((
                text.galley.rect.translate(text.pos.to_vec2()),
                text.galley
                    .rows
                    .iter()
                    .map(|row| row.glyphs.iter().map(|glyph| glyph.chr).collect())
                    .collect(),
            )),
            _ => None,
        })
        .collect()
}

fn text_rects_named(output: &egui::FullOutput, value: &str) -> Vec<Rect> {
    flat_shapes(output)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Text(text) if text.galley.text() == value => {
                Some(text.galley.rect.translate(text.pos.to_vec2()))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn 상태바_내용은_원본_h_6_border_t_items_center처럼_상단선_아래_23px의_가운데에_놓인다() {
    let shell = shell(WindowScope::Main);
    let context = egui::Context::default();
    let (_, output) = frame(&context, &shell, &fixture(), 0.0, Vec::new());
    let top = WINDOW_SIZE[1] - ORIGINAL_STATUS_BAR_PX;
    let center = top + CSS_BORDER_WIDTH + (ORIGINAL_STATUS_BAR_PX - CSS_BORDER_WIDTH) / 2.0;
    let labels = text_rects_named(&output, "test-only status");
    assert_eq!(labels.len(), 1, "{labels:?}");
    assert!(
        (labels[0].center().y - center).abs() <= GEOMETRY_EPSILON,
        "status label {:?}, expected center y {center}",
        labels[0]
    );
    assert!(
        (labels[0].left() - ORIGINAL_STATUS_BAR_PADDING_X).abs() <= GEOMETRY_EPSILON,
        "status label {:?} keeps px-2",
        labels[0]
    );
}

#[test]
fn 슬롯_헤더_내용은_원본_h_6_border_b_items_center처럼_하단선_위_23px의_가운데에_놓인다() {
    let mut snapshot = fixture();
    snapshot.projects[0].root_missing = true;
    let shell = shell(WindowScope::Main);
    let context = themed_context();
    frame(&context, &shell, &snapshot, 0.0, Vec::new());
    let (surfaces, output) = frame(&context, &shell, &snapshot, FRAME_SECONDS, Vec::new());
    let root_missing = format!("{:?}", RailIcon::RootMissing);
    let warnings = surfaces
        .rail_icons
        .iter()
        .filter(|(icon, ..)| icon == &root_missing)
        .map(|(_, rect, ..)| *rect)
        .collect::<Vec<_>>();
    let headers = flat_shapes(&output)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Rect(rect)
                if rect.fill == shell.colors.sidebar
                    && (rect.rect.height() - ORIGINAL_SLOT_HEADER_PX).abs() <= GEOMETRY_EPSILON
                    && rect.rect.bottom() < WINDOW_SIZE[1] - ORIGINAL_STATUS_BAR_PX =>
            {
                Some(rect.rect)
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(headers.len(), 2, "{headers:?}");
    let closes = node_rects(&output, "shellSlot.close");
    let names = snapshot
        .projects
        .iter()
        .flat_map(|project| text_rects_named(&output, &project.name))
        .collect::<Vec<_>>();
    let mut failures = Vec::new();
    let mut warned_headers = 0;
    for header in &headers {
        let center = header.top() + (ORIGINAL_SLOT_HEADER_PX - CSS_BORDER_WIDTH) / 2.0;
        let inside = |rect: &&Rect| header.contains_rect(**rect);
        let close = closes.iter().filter(inside).collect::<Vec<_>>();
        let name = names.iter().filter(inside).collect::<Vec<_>>();
        let warning = warnings.iter().filter(inside).collect::<Vec<_>>();
        warned_headers += warning.len();
        if close.len() != 1 || name.len() != 1 {
            failures.push(format!("{header:?}: closes {close:?}, names {name:?}"));
            continue;
        }
        let parts = [("close", close[0]), ("name", name[0])]
            .into_iter()
            .chain(warning.into_iter().map(|rect| ("warning", rect)));
        for (part, rect) in parts {
            if (rect.center().y - center).abs() > GEOMETRY_EPSILON {
                failures.push(format!(
                    "{part} {rect:?} in {header:?}, expected center y {center}"
                ));
            }
        }
        if (close[0].right() - (header.right() - ORIGINAL_SLOT_HEADER_PADDING_X)).abs()
            > GEOMETRY_EPSILON
        {
            failures.push(format!("close {:?} keeps px-2 in {header:?}", close[0]));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
    assert_eq!((warnings.len(), warned_headers), (1, 1), "{warnings:?}");
}

fn header_drag_context() -> egui::Context {
    let context = egui::Context::default();
    context.enable_accesskit();
    taide_native_ui::presentation::disable_label_text_selection(&context);
    context
}

fn side_by_side_slot_areas() -> Vec<Rect> {
    let body = Rect::from_min_max(
        pos2(PROJECT_RAIL_WIDTH, TITLE_HEIGHT),
        pos2(WINDOW_SIZE[0], WINDOW_SIZE[1] - STATUS_HEIGHT),
    );
    child_rects(body, SplitDir::Horizontal, &[50.0, 50.0], SPLIT_THICKNESS)
}

fn below_slot_header(area: Rect) -> Rect {
    Rect::from_min_max(pos2(area.left(), area.top() + SLOT_HEADER_HEIGHT), area.max)
}

fn header_name(output: &egui::FullOutput, name: &str) -> Rect {
    text_rects_named(output, name)
        .into_iter()
        .find(|rect| rect.left() >= PROJECT_RAIL_WIDTH)
        .unwrap_or_else(|| panic!("{name}"))
}

fn is_drop_preview(output: &egui::FullOutput, preview: Rect) -> bool {
    output.shapes.iter().any(|clipped| {
        matches!(&clipped.shape,
            egui::Shape::Rect(shape)
                if shape.fill == DROP_TARGET.gamma_multiply(DROP_PREVIEW_FILL_OPACITY)
                    && shape.stroke == Stroke::new(CSS_BORDER_WIDTH, DROP_TARGET)
                    && (shape.rect.min - preview.min).length() < PIXEL_SNAP_TOLERANCE
                    && (shape.rect.max - preview.max).length() < PIXEL_SNAP_TOLERANCE)
    })
}

fn is_drag_tile_at(output: &egui::FullOutput, center: egui::Pos2) -> bool {
    output.shapes.iter().any(|clipped| {
        matches!(&clipped.shape,
            egui::Shape::Rect(shape)
                if shape.fill == RAIL_ACTIVE.gamma_multiply(DRAG_PREVIEW_OPACITY)
                    && (shape.rect.center() - center).length() < PIXEL_SNAP_TOLERANCE
                    && (shape.rect.size() - egui::Vec2::splat(RAIL_BUTTON_SIDE)).length()
                        < PIXEL_SNAP_TOLERANCE)
    })
}

#[test]
fn 슬롯_헤더의_프로젝트_이름을_4px_넘게_끌면_rail_끌기처럼_놓기_영역_미리보기와_끌기_타일을_그리고_rail_아이콘을_흐린다()
 {
    let snapshot = fixture();
    let context = header_drag_context();
    let mut time = 0.0;
    let (_, output) = menu_step(&context, &snapshot, &mut time, Vec::new());
    let name = header_name(&output, &snapshot.projects[0].name);
    let icon = rail_node(&output, &snapshot.projects[0].name);
    let target = below_slot_header(side_by_side_slot_areas()[1]);
    let right_zone = pos2(target.right() - SLOT_EDGE_INSET, target.center().y);

    let (_, surfaces, held, was_dragging) = drag_rail(
        &context,
        &snapshot,
        &mut time,
        (
            name.center(),
            &[
                name.center() + vec2(ABOVE_ACTIVATION_DISTANCE, 0.0),
                right_zone,
            ],
        ),
        Vec::new(),
    );

    assert!(
        was_dragging,
        "a press on a slot header's name carried past 4px is the project's drag"
    );
    let preview = slot_drop_preview(target, DropEdge::Right);
    assert!(
        is_drop_preview(&held, preview),
        "the hovered slot previews its right half like a rail drag: {preview:?}"
    );
    assert!(
        is_drag_tile_at(&held, right_zone),
        "the rail drag's 40px tile follows the pointer"
    );
    let faded: Vec<f32> = surfaces
        .rail_icons
        .iter()
        .filter(|(_, rect, ..)| (rect.center() - icon.center()).length() < PIXEL_SNAP_TOLERANCE)
        .map(|(.., opacity)| *opacity)
        .collect();
    assert_eq!(
        faded,
        vec![DRAGGING_OPACITY],
        "the project's rail icon stays in place faded like the source of a rail drag"
    );
}

type SlotRequest = (Option<ShellSlotId>, ProjectId, ShellSlotId, ShellSlotEdge);

fn slot_requests(intents: &[ShellIntent]) -> Vec<SlotRequest> {
    intents
        .iter()
        .filter_map(|intent| match intent {
            ShellIntent::OpenProjectInSlot {
                project,
                slot,
                edge,
            } => Some((None, project.clone(), slot.clone(), *edge)),
            ShellIntent::Shell(taide_native_ui::intents::shell::Intent::MoveProjectToSlot {
                project,
                from,
                slot,
                edge,
            }) => Some((Some(from.clone()), project.clone(), slot.clone(), *edge)),
            _ => None,
        })
        .collect()
}

fn side_by_side_slot_ids(snapshot: &ShellSnapshot) -> Vec<ShellSlotId> {
    let Some(ShellSlotTree::Split { children, .. }) = &snapshot.shell.tree else {
        panic!("fixture splits two slots")
    };
    children
        .iter()
        .filter_map(|child| match child {
            ShellSlotTree::Leaf { slot_id, .. } => Some(slot_id.clone()),
            ShellSlotTree::Split { .. } => None,
        })
        .collect()
}

fn drop_points(body: Rect) -> [(DropEdge, egui::Pos2); 5] {
    let center = body.center();
    [
        (
            DropEdge::Left,
            pos2(body.left() + SLOT_EDGE_INSET, center.y),
        ),
        (
            DropEdge::Right,
            pos2(body.right() - SLOT_EDGE_INSET, center.y),
        ),
        (DropEdge::Top, pos2(center.x, body.top() + SLOT_EDGE_INSET)),
        (
            DropEdge::Bottom,
            pos2(center.x, body.bottom() - SLOT_EDGE_INSET),
        ),
        (DropEdge::Center, center),
    ]
}

#[test]
fn 슬롯_헤더를_다른_슬롯의_네_가장자리와_가운데에_놓으면_rail_끌기와_같은_자리로_그_프로젝트를_옮기길_요청한다()
 {
    let snapshot = fixture();
    let projects: Vec<_> = snapshot
        .projects
        .iter()
        .map(|project| project.id.clone())
        .collect();
    let slots = side_by_side_slot_ids(&snapshot);
    let context = header_drag_context();
    let mut time = 0.0;
    let (_, output) = menu_step(&context, &snapshot, &mut time, Vec::new());
    let name = header_name(&output, &snapshot.projects[0].name);
    let icon = rail_node(&output, &snapshot.projects[0].name);
    let target = below_slot_header(side_by_side_slot_areas()[1]);
    let mut failures = Vec::new();
    for (edge, point) in drop_points(target) {
        let (rail, ..) = drag_rail(
            &context,
            &snapshot,
            &mut time,
            (
                icon.center(),
                &[icon.center() + vec2(ABOVE_ACTIVATION_DISTANCE, 0.0), point],
            ),
            Vec::new(),
        );
        let (header, ..) = drag_rail(
            &context,
            &snapshot,
            &mut time,
            (
                name.center(),
                &[name.center() + vec2(ABOVE_ACTIVATION_DISTANCE, 0.0), point],
            ),
            Vec::new(),
        );
        let rail = slot_requests(&rail);
        let header = slot_requests(&header);
        let landed = |requests: &[SlotRequest]| {
            requests
                .iter()
                .map(|(_, project, slot, edge)| (project.clone(), slot.clone(), *edge))
                .collect::<Vec<_>>()
        };
        let is_expected = rail.len() == 1
            && rail[0].0.is_none()
            && landed(&rail)
                == vec![(projects[0].clone(), slots[1].clone(), shell_slot_edge(edge))]
            && landed(&header) == landed(&rail)
            && header
                .iter()
                .all(|request| request.0.as_ref() == Some(&slots[0]));
        if !is_expected {
            failures.push(format!("{edge:?}: rail {rail:?}, header {header:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

fn has_drop_preview(output: &egui::FullOutput) -> bool {
    output.shapes.iter().any(|clipped| {
        matches!(&clipped.shape,
            egui::Shape::Rect(shape) if shape.stroke.color == DROP_TARGET)
    })
}

#[test]
fn 슬롯_헤더를_자기_슬롯의_네_가장자리와_가운데에_놓으면_미리보기도_요청도_없고_rail_끌기는_그대로_요청한다()
 {
    let snapshot = fixture();
    let slots = side_by_side_slot_ids(&snapshot);
    let context = header_drag_context();
    let mut time = 0.0;
    let (_, output) = menu_step(&context, &snapshot, &mut time, Vec::new());
    let name = header_name(&output, &snapshot.projects[0].name);
    let icon = rail_node(&output, &snapshot.projects[0].name);
    let own = below_slot_header(side_by_side_slot_areas()[0]);
    let start = name.center() + vec2(0.0, ABOVE_ACTIVATION_DISTANCE);
    let mut failures = Vec::new();
    for (edge, point) in drop_points(own) {
        let (header, _, held, was_dragging) = drag_rail(
            &context,
            &snapshot,
            &mut time,
            (name.center(), &[start, point]),
            Vec::new(),
        );
        if !was_dragging {
            failures.push(format!("{edge:?}: the header press never dragged"));
        }
        if has_drop_preview(&held) {
            failures.push(format!("{edge:?}: its own slot previews a drop"));
        }
        if !slot_requests(&header).is_empty() || header.iter().any(is_reorder) {
            failures.push(format!("{edge:?}: header {:?}", slot_requests(&header)));
        }
        let (rail, ..) = drag_rail(
            &context,
            &snapshot,
            &mut time,
            (
                icon.center(),
                &[icon.center() + vec2(ABOVE_ACTIVATION_DISTANCE, 0.0), point],
            ),
            Vec::new(),
        );
        let expected = (edge != DropEdge::Center)
            .then(|| {
                (
                    None,
                    snapshot.projects[0].id.clone(),
                    slots[0].clone(),
                    shell_slot_edge(edge),
                )
            })
            .into_iter()
            .collect::<Vec<_>>();
        if slot_requests(&rail) != expected {
            failures.push(format!("{edge:?}: rail {:?}", slot_requests(&rail)));
        }
    }
    assert!(
        failures.is_empty(),
        "a header dropped anywhere on its own slot changes nothing, while the rail keeps the \
         original request the server refuses: {failures:#?}"
    );
}

fn sized_rail_step(
    context: &egui::Context,
    snapshot: &ShellSnapshot,
    time: &mut f64,
    size: egui::Vec2,
    events: Vec<egui::Event>,
) -> (Vec<ShellIntent>, egui::FullOutput) {
    *time += FRAME_SECONDS;
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), size)),
        time: Some(*time),
        events,
        ..Default::default()
    };
    let mut surfaces = Surfaces::default();
    let mut intents = Vec::new();
    let mut output = context.run_ui(input, |ui| {
        intents.extend(shell(WindowScope::Main).show(ui, snapshot, &mut surfaces));
    });
    output.textures_delta.clear();
    (intents, output)
}

const RESIZED_WINDOW_WIDTH: f32 = 1200.0;

#[test]
fn 슬롯_헤더_끌기는_escape와_창_크기_변경에_취소되어_놓아도_요청이_없다() {
    let snapshot = fixture();
    let context = header_drag_context();
    let mut time = 0.0;
    let (_, output) = menu_step(&context, &snapshot, &mut time, Vec::new());
    let name = header_name(&output, &snapshot.projects[0].name);
    let target = below_slot_header(side_by_side_slot_areas()[1]);
    let right_zone = pos2(target.right() - SLOT_EDGE_INSET, target.center().y);
    let path = [
        name.center() + vec2(ABOVE_ACTIVATION_DISTANCE, 0.0),
        right_zone,
    ];

    let escape = [true, false]
        .map(|pressed| egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        })
        .to_vec();
    let (intents, _, _, was_dragging) = drag_rail(
        &context,
        &snapshot,
        &mut time,
        (name.center(), &path),
        escape,
    );
    assert!(was_dragging);
    assert!(
        slot_requests(&intents).is_empty(),
        "Escape cancels the header drag: {intents:?}"
    );

    let window = vec2(WINDOW_SIZE[0], WINDOW_SIZE[1]);
    let mut intents = Vec::new();
    let mut step = |size: egui::Vec2, events: Vec<egui::Event>| {
        let (frame_intents, output) = sized_rail_step(&context, &snapshot, &mut time, size, events);
        intents.extend(frame_intents);
        output
    };
    step(window, primary_button(name.center(), true));
    for point in path {
        step(window, vec![egui::Event::PointerMoved(point)]);
    }
    assert!(is_dragging(&context), "the header drag is running");
    let resized = step(
        vec2(RESIZED_WINDOW_WIDTH, WINDOW_SIZE[1]),
        vec![egui::Event::PointerMoved(right_zone)],
    );
    assert!(!is_dragging(&context), "a window resize cancels the drag");
    assert!(
        !has_drop_preview(&resized),
        "no zone is previewed once the drag is cancelled"
    );
    step(
        vec2(RESIZED_WINDOW_WIDTH, WINDOW_SIZE[1]),
        primary_button(right_zone, false),
    );
    step(vec2(RESIZED_WINDOW_WIDTH, WINDOW_SIZE[1]), Vec::new());
    assert!(
        slot_requests(&intents).is_empty(),
        "a release after the resize asks for nothing: {intents:?}"
    );
}

#[test]
fn 슬롯_헤더를_4px_안에서_놓으면_끌기가_아니라_그_슬롯_포커스만_요청한다() {
    let snapshot = fixture();
    let slots = side_by_side_slot_ids(&snapshot);
    assert_eq!(snapshot.shell.focused.as_ref(), Some(&slots[1]));
    let context = header_drag_context();
    let mut time = 0.0;
    let (_, output) = menu_step(&context, &snapshot, &mut time, Vec::new());
    let name = header_name(&output, &snapshot.projects[0].name);

    let (intents, _, _, was_dragging) = drag_rail(
        &context,
        &snapshot,
        &mut time,
        (
            name.center(),
            &[name.center() + vec2(BELOW_ACTIVATION_DISTANCE, 0.0)],
        ),
        Vec::new(),
    );

    assert!(!was_dragging, "within 4px the press is still pending");
    assert!(
        intents.iter().any(|intent| matches!(
            intent,
            ShellIntent::Mutate(ShellMutation::FocusSlot(slot)) if slot == &slots[0]
        )),
        "the press focuses the header's slot as before: {intents:?}"
    );
    assert!(slot_requests(&intents).is_empty(), "{intents:?}");
}

const HEADER_DIVIDER_PROBE: f32 = 2.0;
const _: () =
    assert!(HEADER_DIVIDER_PROBE + SPLIT_THICKNESS < taide_native_ui::split::RESIZE_HIT_SIZE / 2.0);

#[test]
fn 슬롯_헤더의_닫기_버튼과_root누락_경고와_옆_분할선에서_시작한_누름은_헤더_끌기가_되지_않는다() {
    let mut snapshot = fixture();
    snapshot.projects[0].root_missing = true;
    let context = header_drag_context();
    let mut time = 0.0;
    let mut intents = Vec::new();
    let (surfaces, output) = rail_step(&context, &snapshot, &mut time, Vec::new(), &mut intents);
    let header = side_by_side_slot_areas()[0];
    let header = Rect::from_min_size(header.min, vec2(header.width(), SLOT_HEADER_HEIGHT));
    let root_missing = format!("{:?}", RailIcon::RootMissing);
    let warning = surfaces
        .rail_icons
        .iter()
        .find(|(icon, rect, ..)| icon == &root_missing && header.contains_rect(*rect))
        .map(|(_, rect, ..)| *rect)
        .expect("root missing warning in the first header");
    let close = node_rects(&output, "shellSlot.close")
        .into_iter()
        .find(|rect| header.contains_rect(*rect))
        .expect("first header close button");
    let target = below_slot_header(side_by_side_slot_areas()[1]);
    let right_zone = pos2(target.right() - SLOT_EDGE_INSET, target.center().y);

    for (part, start) in [("close", close), ("warning", warning)] {
        let (intents, _, _, was_dragging) = drag_rail(
            &context,
            &snapshot,
            &mut time,
            (
                start.center(),
                &[
                    start.center() + vec2(0.0, ABOVE_ACTIVATION_DISTANCE),
                    right_zone,
                ],
            ),
            Vec::new(),
        );
        assert!(!was_dragging, "a press on the {part} never drags");
        assert!(
            slot_requests(&intents).is_empty()
                && !intents.iter().any(|intent| matches!(
                    intent,
                    ShellIntent::Mutate(ShellMutation::CloseSlot(_))
                )),
            "{part}: {intents:?}"
        );
    }

    let [left, right] = [0, 1].map(|index| side_by_side_slot_areas()[index]);
    let inside_headers = [
        (
            "left header",
            pos2(left.right() - HEADER_DIVIDER_PROBE, header.center().y),
        ),
        (
            "right header",
            pos2(right.left() + HEADER_DIVIDER_PROBE, header.center().y),
        ),
    ];
    for (side, start) in inside_headers {
        let context = egui::Context::default();
        rail_step(&context, &snapshot, &mut time, Vec::new(), &mut Vec::new());
        let (intents, _, _, was_dragging) = drag_rail(
            &context,
            &snapshot,
            &mut time,
            (
                start,
                &[start + vec2(ABOVE_ACTIVATION_DISTANCE, 0.0), right_zone],
            ),
            Vec::new(),
        );
        assert!(
            !was_dragging && slot_requests(&intents).is_empty(),
            "{side}: the slot divider's 8px target keeps a press inside the header: {intents:?}"
        );
        assert!(
            !slot_resizes(&intents).is_empty(),
            "{side}: the divider resizes the slots instead: {intents:?}"
        );
    }
}

const TAB_CLOSE_LABEL_PREFIX: &str = "tab.closeAriaLabel";
const SHELL_SWEEP_MIN_MEASURED: usize = 11;
const WELCOME_BUTTON_HEIGHT: f32 = 36.0;
const WELCOME_BUTTON_ICON: f32 = 16.0;
const WELCOME_BUTTON_PADDING_X: f32 = 12.0;
const WELCOME_BUTTON_GAP: f32 = 8.0;
const WELCOME_OUTLINE_BORDER: f32 = 1.0;

fn welcome_button_failures(case: &str, index: usize, button: &button_audit::Button) -> Vec<String> {
    let mut failures = Vec::new();
    let mut check = |name: &str, actual: f32, expected: f32| {
        if !welcome_near(actual, expected) {
            failures.push(format!(
                "{case} {}: {name} {actual} instead of {expected}: {button:?}",
                button.label
            ));
        }
    };
    let (Some(icon), Some(text)) = (
        button.of_kind(button_audit::Kind::Icon).next(),
        button.of_kind(button_audit::Kind::Text).next(),
    ) else {
        return vec![format!("{case}: no icon or text in {button:?}")];
    };
    let border = if index == 0 {
        0.0
    } else {
        WELCOME_OUTLINE_BORDER
    };
    let rect = button.rect;
    check("h-9 height", rect.height(), WELCOME_BUTTON_HEIGHT);
    check("size-4 icon width", icon.rect.width(), WELCOME_BUTTON_ICON);
    check(
        "size-4 icon height",
        icon.rect.height(),
        WELCOME_BUTTON_ICON,
    );
    check("icon center y", icon.rect.center().y, rect.center().y);
    check("text line center y", text.rect.center().y, rect.center().y);
    check(
        "has-[>svg]:px-3 left inset",
        icon.rect.left() - rect.left(),
        WELCOME_BUTTON_PADDING_X + border,
    );
    check(
        "gap-2 icon to text",
        text.rect.left() - icon.rect.right(),
        WELCOME_BUTTON_GAP,
    );
    check(
        "has-[>svg]:px-3 right inset",
        rect.right() - text.rect.right(),
        WELCOME_BUTTON_PADDING_X + border,
    );
    failures
}

#[test]
fn welcome_버튼_세_개는_배율_1과_2와_비활성에서도_원본_button_default처럼_36px_상자_세로_가운데에_16px_아이콘과_글자를_여백_12_간격_8로_그린다()
 {
    let content = welcome_shortcut_content();
    let mut failures = Vec::new();
    for usage in [WelcomeUse::NoProjects, WelcomeUse::ProjectTab] {
        for scale in [1.0, RETINA_PIXELS_PER_POINT] {
            let context = welcome_context();
            context.set_pixels_per_point(scale);
            let (snapshot, area) = welcome_snapshot(usage, WELCOME_WIDE_WINDOW);
            let mut output = None;
            for step in 0..2 {
                output = Some(
                    welcome_render(
                        &context,
                        &snapshot,
                        &content,
                        WELCOME_WIDE_WINDOW,
                        FRAME_SECONDS * f64::from(step),
                        Vec::new(),
                    )
                    .2,
                );
            }
            let output = output.expect("a rendered frame");
            let case = format!("{usage:?} ppp {scale}");
            let buttons = button_audit::buttons(&output, area);
            let welcome = WELCOME_BUTTON_KEYS
                .iter()
                .filter_map(|key| buttons.iter().find(|button| button.label == *key))
                .cloned()
                .collect::<Vec<_>>();
            if welcome.len() != WELCOME_BUTTON_KEYS.len() {
                failures.push(format!("{case}: the three buttons in {buttons:#?}"));
                continue;
            }
            for (index, button) in welcome.iter().enumerate() {
                failures.extend(welcome_button_failures(&case, index, button));
            }
            failures.extend(
                button_audit::findings(&buttons, |_| true)
                    .into_iter()
                    .map(|finding| format!("{case}: {finding}")),
            );
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 두_slot_shell의_rail_탭_slot_헤더_버튼은_배율_1과_2에서_원본_items_center처럼_내용이_상자_가운데이고_나란한_버튼은_가운데와_높이가_같다()
 {
    let mut failures = Vec::new();
    let window = Rect::from_min_size(pos2(0.0, 0.0), vec2(WINDOW_SIZE[0], WINDOW_SIZE[1]));
    for scale in [1.0, RETINA_PIXELS_PER_POINT] {
        let context = welcome_context();
        context.set_pixels_per_point(scale);
        let shell = shell(WindowScope::Main);
        let snapshot = fixture();
        frame(&context, &shell, &snapshot, 0.0, Vec::new());
        let (_, output) = frame(&context, &shell, &snapshot, FRAME_SECONDS, Vec::new());
        let buttons = button_audit::buttons(&output, window);
        let measured = buttons
            .iter()
            .filter(|button| button.block().is_some())
            .count();
        failures.extend(
            button_audit::findings(&buttons, |_| true)
                .into_iter()
                .filter(|finding| {
                    !(finding.ends_with("with different heights")
                        && finding.contains(TAB_CLOSE_LABEL_PREFIX))
                })
                .map(|finding| format!("ppp {scale} ({measured}/{}): {finding}", buttons.len())),
        );
        assert!(
            measured >= SHELL_SWEEP_MIN_MEASURED,
            "ppp {scale}: {measured} measured buttons in {buttons:#?}"
        );
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

const CENTERED_MUTED: Color32 = Color32::from_rgb(31, 32, 33);
const CENTERED_EDITOR_BACKGROUND: Color32 = Color32::from_rgb(34, 35, 36);
const CENTERED_EDITOR_FOREGROUND: Color32 = Color32::from_rgb(37, 38, 39);
const ORIGINAL_TEXT_SM: f32 = 14.0;
const ORIGINAL_TEXT_SM_LINE: f32 = 20.0;
const ORIGINAL_BODY_TEXT: f32 = 13.0;
const ORIGINAL_NO_FILE_OPACITY: f32 = 0.4;

fn centered_shell() -> NativeShell {
    let mut shell = shell(WindowScope::Main);
    shell.colors.muted = CENTERED_MUTED;
    shell.colors.editor_background = CENTERED_EDITOR_BACKGROUND;
    shell.colors.editor_foreground = CENTERED_EDITOR_FOREGROUND;
    shell
}

fn text_lines_named(
    output: &egui::FullOutput,
    value: &str,
) -> Vec<(Rect, egui::epaint::text::TextFormat, usize)> {
    flat_shapes(output)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Text(text) if text.galley.text() == value => Some((
                text.galley.rect.translate(text.pos.to_vec2()),
                text.galley.job.sections[0].format.clone(),
                text.galley.rows.len(),
            )),
            _ => None,
        })
        .collect()
}

#[test]
fn 빈_pane의_파일없음_안내는_원본_pane_node_view처럼_pane_내용_가로세로_가운데에_text_sm_20px_줄_opacity_40으로_그린다()
 {
    let shell = centered_shell();
    let mut snapshot = fixture();
    snapshot.welcome_on_empty_editor = false;
    for layout in snapshot.layouts.values_mut() {
        let PaneNode::Leaf { tabs, active, .. } = &mut layout.root else {
            panic!("expected leaf")
        };
        tabs.clear();
        *active = None;
    }
    let context = egui::Context::default();
    frame(&context, &shell, &snapshot, 0.0, Vec::new());
    let (_, output) = frame(&context, &shell, &snapshot, FRAME_SECONDS, Vec::new());
    let contents = flat_shapes(&output)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Rect(rect) if rect.fill == CENTERED_EDITOR_BACKGROUND => Some(rect.rect),
            _ => None,
        })
        .collect::<Vec<_>>();
    let lines = text_lines_named(&output, "editor.noFileOpen");
    assert_eq!(lines.len(), snapshot.projects.len(), "{contents:?}");
    let mut failures = Vec::new();
    for (rect, format, rows) in lines {
        let Some(content) = contents
            .iter()
            .find(|content| content.contains(rect.center()))
        else {
            failures.push(format!(
                "{rect:?} is outside every pane content {contents:?}"
            ));
            continue;
        };
        if (rect.center() - content.center()).length() > PIXEL_SNAP_TOLERANCE {
            failures.push(format!("{rect:?} is off the center of {content:?}"));
        }
        if format.font_id.size != ORIGINAL_TEXT_SM
            || (rect.height() - ORIGINAL_TEXT_SM_LINE * rows as f32).abs() > PIXEL_SNAP_TOLERANCE
            || format.color != CENTERED_EDITOR_FOREGROUND.gamma_multiply(ORIGINAL_NO_FILE_OPACITY)
        {
            failures.push(format!("text-sm opacity-40 {rect:?} {format:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 슬롯이_없을_때_프로젝트_선택_안내는_원본_m_auto처럼_rail_오른쪽_본문_가로세로_가운데에_본문_글꼴_사이드바_아이콘색으로_그린다()
 {
    let shell = centered_shell();
    let mut snapshot = fixture();
    snapshot.shell.tree = None;
    let context = egui::Context::default();
    frame(&context, &shell, &snapshot, 0.0, Vec::new());
    let (_, output) = frame(&context, &shell, &snapshot, FRAME_SECONDS, Vec::new());
    let body = window_body();
    let main = Rect::from_min_max(pos2(PROJECT_RAIL_WIDTH, body.top()), body.max);
    match text_lines_named(&output, "app.selectProject").as_slice() {
        [(rect, format, _)] => assert!(
            (rect.center() - main.center()).length() <= PIXEL_SNAP_TOLERANCE
                && format.font_id.size == ORIGINAL_BODY_TEXT
                && format.color == CENTERED_MUTED,
            "m-auto text-app-sidebar-icon-default in {main:?}: {rect:?} {format:?}"
        ),
        lines => panic!("one select-project line: {lines:?}"),
    }
}
