use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use eframe::egui::{
    self, Align, Color32, FontId, Id, Layout, Rect, Response, Sense, Stroke, Ui, vec2,
};
use taide_lsp::native::protocol::lsp_types::Diagnostic;
use taide_model::{
    error::AppResult, ids::ShellSlotId, locale::ResolvedLocale, project::ShellSlotTree,
    theme::ResolvedTheme,
};

use crate::diagnostics::{self, Store};
use crate::file_group_header::{ActivationInputs, SpaceActivation, SpaceInputs, TabularText};
use crate::problems_icons::{self, FileColor, Glyph, Icons};
use taide_native_editor::document::{DocumentId, DocumentKey};
use taide_native_ui::line_text;
use taide_native_ui::ui_focus;
use taide_native_ui::ui_tokens::BORDER_WIDTH;

const SEVERITY_KEYS: [&str; 4] = ["error", "warning", "info", "hint"];
const ROW_HEIGHT: f32 = 20.0;
const OVERSCAN: usize = 12;
const TEXT_SIZE: f32 = 12.0;
const STATUS_TEXT_SIZE: f32 = 11.0;
const STATUS_LINE_HEIGHT: f32 = 1.5;
const BUTTON_RADIUS: u8 = 4;
const ICON_SIZE: f32 = 12.0;
const PROBLEM_ICON_SIZE: f32 = 14.0;
const EMPTY_ICON_SIZE: f32 = 20.0;
const EMPTY_GAP: f32 = 8.0;
const TEXT_LINE_HEIGHT: f32 = 16.0;
const EMPTY_PADDING_X: f32 = 16.0;
const PADDING: f32 = 8.0;
const GAP: f32 = 4.0;
const HEADER_PADDING: f32 = 6.0;
const PROBLEM_INDENT: f32 = 32.0;
const PROBLEM_ICON_CENTER_Y: f32 = 11.0;
const INACTIVE_OPACITY: f32 = 0.6;
const STATUS_SPACES_KEY: &str = "native-problems-status-space";

pub(crate) struct Appearance {
    background: Color32,
    foreground: Color32,
    muted: Color32,
    border: Color32,
    selected: Color32,
    hover: Color32,
    focus: Color32,
    tooltip: crate::tooltips::Appearance,
    severities: [Color32; 4],
    files: HashMap<FileColor, Color32>,
}

impl Appearance {
    pub(crate) fn new(theme: &ResolvedTheme) -> AppResult<Self> {
        let color = |key| crate::presentation::color(theme, key);
        Ok(Self {
            background: color("panel.background")?,
            foreground: color("app.foreground")?,
            muted: color("appSidebar.iconDefault")?,
            border: color("app.border")?,
            selected: color("explorer.itemSelected")?,
            hover: color("explorer.itemHover")?,
            focus: color("app.focusBorder")?,
            tooltip: crate::tooltips::Appearance::new(theme)?,
            severities: [
                color("statusIndicator.error")?,
                color("statusIndicator.warning")?,
                color("statusIndicator.info")?,
                color("appSidebar.iconDefault")?,
            ],
            files: FileColor::ALL
                .into_iter()
                .map(|key| Ok((key, color(key.theme_key())?)))
                .collect::<AppResult<_>>()?,
        })
    }
}

struct Group {
    path: Arc<DocumentKey>,
    title: String,
    document: DocumentId,
    revision: u64,
    problems: Vec<Arc<Diagnostic>>,
    icon: (Glyph, FileColor),
}

enum Row {
    Group { group: usize, collapsed: bool },
    Problem { group: usize, index: usize },
}

enum PanelAction {
    Filter(usize),
    Collapse(Arc<DocumentKey>),
    Open {
        path: Arc<DocumentKey>,
        index: usize,
    },
    Close,
}

struct Panel {
    viewport: Option<ScrollViewport>,
    spaces: SpaceInputs,
    active: [bool; 4],
    collapsed: HashSet<DocumentKey>,
    revision: Option<Arc<()>>,
    groups: Vec<Group>,
    rows: Vec<Row>,
}

impl Default for Panel {
    fn default() -> Self {
        Self {
            viewport: None,
            spaces: SpaceInputs::default(),
            active: [true; 4],
            collapsed: HashSet::new(),
            revision: None,
            groups: Vec::new(),
            rows: Vec::new(),
        }
    }
}

