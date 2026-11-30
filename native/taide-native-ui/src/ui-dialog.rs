use std::collections::HashMap;

use egui::accesskit::Role;
use egui::emath::TSTransform;
use egui::epaint::ClippedShape;
use egui::{Align, Color32, Id, Rect, Response, RichText, Shape, Stroke, StrokeKind, Ui};

use crate::modal::{self, Chrome, Composition, Layer, Presence, Transition};
use crate::ui_button;
use crate::ui_tokens::{BORDER_WIDTH, RADIUS_XS, Tokens};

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
const SMALL_FOOTER_COLUMNS: usize = 2;
const SIDES: f32 = 2.0;
const HOVERED_CLOSE_OPACITY: f32 = 1.0;
const CLOSE_RING_WIDTH: f32 = 2.0;
const CLOSE_OPACITY_KEY: &str = "ui-dialog-close-opacity";
const LUCIDE_VIEWBOX: f32 = 24.0;
const LUCIDE_STROKE: f32 = 2.0;
const LUCIDE_X: [[[f32; 2]; 2]; 2] = [[[18.0, 6.0], [6.0, 18.0]], [[6.0, 6.0], [18.0, 18.0]]];
const RETAINED_KEY: &str = "ui-dialog-retained";
const CLOSE_KEY: &str = "ui-dialog-close";
const PRESENCES_NAME: &str = "ui-dialog-presences";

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
        Self::with_origin(Some(origin))
    }

    /// Opens with the control focused right now as the one to refocus once the dialog closes,
    /// like the Radix trigger that holds focus when it is pressed.
    pub fn capture(context: &egui::Context) -> Self {
        Self::with_origin(context.memory(|memory| memory.focused()))
    }

    fn with_origin(origin: Option<Id>) -> Self {
        Self {
            origin,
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
    Outline,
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
    /// The `sm:max-w-*` of the content; [`DEFAULT_WIDTH`] is `sm:max-w-lg`.
    pub max_width: f32,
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
    composition: Composition,
}

impl Retained {
    fn load(context: &egui::Context, id: Id) -> Self {
        let frame = context.cumulative_frame_nr();
        let mut retained = context.data(|data| {
            data.get_temp::<Self>(id.with(RETAINED_KEY))
                .unwrap_or_default()
        });
        if retained
            .frame
            .is_none_or(|last| last != frame && last + 1 != frame)
        {
            retained.is_focus_pending = true;
            retained.composition.reset();
        }
        retained.frame = Some(frame);
        retained
    }

    fn store(self, context: &egui::Context, id: Id) {
        context.data_mut(|data| data.insert_temp(id.with(RETAINED_KEY), self));
    }
}

/// The open and exiting dialogs of a context. A dialog fades and zooms in from 95% for 200ms when
/// it is first drawn; once a pass ends without drawing it, the last frame it drew is replayed
/// fading and zooming out (`data-[state=closed]:fade-out-0 zoom-out-95`) without taking input,
/// and focus goes back to the control that was focused when it opened.
#[derive(Default)]
struct Presences {
    records: HashMap<Id, Record>,
}

struct Record {
    presence: Presence,
    is_closing: bool,
    viewport: egui::ViewportId,
    pass: u64,
    layer: egui::LayerId,
    chrome: Chrome,
    origin: Option<Id>,
    opacity: f32,
    backdrop: Rect,
    scrim: Color32,
    shapes: Vec<ClippedShape>,
}

impl Record {
    fn new(now: f64, layer: egui::LayerId, chrome: Chrome) -> Self {
        Self {
            presence: Presence::enter(now),
            is_closing: false,
            viewport: egui::ViewportId::ROOT,
            pass: 0,
            layer,
            chrome,
            origin: None,
            opacity: 1.0,
            backdrop: Rect::NOTHING,
            scrim: Color32::TRANSPARENT,
            shapes: Vec::new(),
        }
    }

    fn is_backdrop(&self, clipped: &ClippedShape) -> bool {
        matches!(&clipped.shape, Shape::Rect(rect) if rect.rect == self.backdrop && rect.fill == self.scrim)
    }

    fn return_focus(&self, context: &egui::Context) {
        let Some(origin) = self.origin else {
            return;
        };
        let focused = context.memory(|memory| memory.focused());
        let is_inside = focused.is_some_and(|focused| {
            context
                .read_response(focused)
                .is_some_and(|response| response.layer_id == self.layer)
        });
        if focused.is_none() || is_inside {
            context.memory_mut(|memory| memory.request_focus(origin));
        }
    }

    fn paint_exit(&self, context: &egui::Context, now: f64) {
        let screen = context.content_rect();
        let transition = self.presence.sample(now);
        let transform = transition.transform(screen.center());
        context.set_transform_layer(self.layer, transform);
        let backdrop = transform.inverse() * screen;
        let opacity = if self.opacity > 0.0 {
            (transition.opacity / self.opacity).min(1.0)
        } else {
            0.0
        };
        context.graphics_mut(|layers| {
            let list = layers.entry(self.layer);
            list.add(
                backdrop,
                Shape::rect_filled(backdrop, 0.0, self.chrome.scrim(transition.scrim_opacity)),
            );
            for clipped in &self.shapes {
                let mut shape = clipped.shape.clone();
                egui::epaint::shape_transform::adjust_colors(&mut shape, move |color| {
                    if *color != Color32::PLACEHOLDER {
                        *color = color.gamma_multiply(opacity);
                    }
                });
                list.add(clipped.clip_rect, shape);
            }
        });
        context.request_repaint();
    }
}

impl egui::plugin::Plugin for Presences {
    fn debug_name(&self) -> &'static str {
        PRESENCES_NAME
    }

    fn on_end_pass(&mut self, ui: &mut Ui) {
        let context = ui.ctx().clone();
        let now = context.input(|input| input.time);
        let pass = context.cumulative_pass_nr();
        let viewport = context.viewport_id();
        self.records.retain(|_, record| {
            if record.viewport != viewport {
                return true;
            }
            if record.pass == pass {
                record.shapes = context.graphics(|layers| {
                    layers.get(record.layer).map_or_else(Vec::new, |list| {
                        list.all_entries()
                            .filter(|clipped| !record.is_backdrop(clipped))
                            .cloned()
                            .collect()
                    })
                });
                return true;
            }
            if !record.is_closing {
                record.is_closing = true;
                record.presence.target(false, now);
                modal::unmount(&context, record.layer);
                record.return_focus(&context);
            }
            if !record.presence.is_present(now) || record.presence.sample(now).opacity <= 0.0 {
                context.set_transform_layer(record.layer, TSTransform::IDENTITY);
                return false;
            }
            record.paint_exit(&context, now);
            true
        });
    }
}

