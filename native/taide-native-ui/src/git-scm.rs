use std::collections::{HashMap, hash_map::Entry};
use std::f32::consts::{FRAC_PI_2, TAU};
use std::sync::Arc;
use std::time::Duration;

pub use web_time::Instant;

use crate::commands::ShellIntent;
use crate::intents::git::{Intent, RowKey, Section};
use crate::modal::Composition;
use crate::ui_button::{self, Size, Spec, Variant};
use crate::ui_tokens::{RADIUS_SM, Tokens};
use crate::{line_text, ui_dialog, ui_focus, ui_menu};
use egui::emath::GuiRounding;
use egui::{self, Color32, FontFamily, FontId, Id, Key, Rect, Sense, Stroke, Ui, pos2, vec2};
use taide_model::error::{AppError, AppResult};
use taide_model::git::{
    CommitFile, GitBranch, GitChangeKind, GitRemote, GitStashEntry, GitStatus, LogEntry, StatusRow,
    TagInfo,
};
use taide_model::ids::{ProjectId, ShellSlotId};
use taide_model::locale::ResolvedLocale;
use taide_model::theme::ResolvedTheme;

use crate::git_scm_model::{self as model, ChangeRow, Collapsed, ListRow, RowAction};
use crate::presentation;

const ROW_HEIGHT: f32 = 24.0;
const ROW_INDENT: f32 = 16.0;
const PADDING_X: f32 = 8.0;
const GAP: f32 = 6.0;
const TEXT_SIZE: f32 = 12.0;
const LINE_HEIGHT_RATIO: f32 = 4.0 / 3.0;
const FIT_TOLERANCE: f32 = 0.1;
const HEADER_TEXT_SIZE: f32 = 11.0;
const CHEVRON_SIZE: f32 = 12.0;
const EXPANDED_ANGLE: f32 = FRAC_PI_2;
const BORDER_WIDTH: f32 = 1.0;
const BADGE_HEIGHT: f32 = 16.0;
const BADGE_PADDING_X: f32 = 4.0;
const BADGE_TEXT_SIZE: f32 = 10.0;
const LETTER_WIDTH: f32 = 12.0;
const ACTION_SIZE: f32 = 16.0;
const ACTION_ICON_SIZE: f32 = 12.0;
const ACTION_GAP: f32 = 2.0;
const DIRECTORY_OPACITY: f32 = 0.7;
const EMPTY_PADDING_Y: f32 = 6.0;
const NOTICE_TEXT_SIZE: f32 = 14.0;
const NOTICE_LINE_HEIGHT: f32 = 20.0;
const NOTICE_GAP: f32 = 12.0;
const NOTICE_PADDING: f32 = 16.0;
const BUTTON_HEIGHT: f32 = 32.0;
const DISABLED_OPACITY: f32 = 0.5;
const ELLIPSIS: char = '…';
const LIST_ID: &str = "git-change-list";
const PENDING_FOCUS: &str = "pending-focus";
const STICKY_PADDING: f32 = ROW_HEIGHT;
const DISCARD_ID: &str = "git-discard-confirmation";
const HEADER_HEIGHT: f32 = 32.0;
const HEADER_ICON_SIZE: f32 = 14.0;
const HEADER_BUTTON_SIZE: f32 = 20.0;
const COUNT_ICON_SIZE: f32 = 12.0;
const COUNT_GAP: f32 = 2.0;
const REMOTE_TEXT_SIZE: f32 = 11.0;
const REMOTE_MARGIN: f32 = 4.0;
const SPIN_SECONDS: f64 = 1.0;
const NO_CHANGES_HEIGHT: f32 = 28.0;
const STASH_ROW_HEIGHT: f32 = 30.0;
const STASH_APPLY_PADDING_X: f32 = 6.0;
const STASH_APPLY_HEIGHT: f32 = 20.0;
const STASH_DROP_SIZE: f32 = 22.0;
const COMMIT_PADDING_Y: f32 = 6.0;
const COMMIT_GAP: f32 = 6.0;
const TEXTAREA_BASELINE_SPACE: f32 = 4.75;
const COMMIT_ROWS: usize = 3;
const COMMIT_LINE_HEIGHT: f32 = 16.0;
const COMMIT_INPUT_PADDING_LEFT: i8 = 8;
const COMMIT_INPUT_PADDING_RIGHT: i8 = 28;
const COMMIT_INPUT_PADDING_Y: i8 = 6;
const INPUT_RADIUS: u8 = 4;
const AI_BUTTON_INSET: f32 = 6.0;
const REASON_TEXT_SIZE: f32 = 11.0;
const REASON_LINE_HEIGHT: f32 = 16.5;
const STAGE_ALL_ID: &str = "git-stage-all-confirmation";
const GRAPH_MIN_HEIGHT: f32 = 120.0;
const GRAPH_RESIZE_COMMIT_DELAY: Duration = Duration::from_millis(120);
const GRAPH_SEPARATOR_ID: &str = "git-graph-separator";
const GRAPH_SHARE_ID: &str = "git-graph-share";
const GRAPH_KEYBOARD_STEP: f32 = 0.05;
const HEADER_TRACKING_EM: f32 = 0.025;
pub const ARROWS: egui::EventFilter = egui::EventFilter {
    tab: false,
    horizontal_arrows: true,
    vertical_arrows: true,
    escape: false,
};
const STATUS_KINDS: [GitChangeKind; 6] = [
    GitChangeKind::Modified,
    GitChangeKind::Added,
    GitChangeKind::Deleted,
    GitChangeKind::Renamed,
    GitChangeKind::Untracked,
    GitChangeKind::Conflicted,
];

pub const LANE_COLOR_COUNT: usize = 12;

/// The glyphs the source control panel paints.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Archive,
    ArrowDown,
    ArrowLeft,
    ArrowUp,
    ChevronRight,
    File,
    Loader,
    Minus,
    Plus,
    RefreshCw,
    Sparkles,
    Trash2,
    Undo2,
    X,
}

/// Paints a source control glyph through the host's icon cache.
pub trait PaintGitIcon {
    fn paint_git_icon(
        &mut self,
        ui: &Ui,
        rect: Rect,
        icon: Icon,
        color: Color32,
        angle: f32,
    ) -> AppResult<()>;
}