impl Panel {
    fn refresh(&mut self, store: &Store, collation: &crate::keybinding_search::Search) {
        if self
            .revision
            .as_ref()
            .is_some_and(|revision| Arc::ptr_eq(revision, store.revision()))
        {
            return;
        }
        let mut grouped =
            HashMap::<DocumentKey, (String, DocumentId, u64, Vec<Arc<Diagnostic>>)>::new();
        for batch in store.batches() {
            for diagnostic in &batch.diagnostics {
                if self.active[diagnostics::severity(diagnostic)] {
                    grouped
                        .entry(batch.key.clone())
                        .or_insert_with(|| {
                            (
                                batch.title.clone(),
                                batch.document,
                                batch.revision(),
                                Vec::new(),
                            )
                        })
                        .3
                        .push(diagnostic.clone());
                }
            }
        }
        self.groups = grouped
            .into_iter()
            .map(|(path, (title, document, revision, mut problems))| {
                problems.sort_by_key(|problem| {
                    (problem.range.start.line, problem.range.start.character)
                });
                Group {
                    icon: problems_icons::file(&title),
                    title,
                    document,
                    revision,
                    path: Arc::new(path),
                    problems,
                }
            })
            .collect();
        self.groups
            .sort_by(|left, right| collation.compare(&group_label(left), &group_label(right)));
        self.revision = Some(store.revision().clone());
        self.flatten();
    }

    fn flatten(&mut self) {
        self.rows.clear();
        for (group, entry) in self.groups.iter().enumerate() {
            let collapsed = self.collapsed.contains(entry.path.as_ref());
            self.rows.push(Row::Group { group, collapsed });
            if !collapsed {
                for index in 0..entry.problems.len() {
                    self.rows.push(Row::Problem { group, index });
                }
            }
        }
        if self.rows.is_empty() {
            self.viewport = None;
        } else if self.viewport.is_none() {
            self.viewport = Some(ScrollViewport {
                mount: uuid::Uuid::new_v4(),
                states: HashMap::new(),
            });
        }
    }
}

struct ScrollViewport {
    mount: uuid::Uuid,
    states: HashMap<egui::ViewportId, ScrollState>,
}

struct ScrollState {
    context: egui::Context,
    id: Id,
}

impl Drop for ScrollState {
    fn drop(&mut self) {
        self.context
            .data_mut(|data| data.remove::<egui::scroll_area::State>(self.id));
    }
}

pub(crate) struct Views {
    panels: HashMap<ShellSlotId, Panel>,
    collation: crate::keybinding_search::Search,
    icons: Icons,
    tooltips: crate::tooltips::Provider,
}

impl Views {
    #[cfg(test)]
    pub(crate) fn new(locale: &str) -> AppResult<Self> {
        Self::with_tooltips(locale, crate::tooltips::Provider::default())
    }

    pub(crate) fn with_tooltips(
        locale: &str,
        tooltips: crate::tooltips::Provider,
    ) -> AppResult<Self> {
        Ok(Self {
            panels: HashMap::new(),
            collation: crate::keybinding_search::Search::new(locale)?,
            icons: Icons::new()?,
            tooltips,
        })
    }

    pub(crate) fn is_open(&self, slot: &ShellSlotId) -> bool {
        self.panels.contains_key(slot)
    }

    pub(crate) fn toggle(&mut self, slot: &ShellSlotId) {
        if self.panels.remove(slot).is_none() {
            self.panels.insert(slot.clone(), Panel::default());
        }
    }

    pub(crate) fn reconcile(&mut self, tree: Option<&ShellSlotTree>) {
        fn collect(tree: &ShellSlotTree, slots: &mut HashSet<ShellSlotId>) {
            match tree {
                ShellSlotTree::Leaf { slot_id, .. } => {
                    slots.insert(slot_id.clone());
                }
                ShellSlotTree::Split { children, .. } => {
                    for child in children {
                        collect(child, slots);
                    }
                }
            }
        }
        let mut slots = HashSet::new();
        if let Some(tree) = tree {
            collect(tree, &mut slots);
        }
        self.panels.retain(|slot, _| slots.contains(slot));
    }

    #[cfg(test)]
    pub(crate) fn show_status(
        &mut self,
        ui: &mut Ui,
        slot: Option<&ShellSlotId>,
        store: &Store,
        locale: &ResolvedLocale,
        appearance: &Appearance,
    ) -> AppResult<Response> {
        self.prepare_status(ui.ctx())?;
        let (response, activations) = self.status_button(ui, slot, store, locale, appearance)?;
        if let Some(slot) = slot {
            for _ in 0..activations {
                self.toggle(slot);
            }
        }
        Ok(response)
    }

