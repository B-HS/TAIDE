use std::collections::HashSet;
use std::time::Duration;

use egui::containers::menu::{MenuState, SubMenu, menu_style};
use egui::{
    Color32, Event, FontId, Frame, Galley, Id, InnerResponse, Key, PointerButton, Popup,
    PopupCloseBehavior, Pos2, Rect, RectAlign, Response, Sense, SetOpenCommand, Shadow, Stroke,
    Style, Ui, UiBuilder, Vec2, Widget, WidgetInfo, WidgetType, accesskit, pos2, vec2,
};
use std::sync::Arc;

use crate::line_text;
use crate::lucide_icons::{self, Lucide};
use crate::ui_tokens::{BORDER_WIDTH, DISABLED_OPACITY, RADIUS_MD, RADIUS_SM, Tokens, css_shadow};

#[path = "ui-menu-motion.rs"]
mod motion;
use motion::Placement;
pub use motion::is_moving;
pub(crate) use motion::unmount;

/// The `min-w-[8rem]` of the menu box, its border and padding included.
pub const MIN_WIDTH: f32 = 128.0;
/// The narrowest the items of a menu get: [`MIN_WIDTH`] less the border and padding.
pub const MIN_CONTENT_WIDTH: f32 = MIN_WIDTH - CONTENT_CHROME;
pub const SIDE_OFFSET: f32 = 4.0;
/// The `sideOffset` Radix gives a context menu, which opens to the right of the pointer.
pub const CONTEXT_SIDE_OFFSET: f32 = 2.0;
pub const PADDING: i8 = 4;
pub const ITEM_PADDING: Vec2 = vec2(8.0, 6.0);
pub const ITEM_GAP: f32 = 8.0;
pub const FONT_SIZE: f32 = 14.0;
pub const LINE_HEIGHT: f32 = 20.0;
/// One item row: `py-1.5` around a `text-sm` line.
pub const HEIGHT: f32 = ITEM_PADDING.y * 2.0 + LINE_HEIGHT;
pub const ICON_SIZE: f32 = 16.0;
pub const INSET: f32 = 32.0;
pub const SHORTCUT_FONT_SIZE: f32 = 12.0;
pub const SHORTCUT_LINE_HEIGHT: f32 = 16.0;
pub const SHORTCUT_LETTER_SPACING: f32 = SHORTCUT_FONT_SIZE * 0.1;
pub const SEPARATOR_MARGIN: f32 = 4.0;
pub const SEPARATOR_HEIGHT: f32 = 1.0;
pub const DESTRUCTIVE_FOCUS_OPACITY: f32 = 0.1;
pub const SEARCH_TIMEOUT: Duration = Duration::from_secs(1);
const SHADOW_OFFSET: [i8; 2] = [0, 2];
const SHADOW_BLUR: u8 = 8;
const SUB_SHADOW_OFFSET: [i8; 2] = [0, 8];
const SUB_SHADOW_BLUR: u8 = 24;
const SIDES: f32 = 2.0;
const CONTENT_CHROME: f32 = (PADDING as f32 + BORDER_WIDTH) * SIDES;
const OWNER_SALT: &str = "menu-keyboard-owner";
const SUBMENU_OWNER_SALT: &str = "submenu-keyboard-owner";
const PRESSED_MENU_KEY: &str = "ui-menu-pressed-menu";
const DROPDOWN_KEY: &str = "ui-menu-dropdown";
const SHOWN_KEY: &str = "ui-menu-shown";
const MAX_SUBMENU_DEPTH: usize = 8;

/// The `ContextMenuContent`/`DropdownMenuContent` chrome: `bg-menu-background`, a 1px
/// `menu-border`, `rounded-md`, `p-1` and `shadow-overlay` (`shadow-overlay-lg` for a submenu).
pub fn frame(tokens: &Tokens, is_sub: bool) -> Frame {
    Frame::NONE
        .fill(tokens.menu_background)
        .stroke(Stroke::new(BORDER_WIDTH, tokens.menu_border))
        .shadow(shadow(tokens, is_sub))
        .corner_radius(RADIUS_MD)
        .inner_margin(PADDING)
}

fn shadow(tokens: &Tokens, is_sub: bool) -> Shadow {
    let (offset, blur) = if is_sub {
        (SUB_SHADOW_OFFSET, SUB_SHADOW_BLUR)
    } else {
        (SHADOW_OFFSET, SHADOW_BLUR)
    };
    css_shadow(offset, blur, tokens.shadow)
}

/// The menu style: egui's menu defaults, adjacent items, and the submenu chrome egui derives
/// from the style (`Frame::menu`).
pub fn style(tokens: Tokens) -> impl Fn(&mut Style) + Send + Sync + 'static {
    move |style| {
        menu_style(style);
        style.spacing.item_spacing.y = 0.0;
        style.spacing.menu_margin = egui::Margin::same(PADDING);
        style.visuals.window_fill = tokens.menu_background;
        style.visuals.window_stroke = Stroke::new(BORDER_WIDTH, tokens.menu_border);
        style.visuals.menu_corner_radius = RADIUS_MD.into();
        style.visuals.popup_shadow = shadow(&tokens, true);
    }
}

/// Applies the menu chrome and style to an egui popup.
pub fn popup<'a>(popup: Popup<'a>, tokens: &Tokens) -> Popup<'a> {
    popup.style(style(*tokens)).frame(frame(tokens, false))
}

/// `Response::context_menu` with the shared menu chrome and keyboard behavior, opened when
/// [`context_requested`] and closed like [`show_context`].
pub fn context_menu<R>(
    response: &Response,
    add: impl FnOnce(&mut Ui, &mut Menu) -> R,
) -> Option<InnerResponse<R>> {
    let tokens = Tokens::resolve(&response.ctx);
    let (menu, is_opening) = context_popup(response);
    show_context(popup(menu, &tokens), is_opening, |ui| content(ui, add))
}