pub struct Appearance {
    pub panel: Color32,
    pub sidebar: Color32,
    pub foreground: Color32,
    pub muted: Color32,
    pub header: Color32,
    pub border: Color32,
    pub hover: Color32,
    focused: Color32,
    pub selected: Color32,
    pub badge: Color32,
    button_hover: Color32,
    pub button_hover_foreground: Color32,
    status: [(&'static str, Color32); STATUS_KINDS.len()],
    pub accent: Color32,
    pub error: Color32,
    input: Color32,
    input_border: Color32,
    pub focus_border: Color32,
    pub lanes: [Color32; LANE_COLOR_COUNT],
    pub ref_branch: Color32,
}

impl Appearance {
    pub fn new(theme: &ResolvedTheme) -> AppResult<Self> {
        let color = |key| presentation::color(theme, key);
        let mut status =
            STATUS_KINDS.map(|kind| (model::status_color_key(kind), Color32::TRANSPARENT));
        for (key, value) in status.iter_mut() {
            *value = color(key)?;
        }
        let mut lanes = [Color32::TRANSPARENT; LANE_COLOR_COUNT];
        for (lane, value) in lanes.iter_mut().enumerate() {
            *value = presentation::color(theme, &format!("graph.lane{}", lane + 1))?;
        }
        Ok(Self {
            panel: color("panel.background")?,
            sidebar: color("explorer.background")?,
            foreground: color("app.foreground")?,
            muted: color("appSidebar.iconDefault")?,
            header: color("panel.sectionHeader")?,
            border: color("app.border")?,
            hover: color("explorer.itemHover")?,
            focused: color("explorer.itemFocused")?,
            selected: color("explorer.itemSelected")?,
            badge: color("appSidebar.itemActive")?,
            button_hover: color("list.hoverBackground")?,
            button_hover_foreground: color("list.foreground")?,
            status,
            accent: color("app.accent")?,
            error: color("statusIndicator.error")?,
            input: color("panel.inputBackground")?,
            input_border: color("panel.inputBorder")?,
            focus_border: color("app.focusBorder")?,
            lanes,
            ref_branch: color("graph.refBranch")?,
        })
    }

    pub fn status(&self, kind: GitChangeKind) -> Color32 {
        let key = model::status_color_key(kind);
        self.status
            .iter()
            .find(|(status, _)| *status == key)
            .map_or(self.foreground, |(_, color)| *color)
    }
}

/// The create tag dialog of one panel (`commit-graph.tsx` `tagDialogTarget`): `opened` tells one
/// opening's input drafts from the next.
pub struct TagDialog {
    pub target: String,
    pub opened: u64,
    pub is_pending: bool,
}

pub struct Panel {
    project: ProjectId,
    mount: u64,
    collapsed: Collapsed,
    is_shown: bool,
    selected: Vec<RowKey>,
    anchor: Option<RowKey>,
    menu: Option<RowKey>,
    discard: Option<Vec<String>>,
    stage_all: bool,
    selected_commit: Option<String>,
    graph_menu: Option<String>,
    tag: Option<TagDialog>,
    graph_height: Option<f32>,
    graph_resizes: u64,
}

impl Panel {
    pub fn selected_commit(&self) -> Option<&str> {
        self.selected_commit.as_deref()
    }

    pub fn graph_menu(&self) -> Option<&str> {
        self.graph_menu.as_deref()
    }

    pub fn tag(&self) -> Option<&TagDialog> {
        self.tag.as_ref()
    }
}

/// The source control panels mounted this frame, one per sidebar slot: each reads the stored
/// collapse list when it mounts and keeps its own copy until it unmounts (`git-panel.tsx`). The
/// graph height saves wait per slot and outlive the panel (`pane-resize-commit.ts`).
#[derive(Default)]
pub struct Panels {
    entries: HashMap<ShellSlotId, Panel>,
    mounts: u64,
    tag_opens: u64,
    resizes: HashMap<ShellSlotId, (u32, Instant)>,
}

impl Panels {
    pub fn collapsed(&self, project: &ProjectId, slot: &ShellSlotId) -> Option<Collapsed> {
        self.entries
            .get(slot)
            .filter(|panel| panel.project == *project)
            .map(|panel| panel.collapsed)
    }

    fn mount(
        &mut self,
        project: &ProjectId,
        slot: &ShellSlotId,
        stored: impl FnOnce() -> Collapsed,
    ) -> &mut Panel {
        let mount = self.mounts + 1;
        let mounted = |collapsed| Panel {
            project: project.clone(),
            mount,
            collapsed,
            is_shown: false,
            selected: Vec::new(),
            anchor: None,
            menu: None,
            discard: None,
            stage_all: false,
            selected_commit: None,
            graph_menu: None,
            tag: None,
            graph_height: None,
            graph_resizes: 0,
        };
        match self.entries.entry(slot.clone()) {
            Entry::Occupied(entry) if entry.get().project == *project => entry.into_mut(),
            Entry::Occupied(mut entry) => {
                self.mounts = mount;
                entry.insert(mounted(stored()));
                entry.into_mut()
            }
            Entry::Vacant(entry) => {
                self.mounts = mount;
                entry.insert(mounted(stored()))
            }
        }
    }

    pub fn shown(
        &mut self,
        project: &ProjectId,
        slot: &ShellSlotId,
        stored: impl FnOnce() -> Collapsed,
    ) {
        self.mount(project, slot, stored).is_shown = true;
    }

    pub fn toggle(
        &mut self,
        project: &ProjectId,
        slot: &ShellSlotId,
        section: Section,
        stored: impl FnOnce() -> Collapsed,
    ) -> Collapsed {
        let panel = self.mount(project, slot, stored);
        panel.collapsed = panel.collapsed.toggled(section);
        if section == Section::Graph {
            panel.graph_height = None;
            panel.graph_resizes += 1;
        }
        panel.collapsed
    }

    pub fn panel(&self, project: &ProjectId, slot: &ShellSlotId) -> Option<&Panel> {
        self.entries
            .get(slot)
            .filter(|panel| panel.project == *project)
    }

    fn panel_mut(&mut self, project: &ProjectId, slot: &ShellSlotId) -> Option<&mut Panel> {
        self.entries
            .get_mut(slot)
            .filter(|panel| panel.project == *project)
    }

    pub fn select(
        &mut self,
        project: &ProjectId,
        slot: &ShellSlotId,
        selected: Vec<RowKey>,
        anchor: Option<RowKey>,
    ) {
        if let Some(panel) = self.panel_mut(project, slot) {
            panel.selected = selected;
            panel.anchor = anchor;
        }
    }

    pub fn open_menu(&mut self, project: &ProjectId, slot: &ShellSlotId, target: RowKey) {
        if let Some(panel) = self.panel_mut(project, slot) {
            panel.menu = Some(target);
        }
    }

    pub fn request_discard(&mut self, project: &ProjectId, slot: &ShellSlotId, paths: Vec<String>) {
        if let Some(panel) = self.panel_mut(project, slot) {
            panel.discard = Some(paths);
        }
    }

    pub fn take_discard(&mut self, project: &ProjectId, slot: &ShellSlotId) -> Option<Vec<String>> {
        self.panel_mut(project, slot)
            .and_then(|panel| panel.discard.take())
    }

    pub fn request_stage_all(&mut self, project: &ProjectId, slot: &ShellSlotId) {
        if let Some(panel) = self.panel_mut(project, slot) {
            panel.stage_all = true;
        }
    }

    /// Closes the stage-all confirmation, reporting whether it was open.
    pub fn take_stage_all(&mut self, project: &ProjectId, slot: &ShellSlotId) -> bool {
        self.panel_mut(project, slot)
            .is_some_and(|panel| std::mem::take(&mut panel.stage_all))
    }

    pub fn select_commit(
        &mut self,
        project: &ProjectId,
        slot: &ShellSlotId,
        commit: Option<String>,
    ) {
        if let Some(panel) = self.panel_mut(project, slot) {
            panel.selected_commit =
                commit.filter(|commit| panel.selected_commit.as_ref() != Some(commit));
        }
    }

    pub fn open_graph_menu(&mut self, project: &ProjectId, slot: &ShellSlotId, commit: String) {
        if let Some(panel) = self.panel_mut(project, slot) {
            panel.graph_menu = Some(commit);
        }
    }

    /// Opens the slot's create tag dialog on `target`, mounting the panel when the request comes
    /// before the Git view shows (`git.createTagOnHead`). An open dialog keeps its inputs and only
    /// takes the new target, as the mounted dialog of the original does.
    pub fn request_tag(
        &mut self,
        project: &ProjectId,
        slot: &ShellSlotId,
        target: String,
        stored: impl FnOnce() -> Collapsed,
    ) {
        let opened = self.tag_opens + 1;
        let panel = self.mount(project, slot, stored);
        panel.is_shown = true;
        match &mut panel.tag {
            Some(dialog) => dialog.target = target,
            None => {
                panel.tag = Some(TagDialog {
                    target,
                    opened,
                    is_pending: false,
                });
                self.tag_opens = opened;
            }
        }
    }

    /// Unmounts the panels of the reloaded slots, like a reloaded window: selection, menus,
    /// confirmations and the tag dialog go, and the next show mounts afresh from the stored
    /// collapse list.
    pub fn remount(&mut self, is_reloaded: impl Fn(&ShellSlotId) -> bool) {
        self.entries.retain(|slot, _| !is_reloaded(slot));
    }

    pub fn close_tag(&mut self, project: &ProjectId, slot: &ShellSlotId) {
        if let Some(panel) = self.panel_mut(project, slot) {
            panel.tag = None;
        }
    }

    /// Marks the slot's open tag dialog as creating and returns its target, unless it is already.
    pub fn begin_tag(&mut self, project: &ProjectId, slot: &ShellSlotId) -> Option<String> {
        let dialog = self.panel_mut(project, slot)?.tag.as_mut()?;
        if dialog.is_pending {
            return None;
        }
        dialog.is_pending = true;
        Some(dialog.target.clone())
    }

    /// Ends a tag creation: success closes the dialog, failure leaves it open for another try.
    pub fn finish_tag(&mut self, project: &ProjectId, slot: &ShellSlotId, is_created: bool) {
        let Some(panel) = self.panel_mut(project, slot) else {
            return;
        };
        if is_created {
            panel.tag = None;
        } else if let Some(dialog) = &mut panel.tag {
            dialog.is_pending = false;
        }
    }

    /// Re-enables every tag dialog whose creation will not answer (the host connection restarted).
    pub fn cancel_pending_tags(&mut self) {
        for dialog in self
            .entries
            .values_mut()
            .filter_map(|panel| panel.tag.as_mut())
        {
            dialog.is_pending = false;
        }
    }

    /// `handleGraphLayoutChanged`: a drag that crosses the collapse threshold records the collapse
    /// and stores no height, returning the new collapse flags to persist; any other drag keeps the
    /// pane at its new height and saves that height after the resize delay.
    pub fn resize_graph(
        &mut self,
        project: &ProjectId,
        slot: &ShellSlotId,
        height: Option<f32>,
        now: Instant,
    ) -> Option<Collapsed> {
        let panel = self.panel_mut(project, slot)?;
        if height.is_some() {
            panel.graph_height = height;
            panel.graph_resizes += 1;
        }
        if panel.collapsed.is_collapsed(Section::Graph) != height.is_none() {
            panel.collapsed = panel.collapsed.toggled(Section::Graph);
            return Some(panel.collapsed);
        }
        let size = height?.round() as u32;
        self.resizes
            .insert(slot.clone(), (size, now + GRAPH_RESIZE_COMMIT_DELAY));
        None
    }

    /// The graph heights whose save delay ran out, removed from the waiting saves.
    pub fn take_due_resizes(&mut self, now: Instant) -> Vec<u32> {
        let mut due = Vec::new();
        self.resizes.retain(|_, (size, at)| {
            let is_due = *at <= now;
            if is_due {
                due.push(*size);
            }
            !is_due
        });
        due
    }

    /// How long until the next waiting graph height save is due.
    pub fn next_resize(&self, now: Instant) -> Option<std::time::Duration> {
        self.resizes
            .values()
            .map(|(_, at)| at.saturating_duration_since(now))
            .min()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn finish_frame(&mut self) {
        self.entries
            .retain(|_, panel| std::mem::take(&mut panel.is_shown));
    }
}

/// What the commit box shows for this panel's project (`commit-box.tsx` props).
#[derive(Default)]
pub struct Commit<'a> {
    pub message: &'a str,
    pub is_committing: bool,
    pub is_generating: bool,
}

/// What the graph pane shows for this panel's project (`git-panel.tsx` graph props and settings).
#[derive(Default)]
pub struct Graph<'a> {
    pub log: &'a [LogEntry],
    pub tags: &'a [TagInfo],
    pub commit_files: Option<Result<&'a [CommitFile], &'a AppError>>,
    pub size: f32,
    pub resizer_thickness: f32,
    pub now_unix: f64,
}

pub struct View<'a> {
    pub project: &'a ProjectId,
    pub slot: &'a ShellSlotId,
    pub status: Option<Result<&'a GitStatus, &'a AppError>>,
    pub collapsed: Collapsed,
    pub panel: Option<&'a Panel>,
    pub is_initializing: bool,
    pub remotes: &'a [GitRemote],
    pub branches: &'a [GitBranch],
    pub stashes: &'a [GitStashEntry],
    pub is_stashing: bool,
    pub is_syncing: bool,
    pub commit: Commit<'a>,
    pub graph: Graph<'a>,
    pub appearance: &'a Appearance,
    pub locale: &'a ResolvedLocale,
    pub tooltips: &'a crate::tooltips::Provider,
    pub tooltip_appearance: &'a crate::tooltips::Appearance,
}

