use std::{collections::HashMap, time::Duration};

use super::Instant;
use egui::{self, Align, Color32, Event, FontId, Id, Key, Layout, RichText, Stroke};
use taide_model::{error::AppResult, locale::ResolvedLocale, theme::ResolvedTheme};

use super::{
    font_families, line_text, ui_button, ui_command_list, ui_dialog, ui_focus, ui_scroll,
    ui_tokens::{BORDER_WIDTH, RADIUS_SM, Tokens},
};
use crate::keybinding_search::{Search, label};
use crate::keymap::{
    Context,
    catalog::{
        self, ConflictIndex, Overrides, Row,
        capture::{Capture, Effect, Target},
    },
};
use crate::modal::{self, Composition, FocusReturn};
use crate::presentation::{color, message};
use crate::settings_view::input::{self, PanelInput};

use crate::ui_icons::{Icon, Icons};

const CONTEXT_POLL: Duration = Duration::from_millis(500);
/// The minimum interval between two `when` context samples taken while the editor is closed.
#[cfg(any(test, feature = "inspection"))]
pub const INSPECTION_CONTEXT_POLL: Duration = CONTEXT_POLL;
const MAX_WIDTH: f32 = 768.0;
const SCREEN_MARGIN: f32 = 16.0;
const HEIGHT_RATIO: f32 = 0.7;
const PADDING: i8 = 24;
const SECTION_GAP: f32 = 16.0;
const ROW_GAP: f32 = 4.0;
const ROW_PADDING_X: i8 = 12;
const ROW_PADDING_Y: i8 = 6;
const LIST_PADDING_RIGHT: f32 = 8.0;
const SMALL_FONT: f32 = 12.0;
const SMALL_LINE_HEIGHT: f32 = 16.0;
const PILL_LINE_HEIGHT: f32 = 511.0 / 32.0;
const DETAIL_FONT: f32 = 10.0;
const DETAIL_LINE_HEIGHT: f32 = 15.0;
const ROW_DETAIL_LINE_HEIGHT: f32 = DETAIL_FONT * SMALL_LINE_HEIGHT / SMALL_FONT;
const WIDE_LETTER_SPACING: f32 = DETAIL_FONT * 0.025;
const TITLE_FONT: f32 = 18.0;
const ROW_CONTROL_GAP: f32 = 12.0;
const ICON_BUTTON_SIZE: f32 = 24.0;
const CONTROL_GAP: f32 = 4.0;
const BINDING_GAP: f32 = 6.0;
const LABEL_GAP: f32 = 2.0;
const BUTTON_PADDING: f32 = 8.0;
const INPUT_PADDING: egui::Vec2 = egui::vec2(8.0, 4.0);
const PILL_PADDING: egui::Vec2 = egui::vec2(8.0, 2.0);
const CHIP_PADDING: egui::Vec2 = egui::vec2(6.0, 2.0);
const BADGE_PADDING: egui::Vec2 = egui::vec2(4.0, 2.0);
const BADGE_OPACITY: f32 = 0.15;
const BODY_FONT: f32 = 13.0;
const BODY_LINE_HEIGHT: f32 = 19.5;
const SEARCH_GAP: f32 = 8.0;
const PILL_RADIUS: f32 = 255.0;
const ACTIVE_WARNING_BORDER_OPACITY: f32 = 0.4;

fn reveal_focused_control(response: &egui::Response) {
    if response.has_focus() && !response.interact_rect.contains_rect(response.rect) {
        response.scroll_to_me_animation(None, egui::style::ScrollAnimation::none());
    }
}

fn register_focus_control(order: &mut Vec<Id>, response: &egui::Response) {
    if response.enabled() && response.sense.is_focusable() {
        order.push(response.id);
    }
}