/// `Popup::context_menu` of `response`, opened when [`context_requested`] and closed by its
/// click, with whether it opens this pass, for [`show_context`]. It opens where Radix puts it:
/// [`CONTEXT_SIDE_OFFSET`] right of the pointer, or left of it when only that side has room, with
/// its top at the pointer unless the window ends too soon.
pub fn context_popup(response: &Response) -> (Popup<'_>, bool) {
    let is_opening = context_requested(response);
    let menu = Popup::context_menu(response).open_memory(if is_opening {
        Some(SetOpenCommand::Bool(true))
    } else {
        response.clicked().then_some(SetOpenCommand::Bool(false))
    });
    (place_context(menu), is_opening)
}

/// Puts a context menu anchored at the pointer where [`context_popup`] opens one, for a list whose
/// rows share one menu.
pub fn place_context(menu: Popup<'_>) -> Popup<'_> {
    let menu = menu.gap(CONTEXT_SIDE_OFFSET);
    let side = context_side(&menu);
    menu.align(side).align_alternatives(&[])
}

fn context_side(menu: &Popup<'_>) -> RectAlign {
    let (Some(pointer), Some(size)) = (menu.get_anchor_rect(), menu.get_expected_size()) else {
        return RectAlign::RIGHT_START;
    };
    let screen = menu.ctx().content_rect();
    let needed = size.x + CONTEXT_SIDE_OFFSET;
    let is_right_short = pointer.right() + needed > screen.right();
    if is_right_short && pointer.left() - needed >= screen.left() {
        RectAlign::LEFT_START
    } else {
        RectAlign::RIGHT_START
    }
}

/// Whether context menus open on the secondary press: the browser fires `contextmenu` on
/// mousedown on macOS and on mouseup elsewhere.
pub fn opens_on_press(context: &egui::Context) -> bool {
    context.os().is_mac()
}

/// Whether `response` asks for its context menu this pass: the secondary press on it where
/// [`opens_on_press`], its secondary click elsewhere. A press that starts a drag at once (a
/// drag-only widget over a tab) still belongs to the widget it went down on.
pub fn context_requested(response: &Response) -> bool {
    if !opens_on_press(&response.ctx) {
        return response.secondary_clicked();
    }
    response
        .ctx
        .input(|input| input.pointer.button_pressed(PointerButton::Secondary))
        && response.contains_pointer()
        && (response.is_pointer_button_down_on() || response.secondary_clicked())
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct OpeningPress {
    held: Option<(PointerButton, Pos2)>,
}

impl OpeningPress {
    fn pressed(button: PointerButton, position: Pos2) -> Self {
        Self {
            held: Some((button, position)),
        }
    }

    fn is_released(self, context: &egui::Context, pointer: Pos2) -> bool {
        let click_distance = context.options(|options| options.input_options.max_click_dist);
        self.held.is_some_and(|(button, position)| {
            position.distance(pointer) > click_distance
                && context.input(|input| input.pointer.button_released(button))
        })
    }

    fn is_held_moving(self, context: &egui::Context) -> bool {
        self.held.is_some_and(|(button, _)| {
            context.input(|input| {
                input.pointer.button_down(button) && input.pointer.delta() != Vec2::ZERO
            })
        })
    }

    fn finish_pass(&mut self, context: &egui::Context) {
        self.held = self
            .held
            .filter(|(button, _)| context.input(|input| input.pointer.button_down(*button)));
    }
}

#[derive(Clone, Default)]
struct OpenPressedMenu {
    popup: Option<Id>,
    press: OpeningPress,
    is_showing: bool,
    choices: Vec<(Id, Rect)>,
}

fn open_pressed_menu_id(context: &egui::Context) -> Id {
    Id::new(PRESSED_MENU_KEY).with(context.viewport_id())
}

/// Records an enabled leaf item of the menu being shown, so the release of the press that opened
/// the menu chooses the item under it.
pub fn register_choice(response: &Response) {
    if !response.enabled() {
        return;
    }
    let key = open_pressed_menu_id(&response.ctx);
    let transform = response
        .ctx
        .layer_transform_to_global(response.layer_id)
        .unwrap_or_default();
    response.ctx.data_mut(|data| {
        let menu = data.get_temp_mut_or_default::<OpenPressedMenu>(key);
        if menu.is_showing {
            menu.choices
                .push((response.id, transform * response.interact_rect));
        }
    });
}

/// Shows `popup` with the open and close transition of the Radix menu contents: 150ms of fade, zoom
/// and slide in, 150ms of fade and zoom out. The popup keeps its open state in egui's memory, and
/// its owner calls this every pass, open or not, so the menu can close with its transition.
pub fn show<R>(popup: Popup<'_>, add: impl FnOnce(&mut Ui) -> R) -> Option<InnerResponse<R>> {
    show_moving(popup, false, true, add)
}

/// [`show`] for a Radix popover (`PopoverContent`), which fades and zooms without sliding.
pub fn show_popover<R>(
    popup: Popup<'_>,
    add: impl FnOnce(&mut Ui) -> R,
) -> Option<InnerResponse<R>> {
    show_moving(popup, false, false, add)
}

fn show_moving<R>(
    popup: Popup<'_>,
    is_reopened: bool,
    slides: bool,
    add: impl FnOnce(&mut Ui) -> R,
) -> Option<InnerResponse<R>> {
    let context = popup.ctx().clone();
    let id = popup.get_id();
    let measured_align = context
        .read_response(id)
        .is_some()
        .then(|| popup.get_best_align());
    let shown = popup.fade_in(false).show(add);
    match (&shown, measured_align) {
        (Some(shown), Some(align)) => motion::present(
            &shown.response,
            id,
            Placement {
                align,
                parent: None,
                is_reopened,
                slides,
            },
        ),
        (Some(_), None) => motion::measure(&context),
        (None, _) => motion::close(&context, id),
    }
    shown
}

/// Shows the context menu `popup`, opened this pass when `is_opening`. A click never closes it;
/// a pointer press outside it and its open submenus does (Radix `DismissableLayer`
/// `pointerdown`), except in the pass that opened it. While the secondary press that opened it is
/// held, the item under the pointer takes focus, and its release over an item chooses that item
/// (Radix `MenuItem` `pointerup`). It opens and closes like [`show`].
pub fn show_context<R>(
    popup: Popup<'_>,
    is_opening: bool,
    add: impl FnOnce(&mut Ui) -> R,
) -> Option<InnerResponse<R>> {
    let press = is_opening.then_some(PointerButton::Secondary);
    show_pressed(popup, press, |popup| {
        show_moving(popup, is_opening, true, add)
    })
}

/// [`show_context`] for a menu Monaco draws, which closes at once (Monaco `contextMenuHandler`
/// `mousedown`).
pub fn show_monaco_context<R>(
    popup: Popup<'_>,
    is_opening: bool,
    add: impl FnOnce(&mut Ui) -> R,
) -> Option<InnerResponse<R>> {
    let press = is_opening.then_some(PointerButton::Secondary);
    show_pressed(popup, press, |popup| popup.show(add))
}

fn show_pressed<R>(
    popup: Popup<'_>,
    opening: Option<PointerButton>,
    show: impl FnOnce(Popup<'_>) -> Option<InnerResponse<R>>,
) -> Option<InnerResponse<R>> {
    let context = popup.ctx().clone();
    let id = popup.get_id();
    let is_opening = opening.is_some();
    let key = open_pressed_menu_id(&context);
    let previous = context
        .data(|data| data.get_temp::<OpenPressedMenu>(key))
        .unwrap_or_default();
    let popup = popup.close_behavior(PopupCloseBehavior::IgnoreClicks);
    if !is_opening && previous.popup != Some(id) {
        let shown = show(popup);
        close_on_press_outside(&context, id, shown.is_some());
        return shown;
    }
    let press = if let Some(button) = opening {
        context
            .input(|input| {
                input
                    .pointer
                    .latest_pos()
                    .filter(|_| input.pointer.button_pressed(button))
            })
            .map(|position| OpeningPress::pressed(button, position))
            .unwrap_or_default()
    } else {
        previous.press
    };
    let choice = (!is_opening && Popup::is_id_open(&context, id))
        .then(|| follow_opening_press(&context, press, &previous.choices))
        .flatten();
    context.data_mut(|data| {
        data.insert_temp(
            key,
            OpenPressedMenu {
                popup: Some(id),
                press,
                is_showing: true,
                choices: Vec::new(),
            },
        );
    });
    let shown = show(popup);
    if let Some(choice) = &choice {
        context.input_mut(|input| input.events.retain(|event| event != choice));
    }
    let mut press = press;
    press.finish_pass(&context);
    context.data_mut(|data| {
        let menu = data.get_temp_mut_or_default::<OpenPressedMenu>(key);
        menu.is_showing = false;
        menu.press = press;
    });
    close_on_press_outside(&context, id, shown.is_some() && !is_opening);
    shown
}

fn follow_opening_press(
    context: &egui::Context,
    press: OpeningPress,
    choices: &[(Id, Rect)],
) -> Option<Event> {
    let pointer = context.input(|input| input.pointer.latest_pos())?;
    let (item, _) = choices.iter().find(|(_, rect)| rect.contains(pointer))?;
    if press.is_released(context, pointer) {
        let request = Event::AccessKitActionRequest(accesskit::ActionRequest {
            action: accesskit::Action::Click,
            target_tree: accesskit::TreeId::ROOT,
            target_node: item.accesskit_id(),
            data: None,
        });
        context.input_mut(|input| input.events.push(request.clone()));
        return Some(request);
    }
    if press.is_held_moving(context) {
        context.memory_mut(|memory| memory.request_focus(*item));
    }
    None
}

fn close_on_press_outside(context: &egui::Context, popup: Id, is_shown: bool) {
    if is_shown && pressed_outside(context, popup) {
        Popup::close_id(context, popup);
    }
}

fn pressed_outside(context: &egui::Context, popup: Id) -> bool {
    let presses: Vec<Pos2> = context.input(|input| {
        input
            .raw
            .events
            .iter()
            .filter_map(|event| match event {
                Event::PointerButton {
                    pos, pressed: true, ..
                } => Some(*pos),
                _ => None,
            })
            .collect()
    });
    presses
        .into_iter()
        .any(|position| !is_inside_menu(context, popup, position))
}

fn is_inside_menu(context: &egui::Context, popup: Id, position: Pos2) -> bool {
    let Some(layer) = context.layer_id_at(position) else {
        return false;
    };
    std::iter::successors(Some(popup), |menu| {
        MenuState::from_id(context, *menu, |state| state.open_item)
    })
    .take(MAX_SUBMENU_DEPTH)
    .any(|menu| layer.id == menu)
}

fn trigger_change(trigger: &Response, popup: Id) -> Option<bool> {
    let context = &trigger.ctx;
    let (is_pressed, is_released) = context.input(|input| {
        (
            input.pointer.button_pressed(PointerButton::Primary) && !input.modifiers.ctrl,
            input.pointer.button_released(PointerButton::Primary),
        )
    });
    if is_pressed
        && trigger.contains_pointer()
        && (trigger.is_pointer_button_down_on() || trigger.clicked())
    {
        return (!is_open(context)).then_some(true);
    }
    (trigger.clicked() && !is_released).then(|| !Popup::is_id_open(context, popup))
}

/// The dropdown of `trigger` (`DropdownMenuContent`) on its side `align`, with the shared menu
/// chrome, `sideOffset` and keyboard behavior. It opens on the press; releasing that press over an
/// item chooses the item, and it closes and moves like [`show_context`].
pub fn dropdown<R>(
    trigger: &Response,
    align: RectAlign,
    add: impl FnOnce(&mut Ui, &mut Menu) -> R,
) -> Option<InnerResponse<R>> {
    let tokens = Tokens::resolve(&trigger.ctx);
    let menu = Popup::menu(trigger).id(trigger.id.with(DROPDOWN_KEY));
    let change = trigger_change(trigger, menu.get_id());
    let is_opening = change == Some(true);
    let menu = popup(
        menu.align(align)
            .gap(SIDE_OFFSET)
            .open_memory(change.map(SetOpenCommand::Bool)),
        &tokens,
    );
    let press = is_opening.then_some(PointerButton::Primary);
    show_pressed(menu, press, |menu| {
        show_moving(menu, is_opening, true, |ui| content(ui, add))
    })
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Variant {
    #[default]
    Default,
    Destructive,
}

/// One `ContextMenuItem`/`DropdownMenuItem` (or a `SubTrigger` when drawn by [`submenu`]).
#[derive(Clone, Copy)]
pub struct Item<'a> {
    label: &'a str,
    shortcut: Option<&'a str>,
    variant: Variant,
    inset: bool,
    enabled: bool,
    is_open: bool,
    is_trigger: bool,
}

impl<'a> Item<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            shortcut: None,
            variant: Variant::Default,
            inset: false,
            enabled: true,
            is_open: false,
            is_trigger: false,
        }
    }

    pub fn shortcut(self, shortcut: &'a str) -> Self {
        Self {
            shortcut: Some(shortcut),
            ..self
        }
    }

    pub fn destructive(self) -> Self {
        Self {
            variant: Variant::Destructive,
            ..self
        }
    }

    pub fn inset(self) -> Self {
        Self {
            inset: true,
            ..self
        }
    }

    pub fn enabled(self, enabled: bool) -> Self {
        Self { enabled, ..self }
    }

    pub fn label(&self) -> &'a str {
        self.label
    }
}

