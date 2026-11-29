use egui::{Align, Color32, Id, Rect, Response, RichText, Shape, Stroke, Ui};

use crate::modal::{self, Chrome, Composition, Layer, Transition};
use crate::ui_tokens::{BORDER_WIDTH, RADIUS_MD, RADIUS_XS, Tokens};

pub const SMALL_WIDTH: f32 = 320.0;
pub const DEFAULT_WIDTH: f32 = 512.0;
pub const PADDING: i8 = 24;
pub const CONTENT_GAP: f32 = 16.0;
pub const BUTTON_HEIGHT: f32 = 36.0;
pub const FOOTER_GAP: f32 = 8.0;
pub const CLOSE_INSET: f32 = 16.0;
pub const CLOSE_SIZE: f32 = 16.0;
pub const CLOSE_OPACITY: f32 = 0.7;
const WIDE_BREAKPOINT: f32 = 640.0;
const VIEWPORT_MARGIN: f32 = 32.0;
const ALERT_HEADER_GAP: f32 = 6.0;
const DIALOG_HEADER_GAP: f32 = 8.0;
const TITLE_SIZE: f32 = 18.0;
const DESCRIPTION_SIZE: f32 = 14.0;
const BUTTON_PADDING_X: f32 = 16.0;
const SMALL_FOOTER_COLUMNS: usize = 2;
const SIDES: f32 = 2.0;
const HOVERED_CLOSE_OPACITY: f32 = 1.0;
const LUCIDE_VIEWBOX: f32 = 24.0;
const LUCIDE_STROKE: f32 = 2.0;
const LUCIDE_X: [[[f32; 2]; 2]; 2] = [[[18.0, 6.0], [6.0, 18.0]], [[6.0, 6.0], [18.0, 18.0]]];
const RETAINED_KEY: &str = "ui-dialog-retained";
const CLOSE_KEY: &str = "ui-dialog-close";

/// Focus and layer bookkeeping of one open dialog: the control that opened it, the first-focus
/// request, the IME composition that vetoes Escape, and the layer to unmount when it is dropped.
pub struct Focus {
    origin: Option<Id>,
    is_focus_pending: bool,
    layer: Option<(egui::Context, egui::LayerId)>,
    composition: Composition,
}

impl Focus {
    pub fn open(origin: Id) -> Self {
        Self {
            origin: Some(origin),
            is_focus_pending: true,
            layer: None,
            composition: Composition::default(),
        }
    }

    /// Closes the dialog and returns the control to refocus once its layer stops being the top modal.
    pub fn close(mut self) -> Option<Returning> {
        let layer = self.layer.as_ref().map(|(_, layer)| *layer)?;
        self.origin.take().map(|origin| Returning { origin, layer })
    }

    fn mount(&mut self, context: &egui::Context, layer: &Layer) {
        if self.layer.is_none() {
            self.layer = Some((context.clone(), layer.layer_id()));
        }
    }
}

impl Drop for Focus {
    fn drop(&mut self) {
        if let Some((context, layer)) = self.layer.take() {
            modal::unmount(&context, layer);
        }
    }
}

/// Focus waiting to return to the control that opened a closed dialog.
#[derive(Clone, Copy, Debug)]
pub struct Returning {
    origin: Id,
    layer: egui::LayerId,
}

/// Returns focus to the opener once the closed dialog no longer owns modal focus.
pub fn settle(ui: &Ui, returning: &mut Option<Returning>) {
    let Some(pending) = *returning else {
        return;
    };
    if ui.memory(|memory| memory.top_modal_layer()) == Some(pending.layer) {
        ui.ctx().request_repaint();
        return;
    }
    *returning = None;
    ui.memory_mut(|memory| memory.request_focus(pending.origin));
}

/// `data-size` of `AlertDialogContent`: `sm` is 320px wide with a two-column footer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    Small,
    Default,
}

/// The `variant` an `AlertDialogAction` passes to its Button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    Default,
    Destructive,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Style {
    Outline,
    Primary,
    Destructive,
}

pub struct Alert<'a> {
    pub title: &'a str,
    pub description: &'a str,
    pub cancel: &'a str,
    pub actions: &'a [(&'a str, Variant)],
    pub size: Size,
}

/// How an alert dialog was answered: the Cancel button, Escape, or the action at an index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlertChoice {
    Cancel,
    Escape,
    Action(usize),
}

