use egui::{Color32, Context, Id, Visuals};
use taide_model::error::AppResult;
use taide_model::theme::ResolvedTheme;

use crate::presentation::color;

pub const RADIUS_XS: f32 = 2.0;
pub const RADIUS_SM: f32 = 4.0;
pub const RADIUS_MD: f32 = 6.0;
pub const RADIUS_LG: f32 = 8.0;
pub const BORDER_WIDTH: f32 = 1.0;
pub const FOCUS_RING_WIDTH: f32 = 3.0;
pub const FOCUS_RING_OPACITY: f32 = 0.5;
pub const DISABLED_OPACITY: f32 = 0.5;
pub const PLACEHOLDER_OPACITY: f32 = 0.5;
pub const TRANSITION_SECONDS: f32 = 0.15;
const SHADOW_RAMP_PER_BLUR: f32 = 1.25;

const STORE_KEY: &str = "taide-ui-tokens";

/// The shadcn color aliases of `global.css` (`--background` .. `--ring`) resolved from one theme,
/// plus the scrollbar and shadow tokens the shared overlay widgets read.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tokens {
    pub background: Color32,
    pub foreground: Color32,
    pub card: Color32,
    pub popover: Color32,
    pub popover_border: Color32,
    pub primary: Color32,
    pub primary_foreground: Color32,
    pub muted: Color32,
    pub muted_foreground: Color32,
    pub accent: Color32,
    pub accent_foreground: Color32,
    pub destructive: Color32,
    pub border: Color32,
    pub input: Color32,
    pub ring: Color32,
    pub scrollbar_thumb: Color32,
    pub scrollbar_thumb_hover: Color32,
    pub scrollbar_track: Color32,
    pub shadow: Color32,
    pub modal_background: Color32,
    pub modal_border: Color32,
    pub modal_item_hover: Color32,
    pub popover_separator: Color32,
    pub menu_background: Color32,
    pub menu_border: Color32,
    pub menu_item_hover: Color32,
    pub menu_separator: Color32,
    pub list_active_background: Color32,
    pub accent_ring: Color32,
}

impl Tokens {
    pub fn new(theme: &ResolvedTheme) -> AppResult<Self> {
        Ok(Self {
            background: color(theme, "app.background")?,
            foreground: color(theme, "app.foreground")?,
            card: color(theme, "panel.background")?,
            popover: color(theme, "popover.background")?,
            popover_border: color(theme, "popover.border")?,
            primary: color(theme, "button.primaryBackground")?,
            primary_foreground: color(theme, "button.primaryForeground")?,
            muted: color(theme, "appSidebar.itemHover")?,
            muted_foreground: color(theme, "appSidebar.iconDefault")?,
            accent: color(theme, "list.hoverBackground")?,
            accent_foreground: color(theme, "list.foreground")?,
            destructive: color(theme, "statusIndicator.error")?,
            border: color(theme, "app.border")?,
            input: color(theme, "input.border")?,
            ring: color(theme, "app.focusBorder")?,
            scrollbar_thumb: color(theme, "scrollbar.thumb")?,
            scrollbar_thumb_hover: color(theme, "scrollbar.thumbHover")?,
            scrollbar_track: color(theme, "scrollbar.track")?,
            shadow: color(theme, "app.shadow")?,
            modal_background: color(theme, "modal.background")?,
            modal_border: color(theme, "modal.border")?,
            modal_item_hover: color(theme, "modal.itemHover")?,
            popover_separator: color(theme, "popover.separator")?,
            menu_background: color(theme, "menu.background")?,
            menu_border: color(theme, "menu.border")?,
            menu_item_hover: color(theme, "menu.itemHover")?,
            menu_separator: color(theme, "menu.separator")?,
            list_active_background: color(theme, "list.activeBackground")?,
            accent_ring: color(theme, "app.accent")?,
        })
    }

    /// Tokens approximated from egui visuals, for contexts where no theme was stored yet.
    pub fn from_visuals(visuals: &Visuals) -> Self {
        let widgets = &visuals.widgets;
        Self {
            background: visuals.panel_fill,
            foreground: visuals.text_color(),
            card: visuals.panel_fill,
            popover: visuals.window_fill,
            popover_border: visuals.window_stroke.color,
            primary: visuals.selection.bg_fill,
            primary_foreground: visuals.strong_text_color(),
            muted: widgets.inactive.weak_bg_fill,
            muted_foreground: visuals.weak_text_color(),
            accent: widgets.hovered.weak_bg_fill,
            accent_foreground: visuals.text_color(),
            destructive: visuals.error_fg_color,
            border: widgets.noninteractive.bg_stroke.color,
            input: widgets.inactive.bg_stroke.color,
            ring: widgets.active.bg_stroke.color,
            scrollbar_thumb: widgets.inactive.fg_stroke.color,
            scrollbar_thumb_hover: widgets.hovered.fg_stroke.color,
            scrollbar_track: Color32::TRANSPARENT,
            shadow: visuals.popup_shadow.color,
            modal_background: visuals.window_fill,
            modal_border: visuals.window_stroke.color,
            modal_item_hover: widgets.hovered.weak_bg_fill,
            popover_separator: widgets.noninteractive.bg_stroke.color,
            menu_background: visuals.window_fill,
            menu_border: visuals.window_stroke.color,
            menu_item_hover: widgets.hovered.weak_bg_fill,
            menu_separator: widgets.noninteractive.bg_stroke.color,
            list_active_background: visuals.selection.bg_fill,
            accent_ring: visuals.hyperlink_color,
        }
    }

