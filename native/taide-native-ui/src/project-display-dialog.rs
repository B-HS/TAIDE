use egui::{Align, Color32, Id, Rect, RichText, Sense, Stroke, StrokeKind, Ui, Vec2, vec2};
use taide_model::ids::ProjectId;
use taide_model::project::{ProjectDisplay, ProjectDisplayPatch, ProjectRef};

use crate::icons::glyphs::PROJECT_ICONS;
use crate::line_text;
use crate::modal::Composition;
use crate::project_rail::{
    PROJECT_COLOR_TOKENS, PROJECT_LABEL_MAX_CODEPOINTS, ProjectDisplayResolution, ProjectGlyph,
    RailIcon, clamp_project_label, normalize_project_label, paint_project_glyph,
    resolve_project_color_lane, resolve_project_display, resolve_project_icon_name,
};
use crate::shell::ShellColors;
use crate::ui_button::{Size, Spec, Variant};
use crate::ui_command_list::{Navigation, TextSize};
use crate::ui_dialog;
use crate::ui_radio;
use crate::ui_tokens::paint_disc;

pub const DIALOG_ID: &str = "native-project-display";
const SEARCH_ID: &str = "native-project-display-icon-search";
const LABEL_ID: &str = "native-project-display-label";
const ICON_LIST_ID: &str = "native-project-display-icons";
pub(crate) const ROW_GAP: f32 = 12.0;
const MODE_GAP: f32 = 16.0;
const COLOR_LABEL_GAP: f32 = 8.0;
const ICON_COLUMNS: usize = 8;
const ICON_GAP: f32 = 4.0;
const ICON_LIST_PADDING: f32 = 4.0;
const ICON_LIST_MAX_HEIGHT: f32 = 176.0;
const ICON_GLYPH_SIZE: f32 = 16.0;
const LABEL_INPUT_WIDTH: f32 = 96.0;
const SWATCH_SIZE: f32 = 24.0;
const SWATCH_GAP: f32 = 6.0;
const SWATCH_RING_WIDTH: f32 = 2.0;
const SWATCH_RING_OFFSET: f32 = 1.0;
const SWATCH_RING_OFFSET_COLOR: Color32 = Color32::WHITE;
const PREVIEW_SIZE: f32 = 40.0;
const BOX_RADIUS: f32 = 6.0;
const ITEM_RADIUS: f32 = 4.0;
const BORDER_WIDTH: f32 = 1.0;

/// `ProjectDisplayMode`; the three presentations compete for the same 40px rail button.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DisplayMode {
    Icon,
    Label,
    #[default]
    Default,
}

/// Original `DISPLAY_MODE_ORDER` with `DISPLAY_MODE_LABEL_KEY`.
const DISPLAY_MODES: [(DisplayMode, &str); 3] = [
    (DisplayMode::Icon, "project.displayModeIcon"),
    (DisplayMode::Label, "project.displayModeLabel"),
    (DisplayMode::Default, "project.displayModeDefault"),
];

/// `project-display-dialog.tsx`: every field is reset from the stored display on open, and Save
/// sends all three axes with `""` for the ones the chosen mode does not use.
#[derive(Default)]
pub struct ProjectDisplayDialog {
    project: Option<ProjectId>,
    name: String,
    mode: DisplayMode,
    label: String,
    icon: &'static str,
    lane: Option<usize>,
    search: String,
    cursor: usize,
    is_pending: bool,
    focus_label: bool,
    scroll_to_cursor: bool,
    composition: Composition,
    focus: Option<ui_dialog::Focus>,
}

impl ProjectDisplayDialog {
    pub fn open(&mut self, project: &ProjectRef) {
        let display = &project.display;
        self.project = Some(project.id.clone());
        self.name = project.name.clone();
        self.mode = match resolve_project_display(display).glyph {
            ProjectGlyph::Label(_) => DisplayMode::Label,
            ProjectGlyph::Icon(_) => DisplayMode::Icon,
            ProjectGlyph::Default => DisplayMode::Default,
        };
        self.label = clamp_project_label(display.label.as_deref().unwrap_or_default());
        self.icon = resolve_project_icon_name(display.icon.as_deref());
        self.lane = resolve_project_color_lane(display.color.as_deref());
        self.is_pending = false;
        self.focus = None;
        self.select_mode(self.mode);
    }