fn present(
    context: &egui::Context,
    id: Id,
    chrome: Chrome,
    origin: impl FnOnce() -> Option<Id>,
) -> Transition {
    if context.with_plugin(|_: &mut Presences| ()).is_none() {
        context.add_plugin(Presences::default());
    }
    let now = context.input(|input| input.time);
    let screen = context.content_rect();
    let pass = context.cumulative_pass_nr();
    let viewport = context.viewport_id();
    let transition = context
        .with_plugin(|presences: &mut Presences| {
            let is_new = !presences.records.contains_key(&id);
            let record = presences
                .records
                .entry(id)
                .or_insert_with(|| Record::new(now, modal::layer_id(id), chrome));
            if is_new || record.is_closing {
                record.is_closing = false;
                record.presence.target(true, now);
                record.origin = origin();
            }
            record.viewport = viewport;
            record.pass = pass;
            record.chrome = chrome;
            let transition = record.presence.sample(now);
            record.opacity = transition.opacity;
            record.backdrop = transition.transform(screen.center()).inverse() * screen;
            record.scrim = chrome.scrim(transition.scrim_opacity);
            transition
        })
        .unwrap_or(Transition::SETTLED);
    if transition.is_active {
        context.request_repaint();
    }
    transition
}

fn chrome(tokens: &Tokens) -> Chrome {
    Chrome {
        background: tokens.modal_background,
        border: tokens.modal_border,
        shadow: tokens.shadow,
    }
}

fn layer(id: Id, tokens: &Tokens, transition: Transition) -> Layer {
    Layer {
        id,
        chrome: chrome(tokens),
        padding: PADDING,
        transition: Some(transition),
        is_modal: true,
    }
}