    pub(crate) fn prepare_status(&mut self, context: &egui::Context) -> AppResult<()> {
        self.icons.prepare(
            context,
            vec2(ICON_SIZE, ICON_SIZE),
            problems_icons::SEVERITIES[diagnostics::ERROR],
        )
    }

    pub(crate) fn status_button(
        &self,
        ui: &mut Ui,
        slot: Option<&ShellSlotId>,
        store: &Store,
        locale: &ResolvedLocale,
        appearance: &Appearance,
    ) -> AppResult<(Response, usize)> {
        let count = store.counts()[diagnostics::ERROR];
        let selected = slot.is_some_and(|slot| self.is_open(slot));
        let color = if count > 0 {
            appearance.severities[diagnostics::ERROR]
        } else {
            appearance.muted
        };
        let label = crate::presentation::message(locale, "problems.toggleAriaLabel", &[]);
        let response = icon_count_button(
            ui,
            appearance,
            &self.icons,
            &self.tooltips,
            CountButton {
                label: &label,
                count,
                severity: diagnostics::ERROR,
                selected,
                icon_color: color,
                text_color: color,
                opacity: 1.0,
                size: STATUS_TEXT_SIZE,
                line_height: STATUS_TEXT_SIZE * STATUS_LINE_HEIGHT,
                padding: GAP,
                height: STATUS_TEXT_SIZE * STATUS_LINE_HEIGHT,
                tooltip_align: egui::RectAlign::TOP,
            },
        )?;
        let spaces_id = response.id.with(STATUS_SPACES_KEY);
        let mut spaces = ui
            .data(|data| data.get_temp::<SpaceInputs>(spaces_id))
            .unwrap_or_default();
        let mut inputs = ActivationInputs::new(ui);
        let activations = inputs.activate(ui, &response, SpaceActivation::Release(&mut spaces));
        ui.data_mut(|data| data.insert_temp(spaces_id, spaces));
        Ok((response, activations.len()))
    }

    pub(crate) fn apply_panel(&mut self, slot: &ShellSlotId, output: PanelOutput) -> Vec<Open> {
        if output.is_closed {
            self.panels.remove(slot);
        }
        output.opens
    }

    #[cfg(test)]
    pub(crate) fn active_severities(&self, slot: &ShellSlotId) -> Option<[bool; 4]> {
        self.panels.get(slot).map(|panel| panel.active)
    }

    /// The panel's mount starts over (`problems-panel-container.tsx` severities and
    /// `problems-panel.tsx` collapsed groups are component state), while it stays open.
    pub(crate) fn remount(&mut self, slot: &ShellSlotId) {
        if let Some(panel) = self.panels.get_mut(slot) {
            *panel = Panel::default();
        }
    }