fn line_galley(ui: &Ui, text: String, format: egui::TextFormat) -> Arc<Galley> {
    let mut job = egui::text::LayoutJob::single_section(text, format);
    job.wrap = egui::text::TextWrapping::no_max_width();
    ui.fonts_mut(|fonts| fonts.layout_job(job))
}

fn shortcut_galley(ui: &Ui, text: &str) -> Arc<Galley> {
    line_galley(
        ui,
        text.to_owned(),
        egui::TextFormat {
            font_id: FontId::proportional(SHORTCUT_FONT_SIZE),
            line_height: Some(SHORTCUT_LINE_HEIGHT),
            color: Color32::PLACEHOLDER,
            extra_letter_spacing: SHORTCUT_LETTER_SPACING,
            ..Default::default()
        },
    )
}

struct Layout {
    label: Arc<Galley>,
    shortcut: Option<Arc<Galley>>,
    left: f32,
    desired: Vec2,
}

impl Item<'_> {
    fn layout(&self, ui: &Ui) -> Layout {
        let label = line_galley(
            ui,
            self.label.replace(['\n', '\r'], " "),
            egui::TextFormat {
                font_id: FontId::proportional(FONT_SIZE),
                line_height: Some(LINE_HEIGHT),
                color: Color32::PLACEHOLDER,
                ..Default::default()
            },
        );
        let shortcut = self.shortcut.map(|text| shortcut_galley(ui, text));
        let left = if self.inset { INSET } else { ITEM_PADDING.x };
        let trailing = match (&shortcut, self.is_trigger) {
            (Some(galley), _) => ITEM_GAP + galley.size().x,
            (None, true) => ITEM_GAP + ICON_SIZE,
            (None, false) => 0.0,
        };
        let desired = vec2(left + label.size().x + trailing + ITEM_PADDING.x, HEIGHT);
        Layout {
            label,
            shortcut,
            left,
            desired,
        }
    }

    /// The width this item needs, for consumers that size their own rows.
    pub fn width(&self, ui: &Ui) -> f32 {
        self.layout(ui).desired.x
    }
}