    pub fn is_open(&self) -> bool {
        self.project.is_some()
    }

    pub fn project(&self) -> Option<&ProjectId> {
        self.project.as_ref()
    }

    pub fn close(&mut self) {
        self.project = None;
        self.is_pending = false;
    }

    /// Settles a submitted save: success closes the dialog, failure keeps every field.
    pub fn finish(&mut self, is_success: bool) {
        if !self.is_pending {
            return;
        }
        self.is_pending = false;
        if is_success {
            self.project = None;
        }
    }

    /// Returns the project and the full patch to write when the user saves.
    pub fn show(
        &mut self,
        context: &egui::Context,
        colors: &ShellColors,
        text: &dyn Fn(&str) -> String,
        icon: &mut dyn FnMut(&Ui, Rect, RailIcon<'_>, Color32),
    ) -> Option<(ProjectId, ProjectDisplayPatch)> {
        let Some(project) = self.project.clone() else {
            self.focus = None;
            return None;
        };
        let mut is_saved = false;
        let mut is_cancelled = false;
        let (title, close, cancel, save) = (
            text("project.displayDialogTitle"),
            text("common.close"),
            text("common.cancel"),
            text("common.save"),
        );
        let tokens = crate::ui_tokens::Tokens::resolve(context);
        let mut focus = self
            .focus
            .take()
            .unwrap_or_else(|| ui_dialog::Focus::capture(context));
        let shown = ui_dialog::dialog(
            context,
            Id::new(DIALOG_ID),
            &mut focus,
            ui_dialog::DialogFrame {
                dialog: &ui_dialog::Dialog {
                    title: &title,
                    description: None,
                    close_label: &close,
                    show_close: true,
                    footer_close: false,
                    max_width: ui_dialog::DEFAULT_WIDTH,
                },
                tokens: &tokens,
                enabled: true,
            },
            |ui, order| {
                row(ui, TextSize::Xs.line_height(), |ui| {
                    ui.spacing_mut().item_spacing.x = MODE_GAP;
                    for (mode, key) in DISPLAY_MODES {
                        let radio = ui_radio::show(
                            ui,
                            self.mode == mode,
                            &text(key),
                            TextSize::Xs,
                            colors.foreground,
                        );
                        order.push(radio.id);
                        if radio.clicked() && self.mode != mode {
                            self.select_mode(mode);
                        }
                    }
                });
                match self.mode {
                    DisplayMode::Icon => {
                        self.icon_picker(ui, colors, text, icon);
                        order.push(Id::new(SEARCH_ID));
                    }
                    DisplayMode::Label => {
                        self.label_field(ui, colors, text);
                        order.push(Id::new(LABEL_ID));
                    }
                    DisplayMode::Default => {}
                }
                order.extend(color_picker(
                    ui,
                    colors,
                    &text("project.displayColor"),
                    &mut self.lane,
                ));
                self.preview_row(ui, colors, text, icon);
                let can_save = self.can_save() && !self.is_pending;
                let buttons = ui_dialog::footer(
                    ui,
                    vec![
                        Spec::new(&cancel, Variant::Outline, Size::Default),
                        Spec::new(&save, Variant::Default, Size::Default).enabled(can_save),
                    ],
                    &tokens,
                );
                order.extend(
                    buttons
                        .iter()
                        .filter(|button| button.enabled())
                        .map(|button| button.id),
                );
                is_cancelled = buttons[0].clicked();
                is_saved = buttons[1].clicked();
            },
            |_, _| (),
        );
        self.focus = Some(focus);
        if is_cancelled || shown.close {
            self.close();
            return None;
        }
        if is_saved && self.can_save() && !self.is_pending {
            self.is_pending = true;
            return Some((project, self.patch()));
        }
        None
    }

    fn select_mode(&mut self, mode: DisplayMode) {
        self.mode = mode;
        self.search.clear();
        self.cursor = 0;
        self.scroll_to_cursor = false;
        self.composition.reset();
        self.focus_label = mode == DisplayMode::Label;
    }

    fn can_save(&self) -> bool {
        self.mode != DisplayMode::Label || !normalize_project_label(&self.label).is_empty()
    }

    fn color_token(&self) -> Option<&'static str> {
        self.lane.map(|lane| PROJECT_COLOR_TOKENS[lane])
    }