    /// Paints the slot's panel, changing only the panel's own view state (filters, collapsed
    /// groups, keyboard activation); opening a problem and closing the panel are returned for the
    /// host to apply once the editor area finished painting.
    pub(crate) fn paint_panel(
        &mut self,
        ui: &mut Ui,
        slot: &ShellSlotId,
        store: &Store,
        locale: &ResolvedLocale,
        appearance: &Appearance,
    ) -> AppResult<PanelOutput> {
        let Self {
            panels,
            collation,
            icons,
            tooltips,
            ..
        } = self;
        let Some(panel) = panels.get_mut(slot) else {
            return Ok(PanelOutput::default());
        };
        let mut inputs = ActivationInputs::new(ui);
        ui.painter()
            .rect_filled(ui.available_rect_before_wrap(), 0.0, appearance.background);
        panel.refresh(store, collation);
        let mut actions = Vec::new();
        ui.spacing_mut().item_spacing.y = 0.0;
        egui::Frame::NONE
            .inner_margin(egui::Margin::symmetric(PADDING as i8, HEADER_PADDING as i8))
            .show(ui, |ui| -> AppResult<()> {
                ui.allocate_ui_with_layout(
                    vec2(ui.available_width(), ROW_HEIGHT),
                    Layout::left_to_right(Align::Center),
                    |ui| -> AppResult<()> {
                        ui.spacing_mut().item_spacing.x = PADDING;
                        ui.add(line_text::Label::new(
                            egui::RichText::new(crate::presentation::message(
                                locale,
                                "problems.title",
                                &[],
                            ))
                            .font(FontId::new(TEXT_SIZE, crate::ui_fonts::medium(ui)))
                            .line_height(Some(TEXT_LINE_HEIGHT))
                            .color(appearance.foreground),
                        ));
                        let filters = ui.allocate_ui_with_layout(
                            vec2(ui.available_width(), ROW_HEIGHT),
                            Layout::left_to_right(Align::Center),
                            |ui| -> AppResult<()> {
                                ui.spacing_mut().item_spacing.x = GAP;
                                for (severity, key) in SEVERITY_KEYS.iter().enumerate() {
                                    let label = crate::presentation::message(
                                        locale,
                                        &format!("problems.severity.{key}"),
                                        &[],
                                    );
                                    icons.prepare(
                                        ui.ctx(),
                                        vec2(ICON_SIZE, ICON_SIZE),
                                        problems_icons::SEVERITIES[severity],
                                    )?;
                                    let response = icon_count_button(
                                        ui,
                                        appearance,
                                        icons,
                                        tooltips,
                                        CountButton {
                                            label: &label,
                                            count: store.counts()[severity],
                                            severity,
                                            selected: panel.active[severity],
                                            icon_color: appearance.severities[severity],
                                            text_color: if panel.active[severity] {
                                                appearance.foreground
                                            } else {
                                                appearance.muted
                                            },
                                            opacity: if panel.active[severity] {
                                                1.0
                                            } else {
                                                INACTIVE_OPACITY
                                            },
                                            size: TEXT_SIZE,
                                            line_height: TEXT_LINE_HEIGHT,
                                            padding: HEADER_PADDING,
                                            height: ROW_HEIGHT,
                                            tooltip_align: egui::RectAlign::BOTTOM,
                                        },
                                    )?;
                                    let activations = inputs.activate(
                                        ui,
                                        &response,
                                        SpaceActivation::Release(&mut panel.spaces),
                                    );
                                    for order in activations {
                                        actions.push((order, PanelAction::Filter(severity)));
                                    }
                                }
                                Ok(())
                            },
                        );
                        filters.inner?;
                        let filter_label =
                            crate::presentation::message(locale, "problems.filterAriaLabel", &[]);
                        ui.ctx()
                            .accesskit_node_builder(filters.response.id, |node| {
                                node.set_role(egui::accesskit::Role::Group);
                                node.set_label(filter_label);
                            });
                        ui.with_layout(
                            Layout::right_to_left(Align::Center),
                            |ui| -> AppResult<()> {
                                let label =
                                    crate::presentation::message(locale, "common.close", &[]);
                                let (rect, response) = ui.allocate_exact_size(
                                    vec2(ROW_HEIGHT, ROW_HEIGHT),
                                    Sense::click(),
                                );
                                response.widget_info(|| {
                                    egui::WidgetInfo::labeled(
                                        egui::WidgetType::Button,
                                        ui.is_enabled(),
                                        &label,
                                    )
                                });
                                if response.hovered() {
                                    ui.painter()
                                        .rect_filled(rect, BUTTON_RADIUS, appearance.hover);
                                }
                                ui_focus::paint_outline(
                                    ui,
                                    &response,
                                    rect,
                                    f32::from(BUTTON_RADIUS),
                                    appearance.focus,
                                );
                                icons.paint(
                                    ui,
                                    Rect::from_center_size(
                                        rect.center(),
                                        vec2(PROBLEM_ICON_SIZE, PROBLEM_ICON_SIZE),
                                    ),
                                    Glyph::X,
                                    appearance.muted,
                                    0.0,
                                )?;
                                for order in inputs.activate(
                                    ui,
                                    &response,
                                    SpaceActivation::Release(&mut panel.spaces),
                                ) {
                                    actions.push((order, PanelAction::Close));
                                }
                                tooltips.show(
                                    &response,
                                    &label,
                                    egui::RectAlign::BOTTOM,
                                    &appearance.tooltip,
                                );
                                Ok(())
                            },
                        )
                        .inner?;
                        Ok(())
                    },
                )
                .inner?;
                Ok(())
            })
            .inner?;
        panel.refresh(store, collation);
        let y = ui.cursor().top();
        ui.painter().hline(
            ui.max_rect().x_range(),
            y + BORDER_WIDTH / 2.0,
            Stroke::new(BORDER_WIDTH, appearance.border),
        );
        ui.add_space(BORDER_WIDTH);
        if panel.rows.is_empty() {
            let rect = ui.available_rect_before_wrap();
            ui.allocate_rect(rect, Sense::hover());
            let key = if store.counts().iter().any(|count| *count > 0) {
                "problems.emptyFiltered"
            } else {
                "problems.empty"
            };
            let text = taide_native_ui::centered_stack::galley(
                ui,
                egui::RichText::new(crate::presentation::message(locale, key, &[]))
                    .size(TEXT_SIZE)
                    .line_height(Some(TEXT_LINE_HEIGHT))
                    .color(appearance.muted),
                (rect.width() - EMPTY_PADDING_X * 2.0).max(0.0),
            );
            let [icon_row, text_row] = taide_native_ui::centered_stack::rows(
                rect,
                [EMPTY_ICON_SIZE, text.size().y],
                EMPTY_GAP,
            );
            icons.paint(
                ui,
                Rect::from_center_size(icon_row.center(), vec2(EMPTY_ICON_SIZE, EMPTY_ICON_SIZE)),
                Glyph::CircleCheck,
                appearance.muted.gamma_multiply(INACTIVE_OPACITY),
                0.0,
            )?;
            line_text::paint(ui.painter(), text_row.center_top(), text, appearance.muted);
        } else {
            let viewport_mount = panel.viewport.as_ref().map(|viewport| viewport.mount);
            let scroll = taide_native_ui::ui_scroll::show_viewport(
                ui,
                ("problems", slot, viewport_mount),
                taide_native_ui::ui_scroll::Orientation::Vertical,
                egui::ScrollArea::vertical().auto_shrink([false, false]),
                |ui, viewport| -> AppResult<()> {
                    let total = panel.rows.len();
                    ui.set_height(ROW_HEIGHT * total as f32);
                    let start = ((viewport.min.y / ROW_HEIGHT).floor().max(0.0) as usize)
                        .saturating_sub(OVERSCAN)
                        .min(total);
                    let end = ((viewport.max.y / ROW_HEIGHT).ceil().max(0.0) as usize)
                        .saturating_add(OVERSCAN)
                        .min(total);
                    for index in start..end {
                        let rect = Rect::from_min_size(
                            ui.max_rect().min + vec2(0.0, index as f32 * ROW_HEIGHT),
                            vec2(ui.available_width(), ROW_HEIGHT),
                        );
                        let (group, problem, collapsed) = match panel.rows[index] {
                            Row::Group { group, collapsed } => (group, None, collapsed),
                            Row::Problem { group, index } => (group, Some(index), false),
                        };
                        let entry = &panel.groups[group];
                        let id = match entry.path.as_ref() {
                            DocumentKey::File(path) => {
                                Id::new(("problem-row", slot, path, problem))
                            }
                            key => Id::new(("problem-row", slot, key, problem)),
                        };
                        let Some(index) = problem else {
                            let output = crate::file_group_header::show(
                                ui,
                                &mut inputs,
                                &crate::file_group_header::Row {
                                    rect,
                                    id,
                                    label: &group_label(entry),
                                    header: crate::file_group_header::Header {
                                        name: &entry.title,
                                        path: &group_path(entry),
                                        count: entry.problems.len(),
                                        is_expanded: !collapsed,
                                        file_icon: entry.icon.0,
                                        file_color: appearance.files[&entry.icon.1],
                                    },
                                    selection: None,
                                },
                                &crate::file_group_header::Colors {
                                    foreground: appearance.foreground,
                                    muted: appearance.muted,
                                    hover: appearance.hover,
                                    focus: appearance.focus,
                                },
                                &mut *icons,
                            )?;
                            for order in output.toggles {
                                actions.push((order, PanelAction::Collapse(entry.path.clone())));
                            }
                            continue;
                        };
                        let response = ui.interact(rect, id, Sense::click());
                        let diagnostic = &entry.problems[index];
                        let severity_label = crate::presentation::message(
                            locale,
                            &format!(
                                "problems.severity.{}",
                                SEVERITY_KEYS[diagnostics::severity(diagnostic)]
                            ),
                            &[],
                        );
                        let label = format!(
                            "{severity_label} {} {} {}:{}",
                            diagnostic.message,
                            diagnostic.source.as_deref().unwrap_or_default(),
                            u64::from(diagnostic.range.start.line) + 1,
                            u64::from(diagnostic.range.start.character) + 1
                        );
                        response.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::WidgetType::Button,
                                ui.is_enabled(),
                                &label,
                            )
                        });
                        if response.hovered() {
                            ui.painter().rect_filled(rect, 0.0, appearance.hover);
                        }
                        ui_focus::paint_outline(ui, &response, rect, 0.0, appearance.focus);
                        let mut content = rect.shrink2(vec2(PADDING, 0.0));
                        let severity = diagnostics::severity(diagnostic);
                        let icon = Rect::from_center_size(
                            rect.left_top()
                                + vec2(
                                    PROBLEM_INDENT + PROBLEM_ICON_SIZE / 2.0,
                                    PROBLEM_ICON_CENTER_Y,
                                ),
                            vec2(PROBLEM_ICON_SIZE, PROBLEM_ICON_SIZE),
                        );
                        icons.paint(
                            ui,
                            icon,
                            problems_icons::SEVERITIES[severity],
                            appearance.severities[severity],
                            0.0,
                        )?;
                        content.min.x = icon.right() + PADDING;
                        let place = TabularText::new(
                            ui,
                            &format!(
                                "{}:{}",
                                u64::from(diagnostic.range.start.line) + 1,
                                u64::from(diagnostic.range.start.character) + 1
                            ),
                            FontId::proportional(TEXT_SIZE),
                            TEXT_LINE_HEIGHT,
                            appearance.muted,
                        );
                        let place_left = (content.right() - place.width).max(content.left());
                        place.paint(
                            &ui.painter()
                                .with_clip_rect(content.intersect(ui.clip_rect())),
                            egui::pos2(place_left, content.center().y),
                        );
                        content.max.x = (place_left - PADDING).max(content.min.x);
                        if let Some(source) = diagnostic
                            .source
                            .as_ref()
                            .filter(|source| !source.is_empty())
                        {
                            paint_tail(ui, &mut content, source, appearance.muted);
                        }
                        paint_label(
                            ui,
                            content,
                            &diagnostic.message,
                            appearance.foreground,
                            FontId::proportional(TEXT_SIZE),
                        );
                        for order in inputs.activate(ui, &response, SpaceActivation::Press) {
                            actions.push((
                                order,
                                PanelAction::Open {
                                    path: entry.path.clone(),
                                    index,
                                },
                            ));
                        }
                    }
                    Ok(())
                },
            );
            if let Some(viewport) = panel.viewport.as_mut() {
                let live_viewports =
                    ui.input(|input| input.raw.viewports.keys().copied().collect::<HashSet<_>>());
                viewport.states.retain(|id, _| live_viewports.contains(id));
                viewport
                    .states
                    .entry(ui.ctx().viewport_id())
                    .and_modify(|state| {
                        if state.id != scroll.id || state.context != *ui.ctx() {
                            *state = ScrollState {
                                context: ui.ctx().clone(),
                                id: scroll.id,
                            };
                        }
                    })
                    .or_insert_with(|| ScrollState {
                        context: ui.ctx().clone(),
                        id: scroll.id,
                    });
            }
            scroll.inner?;
        }
        actions.sort_by_key(|(order, _)| *order);
        let mut open = Vec::new();
        let mut close = false;
        let mut should_repaint = false;
        for (_, action) in actions {
            match action {
                PanelAction::Filter(severity) => {
                    panel.active[severity] = !panel.active[severity];
                    panel.revision = None;
                    panel.refresh(store, collation);
                    should_repaint = true;
                }
                PanelAction::Collapse(path) => {
                    if !panel.groups.iter().any(|group| group.path == path) {
                        continue;
                    }
                    if !panel.collapsed.remove(path.as_ref()) {
                        panel.collapsed.insert(path.as_ref().clone());
                    }
                    panel.flatten();
                    should_repaint = true;
                }
                PanelAction::Open { path, index } => {
                    if panel.collapsed.contains(path.as_ref()) {
                        continue;
                    }
                    let Some(group) = panel.groups.iter().find(|group| group.path == path) else {
                        continue;
                    };
                    let Some(diagnostic) = group.problems.get(index) else {
                        continue;
                    };
                    open.push(Open {
                        key: path.as_ref().clone(),
                        document: group.document,
                        revision: group.revision,
                        line: u64::from(diagnostic.range.start.line) + 1,
                        column: u64::from(diagnostic.range.start.character) + 1,
                    });
                }
                PanelAction::Close => {
                    close = true;
                    break;
                }
            }
        }
        if close || should_repaint {
            ui.ctx().request_repaint();
        }
        Ok(PanelOutput {
            opens: open,
            is_closed: close,
        })
    }
}