impl Widget for Item<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let layout = self.layout(ui);
        let (rect, response) = ui.allocate_at_least(layout.desired, Sense::click());
        let enabled = ui.is_enabled();
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, self.label));
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_role(accesskit::Role::MenuItem);
        });
        paint_layout(ui, rect, &response, &self, layout);
        response
    }
}

/// Paints `item` into a row the consumer allocated and interacts with itself (a virtualized
/// list), highlighted while `response` is hovered or focused.
pub fn paint(ui: &Ui, rect: Rect, response: &Response, item: &Item<'_>) {
    paint_layout(ui, rect, response, item, item.layout(ui));
}

fn paint_layout(ui: &Ui, rect: Rect, response: &Response, item: &Item<'_>, layout: Layout) {
    if !ui.is_rect_visible(rect) {
        return;
    }
    let tokens = Tokens::resolve(ui.ctx());
    let enabled = ui.is_enabled() && item.enabled;
    let fade = if ui.is_enabled() && !item.enabled {
        DISABLED_OPACITY
    } else {
        1.0
    };
    let is_destructive = item.variant == Variant::Destructive;
    let is_highlighted = enabled && (response.hovered() || response.has_focus() || item.is_open);
    if is_highlighted {
        let fill = if is_destructive {
            tokens.destructive.gamma_multiply(DESTRUCTIVE_FOCUS_OPACITY)
        } else {
            tokens.menu_item_hover
        };
        ui.painter().rect_filled(rect, RADIUS_SM, fill);
    }
    let text = if is_destructive {
        tokens.destructive
    } else {
        tokens.foreground
    };
    let (text, muted) = (
        text.gamma_multiply(fade),
        tokens.muted_foreground.gamma_multiply(fade),
    );
    let Layout {
        label,
        shortcut,
        left,
        ..
    } = layout;
    {
        let painter = ui.painter();
        line_text::paint(
            painter,
            pos2(rect.left() + left, rect.center().y - label.size().y / 2.0),
            label,
            text,
        );
        let right = rect.right() - ITEM_PADDING.x;
        if let Some(galley) = shortcut {
            line_text::paint(
                painter,
                pos2(
                    right - galley.size().x,
                    rect.center().y - galley.size().y / 2.0,
                ),
                galley,
                muted,
            );
        } else if item.is_trigger {
            lucide_icons::paint(
                painter,
                Rect::from_min_size(
                    pos2(right - ICON_SIZE, rect.center().y - ICON_SIZE / 2.0),
                    Vec2::splat(ICON_SIZE),
                ),
                Lucide::ChevronRight,
                muted,
            );
        }
    }
}