impl View<'_> {
    pub fn text(&self, key: &str) -> String {
        presentation::message(self.locale, key, &[])
    }

    /// Widget state that lives as long as this slot's mounted panel (`git-panel.tsx` local state).
    pub fn mounted_id(&self, name: &str) -> Id {
        Id::new((name, self.slot, self.panel.map(|panel| panel.mount)))
    }

    fn icon_button(
        &self,
        ui: &mut Ui,
        (bounds, id): (Rect, Id),
        (icon, angle): (Icon, f32),
        (label, side): (&str, egui::RectAlign),
        is_enabled: bool,
        icons: &mut impl PaintGitIcon,
    ) -> AppResult<bool> {
        let response = ui.interact(
            bounds,
            id,
            if is_enabled {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        response
            .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, is_enabled, label));
        self.tooltips
            .show(&response, label, side, self.tooltip_appearance);
        if is_enabled && response.hovered() {
            ui.painter()
                .rect_filled(bounds, RADIUS_SM, self.appearance.hover);
        }
        self.paint_focus(ui, &response, bounds);
        let opacity = if is_enabled { 1.0 } else { DISABLED_OPACITY };
        icons.paint_git_icon(
            ui,
            Rect::from_center_size(bounds.center(), vec2(HEADER_ICON_SIZE, HEADER_ICON_SIZE)),
            icon,
            self.appearance.foreground.gamma_multiply(opacity),
            angle,
        )?;
        if response.has_focus() {
            ui.memory_mut(|memory| memory.set_focus_lock_filter(id, ARROWS));
        }
        Ok(is_enabled && response.clicked())
    }

    /// The browser's outline of a keyboard-focused button without a focus style of its own.
    pub(crate) fn paint_focus(&self, ui: &Ui, response: &egui::Response, bounds: Rect) {
        ui_focus::paint_outline(
            ui,
            response,
            bounds,
            RADIUS_SM,
            self.appearance.focus_border,
        );
    }

    fn selected(&self) -> &[RowKey] {
        self.panel.map_or(&[], |panel| &panel.selected)
    }

    fn row_intent(&self, section: Section, row: &StatusRow, action: RowAction) -> ShellIntent {
        let project = self.project.clone();
        ShellIntent::Git(match action {
            RowAction::OpenFile => Intent::OpenFile {
                project,
                path: row.abs_path.clone(),
            },
            RowAction::OpenChanges => Intent::OpenChanges {
                project,
                path: row.abs_path.clone(),
                staged: section == Section::Staged,
                before_path: row.orig_abs_path.clone(),
            },
            RowAction::Stage => Intent::Stage {
                project,
                paths: vec![row.path.clone()],
            },
            RowAction::Unstage => Intent::Unstage {
                project,
                paths: vec![row.path.clone()],
            },
            RowAction::Discard => Intent::RequestDiscard {
                project,
                slot: self.slot.clone(),
                paths: vec![row.path.clone()],
            },
            RowAction::CopyPath => return ShellIntent::CopyText(row.abs_path.clone()),
            RowAction::Reveal => return ShellIntent::RevealPath(row.abs_path.clone()),
        })
    }
}

impl crate::git_branch::BranchView for View<'_> {
    fn project(&self) -> &ProjectId {
        self.project
    }

    fn branches(&self) -> &[GitBranch] {
        self.branches
    }

    fn locale(&self) -> &ResolvedLocale {
        self.locale
    }

    fn appearance(&self) -> crate::git_branch::Appearance {
        let appearance = self.appearance;
        crate::git_branch::Appearance {
            panel: appearance.panel,
            foreground: appearance.foreground,
            muted: appearance.muted,
            hover: appearance.hover,
            accent: appearance.accent,
            focus_border: appearance.focus_border,
            button_hover_foreground: appearance.button_hover_foreground,
        }
    }

    fn tooltips(&self) -> &crate::tooltips::Provider {
        self.tooltips
    }

    fn tooltip_appearance(&self) -> &crate::tooltips::Appearance {
        self.tooltip_appearance
    }

    fn mounted_id(&self, name: &str) -> Id {
        self.mounted_id(name)
    }
}

pub fn show(
    ui: &mut Ui,
    view: &View<'_>,
    icons: &mut (impl PaintGitIcon + crate::git_branch::PaintBranchIcon),
    intents: &mut Vec<ShellIntent>,
) -> AppResult<()> {
    let result = match view.status {
        Some(Err(_)) => {
            not_a_repository(ui, view, intents);
            Ok(())
        }
        Some(Ok(status)) => header(ui, view, Some(status), icons, intents)
            .and_then(|()| commit_box(ui, view, &status.rows, icons, intents))
            .and_then(|()| change_list(ui, view, &status.rows, icons, intents)),
        None => header(ui, view, None, icons, intents)
            .and_then(|()| commit_box(ui, view, &[], icons, intents))
            .and_then(|()| change_list(ui, view, &[], icons, intents)),
    };
    if let Some(paths) = view.panel.and_then(|panel| panel.discard.as_deref()) {
        discard_dialog(ui.ctx(), view, paths, intents);
    }
    if view.panel.is_some_and(|panel| panel.stage_all) {
        stage_all_dialog(ui.ctx(), view, intents);
    }
    if let Some(dialog) = view.panel.and_then(Panel::tag) {
        crate::git_graph::tag_dialog(ui.ctx(), view, dialog, intents);
    }
    result
}

/// `Loader2 animate-spin`: one turn per second, repainting while it shows.
fn spinner(ui: &Ui) -> (Icon, f32) {
    ui.ctx().request_repaint();
    let turn = ui.input(|input| input.time).rem_euclid(SPIN_SECONDS) / SPIN_SECONDS;
    (Icon::Loader, turn as f32 * TAU)
}

/// The commit box under the header (`commit-box.tsx`): a three-row message input with the AI
/// button in its corner, the conflict notice, and the full-width commit button. Mod+Enter in the
/// input commits when the button could, and never inserts a line break.
fn commit_box(
    ui: &mut Ui,
    view: &View<'_>,
    rows: &[StatusRow],
    icons: &mut impl PaintGitIcon,
    intents: &mut Vec<ShellIntent>,
) -> AppResult<()> {
    let appearance = view.appearance;
    let available = ui.available_rect_before_wrap();
    let width = (available.width() - 2.0 * PADDING_X).max(0.0);
    let gate = model::commit_gate(rows);
    let reason = (gate == model::CommitGate::BlockedByConflicts).then(|| {
        let mut job = egui::text::LayoutJob::simple(
            view.text("git.commitBlockedByConflicts"),
            FontId::proportional(REASON_TEXT_SIZE),
            appearance.error,
            width,
        );
        for section in &mut job.sections {
            section.format.line_height = Some(REASON_LINE_HEIGHT);
        }
        ui.painter().layout_job(job)
    });
    let input_height = COMMIT_ROWS as f32 * COMMIT_LINE_HEIGHT
        + 2.0 * (f32::from(COMMIT_INPUT_PADDING_Y) + BORDER_WIDTH);
    let reason_height = reason
        .as_ref()
        .map_or(0.0, |galley| galley.size().y + COMMIT_GAP);
    let reason_top =
        available.top() + COMMIT_PADDING_Y + input_height + TEXTAREA_BASELINE_SPACE + COMMIT_GAP;
    let button_top = reason_top + reason_height;
    let rect = Rect::from_min_max(
        available.min,
        pos2(
            available.right(),
            button_top + BUTTON_HEIGHT + COMMIT_PADDING_Y + BORDER_WIDTH,
        ),
    );
    ui.painter().rect_filled(rect, 0.0, appearance.sidebar);
    let can_commit = !view.commit.message.trim().is_empty()
        && !view.commit.is_committing
        && gate != model::CommitGate::BlockedByConflicts;
    let request = || {
        ShellIntent::Git(Intent::RequestCommit {
            project: view.project.clone(),
            slot: view.slot.clone(),
        })
    };

    let input = Rect::from_min_size(
        pos2(rect.left() + PADDING_X, rect.top() + COMMIT_PADDING_Y),
        vec2(width, input_height),
    );
    let input_id = view.mounted_id("git-commit-message");
    let has_focus = ui.memory(|memory| memory.has_focus(input_id));
    if has_focus {
        let events = ui.input(|input| input.events.clone());
        let mut composition: Composition =
            ui.data(|data| data.get_temp(input_id)).unwrap_or_default();
        let is_composing = composition.observe(&events);
        ui.data_mut(|data| data.insert_temp(input_id, composition));
        if !is_composing
            && ui.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, Key::Enter))
            && can_commit
        {
            intents.push(request());
        }
    }
    ui.painter().rect(
        input,
        INPUT_RADIUS,
        appearance.input,
        Stroke::new(
            BORDER_WIDTH,
            if has_focus {
                appearance.focus_border
            } else {
                appearance.input_border
            },
        ),
        egui::StrokeKind::Inside,
    );
    let padding_box = input.shrink(BORDER_WIDTH);
    let mut message = view.commit.message.to_owned();
    let font = FontId::proportional(TEXT_SIZE);
    let mut layouter = |ui: &Ui, buffer: &dyn egui::TextBuffer, width: f32| {
        let mut job = egui::text::LayoutJob::simple(
            buffer.as_str().to_owned(),
            font.clone(),
            appearance.foreground,
            width,
        );
        job.keep_trailing_whitespace = true;
        for section in &mut job.sections {
            section.format.line_height = Some(COMMIT_LINE_HEIGHT);
        }
        line_text::centered(ui.fonts_mut(|fonts| fonts.layout_job(job)))
    };
    let tokens = Tokens::resolve(ui.ctx());
    let mut field = ui.new_child(egui::UiBuilder::new().max_rect(padding_box));
    let edited = crate::ui_scroll::show_default(
        &mut field,
        input_id.with("scroll"),
        crate::ui_scroll::Orientation::Vertical,
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .min_scrolled_height(padding_box.height())
            .max_height(padding_box.height())
            .content_margin(egui::Margin {
                left: COMMIT_INPUT_PADDING_LEFT,
                right: COMMIT_INPUT_PADDING_RIGHT,
                top: COMMIT_INPUT_PADDING_Y,
                bottom: COMMIT_INPUT_PADDING_Y,
            }),
        |ui| {
            let mut placeholder = egui::text::LayoutJob::simple(
                view.text("git.commitMessagePlaceholder"),
                font.clone(),
                tokens.placeholder(),
                ui.available_width(),
            );
            for section in &mut placeholder.sections {
                section.format.line_height = Some(COMMIT_LINE_HEIGHT);
            }
            let placeholder = line_text::centered(ui.painter().layout_job(placeholder));
            ui.add(
                egui::TextEdit::multiline(&mut message)
                    .id(input_id)
                    .frame(egui::Frame::NONE)
                    .margin(egui::Margin::ZERO)
                    .desired_width(f32::INFINITY)
                    .desired_rows(COMMIT_ROWS)
                    .min_size(vec2(0.0, COMMIT_ROWS as f32 * COMMIT_LINE_HEIGHT))
                    .font(font.clone())
                    .layouter(&mut layouter)
                    .hint_text(placeholder),
            )
        },
    )
    .inner;
    if edited.changed() {
        intents.push(ShellIntent::Git(Intent::SetCommitMessage {
            project: view.project.clone(),
            slot: view.slot.clone(),
            message,
        }));
    }

    let can_generate = !model::build_sections(rows, 0, 0, view.collapsed).shows_no_changes;
    let generate_label = view.text(if view.commit.is_generating {
        "git.generatingCommitMessage"
    } else if can_generate {
        "git.generateCommitMessage"
    } else {
        "git.noChangesForCommitMessage"
    });
    let glyph = if view.commit.is_generating {
        spinner(ui)
    } else {
        (Icon::Sparkles, 0.0)
    };
    if view.icon_button(
        ui,
        (
            Rect::from_min_size(
                pos2(
                    input.right() - AI_BUTTON_INSET - HEADER_BUTTON_SIZE,
                    input.top() + AI_BUTTON_INSET,
                ),
                vec2(HEADER_BUTTON_SIZE, HEADER_BUTTON_SIZE),
            ),
            view.mounted_id("git-generate-commit-message"),
        ),
        glyph,
        (&generate_label, egui::RectAlign::LEFT),
        view.commit.is_generating || can_generate,
        icons,
    )? {
        intents.push(ShellIntent::Git(Intent::GenerateCommitMessage {
            project: view.project.clone(),
            slot: view.slot.clone(),
        }));
    }

    if let Some(galley) = reason {
        line_text::paint(
            ui.painter(),
            pos2(input.left(), reason_top),
            galley,
            appearance.error,
        );
    }
    let button = Rect::from_min_size(pos2(input.left(), button_top), vec2(width, BUTTON_HEIGHT));
    let label = view.text(if view.commit.is_committing {
        "git.committing"
    } else {
        "git.commit"
    });
    let spec = Spec::new(&label, Variant::Default, Size::Sm)
        .width(Some(width))
        .backdrop(appearance.sidebar)
        .enabled(can_commit);
    if button_at(ui, button, view.mounted_id("git-commit"), &label, spec).clicked() {
        intents.push(request());
    }

    let border = rect.bottom() - BORDER_WIDTH / 2.0;
    ui.painter().line_segment(
        [pos2(rect.left(), border), pos2(rect.right(), border)],
        Stroke::new(BORDER_WIDTH, appearance.border),
    );
    ui.advance_cursor_after_rect(rect);
    Ok(())
}

