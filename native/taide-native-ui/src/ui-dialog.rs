use std::collections::{HashMap, HashSet};

use egui::accesskit::Role;
use egui::epaint::ClippedShape;
use egui::{Align, Color32, FontId, Id, Rect, Response, RichText, Shape, Stroke, StrokeKind, Ui};

use crate::line_text;
use crate::lucide_icons::{self, Lucide};
use crate::modal::{self, Chrome, Composition, Layer, Presence, Transition};
use crate::ui_button;
use crate::ui_command_list::TextSize;
use crate::ui_tokens::{BORDER_WIDTH, RADIUS_SM, RADIUS_XS, Tokens};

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
const ALERT_TITLE_LINE_HEIGHT: f32 = 28.0;
const DESCRIPTION_SIZE: f32 = 14.0;
const DESCRIPTION_LINE_HEIGHT: f32 = 20.0;
const SMALL_FOOTER_COLUMNS: usize = 2;
const SIDES: f32 = 2.0;
const INPUT_PADDING_X: i8 = 8;
const INPUT_PADDING_Y: i8 = 4;
const HOVERED_CLOSE_OPACITY: f32 = 1.0;
const CLOSE_RING_WIDTH: f32 = 2.0;
const CLOSE_OPACITY_KEY: &str = "ui-dialog-close-opacity";
const RETAINED_KEY: &str = "ui-dialog-retained";
const CLOSE_KEY: &str = "ui-dialog-close";
const PRESENCES_NAME: &str = "ui-dialog-presences";
const EXIT_COVER_KEY: &str = "ui-dialog-exit-cover";
const POINTER_BUTTONS: [egui::PointerButton; egui::NUM_POINTER_BUTTONS] = [
    egui::PointerButton::Primary,
    egui::PointerButton::Secondary,
    egui::PointerButton::Middle,
    egui::PointerButton::Extra1,
    egui::PointerButton::Extra2,
];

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

/// Dropping the state lets go of focus inside the dialog at once; the layer itself unmounts when
/// its exit transition ends, so it keeps its place among the dismissal layers until then.
impl Drop for Focus {
    fn drop(&mut self) {
        let Some((context, layer)) = self.layer.take() else {
            return;
        };
        let focused = context.memory(|memory| memory.focused());
        if let Some(focused) = focused
            && context
                .read_response(focused)
                .is_some_and(|response| response.layer_id == layer)
        {
            context.memory_mut(|memory| memory.surrender_focus(focused));
        }
    }
}

/// Focus waiting to return to the control that opened a closed dialog.
#[derive(Clone, Copy, Debug)]
pub struct Returning {
    origin: Id,
    layer: egui::LayerId,
}

/// Returns focus to the opener once the closed dialog no longer owns modal focus. An opener that is
/// not drawn any more, such as the editor of a tab the dialog closed, gets nothing back.
pub fn settle(ui: &Ui, returning: &mut Option<Returning>) {
    let Some(pending) = *returning else {
        return;
    };
    if ui.memory(|memory| memory.top_modal_layer()) == Some(pending.layer) {
        ui.ctx().request_repaint();
        return;
    }
    *returning = None;
    restore_origin(ui.ctx(), pending.origin);
}

fn restore_origin(context: &egui::Context, origin: Id) {
    if context.read_response(origin).is_some() {
        crate::ui_focus::restore(context, origin);
    }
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
    /// The content surface in the coordinates of the dialog layer.
    pub frame: Rect,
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

/// What [`dialog`] draws around its content: the dialog's texts and options, the tokens it paints
/// with and whether its controls take input.
pub struct DialogFrame<'a> {
    pub dialog: &'a Dialog<'a>,
    pub tokens: &'a Tokens,
    pub enabled: bool,
}