    fn preview(&self) -> ProjectDisplayResolution {
        resolve_project_display(&ProjectDisplay {
            icon: (self.mode == DisplayMode::Icon).then(|| self.icon.to_owned()),
            label: (self.mode == DisplayMode::Label).then(|| normalize_project_label(&self.label)),
            color: self.color_token().map(str::to_owned),
        })
    }

    fn patch(&self) -> ProjectDisplayPatch {
        ProjectDisplayPatch {
            icon: Some(if self.mode == DisplayMode::Icon {
                self.icon.to_owned()
            } else {
                String::new()
            }),
            label: Some(if self.mode == DisplayMode::Label {
                normalize_project_label(&self.label)
            } else {
                String::new()
            }),
            color: Some(self.color_token().unwrap_or_default().to_owned()),
        }
    }

    /// The cmdk icon picker: fuzzy-filtered, score-sorted, first match selected after each search,
    /// arrows/Home/End move the selection and Enter or a click chooses it.
    fn icon_picker(
        &mut self,
        ui: &mut Ui,
        colors: &ShellColors,
        text: &dyn Fn(&str) -> String,
        icon: &mut dyn FnMut(&Ui, Rect, RailIcon<'_>, Color32),
    ) {
        egui::Frame::NONE
            .stroke(Stroke::new(BORDER_WIDTH, colors.border))
            .corner_radius(BOX_RADIUS)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let search_id = Id::new(SEARCH_ID);
                let events = ui.input(|input| input.events.clone());
                let is_composing = self.composition.observe(&events);
                let has_focus = ui.memory(|memory| memory.has_focus(search_id));
                let steps = if has_focus && !is_composing {
                    crate::ui_command_list::take(ui.ctx(), |step| step != Navigation::Dismiss)
                } else {
                    Vec::new()
                };
                let (row, _) = ui.allocate_exact_size(
                    vec2(ui.available_width(), crate::ui_command_list::INPUT_HEIGHT),
                    Sense::hover(),
                );
                let layout = crate::ui_command_list::paint_input(
                    ui.painter(),
                    row,
                    colors.border,
                    colors.foreground,
                );
                let search = crate::ui_command_list::show_field(
                    ui,
                    layout.field,
                    crate::ui_command_list::field(
                        &mut self.search,
                        search_id,
                        crate::ui_command_list::TextSize::Xs,
                        colors.foreground,
                        &text("project.displayIconSearch"),
                    ),
                    colors.muted,
                );
                if search.changed() {
                    self.cursor = 0;
                }
                let matches = icon_matches(&self.search);
                let last = matches.len().saturating_sub(1);
                let previous = self.cursor;
                self.cursor = self.cursor.min(last);
                for step in steps.iter().copied() {
                    if let Some(index) =
                        crate::ui_command_list::target(Some(self.cursor), matches.len(), step)
                    {
                        self.cursor = index;
                    }
                }
                self.scroll_to_cursor |= self.cursor != previous;
                if steps.contains(&Navigation::Activate)
                    && let Some(name) = matches.get(self.cursor)
                {
                    self.icon = name;
                }
                if matches.is_empty() {
                    crate::ui_command_list::empty(
                        ui,
                        &text("palette.noResults"),
                        crate::ui_command_list::Empty::Compact,
                        colors.muted,
                    );
                    return;
                }
                egui::ScrollArea::vertical()
                    .id_salt(ICON_LIST_ID)
                    .max_height(ICON_LIST_MAX_HEIGHT)
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                    .show(ui, |ui| self.icon_grid(ui, &matches, colors, icon));
            });
    }

    fn icon_grid(
        &mut self,
        ui: &mut Ui,
        matches: &[&'static str],
        colors: &ShellColors,
        icon: &mut dyn FnMut(&Ui, Rect, RailIcon<'_>, Color32),
    ) {
        let columns = ICON_COLUMNS as f32;
        let width = ui.available_width();
        let cell = (width - 2.0 * ICON_LIST_PADDING - ICON_GAP * (columns - 1.0)) / columns;
        let rows = matches.len().div_ceil(ICON_COLUMNS) as f32;
        let height = rows * cell + (rows - 1.0).max(0.0) * ICON_GAP + 2.0 * ICON_LIST_PADDING;
        let (area, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        let is_pointer_moving = ui.input(|input| input.pointer.is_moving());
        for (index, name) in matches.iter().copied().enumerate() {
            let offset = vec2(
                (index % ICON_COLUMNS) as f32 * (cell + ICON_GAP),
                (index / ICON_COLUMNS) as f32 * (cell + ICON_GAP),
            );
            let rect = Rect::from_min_size(
                area.min + Vec2::splat(ICON_LIST_PADDING) + offset,
                Vec2::splat(cell),
            );
            let response = ui.interact(rect, Id::new(ICON_LIST_ID).with(name), Sense::click());
            let is_chosen = self.icon == name;
            response.widget_info(|| {
                egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, is_chosen, name)
            });
            if response.hovered() && is_pointer_moving {
                self.cursor = index;
            }
            if response.clicked() {
                self.cursor = index;
                self.icon = name;
            }
            let is_selected = self.cursor == index;
            if is_selected {
                crate::ui_command_list::paint_selected(
                    ui.painter(),
                    rect,
                    1.0,
                    &crate::ui_tokens::Tokens::resolve(ui.ctx()),
                );
            } else if self.icon == name {
                ui.painter().rect(
                    rect,
                    ITEM_RADIUS,
                    colors.rail.item_active,
                    Stroke::new(BORDER_WIDTH, colors.rail.accent),
                    StrokeKind::Inside,
                );
            }
            icon(
                ui,
                Rect::from_center_size(rect.center(), Vec2::splat(ICON_GLYPH_SIZE)),
                RailIcon::Project(Some(name)),
                colors.foreground,
            );
            if is_selected && std::mem::take(&mut self.scroll_to_cursor) {
                ui.scroll_to_rect(rect, None);
            }
        }
    }

    fn label_field(&mut self, ui: &mut Ui, colors: &ShellColors, text: &dyn Fn(&str) -> String) {
        ui_dialog::input_row(ui, TextSize::Xs, |ui| {
            ui.spacing_mut().item_spacing.x = ROW_GAP;
            let mut is_focused =
                input_label(ui, &text("project.displayLabelField"), colors.foreground);
            let response = ui_dialog::input(
                ui,
                &mut self.label,
                TextSize::Xs,
                Align::Center,
                "",
                |edit| {
                    edit.id(Id::new(LABEL_ID))
                        .char_limit(PROJECT_LABEL_MAX_CODEPOINTS)
                        .desired_width(LABEL_INPUT_WIDTH)
                },
            );
            if response.changed() {
                self.label = clamp_project_label(&self.label);
            }
            is_focused |= input_label(ui, &text("project.displayLabelHint"), colors.muted);
            if std::mem::take(&mut self.focus_label) || is_focused {
                response.request_focus();
            }
        });
    }

    fn preview_row(
        &self,
        ui: &mut Ui,
        colors: &ShellColors,
        text: &dyn Fn(&str) -> String,
        icon: &mut dyn FnMut(&Ui, Rect, RailIcon<'_>, Color32),
    ) {
        row(ui, PREVIEW_SIZE, |ui| {
            ui.spacing_mut().item_spacing.x = ROW_GAP;
            ui.add(small_text(&text("project.displayPreview"), colors.muted));
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(PREVIEW_SIZE), Sense::hover());
            let painter = ui.painter().clone();
            painter.rect_filled(rect, BOX_RADIUS, colors.sidebar);
            let preview = self.preview();
            let color = preview
                .lane
                .map_or(colors.muted, |lane| colors.rail.lanes[lane]);
            paint_project_glyph(ui, &painter, rect, &preview, color, icon);
            ui.add(
                small_text(&self.name, colors.foreground)
                    .truncate()
                    .show_tooltip_when_elided(false),
            );
        });
    }
}

fn row<R>(ui: &mut Ui, height: f32, content: impl FnOnce(&mut Ui) -> R) -> R {
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), height),
        egui::Layout::left_to_right(Align::Center),
        content,
    )
    .inner
}