/// The stage-all confirmation (`git-panel.tsx` `AlertDialog`) shown when committing with nothing
/// staged.
fn stage_all_dialog(context: &egui::Context, view: &View<'_>, intents: &mut Vec<ShellIntent>) {
    if let Some(confirmed) = confirmation(
        context,
        Id::new((STAGE_ALL_ID, view.slot)),
        view,
        (
            view.text("git.stageAllTitle"),
            view.text("git.stageAllDescription"),
        ),
        (view.text("git.commit"), false),
    ) {
        intents.push(ShellIntent::Git(Intent::ResolveStageAll {
            project: view.project.clone(),
            slot: view.slot.clone(),
            confirmed,
        }));
    }
}

fn not_a_repository(ui: &mut Ui, view: &View<'_>, intents: &mut Vec<ShellIntent>) {
    let appearance = view.appearance;
    let rect = ui.available_rect_before_wrap();
    ui.painter().rect_filled(rect, 0.0, appearance.panel);
    let message = crate::centered_stack::galley(
        ui,
        egui::RichText::new(view.text("git.notARepository"))
            .size(NOTICE_TEXT_SIZE)
            .line_height(Some(NOTICE_LINE_HEIGHT))
            .color(appearance.muted),
        (rect.width() - 2.0 * NOTICE_PADDING).max(0.0),
    );
    let message_height = message.size().y;
    let top = rect.center().y - (message_height + NOTICE_GAP + BUTTON_HEIGHT) / 2.0;
    line_text::paint(
        ui.painter(),
        pos2(rect.center().x, top),
        message,
        appearance.muted,
    );
    let row = Rect::from_min_size(
        pos2(rect.left(), top + message_height + NOTICE_GAP),
        vec2(rect.width(), BUTTON_HEIGHT),
    );
    let label = view.text("git.initRepository");
    let spec = Spec::new(&label, Variant::Outline, Size::Sm)
        .enabled(!view.is_initializing)
        .color(Some(appearance.muted));
    let id = ui.id().with(("git-init", view.slot));
    if button_at(ui, row, id, &label, spec).clicked() {
        intents.push(ShellIntent::Git(Intent::Init(view.project.clone())));
    }
    ui.advance_cursor_after_rect(rect);
}

fn button_at(ui: &mut Ui, row: Rect, id: Id, label: &str, spec: Spec<'_>) -> egui::Response {
    let tokens = Tokens::resolve(ui.ctx());
    let layout = egui::Layout::top_down(egui::Align::Center);
    let mut row = ui.new_child(egui::UiBuilder::new().max_rect(row).layout(layout));
    ui_button::show_with_id(&mut row, id, label, spec, &tokens)
}

/// The panel's top bar (`git-panel.tsx` header): branch switcher, ahead/behind counts, then the
/// stash and sync buttons pushed right and the first remote's name. Only the switcher shrinks.
fn header(
    ui: &mut Ui,
    view: &View<'_>,
    status: Option<&GitStatus>,
    icons: &mut (impl PaintGitIcon + crate::git_branch::PaintBranchIcon),
    intents: &mut Vec<ShellIntent>,
) -> AppResult<()> {
    let appearance = view.appearance;
    let available = ui.available_rect_before_wrap();
    let rect = Rect::from_min_size(available.min, vec2(available.width(), HEADER_HEIGHT));
    ui.painter().rect_filled(rect, 0.0, appearance.sidebar);
    let center = rect.top() + (HEADER_HEIGHT - BORDER_WIDTH) / 2.0;
    let has_remote = status.is_some_and(|status| status.has_remote);
    let remote = view.remotes.first().map(|remote| {
        Line::fixed(
            ui,
            remote.name.clone(),
            FontId::proportional(REMOTE_TEXT_SIZE),
            appearance.muted,
        )
    });
    let counts: Vec<_> = status
        .filter(|_| has_remote)
        .map(|status| {
            [
                (Icon::ArrowUp, status.ahead),
                (Icon::ArrowDown, status.behind),
            ]
        })
        .into_iter()
        .flatten()
        .filter(|(_, count)| *count > 0)
        .map(|(icon, count)| {
            let text = Line::fixed(
                ui,
                count.to_string(),
                FontId::proportional(TEXT_SIZE),
                appearance.foreground,
            );
            (icon, text)
        })
        .collect();
    let mut right = rect.right() - PADDING_X;
    let remote_left = remote.as_ref().map(|name| {
        right -= name.width;
        let left = right;
        right -= REMOTE_MARGIN + GAP;
        left
    });
    let sync = has_remote.then(|| {
        right -= HEADER_BUTTON_SIZE;
        let left = right;
        right -= GAP;
        left
    });
    right -= HEADER_BUTTON_SIZE;
    let stash = right;
    let button = |left: f32| {
        Rect::from_min_size(
            pos2(left, center - HEADER_BUTTON_SIZE / 2.0),
            vec2(HEADER_BUTTON_SIZE, HEADER_BUTTON_SIZE),
        )
    };
    let counts_width: f32 = counts
        .iter()
        .map(|(_, text)| COUNT_ICON_SIZE + COUNT_GAP + text.width + GAP)
        .sum();
    let mut left = rect.left() + PADDING_X;
    let branch = status.and_then(|status| status.branch.as_deref());
    let switcher_width = crate::git_branch::trigger_width(ui, view, branch)
        .min((stash - GAP - counts_width - left).max(0.0));
    crate::git_branch::show(
        ui,
        Rect::from_min_size(
            pos2(left, center - crate::git_branch::TRIGGER_HEIGHT / 2.0),
            vec2(switcher_width, crate::git_branch::TRIGGER_HEIGHT),
        ),
        view,
        branch,
        icons,
        intents,
    )?;
    left += switcher_width + GAP;
    for (icon, text) in counts {
        icons.paint_git_icon(
            ui,
            Rect::from_min_size(
                pos2(left, center - COUNT_ICON_SIZE / 2.0),
                vec2(COUNT_ICON_SIZE, COUNT_ICON_SIZE),
            ),
            icon,
            appearance.foreground,
            0.0,
        )?;
        left += COUNT_ICON_SIZE + COUNT_GAP;
        let width = text.width;
        text.paint(ui, left, center, appearance.foreground);
        left += width + GAP;
    }
    let can_stash = status.is_some_and(|status| !status.rows.is_empty());
    if view.icon_button(
        ui,
        (button(stash), view.mounted_id("git-stash-push")),
        (Icon::Archive, 0.0),
        (&view.text("git.stashPush"), egui::RectAlign::BOTTOM),
        can_stash,
        icons,
    )? {
        intents.push(ShellIntent::Git(Intent::StashPush(view.project.clone())));
    }
    if let Some(sync) = sync {
        let glyph = if view.is_syncing {
            spinner(ui)
        } else {
            (Icon::RefreshCw, 0.0)
        };
        if view.icon_button(
            ui,
            (button(sync), view.mounted_id("git-sync")),
            glyph,
            (&view.text("git.sync"), egui::RectAlign::BOTTOM),
            !view.is_syncing,
            icons,
        )? {
            intents.push(ShellIntent::Git(Intent::Sync(view.project.clone())));
        }
    }
    if let (Some(name), Some(left)) = (remote, remote_left) {
        name.paint(ui, left, center, appearance.muted);
    }
    let border = rect.bottom() - BORDER_WIDTH / 2.0;
    ui.painter().line_segment(
        [pos2(rect.left(), border), pos2(rect.right(), border)],
        Stroke::new(BORDER_WIDTH, appearance.border),
    );
    ui.spacing_mut().item_spacing.y = 0.0;
    ui.advance_cursor_after_rect(rect);
    Ok(())
}