pub struct DialogOutput<R> {
    pub inner: R,
    pub close: bool,
    pub corner: Option<Response>,
    pub footer: Option<Response>,
    /// The content surface in the coordinates of the dialog layer.
    pub frame: Rect,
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

#[derive(Default)]
struct Presences {
    records: HashMap<Id, Record>,
    mounts: u64,
    hidden: HashMap<egui::ViewportId, Hidden>,
    unmounting: HashSet<egui::ViewportId>,
}

struct Hidden {
    position: Option<egui::Pos2>,
    held: Vec<egui::PointerButton>,
    is_gone: bool,
}

impl Hidden {
    fn capture(context: &egui::Context, viewport: egui::ViewportId) -> Self {
        context.input_for(viewport, |input| Self {
            position: input.pointer.latest_pos(),
            held: POINTER_BUTTONS
                .into_iter()
                .filter(|button| input.pointer.button_down(*button))
                .collect(),
            is_gone: false,
        })
    }

    fn filter(&mut self, events: &mut Vec<egui::Event>) {
        let mut is_released = false;
        events.retain(|event| match event {
            egui::Event::PointerMoved(position) => {
                self.position = Some(*position);
                false
            }
            egui::Event::PointerGone => {
                self.position = None;
                false
            }
            egui::Event::PointerButton {
                pos,
                button,
                pressed,
                ..
            } => {
                self.position = Some(*pos);
                let is_held = !pressed && self.held.contains(button);
                if is_held {
                    self.held.retain(|held| held != button);
                    is_released = true;
                }
                is_held
            }
            egui::Event::MouseWheel { .. } => false,
            _ => true,
        });
        if is_released || !self.is_gone {
            events.push(egui::Event::PointerGone);
            self.is_gone = true;
        }
    }

    fn restore(self, events: &mut Vec<egui::Event>) {
        if let Some(position) = self.position {
            events.insert(0, egui::Event::PointerMoved(position));
        }
    }
}

struct Record {
    presence: Presence,
    is_closing: bool,
    mount: u64,
    viewport: egui::ViewportId,
    pass: u64,
    drawn_at: f64,
    layer: egui::LayerId,
    chrome: Chrome,
    origin: Option<Id>,
    opacity: f32,
    center: egui::Pos2,
    backdrop: Rect,
    scrim: Color32,
    shapes: Vec<ClippedShape>,
}

impl Record {
    fn new(now: f64, layer: egui::LayerId, chrome: Chrome) -> Self {
        Self {
            presence: Presence::enter(now),
            is_closing: false,
            mount: 0,
            viewport: egui::ViewportId::ROOT,
            pass: 0,
            drawn_at: now,
            layer,
            chrome,
            origin: None,
            opacity: 1.0,
            center: egui::Pos2::ZERO,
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
            restore_origin(context, origin);
        }
    }

    fn is_exiting(&self, now: f64) -> bool {
        self.presence.is_present(now) && self.presence.sample(now).opacity > 0.0
    }

    fn cover(&self, ui: &mut Ui, now: f64) {
        let transform = self.presence.sample(now).transform(self.center);
        let rect = transform.inverse() * ui.ctx().content_rect();
        let mut cover = ui.new_child(
            egui::UiBuilder::new()
                .layer_id(self.layer)
                .id_salt((EXIT_COVER_KEY, self.mount))
                .max_rect(rect),
        );
        cover.set_clip_rect(rect);
        cover.interact(rect, cover.id().with(EXIT_COVER_KEY), egui::Sense::hover());
    }

    fn hold(&self, context: &egui::Context, is_topmost: bool) {
        if is_topmost {
            context.memory_mut(|memory| memory.set_modal_layer(self.layer));
        }
        context.register_dismissal_layer(self.layer.id);
    }