fn small_text(text: &str, color: Color32) -> line_text::Label {
    line_text::Label::new(
        RichText::new(text)
            .size(TextSize::Xs.font_size())
            .line_height(Some(TextSize::Xs.line_height()))
            .color(color),
    )
}

/// The text beside an input inside its `<label>` and whether it was clicked, which focuses the
/// input. The caller requests that focus after drawing the input, which drops its focus on a click
/// elsewhere.
pub(crate) fn input_label(ui: &mut Ui, text: &str, color: Color32) -> bool {
    ui.add(
        small_text(text, color)
            .selectable(false)
            .sense(Sense::CLICK),
    )
    .clicked()
}

/// The twelve `PROJECT_COLOR_TOKENS` swatches the display and group dialogs share: a press toggles
/// the lane and the pressed one wears the accent ring. Returns the swatches in Tab order.
pub(crate) fn color_picker(
    ui: &mut Ui,
    colors: &ShellColors,
    title: &str,
    selected: &mut Option<usize>,
) -> Vec<Id> {
    let mut swatches = Vec::new();
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = COLOR_LABEL_GAP;
        ui.add(small_text(title, colors.foreground));
        swatch_row(ui, colors, title, selected, &mut swatches);
    });
    swatches
}

fn swatch_row(
    ui: &mut Ui,
    colors: &ShellColors,
    title: &str,
    selected: &mut Option<usize>,
    swatches: &mut Vec<Id>,
) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(SWATCH_GAP);
        for (lane, fill) in colors.rail.lanes.iter().copied().enumerate() {
            let (rect, response) = ui.allocate_exact_size(Vec2::splat(SWATCH_SIZE), Sense::click());
            swatches.push(response.id);
            let is_pressed = *selected == Some(lane);
            let label = format!("{title} {}", lane + 1);
            response.widget_info(|| {
                egui::WidgetInfo::selected(egui::WidgetType::Button, true, is_pressed, &label)
            });
            if response.clicked() {
                *selected = (!is_pressed).then_some(lane);
            }
            let radius = SWATCH_SIZE / 2.0;
            let painter = ui.painter();
            let offset_radius = radius + SWATCH_RING_OFFSET;
            let disc = |radius: f32, fill: Color32| {
                paint_disc(painter, rect.center(), radius, fill);
            };
            if *selected == Some(lane) {
                disc(offset_radius + SWATCH_RING_WIDTH, colors.rail.accent);
                disc(offset_radius, SWATCH_RING_OFFSET_COLOR);
            }
            disc(radius, colors.border);
            disc(radius - BORDER_WIDTH, fill);
            crate::ui_focus::paint_outline(ui, &response, rect, radius, colors.focus_border);
        }
    });
}

/// cmdk's default filter over the icon ids: positive `commandScore` only, best first, catalog order
/// kept for ties and for an empty search.
fn icon_matches(search: &str) -> Vec<&'static str> {
    if search.is_empty() {
        return PROJECT_ICONS.iter().map(|(id, _)| *id).collect();
    }
    let mut scored = PROJECT_ICONS
        .iter()
        .map(|(id, _)| (*id, crate::command_score::score(id, search)))
        .filter(|(_, score)| *score > 0.0)
        .collect::<Vec<_>>();
    scored.sort_by(|left, right| right.1.total_cmp(&left.1));
    scored.into_iter().map(|(id, _)| id).collect()
}

#[cfg(test)]
#[path = "project-display-dialog-tests.rs"]
mod tests;