    pub fn store(&self, context: &Context) {
        context.data_mut(|data| data.insert_temp(Id::new(STORE_KEY), *self));
    }

    pub fn get(context: &Context) -> Option<Self> {
        context.data(|data| data.get_temp(Id::new(STORE_KEY)))
    }

    /// The stored theme tokens, or the visuals approximation when none were stored.
    pub fn resolve(context: &Context) -> Self {
        Self::get(context).unwrap_or_else(|| Self::from_visuals(&context.global_style().visuals))
    }

    /// Stores these tokens and returns the ones drawn with before, so a window can draw a pass
    /// with its own theme and hand the shared tokens back. Call it before the visuals change:
    /// with none stored, the previous tokens are the current visuals approximation.
    pub fn swap(self, context: &Context) -> Self {
        let previous = Self::resolve(context);
        self.store(context);
        previous
    }

    /// The hint color of an input without a `placeholder:` class: the `::placeholder` of
    /// Tailwind's preflight, half of the input's own text color. Inputs with
    /// `placeholder:text-muted-foreground` (`CommandInput`) use `muted_foreground` instead.
    pub fn placeholder(&self) -> Color32 {
        self.foreground.gamma_multiply(PLACEHOLDER_OPACITY)
    }

    /// `ring/50`: the 3px focus-visible halo color.
    pub fn focus_halo(&self) -> Color32 {
        self.ring.gamma_multiply(FOCUS_RING_OPACITY)
    }
}

/// Fades a color like CSS `opacity-50` on a disabled control.
pub fn enabled_color(color: Color32, enabled: bool) -> Color32 {
    if enabled {
        color
    } else {
        color.gamma_multiply(DISABLED_OPACITY)
    }
}

/// Fills a `rounded-full` box of `radius`. epaint draws a small filled circle from a scaled down disc
/// texture whose edge reaches past the box; a rounded rect keeps the one pixel edge of CSS.
pub fn paint_disc(painter: &egui::Painter, center: egui::Pos2, radius: f32, fill: Color32) {
    painter.rect_filled(
        egui::Rect::from_center_size(center, egui::Vec2::splat(radius * 2.0)),
        radius,
        fill,
    );
}

/// `Ui::add_enabled(false, widget)` that also fades the widget on a page a modal covers, where egui
/// adds a widget to an already disabled `Ui` as it is.
pub fn add_disabled(ui: &mut egui::Ui, widget: impl egui::Widget) -> egui::Response {
    ui.add_enabled_ui(false, |ui| ui.add(widget)).inner
}

/// A CSS `box-shadow` of `offset` and `blur` in `color`. CSS fades the edge along a Gaussian whose
/// deviation is half the blur radius, epaint along a straight ramp as wide as its `blur`: a ramp of
/// one and a quarter blur radii has the Gaussian's slope at the edge.
pub fn css_shadow(offset: [i8; 2], blur: u8, color: Color32) -> egui::epaint::Shadow {
    egui::epaint::Shadow {
        offset,
        blur: (f32::from(blur) * SHADOW_RAMP_PER_BLUR).round() as u8,
        spread: 0,
        color,
    }
}

/// CSS `opacity` on a box drawn shape by shape. CSS composites the box first and fades the
/// result, so its text ends up as the text color mixed with what lies behind the box, never with
/// the box's own fill.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoxOpacity {
    pub opacity: f32,
    /// The opaque color behind the box; [`backdrop`] when the caller does not know it.
    pub backdrop: Color32,
}

impl BoxOpacity {
    /// The color to paint the box's own `fill` with.
    pub fn fill(self, fill: Color32) -> Color32 {
        fill.gamma_multiply(self.opacity)
    }

    /// The color to paint `content` (text, icon or border) with on top of the faded `fill`.
    pub fn content(self, content: Color32, fill: Color32) -> Color32 {
        if self.opacity >= 1.0 {
            return content;
        }
        if fill.a() == 0 {
            return content.gamma_multiply(self.opacity);
        }
        self.backdrop
            .blend(fill.blend(content).gamma_multiply(self.opacity))
    }
}

/// The color behind the widgets of `ui`: the fills of the egui frames around it over the app
/// background. Backgrounds painted without a frame are not seen; their screens pass the color.
pub fn backdrop(ui: &egui::Ui, tokens: &Tokens) -> Color32 {
    tokens.background.blend(ui.stack().bg_color())
}

#[cfg(test)]
#[path = "ui-tokens-tests.rs"]
mod tests;