fn change_list(
    ui: &mut Ui,
    view: &View<'_>,
    rows: &[taide_model::git::StatusRow],
    icons: &mut impl PaintGitIcon,
    intents: &mut Vec<ShellIntent>,
) -> AppResult<()> {
    let appearance = view.appearance;
    let area = ui.available_rect_before_wrap();
    let sections = model::build_sections(
        rows,
        view.stashes.len(),
        view.graph.log.len(),
        view.collapsed,
    );
    let graph = sections.state(Section::Graph);
    let separator_id = view.mounted_id(GRAPH_SEPARATOR_ID);
    let graph_layout = graph
        .is_visible
        .then(|| graph_layout(ui, view, area, separator_id, graph.is_collapsed));
    let rect = graph_layout.map_or(area, |layout| {
        Rect::from_min_max(area.min, pos2(area.right(), layout.separator.top()))
    });
    ui.painter().rect_filled(rect, 0.0, appearance.sidebar);
    let items = model::list_rows(&sections);
    let keys: Vec<_> = items
        .iter()
        .map(|item| model::row_key(&sections, *item))
        .collect();
    let id = Id::new((LIST_ID, view.slot));
    let ids = items
        .iter()
        .zip(&keys)
        .map(|(item, key)| match item {
            ListRow::Header(section) => id.with(("header", *section)),
            ListRow::Row(..) => id.with(("row", key)),
        })
        .collect();
    let stash = sections.state(Section::Stashes);
    let list = List {
        view,
        sections: &sections,
        items,
        keys,
        ids,
        id,
        stash_header: stash
            .is_visible
            .then(|| id.with(("header", Section::Stashes))),
        graph_header: graph
            .is_visible
            .then(|| id.with(("header", Section::Graph))),
    };
    let scroll_to = list.rove(ui, intents);
    let headers = model::header_indexes(&list.items);
    let mut opened_menu = None;
    ui.spacing_mut().item_spacing.y = 0.0;
    let mut changes = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    let changes_id = changes.unique_id();
    let count = list.items.len();
    let list_height = count as f32 * ROW_HEIGHT;
    let notice_height = if sections.shows_no_changes {
        NO_CHANGES_HEIGHT
    } else {
        0.0
    };
    let stash_rows = if stash.is_collapsed {
        &[][..]
    } else {
        view.stashes
    };
    let stash_height = if stash.is_visible {
        ROW_HEIGHT + stash_rows.len() as f32 * STASH_ROW_HEIGHT
    } else {
        0.0
    };
    let subpixel = rect.top() - rect.top().round_to_pixels(changes.pixels_per_point());
    crate::ui_scroll::show_viewport(
        &mut changes,
        ("git-changes", view.slot),
        crate::ui_scroll::Orientation::Vertical,
        egui::ScrollArea::vertical().auto_shrink([false, false]),
        |ui, viewport| -> AppResult<()> {
            ui.set_height(list_height + notice_height + stash_height);
            let x = ui.max_rect().x_range();
            let top = ui.max_rect().top() + subpixel;
            let natural = |index: usize| top + index as f32 * ROW_HEIGHT;
            let at = |y: f32| Rect::from_x_y_ranges(x, y..=y + ROW_HEIGHT);
            let first = ((viewport.min.y / ROW_HEIGHT).floor().max(0.0) as usize).min(count);
            let end = ((viewport.max.y / ROW_HEIGHT).ceil().max(0.0) as usize + 1).min(count);
            let range = first..end.max(first);
            let stash_top = top + list_height + notice_height;
            let clip = ui.clip_rect();
            let pinned_stash = at(stash_top
                .max(rect.top())
                .min(stash_top + stash_height - ROW_HEIGHT));
            if let Some(target) = scroll_to {
                let target = if target < count {
                    Rect::from_x_y_ranges(
                        x,
                        natural(target) - STICKY_PADDING..=natural(target) + ROW_HEIGHT,
                    )
                } else {
                    pinned_stash
                };
                ui.scroll_to_rect(target, None);
            }
            let sticky = model::sticky_header_index(&headers, range.start)
                .filter(|_| !range.is_empty())
                .map(|index| {
                    let y = natural(index)
                        .max(rect.top())
                        .min(top + list_height - ROW_HEIGHT);
                    (index, at(y))
                });
            let is_sticky =
                |index: usize| sticky.is_some_and(|(sticky_index, _)| sticky_index == index);
            let is_row = |index: &usize| matches!(list.items[*index], ListRow::Row(..));
            if let Some((_, pinned)) = sticky {
                ui.set_clip_rect(clip.with_min_y(pinned.bottom()));
            }
            for index in range.clone().filter(is_row) {
                list.item(
                    ui,
                    index,
                    at(natural(index)),
                    icons,
                    intents,
                    &mut opened_menu,
                )?;
            }
            if let Some((index, pinned)) = sticky {
                let covered_from = headers
                    .iter()
                    .find(|header| **header > index)
                    .map_or(clip.bottom(), |next| natural(*next).min(clip.bottom()));
                ui.set_clip_rect(clip.with_max_y(covered_from));
                list.item(ui, index, pinned, icons, intents, &mut opened_menu)?;
            }
            ui.set_clip_rect(clip);
            for index in range.filter(|index| !is_row(index) && !is_sticky(*index)) {
                list.item(
                    ui,
                    index,
                    at(natural(index)),
                    icons,
                    intents,
                    &mut opened_menu,
                )?;
            }
            if sections.shows_no_changes {
                Line::fixed(
                    ui,
                    view.text("git.noChanges"),
                    FontId::proportional(TEXT_SIZE),
                    appearance.muted,
                )
                .paint(
                    ui,
                    x.min + PADDING_X,
                    top + EMPTY_PADDING_Y + line_box_height(TEXT_SIZE) / 2.0,
                    appearance.muted,
                );
            }
            if let Some(stash_id) = list.stash_header {
                list.take_pending_focus(ui, stash_id);
                list.header(ui, pinned_stash, stash_id, Section::Stashes, icons, intents)?;
                ui.set_clip_rect(clip.with_min_y(pinned_stash.bottom()));
                for (row, entry) in stash_rows.iter().enumerate() {
                    let row_top = stash_top + ROW_HEIGHT + row as f32 * STASH_ROW_HEIGHT;
                    list.stash_row(
                        ui,
                        Rect::from_x_y_ranges(
                            x.min + ROW_INDENT..=x.max,
                            row_top..=row_top + STASH_ROW_HEIGHT,
                        ),
                        entry,
                        icons,
                        intents,
                    )?;
                }
                ui.set_clip_rect(clip);
            }
            Ok(())
        },
    )
    .inner?;
    list.menu(ui, opened_menu, intents);
    if let (Some(layout), Some(header)) = (graph_layout, list.graph_header) {
        list.take_pending_focus(ui, header);
        list.header(ui, layout.header, header, Section::Graph, icons, intents)?;
        if let Some(body) = layout.body {
            crate::git_graph::show_pane(ui, body, view, icons, intents)?;
        }
        graph_separator(ui, view, area, layout, (separator_id, changes_id), intents);
    }
    ui.advance_cursor_after_rect(area);
    Ok(())
}

const GRAPH_COLLAPSED_HEIGHT: f32 = ROW_HEIGHT;

/// The graph pane's place below the change pane (`git-panel.tsx` vertical `Group`): its height, never
/// under the minimum unless collapsed to its header, never over the panel.
#[derive(Clone, Copy, Debug)]
struct GraphLayout {
    separator: Rect,
    header: Rect,
    body: Option<Rect>,
    height: f32,
    settled: f32,
}

/// `react-resizable-panels` collapsible clamping: below the minimum a size snaps to the collapsed
/// header once it is under halfway between the two, otherwise to the minimum.
fn snap_graph_height(height: f32, max: f32) -> f32 {
    let snapped = if height >= GRAPH_MIN_HEIGHT {
        height
    } else if height < (GRAPH_COLLAPSED_HEIGHT + GRAPH_MIN_HEIGHT) / 2.0 {
        GRAPH_COLLAPSED_HEIGHT
    } else {
        GRAPH_MIN_HEIGHT
    };
    snapped.min(max)
}

fn keyboard_graph_height(height: f32, delta: f32, max: f32) -> f32 {
    let span = GRAPH_MIN_HEIGHT - GRAPH_COLLAPSED_HEIGHT;
    let delta = if height <= GRAPH_COLLAPSED_HEIGHT && delta > 0.0 {
        delta.max(span)
    } else if height > GRAPH_COLLAPSED_HEIGHT && height <= GRAPH_MIN_HEIGHT && delta < 0.0 {
        delta.min(-span)
    } else {
        delta
    };
    snap_graph_height(height + delta, max)
}

#[derive(Clone, Copy)]
struct GraphShare {
    resizes: u64,
    share: f32,
}

fn settled_graph_height(ui: &Ui, view: &View<'_>, max: f32) -> f32 {
    let clamped = |height: f32| height.max(GRAPH_MIN_HEIGHT).min(max);
    let id = view.mounted_id(GRAPH_SHARE_ID);
    let resizes = view.panel.map_or(0, |panel| panel.graph_resizes);
    if let Some(known) = ui
        .data(|data| data.get_temp::<GraphShare>(id))
        .filter(|known| known.resizes == resizes)
    {
        return clamped(known.share * max);
    }
    let height = clamped(
        view.panel
            .and_then(|panel| panel.graph_height)
            .unwrap_or(view.graph.size),
    );
    if max > 0.0 {
        ui.data_mut(|data| {
            data.insert_temp(
                id,
                GraphShare {
                    resizes,
                    share: height / max,
                },
            );
        });
    }
    height
}

fn graph_layout(
    ui: &Ui,
    view: &View<'_>,
    area: Rect,
    separator_id: Id,
    is_collapsed: bool,
) -> GraphLayout {
    let thickness = view.graph.resizer_thickness;
    let max = (area.height() - thickness).max(0.0);
    let settled = if is_collapsed {
        GRAPH_COLLAPSED_HEIGHT.min(max)
    } else {
        settled_graph_height(ui, view, max)
    };
    let height = ui
        .data(|data| data.get_temp::<f32>(separator_id))
        .map_or(settled, |dragged| snap_graph_height(dragged, max));
    let top = area.bottom() - height;
    let header = Rect::from_x_y_ranges(area.x_range(), top..=top + ROW_HEIGHT);
    let body = (!is_collapsed && height > ROW_HEIGHT)
        .then(|| Rect::from_x_y_ranges(area.x_range(), header.bottom()..=area.bottom()));
    GraphLayout {
        separator: Rect::from_x_y_ranges(area.x_range(), top - thickness..=top),
        header,
        body,
        height,
        settled,
    }
}