/// Draws a menu item; a disabled item is drawn through the disabled painter (egui
/// `disabled_alpha`, 50% like `opacity-50`) and does not take pointer or focus.
pub fn item(ui: &mut Ui, item: Item<'_>) -> Response {
    let response = ui.add_enabled(item.enabled, item);
    if !item.is_trigger {
        register_choice(&response);
    }
    response
}

/// `ContextMenuSeparator`: 1px `menu-separator`, 4px above and below, bleeding over the 4px
/// content padding.
pub fn separator(ui: &mut Ui) -> Response {
    let tokens = Tokens::resolve(ui.ctx());
    let (rect, response) = ui.allocate_at_least(
        vec2(0.0, SEPARATOR_MARGIN * 2.0 + SEPARATOR_HEIGHT),
        Sense::hover(),
    );
    let line = Rect::from_center_size(rect.center(), vec2(rect.width(), SEPARATOR_HEIGHT))
        .expand2(vec2(SEPARATOR_MARGIN, 0.0));
    ui.painter().rect_filled(line, 0.0, tokens.menu_separator);
    response.widget_info(|| WidgetInfo::new(WidgetType::Other));
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_role(accesskit::Role::Splitter);
        node.set_orientation(accesskit::Orientation::Horizontal);
    });
    response
}

/// `DropdownMenuLabel`: `px-2 py-1.5` text in `font` over `line_height`.
pub fn label(ui: &mut Ui, text: &str, font: FontId, line_height: f32) -> Response {
    let tokens = Tokens::resolve(ui.ctx());
    let galley = line_galley(
        ui,
        text.to_owned(),
        egui::TextFormat {
            font_id: font,
            line_height: Some(line_height),
            color: tokens.foreground,
            ..Default::default()
        },
    );
    let (rect, response) = ui.allocate_at_least(
        vec2(
            galley.size().x + ITEM_PADDING.x * 2.0,
            line_height + ITEM_PADDING.y * 2.0,
        ),
        Sense::hover(),
    );
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, text));
    line_text::paint(
        ui.painter(),
        pos2(
            rect.left() + ITEM_PADDING.x,
            rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        tokens.foreground,
    );
    response
}

/// The default `DropdownMenuLabel` font: `text-sm font-medium`.
pub fn label_font(ui: &Ui) -> FontId {
    FontId::new(FONT_SIZE, crate::font_families::medium(ui))
}

/// A `SubTrigger` with its `SubContent`. `open_override` forces the open state this pass (for
/// keyboard opening); otherwise egui's hover and click rules decide.
pub fn submenu<R>(
    ui: &mut Ui,
    trigger: Item<'_>,
    open_override: Option<bool>,
    content: impl FnOnce(&mut Ui) -> R,
) -> (Response, Option<InnerResponse<R>>) {
    let id = ui.next_auto_id();
    let is_open = open_override.unwrap_or_else(|| {
        MenuState::from_ui(ui, |state, _| {
            state.open_item == Some(SubMenu::id_from_widget_id(id))
        })
    });
    let response = item(
        ui,
        Item {
            is_open,
            is_trigger: true,
            ..trigger
        },
    );
    let popup = show_submenu(ui, &response, (is_open, open_override), content);
    (response, popup)
}

fn show_submenu<R>(
    ui: &Ui,
    trigger: &Response,
    (is_open, open_override): (bool, Option<bool>),
    content: impl FnOnce(&mut Ui) -> R,
) -> Option<InnerResponse<R>> {
    let context = ui.ctx();
    let id = SubMenu::id_from_widget_id(trigger.id);
    let is_measured = context.read_response(id).is_some();
    let animation_time = context.global_style().animation_time;
    let set_animation_time = |seconds: f32| {
        if is_open {
            context.global_style_mut(|style| style.animation_time = seconds);
        }
    };
    set_animation_time(0.0);
    let shown = SubMenu::new()
        .open_override(open_override)
        .show(ui, trigger, |ui| {
            set_animation_time(animation_time);
            content(ui)
        });
    set_animation_time(animation_time);
    match &shown {
        Some(shown) if is_measured => {
            let is_right = shown.response.rect.center().x >= trigger.rect.center().x;
            motion::present(
                &shown.response,
                id,
                Placement {
                    align: if is_right {
                        RectAlign::RIGHT_START
                    } else {
                        RectAlign::LEFT_START
                    },
                    parent: Some(ui.layer_id().id),
                    is_reopened: false,
                    slides: true,
                },
            );
        }
        Some(_) => motion::measure(context),
        None => motion::close(context, id),
    }
    shown
}

/// Typeahead state of one menu level (Radix `useTypeahead`): the query typed within
/// [`SEARCH_TIMEOUT`] and the Space presses it swallows.
#[derive(Clone, Default)]
pub struct Search {
    query: String,
    expires_at: f64,
    frame: Option<u64>,
    before_events: Option<(String, f64)>,
    suppressed_space: HashSet<usize>,
}

/// Consumes the first pressed key among `keys`, with whatever modifiers it was pressed.
pub fn consume_key(ui: &Ui, keys: &[Key]) -> bool {
    ui.input_mut(|input| {
        let key = input.events.iter().find_map(|event| {
            if let Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } = event
                && keys.contains(key)
            {
                return Some((*modifiers, *key));
            }
            None
        });
        key.is_some_and(|(modifiers, key)| input.consume_key(modifiers, key))
    })
}