/// The inner width of a dialog: `max-w-xs` or `sm:max-w-lg`, never wider than the viewport less
/// `2rem`, minus the padding and the border.
pub fn content_width(context: &egui::Context, size: Size) -> f32 {
    match size {
        Size::Small => inner_width(SMALL_WIDTH.min(context.content_rect().width())),
        Size::Default => wide_content_width(context, DEFAULT_WIDTH),
    }
}

/// The inner width of a `w-full max-w-[calc(100%-2rem)] sm:max-w-*` dialog whose `sm:` maximum is
/// `max_width`, minus the padding and the border.
pub fn wide_content_width(context: &egui::Context, max_width: f32) -> f32 {
    let viewport = context.content_rect().width();
    inner_width(if viewport >= WIDE_BREAKPOINT {
        max_width.min(viewport)
    } else {
        viewport - VIEWPORT_MARGIN
    })
}

fn inner_width(width: f32) -> f32 {
    (width - f32::from(PADDING) * SIDES - BORDER_WIDTH * SIDES).max(0.0)
}

fn button(
    ui: &mut Ui,
    text: &str,
    variant: ui_button::Variant,
    width: Option<f32>,
    tokens: &Tokens,
) -> Response {
    ui_button::show(
        ui,
        ui_button::Spec::new(text, variant, ui_button::Size::Default).width(width),
        tokens,
    )
}

fn header(
    ui: &mut Ui,
    (dialog, role): (Id, Role),
    title: &str,
    description: Option<&str>,
    gap: f32,
    tokens: &Tokens,
) {
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = gap;
        let title = ui.add(
            egui::Label::new(
                RichText::new(title)
                    .size(TITLE_SIZE)
                    .strong()
                    .color(tokens.foreground),
            )
            .wrap(),
        );
        let description = description.map(|description| {
            ui.add(
                egui::Label::new(
                    RichText::new(description)
                        .size(DESCRIPTION_SIZE)
                        .color(tokens.muted_foreground),
                )
                .wrap(),
            )
        });
        describe(ui, (dialog, role), &title, description.as_ref());
    });
}

/// Gives the accessibility node `dialog` (the content `Ui` of a dialog) its `AlertDialog` or
/// `Dialog` role, named by the `title` label and described by the `description` label.
pub fn describe(
    ui: &Ui,
    (dialog, role): (Id, Role),
    title: &Response,
    description: Option<&Response>,
) {
    ui.ctx().accesskit_node_builder(dialog, |node| {
        node.set_role(role);
        node.push_labelled_by(title.id.accesskit_id());
        if let Some(description) = description {
            node.push_described_by(description.id.accesskit_id());
        }
    });
}

/// The modal surface of a dialog that runs its own keys and focus, like the keybindings editor:
/// the shared chrome with the opening and closing transition, for [`Layer::show`]. `origin` gets
/// focus back once a pass ends without the dialog.
pub fn surface(context: &egui::Context, id: Id, tokens: &Tokens, origin: Option<Id>) -> Layer {
    layer(id, tokens, present(context, id, chrome(tokens), || origin))
}

/// The `DialogContent` close X, 16px from the top right of the dialog whose content `Ui` is `ui`.
pub fn corner_close(ui: &mut Ui, id: Id, label: &str, tokens: &Tokens) -> Response {
    let top = ui.max_rect();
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
        egui::WidgetInfo::labeled(egui::WidgetType::Button, response.enabled(), label)
    });
    response
}

fn is_narrow(context: &egui::Context) -> bool {
    context.content_rect().width() < WIDE_BREAKPOINT
}

/// The `flex-col-reverse gap-2` footer below the `sm` breakpoint: full-width buttons stacked with
/// the last one on top, answered in reading order.
fn stacked<T>(
    ui: &mut Ui,
    buttons: Vec<T>,
    mut show: impl FnMut(&mut Ui, T, f32) -> Response,
) -> Vec<Response> {
    let width = ui.available_width();
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = FOOTER_GAP;
        let mut responses = buttons
            .into_iter()
            .rev()
            .map(|button| show(ui, button, width))
            .collect::<Vec<_>>();
        responses.reverse();
        responses
    })
    .inner
}