/// The separator between the two panes (`PaneSeparator`): app border, focus border while the
/// pointer is on the painted line or dragging, an 8px drag target. Pressing it takes the focus, and
/// the arrow keys, Home and End then resize the pane. A release or a key that changed the height
/// reports the new height, or the collapse.
fn graph_separator(
    ui: &Ui,
    view: &View<'_>,
    area: Rect,
    layout: GraphLayout,
    (id, changes): (Id, Id),
    intents: &mut Vec<ShellIntent>,
) {
    let response = ui
        .interact(
            Rect::from_center_size(
                layout.separator.center(),
                vec2(
                    area.width(),
                    crate::split::RESIZE_HIT_SIZE.max(layout.separator.height()),
                ),
            ),
            id,
            Sense::drag(),
        )
        .on_hover_cursor(crate::split::divider_cursor(
            taide_model::layout::SplitDir::Vertical,
        ));
    response.widget_info(|| egui::WidgetInfo::new(egui::WidgetType::ResizeHandle));
    if response.drag_started_by(egui::PointerButton::Primary) {
        response.request_focus();
    }
    let max = (area.height() - layout.separator.height()).max(0.0);
    let dragged = ui.data(|data| data.get_temp::<f32>(id));
    let color = if crate::split::is_divider_ring(&response, layout.separator) {
        view.appearance.focus_border
    } else {
        view.appearance.border
    };
    ui.painter().rect_filled(layout.separator, 0.0, color);
    if response.dragged() {
        let height = dragged.unwrap_or(layout.height) - response.drag_delta().y;
        ui.data_mut(|data| data.insert_temp(id, height));
        ui.ctx().request_repaint();
    }
    let mut height = layout.settled;
    if response.drag_stopped() {
        ui.data_mut(|data| data.remove::<f32>(id));
        height = snap_graph_height(
            dragged.unwrap_or(layout.height) - response.drag_delta().y,
            max,
        );
    }
    if response.has_focus() {
        ui.memory_mut(|memory| memory.set_focus_lock_filter(id, ARROWS));
        let step = max * GRAPH_KEYBOARD_STEP;
        ui.input_mut(|input| {
            for (key, delta) in [
                (Key::ArrowUp, step),
                (Key::ArrowDown, -step),
                (Key::Home, max),
                (Key::End, -max),
            ] {
                if input.consume_key(egui::Modifiers::NONE, key) {
                    height = keyboard_graph_height(height, delta, max);
                }
            }
            for key in [Key::Enter, Key::ArrowLeft, Key::ArrowRight] {
                input.consume_key(egui::Modifiers::NONE, key);
            }
            input.events.retain(|event| {
                !matches!(
                    event,
                    egui::Event::Key {
                        key: Key::F6,
                        pressed: true,
                        ..
                    }
                )
            });
        });
    }
    ui.ctx().accesskit_node_builder(id, |node| {
        node.set_controls(vec![changes.accesskit_id()]);
        node.set_orientation(egui::accesskit::Orientation::Horizontal);
        if max > 0.0 {
            let changes_percent =
                |graph: f32| f64::from((1.0 - graph / max) * crate::split::PERCENT_TOTAL);
            node.set_numeric_value(changes_percent(layout.height));
            node.set_min_numeric_value(0.0);
            node.set_max_numeric_value(changes_percent(GRAPH_COLLAPSED_HEIGHT.min(max)));
        }
    });
    if height != layout.settled {
        intents.push(ShellIntent::Git(Intent::ResizeGraph {
            project: view.project.clone(),
            slot: view.slot.clone(),
            height: (height > GRAPH_COLLAPSED_HEIGHT).then_some(height),
        }));
    }
}

/// The change pane's flattened list for one frame: items, their row keys and stable widget ids
/// (`git-panel.tsx` single virtualized list).
struct List<'a, 'v> {
    view: &'a View<'v>,
    sections: &'a model::Sections<'a>,
    items: Vec<ListRow>,
    keys: Vec<Option<RowKey>>,
    ids: Vec<Id>,
    id: Id,
    stash_header: Option<Id>,
    graph_header: Option<Id>,
}

impl List<'_, '_> {
    fn toggle(&self, section: Section) -> ShellIntent {
        ShellIntent::Git(Intent::ToggleSection {
            project: self.view.project.clone(),
            slot: self.view.slot.clone(),
            section,
        })
    }

    fn select(&self, selected: Vec<RowKey>, anchor: RowKey) -> ShellIntent {
        ShellIntent::Git(Intent::Select {
            project: self.view.project.clone(),
            slot: self.view.slot.clone(),
            selected,
            anchor: Some(anchor),
        })
    }

    fn pending_focus(&self) -> Id {
        self.id.with(PENDING_FOCUS)
    }

    /// The roving focus stops in order: the list items, then the stash header when it is drawn
    /// (`git-panel.tsx` `stashesRovingIndex`).
    fn stops(&self) -> impl Iterator<Item = Id> + '_ {
        self.ids.iter().copied().chain(self.stash_header)
    }

    fn take_pending_focus(&self, ui: &Ui, id: Id) {
        if ui.data(|data| data.get_temp::<Id>(self.pending_focus())) == Some(id) {
            ui.data_mut(|data| data.remove::<Id>(self.pending_focus()));
            ui.memory_mut(|memory| memory.request_focus_with_filter(id, ARROWS));
        }
    }

    /// Arrow keys on a focused header or row (`handleSectionsKeyDown`, `handleGraphPaneKeyDown`,
    /// `GitSectionHeader`): ↑/↓ move along the stops, the graph pane's header after the scrolled
    /// ones, and return the scrolled stop to bring into view; ←/→ collapse or expand a header.
    fn rove(&self, ui: &mut Ui, intents: &mut Vec<ShellIntent>) -> Option<usize> {
        let focused = ui.memory(|memory| memory.focused())?;
        let origin = if Some(focused) == self.graph_header {
            model::FocusTarget::Graph
        } else {
            model::FocusTarget::Item(self.stops().position(|id| id == focused)?)
        };
        ui.memory_mut(|memory| memory.set_focus_lock_filter(focused, ARROWS));
        let pressed = |key| ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, key));
        let direction = if pressed(Key::ArrowDown) {
            model::Direction::Down
        } else if pressed(Key::ArrowUp) {
            model::Direction::Up
        } else {
            let header = match origin {
                model::FocusTarget::Graph => Some(Section::Graph),
                model::FocusTarget::Item(index) => match self.items.get(index) {
                    Some(ListRow::Header(section)) => Some(*section),
                    Some(ListRow::Row(..)) => None,
                    None => Some(Section::Stashes),
                },
            };
            if let Some(section) = header {
                let toggle_key = if self.sections.state(section).is_collapsed {
                    Key::ArrowRight
                } else {
                    Key::ArrowLeft
                };
                if pressed(toggle_key) {
                    intents.push(self.toggle(section));
                }
            }
            return None;
        };
        let target = model::focus_target(
            direction,
            Some(origin),
            self.stops().count(),
            self.graph_header.is_some(),
        )?;
        let (target_id, scroll_to) = match target {
            model::FocusTarget::Item(target) => (self.stops().nth(target)?, Some(target)),
            model::FocusTarget::Graph => (self.graph_header?, None),
        };
        ui.data_mut(|data| data.insert_temp(self.pending_focus(), target_id));
        scroll_to
    }

    fn item(
        &self,
        ui: &mut Ui,
        index: usize,
        rect: Rect,
        icons: &mut impl PaintGitIcon,
        intents: &mut Vec<ShellIntent>,
        opened_menu: &mut Option<RowKey>,
    ) -> AppResult<()> {
        let id = self.ids[index];
        self.take_pending_focus(ui, id);
        match self.items[index] {
            ListRow::Row(..) => self.change_row(ui, rect, index, icons, intents, opened_menu),
            ListRow::Header(section) => self.header(ui, rect, id, section, icons, intents),
        }
    }

    /// The one row menu the whole list shares, kept by path so a status refresh that drops the
    /// row closes it (`git-panel.tsx` `contextMenuTarget`).
    fn menu(&self, ui: &Ui, opened: Option<RowKey>, intents: &mut Vec<ShellIntent>) {
        let is_opening = opened.is_some();
        let Some(target) = opened.or_else(|| self.view.panel.and_then(|panel| panel.menu.clone()))
        else {
            return;
        };
        let Some(change) = self
            .sections
            .rows(target.section)
            .iter()
            .find(|change| change.row.path == target.path)
        else {
            return;
        };
        let popup = egui::Popup::new(
            self.id.with(("menu", &target)),
            ui.ctx().clone(),
            egui::PopupAnchor::PointerFixed,
            ui.layer_id(),
        )
        .kind(egui::PopupKind::Menu)
        .layout(egui::Layout::top_down_justified(egui::Align::Min))
        .open_memory(is_opening.then_some(egui::SetOpenCommand::Bool(true)));
        let tokens = crate::ui_tokens::Tokens::resolve(ui.ctx());
        let popup = ui_menu::popup(ui_menu::place_context(popup), &tokens);
        ui_menu::show_context(popup, is_opening, |ui| {
            ui_menu::content(ui, |ui, entries| {
                for entry in model::row_menu(target.section) {
                    let Some(action) = *entry else {
                        ui_menu::separator(ui);
                        continue;
                    };
                    let text = self.view.text(action.label());
                    let item = ui_menu::Item::new(&text);
                    let item = if action == RowAction::Discard {
                        item.destructive()
                    } else {
                        item
                    };
                    if entries.item(ui, item).clicked() {
                        intents.push(self.view.row_intent(target.section, change.row, action));
                    }
                }
            })
        });
    }
}

/// A confirmation dialog (`AlertDialog`): focus starts and stays on Cancel until the user moves
/// it, Escape cancels and an outside click is ignored. Answers once the user decides.
fn confirmation(
    context: &egui::Context,
    id: Id,
    view: &View<'_>,
    (title, description): (String, String),
    (confirm, is_destructive): (String, bool),
) -> Option<bool> {
    let variant = if is_destructive {
        ui_dialog::Variant::Destructive
    } else {
        ui_dialog::Variant::Default
    };
    let cancel = view.text("common.cancel");
    let shown = ui_dialog::alert_retained(
        context,
        id,
        &ui_dialog::Alert {
            title: &title,
            description: &description,
            cancel: &cancel,
            actions: &[(confirm.as_str(), variant)],
            size: ui_dialog::Size::Default,
        },
        &crate::ui_tokens::Tokens::resolve(context),
        true,
    );
    shown
        .choice
        .map(|choice| matches!(choice, ui_dialog::AlertChoice::Action(_)))
}

/// The discard confirmation (`git-panel.tsx` `AlertDialog`).
fn discard_dialog(
    context: &egui::Context,
    view: &View<'_>,
    paths: &[String],
    intents: &mut Vec<ShellIntent>,
) {
    if let Some(confirmed) = confirmation(
        context,
        Id::new((DISCARD_ID, view.slot)),
        view,
        (
            view.text("git.discardTitle"),
            model::discard_description(view.locale, paths),
        ),
        (view.text("git.discardConfirm"), true),
    ) {
        intents.push(ShellIntent::Git(Intent::ResolveDiscard {
            project: view.project.clone(),
            slot: view.slot.clone(),
            confirmed,
        }));
    }
}