    fn paint_exit(&self, context: &egui::Context, now: f64) {
        let screen = context.content_rect();
        let transition = self.presence.sample(now);
        let transform = transition.transform(self.center);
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
                crate::css_motion::fade(&mut shape, opacity);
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
        let is_unmounting = self.unmounting.remove(&viewport);
        for record in self
            .records
            .values_mut()
            .filter(|record| record.viewport == viewport)
        {
            if record.pass == pass {
                record.shapes = context.graphics(|layers| {
                    layers.get(record.layer).map_or_else(Vec::new, |list| {
                        list.all_entries()
                            .filter(|clipped| !record.is_backdrop(clipped))
                            .cloned()
                            .collect()
                    })
                });
            } else if !record.is_closing {
                record.is_closing = true;
                record.presence.target(false, record.drawn_at);
                if !is_unmounting && record.is_exiting(now) {
                    record.cover(ui, now);
                }
            }
        }
        let latest_open = self
            .records
            .values()
            .filter(|record| record.viewport == viewport && !record.is_closing)
            .map(|record| record.mount)
            .max();
        self.records.retain(|_, record| {
            if record.viewport != viewport || !record.is_closing {
                return true;
            }
            if is_unmounting {
                modal::unmount(&context, record.layer);
                return false;
            }
            if !record.is_exiting(now) {
                modal::unmount(&context, record.layer);
                record.return_focus(&context);
                return false;
            }
            record.paint_exit(&context, now);
            record.hold(
                &context,
                latest_open.is_none_or(|latest| record.mount > latest),
            );
            true
        });
    }