/// Lays out a `DialogFooter`: the buttons in reading order, right-aligned and `gap-2` apart, or
/// stacked full width with the last on top in a window narrower than the `sm` breakpoint.
pub fn footer(ui: &mut Ui, buttons: Vec<ui_button::Spec<'_>>, tokens: &Tokens) -> Vec<Response> {
    if is_narrow(ui.ctx()) {
        return stacked(ui, buttons, |ui, spec, width| {
            ui_button::show(ui, spec.width(Some(width)), tokens)
        });
    }
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), BUTTON_HEIGHT),
        egui::Layout::right_to_left(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = FOOTER_GAP;
            let mut responses = buttons
                .into_iter()
                .rev()
                .map(|spec| ui_button::show(ui, spec, tokens))
                .collect::<Vec<_>>();
            responses.reverse();
            responses
        },
    )
    .inner
}

fn focus_first(ui: &Ui, is_focus_pending: &mut bool, order: &[Id]) {
    if !*is_focus_pending {
        return;
    }
    let focused = ui.memory(|memory| memory.focused());
    let is_auto_focused =
        focused.is_some_and(|focused| order.iter().skip(1).any(|id| *id == focused));
    if let Some(first) = order.first() {
        if !is_auto_focused {
            ui.memory_mut(|memory| memory.request_focus_with_filter(*first, modal::FOCUS_FILTER));
        }
        *is_focus_pending = ui.is_sizing_pass();
    }
}

fn action_style(variant: Variant) -> ui_button::Variant {
    match variant {
        Variant::Default => ui_button::Variant::Default,
        Variant::Destructive => ui_button::Variant::Destructive,
        Variant::Outline => ui_button::Variant::Outline,
    }
}