fn line_box_height(size: f32) -> f32 {
    2.0 * (size * LINE_HEIGHT_RATIO / 2.0).ceil()
}

/// One text of an `items-center` flex row and the width the row gives it.
pub(crate) struct Line {
    galley: Arc<egui::Galley>,
    pub(crate) width: f32,
    is_cut: bool,
}

impl Line {
    /// A `shrink-0` text at its natural width.
    pub(crate) fn fixed(ui: &Ui, text: String, font: FontId, color: Color32) -> Self {
        Self::laid_out(ui, text, egui::TextFormat::simple(font, color), None)
    }

    /// A `truncate` text the row leaves `available` for: at its natural width, or over all of
    /// `available` ending in an ellipsis. WebKit cuts the text instead where the ellipsis itself does
    /// not fit, so a text without any room shows nothing.
    pub(crate) fn truncated(
        ui: &Ui,
        text: String,
        font: FontId,
        color: Color32,
        available: f32,
    ) -> Self {
        Self::laid_out(
            ui,
            text,
            egui::TextFormat::simple(font, color),
            Some(available),
        )
    }

    fn laid_out(
        ui: &Ui,
        text: String,
        mut format: egui::TextFormat,
        available: Option<f32>,
    ) -> Self {
        format.line_height = Some(line_box_height(format.font_id.size));
        let layout = |text: String, max_width: f32| {
            let mut job = egui::text::LayoutJob::single_section(text, format.clone());
            job.wrap = egui::text::TextWrapping {
                max_width,
                max_rows: 1,
                break_anywhere: true,
                overflow_character: Some(ELLIPSIS),
            };
            ui.painter().layout_job(job)
        };
        let natural = layout(text.clone(), f32::INFINITY);
        let width = natural.size().x + format.extra_letter_spacing;
        let Some(available) = available
            .map(|available| available.max(0.0))
            .filter(|available| available + FIT_TOLERANCE < width)
        else {
            return Self {
                galley: natural,
                width,
                is_cut: false,
            };
        };
        let is_cut = available < layout(ELLIPSIS.into(), f32::INFINITY).size().x;
        Self {
            galley: if is_cut {
                natural
            } else {
                layout(text, available)
            },
            width: available,
            is_cut,
        }
    }

    /// Paints the text from `left` in the vertical middle of the row at `center`.
    pub(crate) fn paint(self, ui: &Ui, left: f32, center: f32, color: Color32) {
        if self.width <= 0.0 {
            return;
        }
        let position = pos2(left, center - self.galley.size().y / 2.0);
        if !self.is_cut {
            line_text::paint(ui.painter(), position, self.galley, color);
            return;
        }
        let clip = ui.clip_rect();
        let cut = Rect::from_x_y_ranges(left..=left + self.width, clip.y_range());
        line_text::paint(
            &ui.painter().with_clip_rect(cut.intersect(clip)),
            position,
            self.galley,
            color,
        );
    }

    /// Paints the text in the middle of a `justify-center` box around `center`.
    pub(crate) fn paint_centered(self, ui: &Ui, center: egui::Pos2, color: Color32) {
        let left = center.x - self.width / 2.0;
        self.paint(ui, left, center.y, color);
    }
}

pub(crate) fn heading(ui: &Ui, text: &str, color: Color32, available: f32) -> Line {
    Line::laid_out(
        ui,
        text.to_uppercase(),
        egui::TextFormat {
            extra_letter_spacing: HEADER_TEXT_SIZE * HEADER_TRACKING_EM,
            ..egui::TextFormat::simple(
                FontId::new(HEADER_TEXT_SIZE, crate::font_families::semibold(ui)),
                color,
            )
        },
        Some(available),
    )
}

/// `GitSectionCountBadge`: the pill from `left` around the row's `center`, measured first so a title
/// before it can shrink.
pub(crate) struct CountBadge {
    count: Line,
    pub(crate) width: f32,
}

impl CountBadge {
    pub(crate) fn new(ui: &Ui, count: usize, color: Color32) -> Self {
        let count = Line::fixed(
            ui,
            count.to_string(),
            FontId::proportional(BADGE_TEXT_SIZE),
            color,
        );
        Self {
            width: (count.width + 2.0 * BADGE_PADDING_X).max(BADGE_HEIGHT),
            count,
        }
    }

    pub(crate) fn paint(self, ui: &Ui, left: f32, center: f32, appearance: &Appearance) {
        let badge = Rect::from_min_size(
            pos2(left, center - BADGE_HEIGHT / 2.0),
            vec2(self.width, BADGE_HEIGHT),
        );
        ui.painter()
            .rect_filled(badge, BADGE_HEIGHT / 2.0, appearance.badge);
        self.count
            .paint_centered(ui, badge.center(), appearance.header);
    }
}

fn header_action(section: Section) -> Option<(Icon, &'static str)> {
    match section {
        Section::Staged => Some((Icon::Minus, "git.unstageAll")),
        Section::Changes => Some((Icon::Plus, "git.stageAll")),
        Section::Merge | Section::Stashes | Section::Graph => None,
    }
}

impl List<'_, '_> {
    fn header(
        &self,
        ui: &mut Ui,
        rect: Rect,
        id: Id,
        section: Section,
        icons: &mut impl PaintGitIcon,
        intents: &mut Vec<ShellIntent>,
    ) -> AppResult<()> {
        let view = self.view;
        let center = rect.top() + (rect.height() + BORDER_WIDTH) / 2.0;
        let action_id = id.with("group-action");
        let is_focus_within =
            ui.memory(|memory| memory.has_focus(id) || memory.has_focus(action_id));
        let response = ui.interact(rect, id, Sense::click());
        let action = header_action(section)
            .filter(|_| is_focus_within || ui.rect_contains_pointer(rect))
            .map(|(icon, key)| {
                let button = Rect::from_min_size(
                    pos2(
                        rect.right() - PADDING_X - ACTION_SIZE,
                        center - ACTION_SIZE / 2.0,
                    ),
                    vec2(ACTION_SIZE, ACTION_SIZE),
                );
                (icon, key, button)
            });
        let trailing = action.map_or(0.0, |_| ACTION_SIZE + GAP);
        let appearance = view.appearance;
        let state = self.sections.state(section);
        let title = view.text(model::section_title(section));
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &title));
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_expanded(!state.is_collapsed);
        });
        let background = if ui.rect_contains_pointer(rect) {
            appearance.hover
        } else if is_focus_within {
            appearance.focused
        } else {
            appearance.sidebar
        };
        ui.painter().rect_filled(rect, 0.0, background);
        ui.painter().hline(
            rect.x_range(),
            rect.top() + BORDER_WIDTH / 2.0,
            Stroke::new(BORDER_WIDTH, appearance.border),
        );
        let chevron = Rect::from_center_size(
            pos2(rect.left() + PADDING_X + CHEVRON_SIZE / 2.0, center),
            vec2(CHEVRON_SIZE, CHEVRON_SIZE),
        );
        icons.paint_git_icon(
            ui,
            chevron,
            Icon::ChevronRight,
            appearance.header,
            if state.is_collapsed {
                0.0
            } else {
                EXPANDED_ANGLE
            },
        )?;
        let badge = CountBadge::new(ui, state.count, appearance.header);
        let left = chevron.right() + GAP;
        let title = heading(
            ui,
            &title,
            appearance.header,
            rect.right() - PADDING_X - trailing - badge.width - GAP - left,
        );
        let badge_left = left + title.width + GAP;
        title.paint(ui, left, center, appearance.header);
        badge.paint(ui, badge_left, center, appearance);
        if let Some((icon, key, button)) = action {
            let label = view.text(key);
            let pressed = ui.interact(button, action_id, Sense::click());
            pressed
                .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &label));
            view.tooltips.show(
                &pressed,
                &label,
                egui::RectAlign::BOTTOM,
                view.tooltip_appearance,
            );
            if pressed.hovered() {
                ui.painter()
                    .rect_filled(button, RADIUS_SM, view.appearance.selected);
            }
            view.paint_focus(ui, &pressed, button);
            icons.paint_git_icon(
                ui,
                Rect::from_center_size(button.center(), vec2(ACTION_ICON_SIZE, ACTION_ICON_SIZE)),
                icon,
                view.appearance.header,
                0.0,
            )?;
            if pressed.has_focus() {
                ui.memory_mut(|memory| memory.set_focus_lock_filter(action_id, ARROWS));
            }
            if pressed.clicked() {
                let project = view.project.clone();
                let paths = self
                    .sections
                    .rows(section)
                    .iter()
                    .map(|change| change.row.path.clone())
                    .collect();
                intents.push(ShellIntent::Git(match section {
                    Section::Staged => Intent::Unstage { project, paths },
                    _ => Intent::Stage { project, paths },
                }));
            }
        }
        if response.clicked() {
            if response.clicked_by(egui::PointerButton::Primary) {
                ui.memory_mut(|memory| memory.request_focus_with_filter(id, ARROWS));
            }
            intents.push(self.toggle(section));
        }
        Ok(())
    }
}

fn row_actions(section: Section) -> &'static [(Icon, RowAction)] {
    match section {
        Section::Merge => &[(Icon::File, RowAction::OpenFile)],
        Section::Staged => &[
            (Icon::Minus, RowAction::Unstage),
            (Icon::File, RowAction::OpenFile),
        ],
        Section::Changes => &[
            (Icon::Plus, RowAction::Stage),
            (Icon::Undo2, RowAction::Discard),
            (Icon::File, RowAction::OpenFile),
        ],
        Section::Stashes | Section::Graph => &[],
    }
}