/// Runs before the level's items: restores the query of an earlier pass of this frame, expires
/// it, and removes the Space presses that continue a query so they do not activate an item.
pub fn prepare_search(ui: &Ui, owner: Id, items: &[Id], search: &mut Search) {
    search.suppressed_space.clear();
    let frame = ui.ctx().cumulative_frame_nr();
    if search.frame == Some(frame) {
        if let Some((query, expires_at)) = &search.before_events {
            search.query.clone_from(query);
            search.expires_at = *expires_at;
        }
    } else {
        search.frame = Some(frame);
        search.before_events = Some((search.query.clone(), search.expires_at));
    }
    let time = ui.input(|input| input.time);
    if time >= search.expires_at {
        search.query.clear();
    }
    if !ui.is_enabled() || !ui.memory(|memory| memory.allows_interaction(ui.layer_id())) {
        return;
    }
    if !search.query.is_empty() {
        ui.ctx()
            .request_repaint_after(Duration::from_secs_f64((search.expires_at - time).max(0.0)));
    }
    let (raw, events) = ui.input(|input| (input.raw.events.clone(), input.events.clone()));
    let mut next = 0;
    let indices: Vec<_> = events
        .iter()
        .map(|event| egui::Context::raw_event_index(&raw, event, &mut next))
        .collect();
    let target = |node| {
        std::iter::once(owner)
            .chain(items.iter().copied())
            .find(|id| id.accesskit_id() == node)
    };
    let mut focused = ui.ctx().keyboard_focus_before_events();
    let mut is_searching = !search.query.is_empty();
    let mut character_key = None;
    for (index, event) in raw.iter().enumerate() {
        if let Some(node) = ui.ctx().keyboard_focus_request_at(index) {
            focused = target(node);
        }
        let preceding_key = character_key.take();
        if indices.contains(&index) {
            let owns_input = focused.is_some_and(|id| id == owner || items.contains(&id));
            if let Event::Key {
                key,
                pressed,
                modifiers,
                ..
            } = event
            {
                if owns_input && is_searching && *key == Key::Space {
                    search.suppressed_space.insert(index);
                }
                if *pressed {
                    character_key = Some(*modifiers);
                }
            }
            if let Event::Text(text) = event
                && let Some(modifiers) = preceding_key
                && !modifiers.ctrl
                && !modifiers.alt
                && !modifiers.command
                && !modifiers.mac_cmd
                && text.encode_utf16().count() == 1
                && owns_input
            {
                is_searching = true;
            }
            if matches!(event, Event::WindowFocused(false)) {
                focused = None;
            }
        }
        if let Some(node) = ui.ctx().keyboard_focus_after_request_at(index) {
            focused = target(node);
        }
    }
    ui.input_mut(|input| {
        let mut next = 0;
        input.events.retain(|event| {
            let index = egui::Context::raw_event_index(&input.raw.events, event, &mut next);
            !search.suppressed_space.contains(&index)
        });
    });
}

/// Runs after the level's items `(id, enabled, label)`: ↑↓ without wrapping, Home/End and
/// PageUp/PageDown, typeahead over enabled labels, Tab swallowed; returns the item chosen with
/// Enter or Space.
pub fn navigate(
    ui: &Ui,
    owner: Id,
    items: &[(Id, bool, String)],
    search: &mut Search,
) -> Option<Id> {
    if !ui.is_enabled() || !ui.memory(|memory| memory.allows_interaction(ui.layer_id())) {
        return None;
    }
    let enabled: Vec<_> = items
        .iter()
        .filter_map(|(id, enabled, _)| enabled.then_some(*id))
        .collect();
    let (raw, events) = ui.input(|input| (input.raw.events.clone(), input.events.clone()));
    let mut next = 0;
    let indices: Vec<_> = events
        .iter()
        .map(|event| egui::Context::raw_event_index(&raw, event, &mut next))
        .collect();
    let mut focused = ui.ctx().keyboard_focus_before_events();
    let target = |node| {
        std::iter::once(owner)
            .chain(enabled.iter().copied())
            .find(|id| id.accesskit_id() == node)
    };
    let mut consumed = HashSet::new();
    let mut scheduled_focus = None;
    let mut selected_item = None;
    let mut is_navigation = false;
    let time = ui.input(|input| input.time);
    let mut character_key = None;
    for (index, event) in raw.iter().enumerate() {
        if let Some(node) = ui.ctx().keyboard_focus_request_at(index) {
            focused = target(node);
        }
        let preceding_key = character_key.take();
        if let Event::Key {
            pressed: true,
            modifiers,
            ..
        } = event
            && (indices.contains(&index) || search.suppressed_space.contains(&index))
        {
            character_key = Some(*modifiers);
        }
        if let Some(position) = indices.iter().position(|candidate| *candidate == index) {
            if let Event::Text(text) = event
                && let Some(modifiers) = preceding_key
                && !modifiers.ctrl
                && !modifiers.alt
                && !modifiers.command
                && !modifiers.mac_cmd
                && text.encode_utf16().count() == 1
                && focused.is_some_and(|id| id == owner || enabled.contains(&id))
            {
                search.query.push_str(text);
                search.expires_at = time + SEARCH_TIMEOUT.as_secs_f64();
                ui.ctx().request_repaint_after(SEARCH_TIMEOUT);
                if let Some(id) = typeahead(items, &enabled, focused, &search.query) {
                    scheduled_focus = Some(id);
                    is_navigation = true;
                }
                consumed.insert(position);
            }
            if let Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } = event
            {
                let is_owner = focused == Some(owner);
                let item =
                    focused.and_then(|id| enabled.iter().position(|candidate| *candidate == id));
                if is_owner || item.is_some() {
                    if item.is_some() && matches!(key, Key::Enter | Key::Space) {
                        selected_item = focused;
                        consumed.insert(position);
                        is_navigation = true;
                    }
                    if *key == Key::Tab {
                        consumed.insert(position);
                        is_navigation = true;
                    }
                    if matches!(key, Key::ArrowLeft | Key::ArrowRight) {
                        is_navigation = true;
                    }
                    if is_owner || !modifiers.any() {
                        let selected = match key {
                            Key::Home | Key::PageUp => enabled.first().copied(),
                            Key::End | Key::PageDown => enabled.last().copied(),
                            Key::ArrowDown => item.map_or_else(
                                || enabled.first().copied(),
                                |index| enabled.get(index + 1).copied(),
                            ),
                            Key::ArrowUp => item.map_or_else(
                                || enabled.last().copied(),
                                |index| {
                                    index
                                        .checked_sub(1)
                                        .and_then(|index| enabled.get(index).copied())
                                },
                            ),
                            _ => None,
                        };
                        if matches!(
                            key,
                            Key::Home
                                | Key::PageUp
                                | Key::End
                                | Key::PageDown
                                | Key::ArrowDown
                                | Key::ArrowUp
                        ) {
                            consumed.insert(position);
                            is_navigation = true;
                            if is_owner {
                                focused = selected.or(Some(owner));
                            } else if let Some(id) = selected {
                                scheduled_focus = Some(id);
                            }
                        }
                    }
                }
            }
            if matches!(event, Event::WindowFocused(false)) {
                focused = None;
                scheduled_focus = None;
            }
        }
        if let Some(node) = ui.ctx().keyboard_focus_after_request_at(index) {
            focused = target(node);
        }
    }
    let lock = egui::EventFilter {
        tab: true,
        horizontal_arrows: true,
        vertical_arrows: true,
        ..Default::default()
    };
    if !is_navigation {
        ui.memory_mut(|memory| {
            if let Some(id) = memory
                .focused()
                .filter(|id| *id == owner || enabled.contains(id))
            {
                memory.set_focus_lock_filter(id, lock);
            }
        });
        return None;
    }
    ui.input_mut(|input| {
        let mut index = 0;
        input.events.retain(|_| {
            let keep = !consumed.contains(&index);
            index += 1;
            keep
        });
    });
    ui.memory_mut(|memory| {
        memory.move_focus(egui::FocusDirection::None);
        if let Some(id) = scheduled_focus
            .or(focused)
            .filter(|id| *id == owner || enabled.contains(id))
        {
            memory.request_focus(id);
            memory.set_focus_lock_filter(id, lock);
        }
    });
    selected_item
}