pub struct AlertOutput {
    pub choice: Option<AlertChoice>,
    pub cancel: Response,
    pub actions: Vec<Response>,
}

pub struct Dialog<'a> {
    pub title: &'a str,
    pub description: Option<&'a str>,
    pub close_label: &'a str,
    pub show_close: bool,
    pub footer_close: bool,
}

pub struct DialogOutput<R> {
    pub inner: R,
    pub close: bool,
    pub corner: Option<Response>,
    pub footer: Option<Response>,
}

#[derive(Clone, Copy, Default)]
struct Retained {
    frame: Option<u64>,
    is_focus_pending: bool,
}

fn layer(id: Id, tokens: &Tokens) -> Layer {
    Layer {
        id,
        chrome: Chrome {
            background: tokens.modal_background,
            border: tokens.modal_border,
            shadow: tokens.shadow,
        },
        padding: PADDING,
        transition: Some(Transition::SETTLED),
        is_modal: true,
    }
}

/// The inner width of a dialog: `max-w-xs` or `sm:max-w-lg`, never wider than the viewport less
/// `2rem`, minus the padding and the border.
pub fn content_width(context: &egui::Context, size: Size) -> f32 {
    let viewport = context.content_rect().width();
    let width = match size {
        Size::Small => SMALL_WIDTH.min(viewport),
        Size::Default if viewport >= WIDE_BREAKPOINT => DEFAULT_WIDTH,
        Size::Default => viewport - VIEWPORT_MARGIN,
    };
    (width - f32::from(PADDING) * SIDES - BORDER_WIDTH * SIDES).max(0.0)
}

fn button(ui: &mut Ui, text: &str, style: Style, width: Option<f32>, tokens: &Tokens) -> Response {
    let (fill, foreground, stroke) = match style {
        Style::Outline => (
            tokens.background,
            tokens.foreground,
            Stroke::new(BORDER_WIDTH, tokens.border),
        ),
        Style::Primary => (tokens.primary, tokens.primary_foreground, Stroke::NONE),
        Style::Destructive => (tokens.destructive, Color32::WHITE, Stroke::NONE),
    };
    ui.scope(|ui| {
        ui.spacing_mut().button_padding = egui::vec2(BUTTON_PADDING_X, 0.0);
        ui.add(
            egui::Button::new(RichText::new(text).size(DESCRIPTION_SIZE).color(foreground))
                .fill(fill)
                .stroke(stroke)
                .corner_radius(RADIUS_MD)
                .min_size(egui::vec2(width.unwrap_or_default(), BUTTON_HEIGHT)),
        )
    })
    .inner
}

fn header(ui: &mut Ui, title: &str, description: Option<&str>, gap: f32, tokens: &Tokens) {
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = gap;
        ui.add(
            egui::Label::new(
                RichText::new(title)
                    .size(TITLE_SIZE)
                    .strong()
                    .color(tokens.foreground),
            )
            .wrap(),
        );
        if let Some(description) = description {
            ui.add(
                egui::Label::new(
                    RichText::new(description)
                        .size(DESCRIPTION_SIZE)
                        .color(tokens.muted_foreground),
                )
                .wrap(),
            );
        }
    });
}

fn focus_first(ui: &Ui, is_focus_pending: &mut bool, order: &[Id]) {
    if !*is_focus_pending || ui.is_sizing_pass() {
        return;
    }
    if let Some(first) = order.first() {
        ui.memory_mut(|memory| memory.request_focus_with_filter(*first, modal::FOCUS_FILTER));
        *is_focus_pending = false;
    }
}

fn action_style(variant: Variant) -> Style {
    match variant {
        Variant::Default => Style::Primary,
        Variant::Destructive => Style::Destructive,
    }
}