impl List<'_, '_> {
    /// One change row (`status-row-item.tsx`): the indented row reacts to the menu, its name part
    /// is the focusable button, and hover or focus inside swaps the status letter for the actions.
    fn change_row(
        &self,
        ui: &mut Ui,
        rect: Rect,
        index: usize,
        icons: &mut impl PaintGitIcon,
        intents: &mut Vec<ShellIntent>,
        opened_menu: &mut Option<RowKey>,
    ) -> AppResult<()> {
        let (ListRow::Row(section, row), Some(key)) = (self.items[index], &self.keys[index]) else {
            return Ok(());
        };
        let change: ChangeRow<'_> = self.sections.rows(section)[row];
        let id = self.ids[index];
        let view = self.view;
        let appearance = view.appearance;
        let item = ui.interact(rect, id.with("item"), Sense::CLICK);
        let content = Rect::from_min_max(pos2(rect.left() + ROW_INDENT, rect.top()), rect.max);
        let actions = row_actions(section);
        let action_ids: Vec<_> = actions
            .iter()
            .map(|(_, action)| id.with(action.label()))
            .collect();
        let is_focus_within = ui.memory(|memory| {
            memory.has_focus(id) || action_ids.iter().any(|action| memory.has_focus(*action))
        });
        let is_hovered = ui.rect_contains_pointer(content);
        let is_selected = view.selected().contains(key);
        let background = if is_hovered {
            Some(appearance.hover)
        } else if is_focus_within {
            Some(appearance.focused)
        } else {
            is_selected.then_some(appearance.selected)
        };
        if let Some(background) = background {
            ui.painter().rect_filled(content, 0.0, background);
        }
        let right = content.right() - PADDING_X;
        let shows_actions = is_hovered || is_focus_within;
        let trailing = if shows_actions {
            actions.len() as f32 * (ACTION_SIZE + ACTION_GAP) - ACTION_GAP
        } else {
            LETTER_WIDTH
        };
        let (name, directory) = model::split_path(&change.row.path);
        let label = directory.map_or_else(
            || name.to_owned(),
            |directory| format!("{name} {directory}"),
        );
        let button = ui.interact(
            Rect::from_min_max(content.min, pos2(right - trailing - GAP, content.bottom())),
            id,
            Sense::click(),
        );
        button.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::Button, true, is_selected, &label)
        });
        view.tooltips.show(
            &button,
            &model::row_tooltip(change.row),
            egui::RectAlign::BOTTOM,
            view.tooltip_appearance,
        );
        let mut is_menu_requested =
            ui_menu::context_requested(&item) || ui_menu::context_requested(&button);
        if shows_actions {
            let mut left = right - trailing;
            for ((icon, action), action_id) in actions.iter().zip(&action_ids) {
                let bounds = Rect::from_min_size(
                    pos2(left, rect.center().y - ACTION_SIZE / 2.0),
                    vec2(ACTION_SIZE, ACTION_SIZE),
                );
                let text = view.text(action.label());
                let pressed = ui.interact(bounds, *action_id, Sense::click());
                pressed.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &text)
                });
                view.tooltips.show(
                    &pressed,
                    &text,
                    egui::RectAlign::BOTTOM,
                    view.tooltip_appearance,
                );
                let color = if pressed.hovered() {
                    ui.painter()
                        .rect_filled(bounds, RADIUS_SM, appearance.button_hover);
                    appearance.foreground
                } else {
                    appearance.muted
                };
                view.paint_focus(ui, &pressed, bounds);
                icons.paint_git_icon(
                    ui,
                    Rect::from_center_size(
                        bounds.center(),
                        vec2(ACTION_ICON_SIZE, ACTION_ICON_SIZE),
                    ),
                    *icon,
                    color,
                    0.0,
                )?;
                if pressed.has_focus() {
                    ui.memory_mut(|memory| memory.set_focus_lock_filter(*action_id, ARROWS));
                }
                if pressed.clicked() {
                    intents.push(view.row_intent(section, change.row, *action));
                }
                is_menu_requested |= ui_menu::context_requested(&pressed);
                left += ACTION_SIZE + ACTION_GAP;
            }
        } else {
            status_letter(
                ui,
                pos2(right - LETTER_WIDTH / 2.0, rect.center().y),
                change.kind,
                appearance,
            );
        }
        paint_path(
            ui,
            rect,
            content.left() + PADDING_X,
            right - trailing - GAP,
            (name, directory),
            appearance,
        );
        if is_menu_requested {
            intents.push(self.select(vec![key.clone()], key.clone()));
            intents.push(ShellIntent::Git(Intent::RowMenu {
                project: view.project.clone(),
                slot: view.slot.clone(),
                target: key.clone(),
            }));
            *opened_menu = Some(key.clone());
        }
        if button.clicked() {
            let is_pointer = button.clicked_by(egui::PointerButton::Primary);
            let modifiers = ui.input(|input| input.modifiers);
            let shift = is_pointer && modifiers.shift;
            let additive = is_pointer && (modifiers.command || modifiers.ctrl || modifiers.mac_cmd);
            let ordered: Vec<RowKey> = self.keys.iter().flatten().cloned().collect();
            let selection = model::resolve_selection(
                &ordered,
                view.selected(),
                view.panel.and_then(|panel| panel.anchor.as_ref()),
                key,
                shift,
                additive,
            );
            intents.push(self.select(selection.selected, selection.anchor));
            if !shift && !additive {
                intents.push(view.row_intent(section, change.row, RowAction::OpenChanges));
            }
            if is_pointer {
                ui.memory_mut(|memory| memory.request_focus_with_filter(id, ARROWS));
            }
        }
        Ok(())
    }
}

impl List<'_, '_> {
    /// One stash entry (`stash-list.tsx`): archive icon, message, an Apply text button and a Drop
    /// icon button, both disabled while a stash push, apply or drop runs. Neither asks first.
    fn stash_row(
        &self,
        ui: &mut Ui,
        rect: Rect,
        entry: &GitStashEntry,
        icons: &mut impl PaintGitIcon,
        intents: &mut Vec<ShellIntent>,
    ) -> AppResult<()> {
        let view = self.view;
        let appearance = view.appearance;
        let id = self.id.with(("stash", entry.index));
        let center = rect.center().y;
        if ui.rect_contains_pointer(rect) {
            ui.painter().rect_filled(rect, 0.0, appearance.hover);
        }
        let is_enabled = !view.is_stashing;
        let opacity = if is_enabled { 1.0 } else { DISABLED_OPACITY };
        let sense = if is_enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let drop = Rect::from_center_size(
            pos2(rect.right() - PADDING_X - STASH_DROP_SIZE / 2.0, center),
            vec2(STASH_DROP_SIZE, STASH_DROP_SIZE),
        );
        let apply_label = view.text("git.stashApply");
        let apply_color = appearance.foreground.gamma_multiply(opacity);
        let apply_text = Line::fixed(
            ui,
            apply_label.clone(),
            FontId::proportional(TEXT_SIZE),
            apply_color,
        );
        let apply = Rect::from_min_max(
            pos2(
                drop.left() - GAP - apply_text.width - 2.0 * STASH_APPLY_PADDING_X,
                center - STASH_APPLY_HEIGHT / 2.0,
            ),
            pos2(drop.left() - GAP, center + STASH_APPLY_HEIGHT / 2.0),
        );
        let archive = Rect::from_min_size(
            pos2(rect.left() + PADDING_X, center - HEADER_ICON_SIZE / 2.0),
            vec2(HEADER_ICON_SIZE, HEADER_ICON_SIZE),
        );
        icons.paint_git_icon(ui, archive, Icon::Archive, appearance.foreground, 0.0)?;
        Line::truncated(
            ui,
            entry.message.clone(),
            FontId::proportional(TEXT_SIZE),
            appearance.foreground,
            apply.left() - GAP - archive.right() - GAP,
        )
        .paint(ui, archive.right() + GAP, center, appearance.foreground);
        let applied = ui.interact(apply, id.with("apply"), sense);
        applied.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, is_enabled, &apply_label)
        });
        if is_enabled && applied.hovered() {
            ui.painter().rect_filled(apply, RADIUS_SM, appearance.badge);
        }
        view.paint_focus(ui, &applied, apply);
        apply_text.paint_centered(ui, apply.center(), apply_color);
        let drop_label = view.text("git.stashDrop");
        let dropped = ui.interact(drop, id.with("drop"), sense);
        dropped.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, is_enabled, &drop_label)
        });
        view.tooltips.show(
            &dropped,
            &drop_label,
            egui::RectAlign::BOTTOM,
            view.tooltip_appearance,
        );
        if is_enabled && dropped.hovered() {
            ui.painter().rect_filled(drop, RADIUS_SM, appearance.badge);
        }
        view.paint_focus(ui, &dropped, drop);
        icons.paint_git_icon(
            ui,
            Rect::from_center_size(drop.center(), vec2(HEADER_ICON_SIZE, HEADER_ICON_SIZE)),
            Icon::Trash2,
            appearance.error.gamma_multiply(opacity),
            0.0,
        )?;
        for button in [&applied, &dropped] {
            if button.has_focus() {
                ui.memory_mut(|memory| memory.set_focus_lock_filter(button.id, ARROWS));
            }
        }
        let project = view.project.clone();
        let index = entry.index;
        if is_enabled && applied.clicked() {
            intents.push(ShellIntent::Git(Intent::StashApply { project, index }));
        } else if is_enabled && dropped.clicked() {
            intents.push(ShellIntent::Git(Intent::StashDrop { project, index }));
        }
        Ok(())
    }
}

/// The semibold status letter in the middle of its `w-3 justify-center` box.
pub(crate) fn status_letter(
    ui: &Ui,
    center: egui::Pos2,
    kind: GitChangeKind,
    appearance: &Appearance,
) {
    let color = appearance.status(kind);
    Line::fixed(
        ui,
        model::status_letter(kind).to_string(),
        FontId::new(TEXT_SIZE, crate::font_families::semibold(ui)),
        color,
    )
    .paint_centered(ui, center, color);
}

fn paint_path(
    ui: &Ui,
    rect: Rect,
    left: f32,
    right: f32,
    (name, directory): (&str, Option<&str>),
    appearance: &Appearance,
) {
    let font = FontId::new(TEXT_SIZE, FontFamily::Proportional);
    let directory_color = appearance.muted.gamma_multiply(DIRECTORY_OPACITY);
    let center = rect.center().y;
    let available = (right - left).max(0.0);
    let truncated =
        |text: &str, color, width| Line::truncated(ui, text.to_owned(), font.clone(), color, width);
    let Some(directory) = directory else {
        truncated(name, appearance.foreground, available).paint(
            ui,
            left,
            center,
            appearance.foreground,
        );
        return;
    };
    let natural = |text: &str| truncated(text, appearance.foreground, f32::INFINITY).width;
    let (name_natural, directory_natural) = (natural(name), natural(directory));
    let shared = (available - GAP).max(0.0);
    let total = name_natural + directory_natural;
    let name_width = if total <= shared || total == 0.0 {
        name_natural
    } else {
        shared * name_natural / total
    };
    truncated(name, appearance.foreground, name_width).paint(
        ui,
        left,
        center,
        appearance.foreground,
    );
    truncated(directory, directory_color, (shared - name_width).max(0.0)).paint(
        ui,
        left + name_width + GAP,
        center,
        directory_color,
    );
}

#[cfg(all(test, feature = "native-host"))]
#[path = "git-scm-tests.rs"]
mod tests;