fn typeahead(
    items: &[(Id, bool, String)],
    enabled: &[Id],
    focused: Option<Id>,
    query: &str,
) -> Option<Id> {
    let labels: Vec<_> = enabled
        .iter()
        .map(|id| {
            items
                .iter()
                .find(|(item, _, _)| item == id)
                .map_or("", |(_, _, label)| label.as_str())
        })
        .collect();
    let current = focused.and_then(|id| enabled.iter().position(|item| *item == id));
    next_match(&labels, current, query).map(|index| enabled[index])
}

/// Radix `getNextMatch` over the enabled items' labels: a repeated single character cycles
/// through matches, a longer query matches the label prefix starting at the `current` item, and
/// one character skips the current item. Returns `None` when the match is the current item.
pub fn next_match(labels: &[&str], current: Option<usize>, query: &str) -> Option<usize> {
    let first = query.chars().next()?;
    let query = if query.chars().all(|character| character == first) {
        first.to_string()
    } else {
        query.to_owned()
    };
    let current = current
        .and_then(|index| labels.get(index))
        .map(|label| label.trim());
    let start = current
        .filter(|current| !current.is_empty())
        .and_then(|current| labels.iter().position(|label| label.trim() == current))
        .unwrap_or_default();
    let exclude_current = query.encode_utf16().count() == 1;
    let query = query.to_lowercase();
    (0..labels.len())
        .map(|offset| (start + offset) % labels.len())
        .find(|index| {
            let text = labels[*index].trim();
            (!exclude_current || Some(text) != current) && text.to_lowercase().starts_with(&query)
        })
        .filter(|index| Some(labels[*index].trim()) != current)
}

#[derive(Clone, Default)]
struct Level {
    search: Search,
    items: Vec<Id>,
    shown_pass: Option<u64>,
    restore: Option<Id>,
    focus_owner: bool,
    focus_first: bool,
    drawn_focus: Option<Id>,
}

/// The items of one menu level, collected so the level's keyboard handling knows them.
pub struct Menu {
    items: Vec<(Id, bool, String)>,
    restore: Option<Id>,
    scroll_to: Option<Id>,
    pointer_focus: Option<Id>,
}

impl Menu {
    /// Draws an item that closes the menu when chosen, with Radix pointer focus (moving over an
    /// enabled item focuses it).
    pub fn item(&mut self, ui: &mut Ui, item: Item<'_>) -> Response {
        let label = item.label.to_owned();
        let response = self::item(ui, item);
        self.record(ui, &response, label);
        if response.clicked() {
            self.close(ui);
        }
        response
    }

    /// Draws a submenu trigger: Enter, Space and → open it and focus its first item, ← inside it
    /// closes it and focuses the trigger again.
    pub fn submenu<R>(
        &mut self,
        ui: &mut Ui,
        trigger: Item<'_>,
        add: impl FnOnce(&mut Ui, &mut Menu) -> R,
    ) -> (Response, Option<R>) {
        let id = ui.next_auto_id();
        let owner = id.with(SUBMENU_OWNER_SALT);
        let mut level = ui
            .data(|data| data.get_temp::<Level>(owner))
            .unwrap_or_default();
        let focus = ui.ctx().keyboard_focus_before_events();
        let is_enabled = ui.is_enabled() && trigger.enabled;
        let open_from_keyboard = focus == Some(id)
            && is_enabled
            && consume_key(ui, &[Key::ArrowRight, Key::Enter, Key::Space]);
        let close_left = focus.is_some_and(|id| id == owner || level.items.contains(&id))
            && ui.is_enabled()
            && consume_key(ui, &[Key::ArrowLeft]);
        let mut open_override = None;
        if open_from_keyboard {
            open_override = Some(true);
            level.focus_first = true;
            ui.memory_mut(|memory| memory.move_focus(egui::FocusDirection::None));
        }
        if close_left {
            open_override = Some(false);
            level.focus_first = false;
            ui.memory_mut(|memory| {
                memory.move_focus(egui::FocusDirection::None);
                memory.request_focus(id);
            });
        }
        let restore = self.restore;
        let label = trigger.label.to_owned();
        let (response, popup) = submenu(ui, trigger, open_override, |ui| {
            scope(ui, owner, &mut level, restore, false, add)
        });
        if popup.is_none() {
            level = Level::default();
        }
        self.record(ui, &response, label.clone());
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_has_popup(accesskit::HasPopup::Menu);
            node.set_expanded(popup.is_some());
            if popup.is_some() {
                node.set_controls([owner.accesskit_id()]);
            }
        });
        ui.data_mut(|data| data.insert_temp(owner, level));
        (response, popup.map(|popup| popup.inner))
    }

    pub fn separator(&self, ui: &mut Ui) -> Response {
        separator(ui)
    }

    fn record(&mut self, ui: &Ui, response: &Response, label: String) {
        if response.enabled()
            && response.hovered()
            && !response.has_focus()
            && ui.input(|input| input.pointer.delta() != Vec2::ZERO)
        {
            response.request_focus();
            self.pointer_focus = Some(response.id);
        }
        if self.scroll_to == Some(response.id) {
            response.scroll_to_me(None);
        }
        self.items.push((response.id, response.enabled(), label));
    }

    fn close(&self, ui: &Ui) {
        ui.close();
        if let Some(id) = self.restore {
            crate::ui_focus::restore(ui.ctx(), id);
        }
    }
}