fn footer(ui: &mut Ui, alert: &Alert, tokens: &Tokens) -> (Response, Vec<Response>) {
    if alert.size == Size::Small {
        let columns = SMALL_FOOTER_COLUMNS as f32;
        let column = ((ui.available_width() - FOOTER_GAP * (columns - 1.0)) / columns).max(0.0);
        let buttons = std::iter::once((alert.cancel, Style::Outline))
            .chain(
                alert
                    .actions
                    .iter()
                    .map(|(text, variant)| (*text, action_style(*variant))),
            )
            .collect::<Vec<_>>();
        let mut responses = buttons
            .chunks(SMALL_FOOTER_COLUMNS)
            .flat_map(|row| {
                ui.horizontal(|ui| {
                    row.iter()
                        .map(|(text, style)| button(ui, text, *style, Some(column), tokens))
                        .collect::<Vec<_>>()
                })
                .inner
            })
            .collect::<Vec<_>>();
        let cancel = responses.remove(0);
        return (cancel, responses);
    }
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), BUTTON_HEIGHT),
        egui::Layout::right_to_left(Align::Center),
        |ui| {
            let mut actions = alert
                .actions
                .iter()
                .rev()
                .map(|(text, variant)| button(ui, text, action_style(*variant), None, tokens))
                .collect::<Vec<_>>();
            actions.reverse();
            let cancel = button(ui, alert.cancel, Style::Outline, None, tokens);
            (cancel, actions)
        },
    )
    .inner
}

fn show_alert(
    context: &egui::Context,
    layer: &Layer,
    is_focus_pending: &mut bool,
    alert: &Alert,
    tokens: &Tokens,
    enabled: bool,
    observe: impl FnOnce(&Response, &[Response]),
) -> AlertOutput {
    let width = content_width(context, alert.size);
    let mut order = Vec::new();
    let response = layer.show(context, |ui| {
        ui.set_width(width);
        ui.visuals_mut().override_text_color = Some(tokens.foreground);
        ui.spacing_mut().item_spacing = egui::vec2(FOOTER_GAP, CONTENT_GAP);
        if !enabled {
            ui.disable();
        }
        ui.with_layout(
            egui::Layout::top_down(if alert.size == Size::Small {
                Align::Center
            } else {
                Align::Min
            }),
            |ui| {
                header(
                    ui,
                    alert.title,
                    Some(alert.description),
                    ALERT_HEADER_GAP,
                    tokens,
                )
            },
        );
        let (cancel, actions) = footer(ui, alert, tokens);
        observe(&cancel, &actions);
        order = std::iter::once(cancel.id)
            .chain(actions.iter().map(|action| action.id))
            .collect();
        focus_first(ui, is_focus_pending, &order);
        (cancel, actions)
    });
    if enabled && response.is_top_modal && !response.any_popup_open {
        modal::trap_focus(context, &order);
    }
    let is_escaped = enabled && modal::takes_escape(context, &response);
    let (cancel, actions) = response.inner;
    let mut choice = cancel.clicked().then_some(AlertChoice::Cancel);
    if let Some(index) = actions.iter().position(Response::clicked) {
        choice = Some(AlertChoice::Action(index));
    }
    if is_escaped {
        choice = Some(AlertChoice::Escape);
    }
    AlertOutput {
        choice,
        cancel,
        actions,
    }
}

/// Draws a Radix alert dialog: only Escape or a footer button answers it, a click outside does
/// nothing, Cancel takes focus on open and Tab stays inside. `observe` sees the Cancel and action
/// buttons as laid out, before this frame's focus trap moves focus.
pub fn alert(
    context: &egui::Context,
    id: Id,
    focus: &mut Focus,
    alert: &Alert,
    tokens: &Tokens,
    enabled: bool,
    observe: impl FnOnce(&Response, &[Response]),
) -> AlertOutput {
    let layer = layer(id, tokens);
    focus.mount(context, &layer);
    show_alert(
        context,
        &layer,
        &mut focus.is_focus_pending,
        alert,
        tokens,
        enabled,
        observe,
    )
}

/// [`alert`] for a caller that keeps no dialog state: it is treated as newly opened (Cancel takes
/// focus) on the first frame after a frame in which it was not drawn.
pub fn alert_retained(
    context: &egui::Context,
    id: Id,
    alert: &Alert,
    tokens: &Tokens,
    enabled: bool,
) -> AlertOutput {
    let key = id.with(RETAINED_KEY);
    let frame = context.cumulative_frame_nr();
    let mut retained = context.data(|data| data.get_temp::<Retained>(key).unwrap_or_default());
    if retained
        .frame
        .is_none_or(|last| last != frame && last + 1 != frame)
    {
        retained.is_focus_pending = true;
    }
    retained.frame = Some(frame);
    let output = show_alert(
        context,
        &layer(id, tokens),
        &mut retained.is_focus_pending,
        alert,
        tokens,
        enabled,
        |_, _| (),
    );
    context.data_mut(|data| data.insert_temp(key, retained));
    output
}