#[derive(Default)]
pub(crate) struct PanelOutput {
    pub(crate) opens: Vec<Open>,
    pub(crate) is_closed: bool,
}

pub(crate) struct Open {
    pub(crate) key: DocumentKey,
    pub(crate) document: DocumentId,
    pub(crate) revision: u64,
    pub(crate) line: u64,
    pub(crate) column: u64,
}

fn paint_label(ui: &Ui, rect: Rect, text: &str, color: Color32, font: FontId) -> f32 {
    let text = text.split_ascii_whitespace().collect::<Vec<_>>().join(" ");
    let mut job = egui::text::LayoutJob::simple(text, font, color, rect.width().max(0.0));
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    for section in &mut job.sections {
        section.format.line_height = Some(TEXT_LINE_HEIGHT);
    }
    let galley = ui.painter().layout_job(job);
    let width = galley.size().x;
    let position = rect.left_center() - vec2(0.0, galley.size().y / 2.0);
    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    line_text::paint(&painter, position, galley, color);
    width
}

fn paint_tail(ui: &Ui, rect: &mut Rect, text: &str, color: Color32) {
    let width = ui
        .painter()
        .layout_no_wrap(text.into(), FontId::proportional(TEXT_SIZE), color)
        .size()
        .x
        .min(rect.width().max(0.0));
    let tail = Rect::from_min_max(egui::pos2(rect.right() - width, rect.top()), rect.max);
    paint_label(ui, tail, text, color, FontId::proportional(TEXT_SIZE));
    rect.max.x = (tail.left() - PADDING).max(rect.min.x);
}