fn scope<R>(
    ui: &mut Ui,
    owner: Id,
    level: &mut Level,
    restore: Option<Id>,
    scrolls: bool,
    add: impl FnOnce(&mut Ui, &mut Menu) -> R,
) -> R {
    let response = ui.interact(ui.max_rect(), owner, Sense::focusable_noninteractive());
    response.widget_info(|| WidgetInfo::new(WidgetType::Other));
    ui.ctx().accesskit_node_builder(owner, |node| {
        node.set_role(accesskit::Role::Menu);
        node.add_action(accesskit::Action::Focus);
    });
    let is_interactive =
        !ui.is_sizing_pass() && ui.memory(|memory| memory.allows_interaction(ui.layer_id()));
    if level.focus_owner && is_interactive {
        response.request_focus();
        level.focus_owner = false;
    }
    ui.scope_builder(UiBuilder::new().accessibility_parent(owner), |ui| {
        ui.set_min_width(MIN_CONTENT_WIDTH);
        prepare_search(ui, owner, &level.items, &mut level.search);
        let focused = ui.memory(|memory| memory.focused());
        let mut menu = Menu {
            items: Vec::new(),
            restore,
            scroll_to: focused.filter(|_| scrolls && focused != level.drawn_focus),
            pointer_focus: None,
        };
        level.drawn_focus = focused;
        let inner = if scrolls {
            let max_height = (ui.ctx().content_rect().height() - CONTENT_CHROME).max(0.0);
            egui::ScrollArea::vertical()
                .max_height(max_height)
                .min_scrolled_height(max_height)
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                .show(ui, |ui| add(ui, &mut menu))
                .inner
        } else {
            add(ui, &mut menu)
        };
        if menu.pointer_focus.is_some() {
            level.drawn_focus = menu.pointer_focus;
        }
        if level.focus_first && is_interactive {
            if let Some((id, _, _)) = menu.items.iter().find(|(_, enabled, _)| *enabled) {
                ui.memory_mut(|memory| memory.request_focus(*id));
            } else {
                response.request_focus();
            }
            level.focus_first = false;
        }
        if navigate(ui, owner, &menu.items, &mut level.search).is_some() {
            menu.close(ui);
        }
        level.items = menu.items.iter().map(|(id, _, _)| *id).collect();
        inner
    })
    .inner
}

fn shown_id(context: &egui::Context) -> Id {
    Id::new(SHOWN_KEY).with(context.viewport_id())
}

/// Whether this window showed a menu's [`content`] in this pass or the last one. Radix menus are
/// modal: while one is open the page behind it gets no pointer events.
pub fn is_open(context: &egui::Context) -> bool {
    let id = shown_id(context);
    let pass = context.cumulative_pass_nr();
    context
        .data(|data| data.get_temp::<u64>(id))
        .is_some_and(|shown| shown.saturating_add(1) >= pass)
}

/// Whether the pointer is over `rect` and reaches it, which it does not while a menu [`is_open`].
pub fn is_pointed(ui: &Ui, rect: Rect) -> bool {
    ui.rect_contains_pointer(rect) && !is_open(ui.ctx())
}

/// The content of an open menu: the keyboard owner that takes focus when the menu opens (Radix
/// focuses the content), typeahead and arrow navigation over the items `add` draws, and focus
/// returned to the control focused before opening when an item is chosen or Escape closes it.
/// Items taller than the window scroll vertically with a hidden scrollbar and the keyboard-focused
/// item is scrolled into view (`max-h-(--radix-…-available-height) overflow-y-auto scrollbar-hidden`).
pub fn content<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui, &mut Menu) -> R) -> R {
    content_from(ui, false, add)
}

/// [`content`] whose first item, not the menu itself, takes focus when the menu opens (Monaco
/// `autoSelectFirstItem`).
pub fn content_from_first_item<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui, &mut Menu) -> R) -> R {
    content_from(ui, true, add)
}

fn content_from<R>(ui: &mut Ui, focus_first: bool, add: impl FnOnce(&mut Ui, &mut Menu) -> R) -> R {
    let owner = ui.id().with(OWNER_SALT);
    let level_id = owner.with(ui.ctx().viewport_id());
    let pass = ui.ctx().cumulative_pass_nr();
    let mut level = ui
        .data(|data| data.get_temp::<Level>(level_id))
        .unwrap_or_default();
    let is_opening = level
        .shown_pass
        .is_none_or(|shown| shown.saturating_add(1) < pass);
    if is_opening {
        level = Level {
            restore: ui.memory(|memory| memory.focused()),
            focus_owner: !focus_first,
            focus_first,
            ..Level::default()
        };
    }
    level.shown_pass = Some(pass);
    let shown = shown_id(ui.ctx());
    ui.data_mut(|data| data.insert_temp(shown, pass));
    if ui.input(|input| input.key_pressed(Key::Escape))
        && let Some(id) = level.restore
    {
        crate::ui_focus::restore(ui.ctx(), id);
    }
    let restore = level.restore;
    let inner = scope(ui, owner, &mut level, restore, true, add);
    ui.data_mut(|data| data.insert_temp(level_id, level));
    inner
}

#[cfg(test)]
#[path = "ui-menu-tests.rs"]
mod tests;