fn paint_close(ui: &Ui, response: &Response, tokens: &Tokens) {
    let rect = response.rect;
    let opacity = if response.hovered() {
        HOVERED_CLOSE_OPACITY
    } else {
        CLOSE_OPACITY
    };
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        RADIUS_XS,
        tokens.modal_item_hover.gamma_multiply(opacity),
    );
    let scale = rect.width() / LUCIDE_VIEWBOX;
    let stroke = Stroke::new(
        LUCIDE_STROKE * scale,
        tokens.muted_foreground.gamma_multiply(opacity),
    );
    for [from, to] in LUCIDE_X {
        painter.add(Shape::line_segment(
            [from, to].map(|[x, y]| rect.min + egui::vec2(x * scale, y * scale)),
            stroke,
        ));
    }
    if crate::ui_focus::is_visible(ui, response) {
        crate::ui_focus::paint_ring(ui, rect, RADIUS_XS, tokens.ring, tokens.focus_halo());
    }
}

/// Draws a Radix dialog: a click outside, the corner X, the optional footer Close and Escape
/// outside an IME composition close it. `content` adds its focusable controls to the Tab order;
/// `observe` sees the footer Close and the corner X before this frame's focus trap moves focus.
pub fn dialog<R>(
    context: &egui::Context,
    id: Id,
    focus: &mut Focus,
    dialog: &Dialog,
    tokens: &Tokens,
    enabled: bool,
    content: impl FnOnce(&mut Ui, &mut Vec<Id>) -> R,
    observe: impl FnOnce(Option<&Response>, Option<&Response>),
) -> DialogOutput<R> {
    let is_composing = context.input(|input| focus.composition.observe(&input.events));
    let layer = layer(id, tokens);
    focus.mount(context, &layer);
    let width = content_width(context, Size::Default);
    let mut order = Vec::new();
    let response = layer.show(context, |ui| {
        ui.set_width(width);
        ui.visuals_mut().override_text_color = Some(tokens.foreground);
        ui.spacing_mut().item_spacing = egui::vec2(FOOTER_GAP, CONTENT_GAP);
        if !enabled {
            ui.disable();
        }
        let top = ui.max_rect();
        header(
            ui,
            dialog.title,
            dialog.description,
            DIALOG_HEADER_GAP,
            tokens,
        );
        let inner = content(ui, &mut order);
        let footer = dialog.footer_close.then(|| {
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), BUTTON_HEIGHT),
                egui::Layout::right_to_left(Align::Center),
                |ui| button(ui, dialog.close_label, Style::Outline, None, tokens),
            )
            .inner
        });
        let corner = dialog.show_close.then(|| {
            let rect = Rect::from_min_size(
                egui::pos2(
                    top.right() + f32::from(PADDING) - CLOSE_INSET - CLOSE_SIZE,
                    top.top() - f32::from(PADDING) + CLOSE_INSET,
                ),
                egui::Vec2::splat(CLOSE_SIZE),
            );
            let response = ui.interact(rect, id.with(CLOSE_KEY), egui::Sense::click());
            paint_close(ui, &response, tokens);
            response.widget_info(|| {
                egui::WidgetInfo::labeled(
                    egui::WidgetType::Button,
                    response.enabled(),
                    dialog.close_label,
                )
            });
            response
        });
        observe(footer.as_ref(), corner.as_ref());
        order.extend(footer.iter().chain(corner.iter()).map(|close| close.id));
        focus_first(ui, &mut focus.is_focus_pending, &order);
        (inner, footer, corner)
    });
    if enabled && response.is_top_modal && !response.any_popup_open {
        modal::trap_focus(context, &order);
    }
    let is_escaped = enabled && !is_composing && modal::takes_escape(context, &response);
    let is_outside = enabled && response.is_top_modal && response.backdrop_response.clicked();
    let (inner, footer, corner) = response.inner;
    let close =
        is_escaped || is_outside || footer.iter().chain(corner.iter()).any(Response::clicked);
    DialogOutput {
        inner,
        close,
        corner,
        footer,
    }
}

#[cfg(test)]
#[path = "ui-dialog-tests.rs"]
mod tests;