fn alert_footer(ui: &mut Ui, alert: &Alert, tokens: &Tokens) -> (Response, Vec<Response>) {
    let buttons = std::iter::once((alert.cancel, ui_button::Variant::Outline))
        .chain(
            alert
                .actions
                .iter()
                .map(|(text, variant)| (*text, action_style(*variant))),
        )
        .collect::<Vec<_>>();
    if alert.size == Size::Small {
        let columns = SMALL_FOOTER_COLUMNS as f32;
        let column = ((ui.available_width() - FOOTER_GAP * (columns - 1.0)) / columns).max(0.0);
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
    if is_narrow(ui.ctx()) {
        let mut responses = stacked(ui, buttons, |ui, (text, style), width| {
            button(ui, text, style, Some(width), tokens)
        });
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
            let cancel = button(ui, alert.cancel, ui_button::Variant::Outline, None, tokens);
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
        let node = (ui.unique_id(), Role::AlertDialog);
        ui.with_layout(
            egui::Layout::top_down(if alert.size == Size::Small || is_narrow(context) {
                Align::Center
            } else {
                Align::Min
            }),
            |ui| {
                header(
                    ui,
                    node,
                    alert.title,
                    Some(alert.description),
                    ALERT_HEADER_GAP,
                    tokens,
                )
            },
        );
        let (cancel, actions) = alert_footer(ui, alert, tokens);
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
    let transition = present(context, id, chrome(tokens), || focus.origin);
    let layer = layer(id, tokens, transition);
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
/// focus) on the first frame after a frame in which it was not drawn, and the control focused at
/// that moment gets focus back once a pass ends without the alert.
pub fn alert_retained(
    context: &egui::Context,
    id: Id,
    alert: &Alert,
    tokens: &Tokens,
    enabled: bool,
) -> AlertOutput {
    let mut retained = Retained::load(context, id);
    let transition = present(context, id, chrome(tokens), || {
        context.memory(|memory| memory.focused())
    });
    let output = show_alert(
        context,
        &layer(id, tokens, transition),
        &mut retained.is_focus_pending,
        alert,
        tokens,
        enabled,
        |_, _| (),
    );
    retained.store(context, id);
    output
}

fn paint_close(ui: &Ui, response: &Response, tokens: &Tokens) {
    let rect = response.rect;
    let opacity = crate::button_color_motion::animate_amount(
        ui.ctx(),
        response.id.with(CLOSE_OPACITY_KEY),
        if response.hovered() {
            HOVERED_CLOSE_OPACITY
        } else {
            CLOSE_OPACITY
        },
    );
    let painter = ui.painter();
    let scale = rect.width() / LUCIDE_VIEWBOX;
    let stroke = Stroke::new(
        LUCIDE_STROKE * scale,
        tokens.foreground.gamma_multiply(opacity),
    );
    for [from, to] in LUCIDE_X {
        painter.add(Shape::line_segment(
            [from, to].map(|[x, y]| rect.min + egui::vec2(x * scale, y * scale)),
            stroke,
        ));
    }
    if response.has_focus() {
        painter.rect_stroke(
            rect,
            RADIUS_XS,
            Stroke::new(CLOSE_RING_WIDTH, tokens.background.gamma_multiply(opacity)),
            StrokeKind::Outside,
        );
        painter.rect_stroke(
            rect.expand(CLOSE_RING_WIDTH),
            RADIUS_XS + CLOSE_RING_WIDTH,
            Stroke::new(CLOSE_RING_WIDTH, tokens.ring.gamma_multiply(opacity)),
            StrokeKind::Outside,
        );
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
    let transition = present(context, id, chrome(tokens), || focus.origin);
    let layer = layer(id, tokens, transition);
    focus.mount(context, &layer);
    show_dialog(
        context,
        &layer,
        (&mut focus.is_focus_pending, is_composing),
        dialog,
        tokens,
        enabled,
        content,
        observe,
    )
}

/// [`dialog`] for a caller that keeps no dialog state, like [`alert_retained`]: the first tabbable
/// takes focus on the first frame after a frame in which it was not drawn, and the control focused
/// at that moment gets focus back once a pass ends without the dialog.
pub fn dialog_retained<R>(
    context: &egui::Context,
    id: Id,
    dialog: &Dialog,
    tokens: &Tokens,
    enabled: bool,
    content: impl FnOnce(&mut Ui, &mut Vec<Id>) -> R,
) -> DialogOutput<R> {
    let mut retained = Retained::load(context, id);
    let is_composing = context.input(|input| retained.composition.observe(&input.events));
    let transition = present(context, id, chrome(tokens), || {
        context.memory(|memory| memory.focused())
    });
    let output = show_dialog(
        context,
        &layer(id, tokens, transition),
        (&mut retained.is_focus_pending, is_composing),
        dialog,
        tokens,
        enabled,
        content,
        |_, _| (),
    );
    retained.store(context, id);
    output
}

fn show_dialog<R>(
    context: &egui::Context,
    layer: &Layer,
    (is_focus_pending, is_composing): (&mut bool, bool),
    dialog: &Dialog,
    tokens: &Tokens,
    enabled: bool,
    content: impl FnOnce(&mut Ui, &mut Vec<Id>) -> R,
    observe: impl FnOnce(Option<&Response>, Option<&Response>),
) -> DialogOutput<R> {
    let id = layer.id;
    let width = wide_content_width(context, dialog.max_width);
    let mut order = Vec::new();
    let response = layer.show(context, |ui| {
        ui.set_width(width);
        ui.visuals_mut().override_text_color = Some(tokens.foreground);
        ui.spacing_mut().item_spacing = egui::vec2(FOOTER_GAP, CONTENT_GAP);
        if !enabled {
            ui.disable();
        }
        let node = (ui.unique_id(), Role::Dialog);
        let header_align = if is_narrow(context) {
            Align::Center
        } else {
            Align::Min
        };
        ui.with_layout(egui::Layout::top_down(header_align), |ui| {
            header(
                ui,
                node,
                dialog.title,
                dialog.description,
                DIALOG_HEADER_GAP,
                tokens,
            )
        });
        let inner = content(ui, &mut order);
        let footer = dialog.footer_close.then(|| {
            footer(
                ui,
                vec![ui_button::Spec::new(
                    dialog.close_label,
                    ui_button::Variant::Outline,
                    ui_button::Size::Default,
                )],
                tokens,
            )
            .remove(0)
        });
        let corner = dialog
            .show_close
            .then(|| corner_close(ui, id, dialog.close_label, tokens));
        observe(footer.as_ref(), corner.as_ref());
        order.extend(footer.iter().chain(corner.iter()).map(|close| close.id));
        focus_first(ui, is_focus_pending, &order);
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