struct CountButton<'a> {
    label: &'a str,
    count: usize,
    severity: usize,
    selected: bool,
    icon_color: Color32,
    text_color: Color32,
    opacity: f32,
    size: f32,
    line_height: f32,
    padding: f32,
    height: f32,
    tooltip_align: egui::RectAlign,
}

fn icon_count_button(
    ui: &mut Ui,
    appearance: &Appearance,
    icons: &Icons,
    tooltips: &crate::tooltips::Provider,
    button: CountButton<'_>,
) -> AppResult<Response> {
    let font = FontId::proportional(button.size);
    let text_color = button.text_color.gamma_multiply(button.opacity);
    let text = TabularText::new(
        ui,
        &button.count.to_string(),
        font,
        button.line_height,
        text_color,
    );
    let (rect, response) = ui.allocate_exact_size(
        vec2(
            ICON_SIZE + GAP + text.width + button.padding * 2.0,
            button.height,
        ),
        Sense::click(),
    );
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::Button,
            ui.is_enabled(),
            button.selected,
            button.label,
        )
    });
    if button.selected || response.hovered() {
        ui.painter().rect_filled(
            rect,
            BUTTON_RADIUS,
            (if button.selected {
                appearance.selected
            } else {
                appearance.hover
            })
            .gamma_multiply(button.opacity),
        );
    }
    ui_focus::paint_outline(
        ui,
        &response,
        rect,
        f32::from(BUTTON_RADIUS),
        appearance.focus,
    );
    icons.paint_prepared(
        ui,
        Rect::from_center_size(
            rect.left_center() + vec2(button.padding + ICON_SIZE / 2.0, 0.0),
            vec2(ICON_SIZE, ICON_SIZE),
        ),
        problems_icons::SEVERITIES[button.severity],
        button.icon_color.gamma_multiply(button.opacity),
        0.0,
    )?;
    text.paint(
        ui.painter(),
        rect.left_center() + vec2(button.padding + ICON_SIZE + GAP, 0.0),
    );
    tooltips.show(
        &response,
        button.label,
        button.tooltip_align,
        &appearance.tooltip,
    );
    Ok(response)
}

#[cfg(test)]
#[path = "problems-tests.rs"]
mod tests;

fn group_label(group: &Group) -> String {
    match group.path.as_ref() {
        DocumentKey::File(path) => path.to_string_lossy().into_owned(),
        _ => group.title.clone(),
    }
}

fn group_path(group: &Group) -> String {
    match group.path.as_ref() {
        DocumentKey::File(path) => path.to_string_lossy().into_owned(),
        _ => String::new(),
    }
}