fn can_unbind(row: &Row) -> bool {
    !row.binding.key().is_empty()
        || row
            .default_binding_label
            .as_ref()
            .is_some_and(|label| !label.is_empty())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum RowControlKind {
    ResolveConflict,
    Capture,
    Confirm,
    Change,
    Reset,
    Unbind,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct RowControl {
    row: String,
    kind: RowControlKind,
}

impl RowControl {
    fn new(row: &Row, kind: RowControlKind) -> Self {
        Self {
            row: row.id.clone(),
            kind,
        }
    }

    fn scope(&self, context: &egui::Context) -> egui::UiBuilder {
        egui::UiBuilder::new().id(Id::new((
            "native-keybinding-control",
            context.viewport_id(),
            self,
        )))
    }
}

#[derive(Clone, PartialEq, Eq)]
enum TabTarget {
    Widget(Id),
    Row(RowControl),
}

pub struct Appearance {
    foreground: Color32,
    muted: Color32,
    border: Color32,
    active: Color32,
    accent: Color32,
    warning: Color32,
    focus: Color32,
    input: Color32,
    input_border: Color32,
}

impl Appearance {
    pub fn new(theme: &ResolvedTheme) -> AppResult<Self> {
        Ok(Self {
            foreground: color(theme, "app.foreground")?,
            muted: color(theme, "appSidebar.iconDefault")?,
            border: color(theme, "app.border")?,
            active: color(theme, "appSidebar.itemActive")?,
            accent: color(theme, "app.accent")?,
            warning: color(theme, "statusIndicator.warning")?,
            focus: color(theme, "app.focusBorder")?,
            input: color(theme, "panel.inputBackground")?,
            input_border: color(theme, "panel.inputBorder")?,
        })
    }
}

struct TextBox {
    font: FontId,
    line_height: f32,
    padding: egui::Vec2,
    radius: f32,
    fill: Color32,
    foreground: Color32,
    border: Option<Color32>,
}

impl TextBox {
    fn inset(&self) -> egui::Vec2 {
        let border = if self.border.is_some() {
            BORDER_WIDTH
        } else {
            0.0
        };
        self.padding + egui::Vec2::splat(border)
    }

    fn show(
        &self,
        ui: &mut egui::Ui,
        text: String,
        width: Option<f32>,
        sense: egui::Sense,
    ) -> egui::Response {
        let mut job = egui::text::LayoutJob::simple_singleline(
            text.clone(),
            self.font.clone(),
            self.foreground,
        );
        for section in &mut job.sections {
            section.format.line_height = Some(self.line_height);
        }
        let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
        let inset = self.inset();
        let size = egui::vec2(
            width.unwrap_or(galley.size().x + inset.x * 2.0),
            self.line_height + inset.y * 2.0,
        );
        let response = ui.allocate_response(size, sense);
        let role = if sense.senses_click() {
            egui::WidgetType::Button
        } else {
            egui::WidgetType::Label
        };
        response.widget_info(|| egui::WidgetInfo::labeled(role, response.enabled(), text.as_str()));
        if ui.is_rect_visible(response.rect) {
            ui.painter().rect(
                response.rect,
                self.radius,
                self.fill,
                self.border
                    .map_or(Stroke::NONE, |color| Stroke::new(BORDER_WIDTH, color)),
                egui::StrokeKind::Inside,
            );
            line_text::paint(
                &ui.painter_at(response.rect),
                egui::pos2(
                    response.rect.left() + inset.x,
                    response.rect.center().y - galley.size().y / 2.0,
                ),
                galley,
                self.foreground,
            );
        }
        response
    }
}

fn small_text(text: impl Into<String>, color: Color32) -> RichText {
    RichText::new(text)
        .size(SMALL_FONT)
        .line_height(Some(SMALL_LINE_HEIGHT))
        .color(color)
}

fn detail_text(text: impl Into<String>, line_height: f32, color: Color32) -> RichText {
    RichText::new(text)
        .size(DETAIL_FONT)
        .line_height(Some(line_height))
        .color(color)
}

fn line(text: RichText) -> line_text::Label {
    line_text::Label::new(text).show_tooltip_when_elided(false)
}

#[derive(Default)]
pub struct Output {
    pub saves: Vec<Overrides>,
    pub warnings: Vec<String>,
    pub started_capture: bool,
    tooltip_triggers: Vec<(&'static str, egui::Response)>,
}

impl Output {
    pub fn show_tooltips(
        &self,
        locale: &ResolvedLocale,
        provider: &crate::tooltips::Provider,
        appearance: &crate::tooltips::Appearance,
    ) {
        for (key, response) in &self.tooltip_triggers {
            provider.show(
                response,
                &message(locale, key, &[]),
                egui::RectAlign::BOTTOM,
                appearance,
            );
        }
    }
}

pub struct Editor {
    open: bool,
    mounted: bool,
    query: String,
    capture: Capture,
    conflicts_only: bool,
    unassigned_only: bool,
    context_keys: Vec<&'static str>,
    polled_at: Option<Instant>,
    previous_focus: FocusReturn,
    capture_focus: Option<Id>,
    search_focus: Option<Id>,
    close_focus: Option<Id>,
    focus_order: Vec<Id>,
    focus_rows: HashMap<Id, RowControl>,
    focus_target: Option<RowControl>,
    rows_scroll: Option<(Id, Vec<String>)>,
    focus_next: bool,
    search_focus_next: bool,
    raw_overrides: Option<Option<String>>,
    overrides: Overrides,
    rows: Vec<Row>,
    search: Search,
    appearance: Appearance,
    icons: Icons,
    composition: Composition,
    is_mac: bool,
    disables_unavailable_rows: bool,
}

#[cfg(feature = "inspection")]
pub struct KeybindingInspection {
    pub open: bool,
    pub capturing: bool,
    pub query: String,
    pub focused: Option<String>,
    pub targets: std::collections::BTreeMap<String, egui::Rect>,
    pub hit_targets: Vec<String>,
}

impl Editor {
    #[cfg(feature = "inspection")]
    pub fn inspection(&self, context: &egui::Context) -> KeybindingInspection {
        let focused = context.memory(|memory| memory.focused());
        let controls = [
            ("search".to_owned(), self.search_focus),
            ("close".to_owned(), self.close_focus),
            ("capture".to_owned(), self.capture_focus),
        ]
        .into_iter()
        .filter_map(|(label, id)| id.map(|id| (label, id)))
        .chain(
            self.focus_rows
                .iter()
                .map(|(id, control)| (format!("row:{}:{:?}", control.row, control.kind), *id)),
        );
        let mut inspection = KeybindingInspection {
            open: self.open,
            capturing: self.is_capturing(),
            query: self.query.clone(),
            focused: None,
            targets: std::collections::BTreeMap::new(),
            hit_targets: Vec::new(),
        };
        if !self.open {
            return inspection;
        }
        for (label, id) in controls {
            let Some(response) = context.read_response(id) else {
                continue;
            };
            if !response.enabled() || !response.interact_rect.is_positive() {
                continue;
            }
            if focused == Some(id) {
                inspection.focused = Some(label.clone());
            }
            if response.contains_pointer() {
                inspection.hit_targets.push(label.clone());
            }
            inspection.targets.insert(label, response.interact_rect);
        }
        inspection
    }

    /// The `when` context keys last sampled while the editor was closed.
    #[cfg(any(test, feature = "inspection"))]
    pub fn inspection_context_keys(&self) -> &[&'static str] {
        &self.context_keys
    }

    /// The control that receives keys while a binding is being captured.
    #[cfg(any(test, feature = "inspection"))]
    pub fn inspection_capture_focus(&self) -> Option<Id> {
        self.capture_focus
    }

    /// Whether a key captured for search by key is held.
    #[cfg(any(test, feature = "inspection"))]
    pub fn inspection_has_searched_key(&self) -> bool {
        self.capture.searched_key.is_some()
    }

    /// The texture the editor painted `icon` with.
    #[cfg(any(test, feature = "inspection"))]
    pub fn inspection_icon_texture(&self, icon: Icon) -> Option<egui::TextureId> {
        self.icons.texture_id(icon)
    }

    /// The ids of the rows the current filters show, in display order.
    #[cfg(any(test, feature = "inspection"))]
    pub fn inspection_visible_row_ids(&self, locale: &ResolvedLocale) -> Vec<&str> {
        self.visible_rows(locale, &ConflictIndex::new(&self.rows, self.is_mac))
            .into_iter()
            .map(|index| self.rows[index].id.as_str())
            .collect()
    }

    fn prepare_row_focus(&self, ui: &egui::Ui, control: &RowControl) {
        if self.focus_target.as_ref() == Some(control) {
            ui.ctx()
                .memory_mut(|memory| memory.request_focus(ui.next_auto_id()));
        }
    }

    fn register_row_control(&mut self, row: &Row, kind: RowControlKind, response: &egui::Response) {
        register_focus_control(&mut self.focus_order, response);
        if response.enabled() && response.sense.is_focusable() {
            self.focus_rows
                .insert(response.id, RowControl::new(row, kind));
        }
    }

    fn tab_targets(&self, locale: &ResolvedLocale) -> Vec<TabTarget> {
        let mut targets = self
            .focus_order
            .iter()
            .filter(|id| !self.focus_rows.contains_key(id) && Some(**id) != self.close_focus)
            .map(|id| TabTarget::Widget(*id))
            .collect::<Vec<_>>();
        let conflicts = ConflictIndex::new(&self.rows, self.is_mac);
        for index in self.visible_rows(locale, &conflicts) {
            let row = &self.rows[index];
            if self.is_row_disabled(row) {
                continue;
            }
            let mut kinds = Vec::new();
            if conflicts.find(row).is_some() {
                kinds.push(RowControlKind::ResolveConflict);
            }
            if let Some(Target::Row { id, first }) = &self.capture.target
                && *id == row.id
            {
                kinds.push(RowControlKind::Capture);
                if first.is_some() {
                    kinds.push(RowControlKind::Confirm);
                }
            }
            kinds.push(RowControlKind::Change);
            if row.is_overridden {
                kinds.push(RowControlKind::Reset);
            }
            if can_unbind(row) {
                kinds.push(RowControlKind::Unbind);
            }
            targets.extend(
                kinds
                    .into_iter()
                    .map(|kind| TabTarget::Row(RowControl::new(row, kind))),
            );
        }
        if let Some(close) = self.close_focus {
            targets.push(TabTarget::Widget(close));
        }
        targets
    }

    fn filter_button(
        &self,
        ui: &mut egui::Ui,
        text: String,
        selected: bool,
        warning: bool,
    ) -> egui::Response {
        let (fill, foreground, border) = match (selected, warning) {
            (true, true) => (
                self.appearance.warning.gamma_multiply(BADGE_OPACITY),
                self.appearance.warning,
                self.appearance
                    .warning
                    .gamma_multiply(ACTIVE_WARNING_BORDER_OPACITY),
            ),
            (true, false) => (
                self.appearance.active,
                self.appearance.foreground,
                self.appearance.border,
            ),
            (false, _) => (
                Color32::TRANSPARENT,
                self.appearance.muted,
                self.appearance.border,
            ),
        };
        let pill = TextBox {
            font: FontId::proportional(SMALL_FONT),
            line_height: PILL_LINE_HEIGHT,
            padding: PILL_PADDING,
            radius: PILL_RADIUS,
            fill,
            foreground,
            border: Some(border),
        };
        let response = pill.show(ui, text, None, egui::Sense::click());
        let focus = self.appearance.focus;
        ui_focus::paint_outline(ui, &response, response.rect, PILL_RADIUS, focus);
        response
    }

    fn text_button(
        &self,
        ui: &mut egui::Ui,
        row: &Row,
        kind: RowControlKind,
        spec: ui_button::Spec<'_>,
    ) -> egui::Response {
        let control = RowControl::new(row, kind);
        let response = ui
            .scope_builder(control.scope(ui.ctx()), |ui| {
                self.prepare_row_focus(ui, &control);
                ui_button::show(ui, spec, &Tokens::resolve(ui.ctx()))
            })
            .inner;
        reveal_focused_control(&response);
        response
    }

    fn badge(&self, ui: &mut egui::Ui, text: String, color: Color32) {
        TextBox {
            font: FontId::proportional(DETAIL_FONT),
            line_height: ROW_DETAIL_LINE_HEIGHT,
            padding: BADGE_PADDING,
            radius: RADIUS_SM,
            fill: color.gamma_multiply(BADGE_OPACITY),
            foreground: color,
            border: None,
        }
        .show(ui, text, None, egui::Sense::hover());
    }

    fn caption(&self, key: &str, locale: &ResolvedLocale) -> RichText {
        detail_text(
            message(locale, key, &[]).to_uppercase(),
            DETAIL_LINE_HEIGHT,
            self.appearance.muted,
        )
        .extra_letter_spacing(WIDE_LETTER_SPACING)
    }

    fn capture_box(&self, font_size: f32, line_height: f32) -> TextBox {
        TextBox {
            font: FontId::monospace(font_size),
            line_height,
            padding: INPUT_PADDING,
            radius: RADIUS_SM,
            fill: self.appearance.active,
            foreground: self.appearance.foreground,
            border: Some(self.appearance.focus),
        }
    }

    fn icon_button(
        &self,
        ui: &mut egui::Ui,
        row: &Row,
        kind: RowControlKind,
        icon: Icon,
    ) -> egui::Response {
        let control = RowControl::new(row, kind);
        let response = ui
            .scope_builder(control.scope(ui.ctx()), |ui| {
                self.prepare_row_focus(ui, &control);
                ui_button::show(
                    ui,
                    ui_button::Spec {
                        label: None,
                        ..ui_button::Spec::new(
                            "",
                            ui_button::Variant::Ghost,
                            ui_button::Size::IconXs,
                        )
                    }
                    .icon(
                        self.icons.image(icon, self.appearance.foreground),
                        Some(icon.size()),
                    ),
                    &Tokens::resolve(ui.ctx()),
                )
            })
            .inner;
        reveal_focused_control(&response);
        response
    }

    pub fn new(theme: &ResolvedTheme, collation_locale: &str, is_mac: bool) -> AppResult<Self> {
        Self::with_appearance(Appearance::new(theme)?, collation_locale, is_mac)
    }

    pub fn with_appearance(
        appearance: Appearance,
        collation_locale: &str,
        is_mac: bool,
    ) -> AppResult<Self> {
        Ok(Self {
            open: false,
            mounted: false,
            query: String::new(),
            capture: Capture::default(),
            conflicts_only: false,
            unassigned_only: false,
            context_keys: Vec::new(),
            polled_at: None,
            previous_focus: FocusReturn::default(),
            capture_focus: None,
            search_focus: None,
            close_focus: None,
            focus_order: Vec::new(),
            focus_rows: HashMap::new(),
            focus_target: None,
            rows_scroll: None,
            focus_next: false,
            search_focus_next: false,
            raw_overrides: None,
            overrides: Overrides::default(),
            rows: Vec::new(),
            search: Search::new(collation_locale)?,
            appearance,
            icons: Icons::new()?,
            composition: Composition::default(),
            is_mac,
            disables_unavailable_rows: false,
        })
    }

    /// Dims the rows of commands without a native execution path and blocks editing them while
    /// they stay searchable.
    pub fn with_unavailable_rows_disabled(mut self) -> Self {
        self.disables_unavailable_rows = true;
        self
    }

    fn is_row_disabled(&self, row: &Row) -> bool {
        self.disables_unavailable_rows && row.is_unavailable
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn set_appearance(&mut self, appearance: Appearance) {
        self.appearance = appearance;
    }

    /// Replaces the appearance and returns the previous one, so a window can draw with its
    /// own theme and hand the shared one back.
    pub fn swap_appearance(&mut self, appearance: Appearance) -> Appearance {
        std::mem::replace(&mut self.appearance, appearance)
    }
    pub fn is_capturing(&self) -> bool {
        self.open && self.capture.target.is_some()
    }

    pub fn open(&mut self, context: &egui::Context) {
        if self.open {
            return;
        }
        self.previous_focus.capture(context);
        self.open = true;
        self.mounted = true;
        self.search_focus_next = true;
        context.request_repaint();
    }

    pub fn dismiss(&mut self, context: &egui::Context) {
        if self.open {
            self.close(context);
        }
    }

    pub fn observe_closed(&mut self, scope: Context, now: Instant) {
        if !self.mounted
            || self.open
            || self
                .polled_at
                .is_some_and(|last| now.saturating_duration_since(last) < CONTEXT_POLL)
        {
            return;
        }
        self.context_keys.clear();
        if scope.editor {
            self.context_keys.push("editorTextFocus");
        }
        if scope.terminal {
            self.context_keys.push("terminalFocus");
        }
        self.polled_at = Some(now);
    }

    fn close(&mut self, context: &egui::Context) {
        self.open = false;
        self.query.clear();
        self.capture = Capture::default();
        self.conflicts_only = false;
        self.unassigned_only = false;
        self.capture_focus = None;
        self.search_focus = None;
        self.close_focus = None;
        self.focus_order.clear();
        self.focus_rows.clear();
        self.focus_target = None;
        self.rows_scroll = None;
        self.focus_next = false;
        self.search_focus_next = false;
        self.polled_at = None;
        self.composition.reset();
        self.previous_focus.release(context, true);
        context.request_repaint();
    }

    fn visible_rows(&self, locale: &ResolvedLocale, conflicts: &ConflictIndex<'_>) -> Vec<usize> {
        let ordered = self.search.ordered_indices(&self.rows, locale);
        let ordered = if self.query.is_empty() {
            ordered
        } else {
            let labels = ordered
                .iter()
                .map(|index| {
                    format!(
                        "{} {}",
                        label(&self.rows[*index], locale),
                        self.rows[*index].id
                    )
                })
                .collect::<Vec<_>>();
            self.search
                .filter(&self.query, &labels)
                .into_iter()
                .map(|ranked| ordered[ranked.index])
                .collect()
        };
        ordered
            .into_iter()
            .filter(|index| {
                let row = &self.rows[*index];
                if let Some(binding) = &self.capture.searched_key
                    && (row.binding.key().is_empty()
                        || !row
                            .binding
                            .matches(&binding.event(self.is_mac), self.is_mac))
                {
                    return false;
                }
                (!self.conflicts_only || conflicts.find(row).is_some())
                    && (!self.unassigned_only || row.is_unassigned())
            })
            .collect()
    }

    fn apply_effect(&mut self, effect: Effect, locale: &ResolvedLocale, output: &mut Output) {
        match effect {
            Effect::None => (),
            Effect::Warning(key) => output.warnings.push(message(locale, key, &[])),
            Effect::Assign { id, binding } => {
                if let Some(row) = self.rows.iter().find(|row| row.id == id)
                    && let Some(conflict) = ConflictIndex::new(&self.rows, self.is_mac)
                        .find(&row.with_binding(binding.clone()))
                {
                    output.warnings.push(message(
                        locale,
                        "settings.keymapConflictWarning",
                        &[("action", &label(conflict, locale))],
                    ));
                }
                output.saves.push(self.overrides.assign(&id, &binding));
            }
        }
    }

    pub fn show(
        &mut self,
        context: &egui::Context,
        locale: &ResolvedLocale,
        raw_overrides: Option<&str>,
        enabled: bool,
    ) -> AppResult<Output> {
        let mut output = Output::default();
        if !self.open {
            self.previous_focus.settle(context);
            return Ok(output);
        }
        self.icons.prepare(context)?;
        if self
            .raw_overrides
            .as_ref()
            .is_none_or(|previous| previous.as_deref() != raw_overrides)
        {
            let overrides = Overrides::parse(raw_overrides);
            let rows = catalog::rows(&overrides, self.is_mac)?;
            self.raw_overrides = Some(raw_overrides.map(str::to_owned));
            self.overrides = overrides;
            self.rows = rows;
        }
        let was_capturing = self.is_capturing();
        let container_focus = Id::new(("native-keybinding-focus-container", context.viewport_id()));
        let previous_focus = context.memory(|memory| memory.focused());
        let previous_row_focus = previous_focus.filter(|id| self.focus_rows.contains_key(id));
        let targets = self.tab_targets(locale);
        if enabled
            && previous_row_focus
                .is_some_and(|id| !targets.contains(&TabTarget::Row(self.focus_rows[&id].clone())))
        {
            context.memory_mut(|memory| {
                memory.move_focus(egui::FocusDirection::None);
                memory.request_focus(container_focus);
            });
        }
        let is_composing = context.input(|input| self.composition.observe(&input.raw.events));
        if !context.input(|input| input.raw.focused) {
            self.capture.blur();
        }
        let mut captured = Vec::new();
        let mut escape = false;
        let has_popup = egui::Popup::is_any_open(context);
        if enabled && !has_popup {
            if was_capturing {
                context.memory_mut(|memory| memory.move_focus(egui::FocusDirection::None));
            }
            context.input_mut(|input| {
                input.events.retain(|event| {
                    if matches!(
                        event,
                        Event::Key {
                            key: Key::Escape,
                            pressed: true,
                            ..
                        }
                    ) {
                        escape = true;
                        return false;
                    }
                    if was_capturing
                        && matches!(
                            event,
                            Event::Key { .. }
                                | Event::Text(_)
                                | Event::Copy
                                | Event::Cut
                                | Event::Paste(_)
                        )
                    {
                        captured.push(event.clone());
                        return false;
                    }
                    true
                })
            });
        }
        let should_escape = escape && !is_composing && !has_popup;
        if enabled && !was_capturing && !has_popup && !is_composing {
            let focused = context.memory(|memory| memory.focused());
            let target = context.input(|input| {
                input.events.iter().find_map(|event| {
                    let Event::Key {
                        key: Key::Tab,
                        pressed: true,
                        modifiers,
                        ..
                    } = event
                    else {
                        return None;
                    };
                    if modifiers.alt || modifiers.ctrl || modifiers.command || modifiers.mac_cmd {
                        return None;
                    }
                    if focused == Some(container_focus) {
                        if modifiers.shift {
                            return Some(TabTarget::Widget(container_focus));
                        }
                        return targets.first().cloned();
                    }
                    let focused = focused.map(|id| {
                        self.focus_rows
                            .get(&id)
                            .map(|control| TabTarget::Row(control.clone()))
                            .unwrap_or(TabTarget::Widget(id))
                    })?;
                    let index = targets.iter().position(|target| *target == focused)?;
                    if modifiers.shift {
                        let previous = index.checked_sub(1).unwrap_or(targets.len() - 1);
                        return Some(targets[previous].clone());
                    }
                    Some(targets[(index + 1) % targets.len()].clone())
                })
            });
            if let Some(target) = target {
                context.memory_mut(|memory| {
                    memory.move_focus(egui::FocusDirection::None);
                });
                match target {
                    TabTarget::Widget(id) => context.memory_mut(|memory| memory.request_focus(id)),
                    TabTarget::Row(control) => self.focus_target = Some(control),
                }
                context.input_mut(|input| {
                    input.events.retain(|event| {
                        !matches!(
                            event,
                            Event::Key {
                                key: Key::Tab,
                                pressed: true,
                                modifiers,
                                ..
                            } if !modifiers.alt && !modifiers.ctrl && !modifiers.command && !modifiers.mac_cmd
                        )
                    })
                });
            }
        }
        self.focus_order.clear();
        self.focus_rows.clear();
        let dialog = ui_dialog::surface(
            context,
            Id::new("native-keybindings-editor"),
            &Tokens::resolve(context),
            self.previous_focus.origin(),
        );
        let response = dialog.show(context, |ui| {
            let available = context.content_rect().size();
            let width = (available.x - SCREEN_MARGIN * 2.0).min(MAX_WIDTH)
                - (f32::from(PADDING) + BORDER_WIDTH) * 2.0;
            let height = available.y * HEIGHT_RATIO - (f32::from(PADDING) + BORDER_WIDTH) * 2.0;
            ui.set_width(width.max(0.0));
            ui.set_height(height.max(0.0));
            ui.spacing_mut().item_spacing.y = SECTION_GAP;
            ui.visuals_mut().override_text_color = Some(self.appearance.foreground);
            ui.add_enabled_ui(enabled, |ui| self.content(ui, locale, &mut output))
                .inner
        });
        if enabled && response.is_top_modal {
            if response.inner
                || response.backdrop_response.clicked()
                || (should_escape && !was_capturing)
            {
                self.close(context);
            } else if should_escape {
                self.capture.cancel();
            } else {
                if previous_row_focus.is_some_and(|id| !self.focus_order.contains(&id))
                    && context.memory(|memory| memory.focused()).is_none()
                {
                    context.memory_mut(|memory| memory.request_focus(container_focus));
                }
                let owns_focus = self
                    .capture_focus
                    .is_some_and(|focus| context.memory(|memory| memory.focused() == Some(focus)));
                if self.is_capturing() && !owns_focus && !self.focus_next {
                    self.capture.blur();
                }
                if owns_focus && context.input(|input| input.raw.focused) {
                    for event in &captured {
                        let effect = self.capture.egui_key(event, self.is_mac);
                        self.apply_effect(effect, locale, &mut output);
                    }
                }
            }
        }
        if !self.open {
            output.tooltip_triggers.clear();
        }
        self.focus_target = None;
        output.started_capture = !was_capturing && self.is_capturing();
        Ok(output)
    }

    fn content(&mut self, ui: &mut egui::Ui, locale: &ResolvedLocale, output: &mut Output) -> bool {
        ui.interact(
            ui.max_rect(),
            Id::new(("native-keybinding-focus-container", ui.ctx().viewport_id())),
            egui::Sense::focusable_noninteractive(),
        );
        ui.spacing_mut().scroll.fade.strength = 0.0;
        let mut closed = false;
        let dialog = ui.unique_id();
        let title = ui.add(line_text::Label::new(
            RichText::new(message(locale, "settings.keymapEditorTitle", &[]))
                .size(TITLE_FONT)
                .line_height(Some(TITLE_FONT))
                .family(font_families::semibold(ui)),
        ));
        ui_dialog::describe(ui, (dialog, egui::accesskit::Role::Dialog), &title, None);
        let search_row = egui::vec2(ui.available_width(), input::height(BODY_LINE_HEIGHT));
        let centered = Layout::left_to_right(Align::Center);
        ui.allocate_ui_with_layout(search_row, centered, |ui| {
            ui.spacing_mut().item_spacing.x = SEARCH_GAP;
            let medium = font_families::medium(ui);
            let search_button_width = ui.fonts_mut(|fonts| {
                fonts
                    .layout_no_wrap(
                        message(locale, "settings.keymapSearchByKey", &[]),
                        egui::FontId::new(SMALL_FONT, medium),
                        self.appearance.foreground,
                    )
                    .size()
                    .x
            }) + Icon::Keyboard.size()
                + CONTROL_GAP
                + (BINDING_GAP + BORDER_WIDTH) * 2.0;
            let width = (ui.available_width() - search_button_width - SEARCH_GAP).max(0.0);
            if matches!(self.capture.target, Some(Target::Search)) {
                let text = self
                    .capture
                    .searched_key
                    .as_ref()
                    .map(|binding| binding.label(self.is_mac))
                    .unwrap_or_else(|| message(locale, "settings.keymapCapturePrompt", &[]));
                let capture = self.capture_box(BODY_FONT, BODY_LINE_HEIGHT).show(
                    ui,
                    text,
                    Some(width),
                    egui::Sense::click(),
                );
                self.capture_focus = Some(capture.id);
                register_focus_control(&mut self.focus_order, &capture);
                if self.focus_next {
                    capture.request_focus();
                    self.focus_next = false;
                }
                capture.ctx.memory_mut(|memory| {
                    memory.set_focus_lock_filter(capture.id, modal::FOCUS_FILTER)
                });
            } else {
                let id = ui.make_persistent_id("native-keybinding-search");
                let response = input::show(
                    ui,
                    width,
                    PanelInput {
                        placeholder: &message(locale, "settings.keymapSearchPlaceholder", &[]),
                        font: FontId::proportional(BODY_FONT),
                        line_height: BODY_LINE_HEIGHT,
                        ..PanelInput::new(id, &mut self.query)
                    },
                    input::Colors {
                        foreground: self.appearance.foreground,
                        background: self.appearance.input,
                        border: self.appearance.input_border,
                        focus: self.appearance.focus,
                    },
                );
                response.widget_info(|| {
                    egui::WidgetInfo::labeled(
                        egui::WidgetType::TextEdit,
                        ui.is_enabled(),
                        message(locale, "settings.keymapSearchAriaLabel", &[]),
                    )
                });
                self.search_focus = Some(response.id);
                register_focus_control(&mut self.focus_order, &response);
                if self.search_focus_next {
                    response.request_focus();
                    self.search_focus_next = false;
                }
            }
            let search = ui_button::show(
                ui,
                ui_button::Spec::new(
                    &message(locale, "settings.keymapSearchByKey", &[]),
                    if matches!(self.capture.target, Some(Target::Search)) {
                        ui_button::Variant::Default
                    } else {
                        ui_button::Variant::Outline
                    },
                    ui_button::Size::Xs,
                )
                .icon(
                    self.icons.image(Icon::Keyboard, self.appearance.foreground),
                    Some(Icon::Keyboard.size()),
                ),
                &Tokens::resolve(ui.ctx()),
            );
            register_focus_control(&mut self.focus_order, &search);
            if search.clicked() {
                if self.capture.toggle_search() {
                    self.query.clear();
                    self.focus_next = true;
                }
                ui.ctx().request_repaint();
            }
        });
        let conflicts = ConflictIndex::new(&self.rows, self.is_mac);
        let conflict_count = self
            .rows
            .iter()
            .filter(|row| conflicts.find(row).is_some())
            .count();
        let unassigned_count = self.rows.iter().filter(|row| row.is_unassigned()).count();
        let mut conflicts_only = self.conflicts_only;
        let mut unassigned_only = self.unassigned_only;
        let filter_row = egui::vec2(
            ui.available_width(),
            PILL_LINE_HEIGHT + (PILL_PADDING.y + BORDER_WIDTH) * 2.0,
        );
        let filters = ui
            .allocate_ui_with_layout(filter_row, centered, |ui| {
                ui.spacing_mut().item_spacing.x = SEARCH_GAP;
                let conflict_filter = self.filter_button(
                    ui,
                    format!(
                        "{} ({conflict_count})",
                        message(locale, "settings.keymapConflictFilter", &[])
                    ),
                    conflicts_only,
                    true,
                );
                if conflict_filter.clicked() {
                    conflicts_only = !conflicts_only;
                }
                let unassigned_filter = self.filter_button(
                    ui,
                    format!(
                        "{} ({unassigned_count})",
                        message(locale, "settings.keymapUnassignedFilter", &[])
                    ),
                    unassigned_only,
                    false,
                );
                if unassigned_filter.clicked() {
                    unassigned_only = !unassigned_only;
                }
                (conflict_filter, unassigned_filter)
            })
            .inner;
        register_focus_control(&mut self.focus_order, &filters.0);
        register_focus_control(&mut self.focus_order, &filters.1);
        self.conflicts_only = conflicts_only;
        self.unassigned_only = unassigned_only;
        let chip = TextBox {
            font: FontId::monospace(DETAIL_FONT),
            line_height: DETAIL_LINE_HEIGHT,
            padding: CHIP_PADDING,
            radius: PILL_RADIUS,
            fill: self.appearance.active,
            foreground: self.appearance.foreground,
            border: None,
        };
        ui.scope(|ui| {
            ui.spacing_mut().interact_size.y = if self.context_keys.is_empty() {
                DETAIL_LINE_HEIGHT
            } else {
                DETAIL_LINE_HEIGHT + chip.inset().y * 2.0
            };
            ui.spacing_mut().item_spacing = egui::Vec2::splat(SEARCH_GAP);
            ui.horizontal_wrapped(|ui| {
                let title = self.caption("settings.keymapInspectorTitle", locale);
                ui.add(line(title).extend());
                if self.context_keys.is_empty() {
                    let empty = message(locale, "settings.keymapInspectorEmpty", &[]);
                    let muted = self.appearance.muted;
                    ui.add(line(detail_text(empty, DETAIL_LINE_HEIGHT, muted)).extend());
                }
                for key in &self.context_keys {
                    chip.show(ui, (*key).to_owned(), None, egui::Sense::hover());
                }
            });
        });
        let columns = egui::vec2(ui.available_width(), DETAIL_LINE_HEIGHT);
        ui.allocate_ui_with_layout(columns, centered, |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let [command, key, source] = [
                "settings.keymapCommandColumn",
                "settings.keymapKeyColumn",
                "settings.keymapSourceColumn",
            ]
            .map(|key| self.caption(key, locale));
            let trailing = [&key, &source]
                .map(|text| {
                    egui::WidgetText::from(text.clone())
                        .into_galley(
                            ui,
                            Some(egui::TextWrapMode::Extend),
                            f32::INFINITY,
                            egui::FontSelection::Default,
                        )
                        .size()
                        .x
                })
                .into_iter()
                .sum::<f32>()
                + ROW_CONTROL_GAP * 2.0
                + f32::from(ROW_PADDING_X) * 2.0;
            ui.add_space(f32::from(ROW_PADDING_X));
            let command_size = egui::vec2((columns.x - trailing).max(0.0), DETAIL_LINE_HEIGHT);
            ui.allocate_ui_with_layout(command_size, centered, |ui| {
                ui.set_min_size(command_size);
                ui.add(line(command).truncate());
            });
            for text in [key, source] {
                ui.add_space(ROW_CONTROL_GAP);
                ui.add(line(text).extend());
            }
        });
        let visible = self.visible_rows(locale, &conflicts);
        let displayed = visible
            .iter()
            .map(|index| {
                let row = &self.rows[*index];
                (
                    row.clone(),
                    conflicts
                        .find(row)
                        .map(|conflict| (conflict.id.clone(), label(conflict, locale))),
                )
            })
            .collect::<Vec<_>>();
        let displayed_ids = displayed
            .iter()
            .map(|(row, _)| row.id.clone())
            .collect::<Vec<_>>();
        let changed_scroll_offset = self.rows_scroll.as_ref().and_then(|(id, previous_rows)| {
            if *previous_rows == displayed_ids {
                return None;
            }
            egui::scroll_area::State::load(ui.ctx(), *id).map(|state| state.offset)
        });
        let area = egui::ScrollArea::vertical()
            .animated(false)
            .auto_shrink([false, false])
            .max_height(ui.available_height());
        let scroll = ui_scroll::show(
            ui,
            "native-keybinding-rows",
            ui_scroll::Orientation::Vertical,
            area,
            |ui| {
                ui.spacing_mut().item_spacing.y = ROW_GAP;
                if displayed.is_empty() {
                    let empty = message(locale, "settings.keymapNoResults", &[]);
                    let style = ui_command_list::Empty::Compact;
                    let rect = ui_command_list::empty(ui, &empty, style, self.appearance.muted);
                    ui.interact(rect, ui.id().with("empty"), egui::Sense::hover())
                        .widget_info(|| {
                            egui::WidgetInfo::labeled(egui::WidgetType::Label, true, &empty)
                        });
                    return;
                }
                ui.set_width((ui.available_width() - LIST_PADDING_RIGHT).max(0.0));
                for (row, conflict) in &displayed {
                    let scope = egui::UiBuilder::new().id(Id::new((
                        "native-keybinding-row",
                        ui.ctx().viewport_id(),
                        &row.id,
                    )));
                    let scope = if self.is_row_disabled(row) {
                        scope.disabled()
                    } else {
                        scope
                    };
                    ui.scope_builder(scope, |ui| {
                        self.row(ui, locale, row, conflict.as_ref(), output)
                    });
                }
            },
        );
        self.rows_scroll = Some((scroll.id, displayed_ids));
        if changed_scroll_offset.is_some_and(|offset| offset != scroll.state.offset) {
            ui.ctx()
                .request_discard("keybinding row filtering changed the scroll layout");
        }
        let close = ui_dialog::corner_close(
            ui,
            ui.make_persistent_id("native-keybinding-close"),
            &message(locale, "common.close", &[]),
            &Tokens::resolve(ui.ctx()),
        );
        self.close_focus = Some(close.id);
        register_focus_control(&mut self.focus_order, &close);
        closed |= close.clicked();
        closed
    }

    fn row(
        &mut self,
        ui: &mut egui::Ui,
        locale: &ResolvedLocale,
        row: &Row,
        conflict: Option<&(String, String)>,
        output: &mut Output,
    ) {
        let pending = match &self.capture.target {
            Some(Target::Row { id, first }) if id == &row.id => Some(first.clone()),
            _ => None,
        };
        let assigned = if row.is_unassigned() {
            message(locale, "settings.keymapUnassigned", &[])
        } else if row.binding.key().is_empty() {
            row.default_binding_label.clone().unwrap_or_default()
        } else {
            row.binding.label(self.is_mac)
        };
        let binding_text = match &pending {
            Some(Some(first)) => message(
                locale,
                "settings.keymapChordCapturePrompt",
                &[("shortcut", &first.label(self.is_mac))],
            ),
            Some(None) => message(locale, "settings.keymapCapturePrompt", &[]),
            None => assigned.clone(),
        };
        let source = if row.is_overridden {
            "settings.keymapSourceUser"
        } else {
            "settings.keymapSourceDefault"
        };
        let can_unbind = can_unbind(row);
        let icon_controls = usize::from(row.is_overridden) + usize::from(can_unbind);
        let button_font = egui::FontId::new(SMALL_FONT, font_families::medium(ui));
        let width = |text: String, font| {
            ui.fonts_mut(|fonts| {
                fonts
                    .layout_no_wrap(text, font, self.appearance.foreground)
                    .size()
                    .x
            })
        };
        let mut binding_width = width(binding_text, egui::FontId::monospace(SMALL_FONT));
        let capture_box = self.capture_box(SMALL_FONT, SMALL_LINE_HEIGHT);
        if pending.is_some() {
            binding_width += capture_box.inset().x * 2.0;
        }
        if matches!(pending, Some(Some(_))) {
            binding_width += BINDING_GAP * 2.0
                + width(
                    message(locale, "settings.keymapChordWaitingBadge", &[]),
                    egui::FontId::proportional(DETAIL_FONT),
                )
                + BADGE_PADDING.x * 2.0
                + width(
                    message(locale, "settings.keymapChordConfirmSingle", &[]),
                    button_font.clone(),
                )
                + BUTTON_PADDING * 2.0;
        } else if conflict.is_some() && pending.is_none() {
            binding_width += BINDING_GAP
                + width(
                    message(locale, "settings.keymapConflictBadge", &[]),
                    egui::FontId::proportional(DETAIL_FONT),
                )
                + BADGE_PADDING.x * 2.0;
        }
        let source_width = width(
            message(locale, source, &[]),
            egui::FontId::proportional(SMALL_FONT),
        );
        let controls_width = width(message(locale, "settings.keymapChange", &[]), button_font)
            + (BUTTON_PADDING + BORDER_WIDTH) * 2.0
            + icon_controls as f32 * (ICON_BUTTON_SIZE + CONTROL_GAP);
        let label_width = (ui.available_width()
            - (f32::from(ROW_PADDING_X) + BORDER_WIDTH) * 2.0
            - binding_width
            - source_width
            - controls_width
            - ROW_CONTROL_GAP * 3.0)
            .max(0.0);
        let label_height = SMALL_LINE_HEIGHT
            + row
                .when
                .as_ref()
                .map_or(0.0, |_| LABEL_GAP + ROW_DETAIL_LINE_HEIGHT)
            + conflict.map_or(0.0, |_| LABEL_GAP + ICON_BUTTON_SIZE);
        let binding_height = if pending.is_some() {
            SMALL_LINE_HEIGHT + capture_box.inset().y * 2.0
        } else if conflict.is_some() {
            ROW_DETAIL_LINE_HEIGHT + BADGE_PADDING.y * 2.0
        } else {
            SMALL_LINE_HEIGHT
        };
        let centered = Layout::left_to_right(Align::Center);
        egui::Frame::NONE
            .stroke(Stroke::new(BORDER_WIDTH, self.appearance.border))
            .corner_radius(RADIUS_SM)
            .inner_margin(egui::Margin::symmetric(ROW_PADDING_X, ROW_PADDING_Y))
            .show(ui, |ui| {
                let size = egui::vec2(
                    ui.available_width(),
                    label_height.max(binding_height).max(ICON_BUTTON_SIZE),
                );
                ui.allocate_ui_with_layout(size, centered, |ui| {
                    ui.set_min_size(size);
                    ui.spacing_mut().item_spacing.x = ROW_CONTROL_GAP;
                    let label_size = egui::vec2(label_width, label_height);
                    ui.allocate_ui_with_layout(label_size, Layout::top_down(Align::Min), |ui| {
                        ui.set_min_size(label_size);
                        ui.set_max_width(label_width);
                        ui.spacing_mut().item_spacing.y = LABEL_GAP;
                        let name = small_text(label(row, locale), self.appearance.foreground);
                        ui.add(line(name).truncate());
                        if let Some(when) = &row.when {
                            let muted = self.appearance.muted;
                            let when = detail_text(when, ROW_DETAIL_LINE_HEIGHT, muted);
                            ui.add(line(when.monospace()).truncate());
                        }
                        if let Some(conflict) = conflict {
                            self.conflict_line(ui, locale, row, conflict, output);
                        }
                    });
                    let binding_size = egui::vec2(binding_width, binding_height);
                    ui.allocate_ui_with_layout(binding_size, centered, |ui| {
                        ui.spacing_mut().item_spacing.x = BINDING_GAP;
                        if let Some(first) = pending {
                            let text = first
                                .as_ref()
                                .map(|binding| {
                                    message(
                                        locale,
                                        "settings.keymapChordCapturePrompt",
                                        &[("shortcut", &binding.label(self.is_mac))],
                                    )
                                })
                                .unwrap_or_else(|| {
                                    message(locale, "settings.keymapCapturePrompt", &[])
                                });
                            let control = RowControl::new(row, RowControlKind::Capture);
                            let capture = ui
                                .scope_builder(control.scope(ui.ctx()), |ui| {
                                    self.prepare_row_focus(ui, &control);
                                    capture_box.show(ui, text, None, egui::Sense::click())
                                })
                                .inner;
                            self.capture_focus = Some(capture.id);
                            self.register_row_control(row, RowControlKind::Capture, &capture);
                            if self.focus_next {
                                capture.request_focus();
                                self.focus_next = false;
                            }
                            reveal_focused_control(&capture);
                            capture.ctx.memory_mut(|memory| {
                                memory.set_focus_lock_filter(capture.id, modal::FOCUS_FILTER)
                            });
                            if first.is_some() {
                                self.badge(
                                    ui,
                                    message(locale, "settings.keymapChordWaitingBadge", &[]),
                                    self.appearance.accent,
                                );
                                let confirm = self.text_button(
                                    ui,
                                    row,
                                    RowControlKind::Confirm,
                                    ui_button::Spec::new(
                                        &message(locale, "settings.keymapChordConfirmSingle", &[]),
                                        ui_button::Variant::Ghost,
                                        ui_button::Size::Xs,
                                    ),
                                );
                                self.register_row_control(row, RowControlKind::Confirm, &confirm);
                                if confirm.is_pointer_button_down_on() {
                                    capture.request_focus();
                                }
                                if confirm.clicked() {
                                    let effect = self.capture.confirm_single();
                                    self.apply_effect(effect, locale, output);
                                }
                            }
                        } else {
                            let color = if row.is_unassigned() {
                                self.appearance.muted
                            } else if row.is_overridden {
                                self.appearance.accent
                            } else {
                                self.appearance.foreground
                            };
                            ui.add(line(small_text(assigned, color).monospace()).extend());
                            if conflict.is_some() {
                                self.badge(
                                    ui,
                                    message(locale, "settings.keymapConflictBadge", &[]),
                                    self.appearance.warning,
                                );
                            }
                        }
                    });
                    let source = small_text(message(locale, source, &[]), self.appearance.muted);
                    ui.add(line(source).extend());
                    let controls_size = egui::vec2(controls_width, ICON_BUTTON_SIZE);
                    ui.allocate_ui_with_layout(controls_size, centered, |ui| {
                        ui.spacing_mut().item_spacing.x = CONTROL_GAP;
                        let change = self.text_button(
                            ui,
                            row,
                            RowControlKind::Change,
                            ui_button::Spec::new(
                                &message(locale, "settings.keymapChange", &[]),
                                ui_button::Variant::Outline,
                                ui_button::Size::Xs,
                            ),
                        );
                        self.register_row_control(row, RowControlKind::Change, &change);
                        if change.clicked() {
                            self.capture.start_row(row.id.clone());
                            self.focus_next = true;
                            ui.ctx().request_repaint();
                        }
                        if row.is_overridden {
                            let reset =
                                self.icon_button(ui, row, RowControlKind::Reset, Icon::Reset);
                            self.register_row_control(row, RowControlKind::Reset, &reset);
                            reset.widget_info(|| {
                                egui::WidgetInfo::labeled(
                                    egui::WidgetType::Button,
                                    ui.is_enabled(),
                                    message(locale, "settings.keymapResetOne", &[]),
                                )
                            });
                            if reset.clicked() {
                                output.saves.push(self.overrides.reset(&row.id));
                            }
                            output
                                .tooltip_triggers
                                .push(("settings.keymapResetOne", reset));
                        }
                        if can_unbind {
                            let unbind =
                                self.icon_button(ui, row, RowControlKind::Unbind, Icon::Unbind);
                            self.register_row_control(row, RowControlKind::Unbind, &unbind);
                            unbind.widget_info(|| {
                                egui::WidgetInfo::labeled(
                                    egui::WidgetType::Button,
                                    ui.is_enabled(),
                                    message(locale, "settings.keymapUnbind", &[]),
                                )
                            });
                            if unbind.clicked() {
                                output.saves.push(self.overrides.unbind(&row.id));
                            }
                            output
                                .tooltip_triggers
                                .push(("settings.keymapUnbind", unbind));
                        }
                    });
                });
            });
    }

    fn conflict_line(
        &mut self,
        ui: &mut egui::Ui,
        locale: &ResolvedLocale,
        row: &Row,
        (id, action): &(String, String),
        output: &mut Output,
    ) {
        let size = egui::vec2(ui.available_width(), ICON_BUTTON_SIZE);
        let centered = Layout::left_to_right(Align::Center);
        ui.allocate_ui_with_layout(size, centered, |ui| {
            ui.spacing_mut().item_spacing.x = CONTROL_GAP;
            let warning = self.appearance.warning;
            let unbind = message(locale, "settings.keymapUnbind", &[]);
            let action = [("action", action.as_str())];
            let text = message(locale, "settings.keymapConflictWarning", &action);
            let medium = font_families::medium(ui);
            let [text_width, unbind_width] = ui.fonts_mut(|fonts| {
                [
                    (text.clone(), FontId::proportional(SMALL_FONT)),
                    (unbind.clone(), FontId::new(SMALL_FONT, medium)),
                ]
                .map(|(text, font)| fonts.layout_no_wrap(text, font, warning).size().x)
            });
            let available = (size.x
                - Icon::Warning.size()
                - unbind_width
                - BUTTON_PADDING * 2.0
                - CONTROL_GAP * 2.0)
                .max(0.0);
            if let Some(image) = self.icons.image(Icon::Warning, warning) {
                ui.add(image);
            }
            let text = line(small_text(text, warning));
            if text_width <= available {
                ui.add(text.extend());
            } else {
                let text_size = egui::vec2(available, SMALL_LINE_HEIGHT);
                ui.allocate_ui_with_layout(text_size, centered, |ui| {
                    ui.set_min_size(text_size);
                    ui.add(text.truncate());
                });
            }
            let resolve = self.text_button(
                ui,
                row,
                RowControlKind::ResolveConflict,
                ui_button::Spec::new(&unbind, ui_button::Variant::Ghost, ui_button::Size::Xs)
                    .color(Some(warning)),
            );
            self.register_row_control(row, RowControlKind::ResolveConflict, &resolve);
            if resolve.clicked() {
                output.saves.push(self.overrides.unbind(id));
            }
        });
    }
}

#[cfg(all(test, feature = "native-host"))]
#[path = "keybinding-editor-tests.rs"]
mod tests;

#[cfg(all(test, feature = "native-host"))]
#[path = "keybinding-tooltip-tests.rs"]
mod tooltip_tests;