    fn input_hook(&mut self, context: &egui::Context, input: &mut egui::RawInput) {
        let viewport = input.viewport_id;
        let is_covered_by_exit = self
            .records
            .values()
            .filter(|record| record.viewport == viewport)
            .max_by_key(|record| record.mount)
            .is_some_and(|record| record.is_closing);
        if is_covered_by_exit {
            self.hidden
                .entry(viewport)
                .or_insert_with(|| Hidden::capture(context, viewport))
                .filter(&mut input.events);
        } else if let Some(hidden) = self.hidden.remove(&viewport) {
            hidden.restore(&mut input.events);
        }
    }
}

/// Drops, at the end of this pass, the dialogs and drawers of the current viewport that the pass
/// did not draw, without their exit transition, as a subtree that unmounts takes its open dialogs
/// with it. A host calls it in a pass where an error boundary's fallback replaced the subtree that
/// draws them.
pub fn unmount_undrawn(context: &egui::Context) {
    let viewport = context.viewport_id();
    context.with_plugin(|presences: &mut Presences| presences.unmounting.insert(viewport));
}

fn present(
    context: &egui::Context,
    id: Id,
    chrome: Chrome,
    origin: impl FnOnce() -> Option<Id>,
) -> Transition {
    present_at(context, id, chrome, context.content_rect().center(), origin)
}

fn present_at(
    context: &egui::Context,
    id: Id,
    chrome: Chrome,
    center: egui::Pos2,
    origin: impl FnOnce() -> Option<Id>,
) -> Transition {
    if context.with_plugin(|_: &mut Presences| ()).is_none() {
        context.add_plugin(Presences::default());
    }
    let now = context.input(|input| input.time);
    let screen = context.content_rect();
    let pass = context.cumulative_pass_nr();
    let viewport = context.viewport_id();
    let is_reduced_motion = crate::css_motion::is_reduced_motion(context);
    let transition = context
        .with_plugin(|presences: &mut Presences| {
            let is_new = !presences.records.contains_key(&id);
            let mount = presences.mounts + 1;
            let record = presences
                .records
                .entry(id)
                .or_insert_with(|| Record::new(now, modal::layer_id(id), chrome));
            let is_mounting = is_new || record.is_closing;
            if is_mounting {
                record.is_closing = false;
                record.presence.target(true, now);
                record.origin = origin();
                record.mount = mount;
            }
            record.presence.set_reduced_motion(is_reduced_motion);
            record.viewport = viewport;
            record.pass = pass;
            record.drawn_at = now;
            record.chrome = chrome;
            let transition = record.presence.sample(now);
            record.opacity = transition.opacity;
            record.center = center;
            record.backdrop = transition.transform(center).inverse() * screen;
            record.scrim = chrome.scrim(transition.scrim_opacity);
            if is_mounting {
                presences.mounts = mount;
            }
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

fn header(
    ui: &mut Ui,
    (dialog, role): (Id, Role),
    title: &str,
    description: Option<&str>,
    gap: f32,
    tokens: &Tokens,
) {
    let title_line_height = if role == Role::AlertDialog {
        ALERT_TITLE_LINE_HEIGHT
    } else {
        TITLE_SIZE
    };
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = gap;
        let title = ui.add(
            line_text::Label::new(
                RichText::new(title)
                    .size(TITLE_SIZE)
                    .line_height(Some(title_line_height))
                    .family(crate::font_families::semibold(ui))
                    .color(tokens.foreground),
            )
            .wrap(),
        );
        let description = description.map(|description| {
            ui.add(
                line_text::Label::new(
                    RichText::new(description)
                        .size(DESCRIPTION_SIZE)
                        .line_height(Some(DESCRIPTION_LINE_HEIGHT))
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

/// A `DialogContent` overridden to the right edge of the window at full height, rounded on its
/// left side, without padding or a corner X, and named by a screen-reader-only `DialogTitle`, like
/// the file history panel (`top-0 right-0 left-auto h-full w-96 max-w-full rounded-l-lg p-0`).
pub struct Drawer<'a> {
    pub label: &'a str,
    pub width: f32,
}

pub struct DrawerOutput<R> {
    pub inner: R,
    /// A click outside or Escape asked to close it.
    pub close: bool,
}

/// Draws a [`Drawer`] with the shared opening and closing transition around its own center.
/// `content` gets the drawer size to fill and lists its tabbable controls in order; the first
/// takes focus on the first frame after a frame in which the drawer was not drawn, and `origin`
/// gets focus back once a pass ends without it. Tab moves in egui order inside the modal layer.
pub fn drawer<R>(
    context: &egui::Context,
    id: Id,
    drawer: &Drawer,
    tokens: &Tokens,
    origin: Option<Id>,
    content: impl FnOnce(&mut Ui, egui::Vec2, &mut Vec<Id>) -> R,
) -> DrawerOutput<R> {
    let screen = context.content_rect();
    let size = egui::vec2(drawer.width.min(screen.width()), screen.height());
    let rect = Rect::from_min_size(egui::pos2(screen.right() - size.x, screen.top()), size);
    let mut retained = Retained::load(context, id);
    let transition = present_at(context, id, chrome(tokens), rect.center(), || origin);
    let layer = Layer {
        id,
        chrome: chrome(tokens),
        padding: 0,
        transition: Some(transition),
        is_modal: true,
    };
    let placement = modal::Placement {
        rect,
        corner_radius: egui::CornerRadius {
            nw: modal::CORNER_RADIUS,
            sw: modal::CORNER_RADIUS,
            ne: 0,
            se: 0,
        },
    };
    let response = layer.show_placed(context, Some(placement), |ui| {
        ui.ctx().accesskit_node_builder(ui.unique_id(), |node| {
            node.set_role(Role::Dialog);
            node.set_label(drawer.label);
        });
        let mut order = Vec::new();
        let padding_box = (size - egui::Vec2::splat(BORDER_WIDTH * SIDES)).max(egui::Vec2::ZERO);
        let inner = content(ui, padding_box, &mut order);
        focus_first(
            ui,
            &mut retained.is_focus_pending,
            &order,
            egui::EventFilter::default(),
        );
        inner
    });
    retained.store(context, id);
    let is_outside = response.is_top_modal && response.backdrop_response.clicked();
    let close = is_outside || modal::takes_escape(context, &response);
    DrawerOutput {
        inner: response.inner,
        close,
    }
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

/// The height of [`input`]: one line of `size` inside `py-1` and the border.
pub fn input_height(size: TextSize) -> f32 {
    size.line_height() + (f32::from(INPUT_PADDING_Y) + BORDER_WIDTH) * SIDES
}

/// A `flex items-center` row as high as an [`input`] of `size`, so the text beside the input shares
/// its vertical center.
pub fn input_row<R>(ui: &mut Ui, size: TextSize, content: impl FnOnce(&mut Ui) -> R) -> R {
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), input_height(size)),
        egui::Layout::left_to_right(Align::Center),
        content,
    )
    .inner
}

/// The single-line input of a dialog (`rounded-sm border bg-panel-input-background px-2 py-1
/// outline-none`): its border keeps the `panel.inputBorder` color on focus, the text and `hint` sit
/// in the middle of one line box of `size` and `hint` has the [`Tokens::placeholder`] color.
/// `configure` adds what one input needs on top.
pub fn input(
    ui: &mut Ui,
    text: &mut String,
    size: TextSize,
    align: Align,
    hint: &str,
    configure: impl for<'t> FnOnce(egui::TextEdit<'t>) -> egui::TextEdit<'t>,
) -> Response {
    let visuals = ui.visuals();
    let line = line_text::InputLine {
        font: FontId::proportional(size.font_size()),
        line_height: size.line_height(),
        color: visuals.text_color(),
        align,
    };
    let padding = egui::Margin::symmetric(INPUT_PADDING_X, INPUT_PADDING_Y);
    let frame = egui::Frame::NONE
        .fill(visuals.text_edit_bg_color())
        .stroke(Stroke::new(
            BORDER_WIDTH,
            visuals.widgets.inactive.bg_stroke.color,
        ))
        .corner_radius(RADIUS_SM)
        .inner_margin(padding);
    let hint = line.placeholder(
        ui,
        hint,
        Tokens::resolve(ui.ctx()).placeholder(),
        ui.available_width() - frame.total_margin().sum().x,
    );
    let mut layouter =
        |ui: &Ui, buffer: &dyn egui::TextBuffer, _: f32| line.text(ui, buffer.as_str().to_owned());
    let edit = egui::TextEdit::singleline(text)
        .font(line.font.clone())
        .hint_text(hint)
        .horizontal_align(align)
        .desired_width(f32::INFINITY)
        .margin(padding)
        .frame(frame)
        .layouter(&mut layouter);
    ui.add(configure(edit))
}

fn is_narrow(context: &egui::Context) -> bool {
    context.content_rect().width() < WIDE_BREAKPOINT
}

/// The `flex-col-reverse gap-2` footer below the `sm` breakpoint: full-width buttons stacked with
/// the last one on top, answered in reading order.
fn stacked(ui: &mut Ui, buttons: Vec<ui_button::Spec<'_>>, tokens: &Tokens) -> Vec<Response> {
    let width = ui.available_width();
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = FOOTER_GAP;
        let mut responses = buttons
            .into_iter()
            .rev()
            .map(|spec| ui_button::show(ui, spec.width(Some(width)), tokens))
            .collect::<Vec<_>>();
        responses.reverse();
        responses
    })
    .inner
}

fn row_width(ui: &Ui, buttons: &[ui_button::Spec<'_>]) -> f32 {
    let gaps = buttons.len().saturating_sub(1) as f32 * FOOTER_GAP;
    buttons
        .iter()
        .map(|spec| spec.natural_width(ui))
        .sum::<f32>()
        + gaps
}

/// Lays out a `DialogFooter`: the buttons in reading order, right-aligned and `gap-2` apart, or
/// stacked full width with the last on top in a window narrower than the `sm` breakpoint. A row
/// that does not wrap (`flex-row`) and is wider than the footer starts at its left and runs past its
/// right without widening the centered dialog; one that would leave the window is stacked too.
pub fn footer(ui: &mut Ui, buttons: Vec<ui_button::Spec<'_>>, tokens: &Tokens) -> Vec<Response> {
    let width = row_width(ui, &buttons);
    let available = ui.available_width();
    let reaches_past_window = width > available.midpoint(ui.ctx().content_rect().width());
    if is_narrow(ui.ctx()) || reaches_past_window {
        return stacked(ui, buttons, tokens);
    }
    if width > available {
        let (_, slot) = ui.allocate_space(egui::vec2(available, BUTTON_HEIGHT));
        let row = Rect::from_min_size(slot.min, egui::vec2(width, BUTTON_HEIGHT));
        let mut row = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(row)
                .layout(egui::Layout::left_to_right(Align::Center)),
        );
        row.spacing_mut().item_spacing.x = FOOTER_GAP;
        return buttons
            .into_iter()
            .map(|spec| ui_button::show(&mut row, spec, tokens))
            .collect();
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

fn focus_first(ui: &Ui, is_focus_pending: &mut bool, order: &[Id], filter: egui::EventFilter) {
    if !*is_focus_pending {
        return;
    }
    let focused = ui.memory(|memory| memory.focused());
    let is_auto_focused =
        focused.is_some_and(|focused| order.iter().skip(1).any(|id| *id == focused));
    if let Some(first) = order.first() {
        if !is_auto_focused {
            ui.memory_mut(|memory| memory.request_focus_with_filter(*first, filter));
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

fn small_footer(ui: &mut Ui, buttons: Vec<ui_button::Spec<'_>>, tokens: &Tokens) -> Vec<Response> {
    let columns = SMALL_FOOTER_COLUMNS as f32;
    let column = ((ui.available_width() - FOOTER_GAP * (columns - 1.0)) / columns).max(0.0);
    let paddings = buttons
        .iter()
        .map(|spec| spec.column_padding(ui, column))
        .collect::<Option<Vec<_>>>();
    let Some(paddings) = paddings else {
        return stacked(ui, buttons, tokens);
    };
    let mut buttons = buttons.into_iter().zip(paddings).peekable();
    let mut responses = Vec::new();
    while buttons.peek().is_some() {
        ui.horizontal(|ui| {
            for (spec, padding) in buttons.by_ref().take(SMALL_FOOTER_COLUMNS) {
                let spec = spec.padding(padding).width(Some(column));
                responses.push(ui_button::show(ui, spec, tokens));
            }
        });
    }
    responses
}

fn alert_footer(ui: &mut Ui, alert: &Alert, tokens: &Tokens) -> (Response, Vec<Response>) {
    let buttons = std::iter::once((alert.cancel, ui_button::Variant::Outline))
        .chain(
            alert
                .actions
                .iter()
                .map(|(text, variant)| (*text, action_style(*variant))),
        )
        .map(|(text, style)| ui_button::Spec::new(text, style, ui_button::Size::Default))
        .collect::<Vec<_>>();
    let mut responses = match alert.size {
        Size::Small => small_footer(ui, buttons, tokens),
        Size::Default => footer(ui, buttons, tokens),
    };
    let cancel = responses.remove(0);
    (cancel, responses)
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
        focus_first(ui, is_focus_pending, &order, modal::FOCUS_FILTER);
        (cancel, actions)
    });
    if enabled && response.is_top_modal && !response.any_popup_open {
        modal::trap_focus(context, &order);
    }
    let is_escaped = enabled && modal::takes_escape(context, &response);
    let frame = response.response.rect;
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
        frame,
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
    lucide_icons::paint(
        painter,
        rect,
        Lucide::X,
        tokens.foreground.gamma_multiply(opacity),
    );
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
    DialogFrame {
        dialog,
        tokens,
        enabled,
    }: DialogFrame<'_>,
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
        DialogFrame {
            dialog,
            tokens,
            enabled,
        },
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
        DialogFrame {
            dialog,
            tokens,
            enabled,
        },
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
    DialogFrame {
        dialog,
        tokens,
        enabled,
    }: DialogFrame<'_>,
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
        focus_first(ui, is_focus_pending, &order, modal::FOCUS_FILTER);
        (inner, footer, corner)
    });
    if enabled && response.is_top_modal && !response.any_popup_open {
        modal::trap_focus(context, &order);
    }
    let is_escaped = enabled && !is_composing && modal::takes_escape(context, &response);
    let is_outside = enabled && response.is_top_modal && response.backdrop_response.clicked();
    let frame = response.response.rect;
    let (inner, footer, corner) = response.inner;
    let close =
        is_escaped || is_outside || footer.iter().chain(corner.iter()).any(Response::clicked);
    DialogOutput {
        inner,
        close,
        corner,
        footer,
        frame,
    }
}

#[cfg(test)]
#[path = "ui-dialog-tests.rs"]
mod tests;

#[cfg(test)]
#[path = "ui-dialog-input-tests.rs"]
mod input_tests;
