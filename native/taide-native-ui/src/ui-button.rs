use std::sync::Arc;

use egui::{
    Color32, FontFamily, Galley, Id, Image, Rect, Response, RichText, Sense, Stroke, StrokeKind,
    Ui, Vec2, WidgetInfo, WidgetText, WidgetType,
};

use crate::button_color_motion::{animate, animate_amount};
use crate::line_text;
use crate::ui_tokens::{
    BORDER_WIDTH, BoxOpacity, DISABLED_OPACITY, FOCUS_RING_OPACITY, FOCUS_RING_WIDTH, RADIUS_MD,
    RADIUS_SM, Tokens, backdrop,
};

const HOVER_OPACITY: f32 = 0.9;
const DESTRUCTIVE_RING_OPACITY: f32 = 0.2;
const SHADOW_XS_OFFSET: [i8; 2] = [0, 1];
const SHADOW_XS_BLUR: u8 = 2;
const SHADOW_XS_ALPHA: u8 = 13;
const SIDES: f32 = 2.0;
const TEXT_SM: f32 = 14.0;
const TEXT_SM_LINE_HEIGHT: f32 = 20.0;
const TEXT_XS: f32 = 12.0;
const TEXT_XS_LINE_HEIGHT: f32 = 16.0;
const TEXT_PLAIN_LINE_HEIGHT: f32 = 18.0;
const ICON: f32 = 16.0;
const ICON_SMALL: f32 = 12.0;
const HEIGHT_DEFAULT: f32 = 36.0;
const HEIGHT_SM: f32 = 32.0;
const HEIGHT_XS: f32 = 24.0;
const HEIGHT_PLAIN: f32 = 22.0;
const PADDING_DEFAULT: [f32; 2] = [16.0, 12.0];
const PADDING_SM: [f32; 2] = [12.0, 10.0];
const PADDING_XS: [f32; 2] = [8.0, 6.0];
const PADDING_PLAIN: [f32; 2] = [8.0, 8.0];
const GAP_DEFAULT: f32 = 8.0;
const GAP_SM: f32 = 6.0;
const GAP_XS: f32 = 4.0;

/// The `variant` values of `buttonVariants` (`button.tsx` 12-17) that TAIDE screens pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    Default,
    Destructive,
    Outline,
    Ghost,
}

impl Variant {
    fn border(self) -> f32 {
        match self {
            Self::Outline => BORDER_WIDTH,
            Self::Default | Self::Destructive | Self::Ghost => 0.0,
        }
    }
}

/// The `size` values of `buttonVariants` (`button.tsx` 20-27) that TAIDE screens pass, and
/// `Plain` for a raw `<button>` with `rounded px-2 py-0.5 text-[12px]` and the inherited
/// `font-normal` and `line-height: 1.5`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    Default,
    Xs,
    Sm,
    IconXs,
    Plain,
}

impl Size {
    /// The `h-*` of the size: 36, 24, 32 and 24px, and the 22px a plain button's content takes.
    pub fn height(self) -> f32 {
        match self {
            Self::Default => HEIGHT_DEFAULT,
            Self::Sm => HEIGHT_SM,
            Self::Xs | Self::IconXs => HEIGHT_XS,
            Self::Plain => HEIGHT_PLAIN,
        }
    }

    fn radius(self) -> f32 {
        match self {
            Self::Plain => RADIUS_SM,
            Self::Default | Self::Sm | Self::Xs | Self::IconXs => RADIUS_MD,
        }
    }

    fn family(self, ui: &Ui) -> FontFamily {
        match self {
            Self::Plain => FontFamily::Proportional,
            Self::Default | Self::Sm | Self::Xs | Self::IconXs => crate::font_families::medium(ui),
        }
    }

    fn padding(self, has_icon: bool) -> f32 {
        let [text, icon] = match self {
            Self::Default => PADDING_DEFAULT,
            Self::Sm => PADDING_SM,
            Self::Xs => PADDING_XS,
            Self::Plain => PADDING_PLAIN,
            Self::IconXs => return 0.0,
        };
        if has_icon { icon } else { text }
    }

    fn gap(self) -> f32 {
        match self {
            Self::Default | Self::IconXs => GAP_DEFAULT,
            Self::Sm => GAP_SM,
            Self::Xs | Self::Plain => GAP_XS,
        }
    }

    fn text(self) -> (f32, f32) {
        match self {
            Self::Xs => (TEXT_XS, TEXT_XS_LINE_HEIGHT),
            Self::Plain => (TEXT_XS, TEXT_PLAIN_LINE_HEIGHT),
            Self::Default | Self::Sm | Self::IconXs => (TEXT_SM, TEXT_SM_LINE_HEIGHT),
        }
    }

    fn icon(self) -> f32 {
        match self {
            Self::Xs | Self::IconXs | Self::Plain => ICON_SMALL,
            Self::Default | Self::Sm => ICON,
        }
    }
}

/// One `<Button>`: its text, its lucide icon (tinted here with the button foreground), and the
/// `size-*` class an icon overrides the size default with.
pub struct Spec<'a> {
    pub label: Option<&'a str>,
    pub icon: Option<Image<'a>>,
    pub icon_size: Option<f32>,
    pub variant: Variant,
    pub size: Size,
    pub enabled: bool,
    pub width: Option<f32>,
    pub padding: Option<f32>,
    pub color: Option<Color32>,
    pub backdrop: Option<Color32>,
}

impl<'a> Spec<'a> {
    pub fn new(label: &'a str, variant: Variant, size: Size) -> Self {
        Self {
            label: Some(label),
            icon: None,
            icon_size: None,
            variant,
            size,
            enabled: true,
            width: None,
            padding: None,
            color: None,
            backdrop: None,
        }
    }

    /// The `px-*` a class overrides the size padding with.
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = Some(padding);
        self
    }

    fn inner_padding(&self) -> f32 {
        self.padding.unwrap_or_else(|| {
            self.size
                .padding(self.icon.is_some() && self.label.is_some())
        })
    }

    /// The opaque color behind the button, which a disabled one lets through. Without it the
    /// button takes [`backdrop`], so a screen that paints its background itself passes it here.
    pub fn backdrop(mut self, backdrop: Color32) -> Self {
        self.backdrop = Some(backdrop);
        self
    }

    /// The `currentColor` an outline or ghost button inherits from its parent until hovered,
    /// like `text-status-error` on the conflict banner; the theme foreground when `None`.
    pub fn color(mut self, color: Option<Color32>) -> Self {
        self.color = color;
        self
    }

    pub fn icon(mut self, icon: Option<Image<'a>>, size: Option<f32>) -> Self {
        self.icon = icon;
        self.icon_size = size;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// A fixed outer width, like a grid column or `w-full`.
    pub fn width(mut self, width: Option<f32>) -> Self {
        self.width = width;
        self
    }

    /// How wide the button is without `width`, for a row that shares its space before drawing it.
    pub fn natural_width(&self, ui: &Ui) -> f32 {
        let icon = self
            .icon
            .as_ref()
            .map(|_| self.icon_size.unwrap_or(self.size.icon()));
        let text = self.label.map(|label| {
            label_galley(ui, label, self.size, Color32::PLACEHOLDER, None)
                .size()
                .x
        });
        let (gap, has_both) = (self.size.gap(), icon.is_some() && text.is_some());
        let content = [icon, text, has_both.then_some(gap)]
            .into_iter()
            .flatten()
            .sum::<f32>();
        content + (self.size.padding(has_both) + self.variant.border()) * SIDES
    }

    /// The horizontal padding that lets the button's text show whole in a grid column `width` wide.
    /// CSS runs centered text over the padding of a button too narrow for it, so the padding gives
    /// way first; `None` when the text is wider than the button itself.
    pub fn column_padding(&self, ui: &Ui, width: f32) -> Option<f32> {
        let missing = (self.natural_width(ui) - width).max(0.0);
        let padding = self.inner_padding() - (missing / SIDES).ceil();
        (padding >= 0.0).then_some(padding)
    }
}

fn foreground(spec: &Spec<'_>, hovered: bool, tokens: &Tokens) -> Color32 {
    match spec.variant {
        Variant::Default => tokens.primary_foreground,
        Variant::Destructive => Color32::WHITE,
        Variant::Outline | Variant::Ghost if hovered => tokens.accent_foreground,
        Variant::Outline | Variant::Ghost => spec.color.unwrap_or(tokens.foreground),
    }
}

/// Paints the box of a `<Button>` whose content the caller lays out itself, like the combobox
/// `PopoverTrigger asChild` of the settings pickers (`font-picker.tsx` 48-61, `option-picker.tsx`
/// 46-49, `language-picker.tsx` 39-42): the variant fill with `hover:` and its transition, the
/// outline `shadow-xs` and border, and the keyboard-only focus ring, all on `response.rect`.
/// Returns the text color of the content (`hover:text-accent-foreground`, otherwise `color` or
/// the theme foreground).
pub fn paint_frame(
    ui: &Ui,
    response: &Response,
    variant: Variant,
    color: Option<Color32>,
    tokens: &Tokens,
) -> Color32 {
    let hovered = response.enabled() && response.hovered();
    let spec = Spec {
        color,
        ..Spec::new("", variant, Size::Default)
    };
    let foreground = animate(
        ui.ctx(),
        response.id.with(("ui-button-color", "foreground")),
        foreground(&spec, hovered, tokens),
    );
    let fill = animate(
        ui.ctx(),
        response.id.with(("ui-button-color", "background")),
        fill(variant, hovered, tokens),
    );
    if variant == Variant::Outline {
        ui.painter()
            .add(shadow_xs().as_shape(response.rect, RADIUS_MD));
    }
    ui.painter().rect_filled(response.rect, RADIUS_MD, fill);
    let opacity = BoxOpacity {
        opacity: 1.0,
        backdrop: tokens.background,
    };
    paint_focus(ui, response, variant, RADIUS_MD, tokens, (opacity, fill));
    foreground
}

fn shadow_xs() -> egui::epaint::Shadow {
    egui::epaint::Shadow {
        offset: SHADOW_XS_OFFSET,
        blur: SHADOW_XS_BLUR,
        spread: 0,
        color: Color32::from_black_alpha(SHADOW_XS_ALPHA),
    }
}

struct Fade {
    parent: f32,
    is_inherited: bool,
}

impl Fade {
    fn new(ui: &Ui) -> Self {
        let disabled = ui.visuals().disabled_alpha;
        let is_inherited = !ui.is_enabled() && disabled > 0.0 && ui.opacity() <= disabled;
        Self {
            parent: if is_inherited {
                ui.opacity() / disabled
            } else {
                ui.opacity()
            },
            is_inherited,
        }
    }
}

struct Paint {
    radius: f32,
    parent_opacity: f32,
    opacity: BoxOpacity,
    fill: Color32,
    foreground: Color32,
}

impl Paint {
    fn new(ui: &Ui, id: Id, spec: &Spec<'_>, tokens: &Tokens) -> Self {
        let hovered = spec.enabled
            && ui.is_enabled()
            && ui
                .ctx()
                .read_response(id)
                .is_some_and(|response| response.hovered());
        let foreground = animate(
            ui.ctx(),
            id.with(("ui-button-color", "foreground")),
            foreground(spec, hovered, tokens),
        );
        let fill = animate(
            ui.ctx(),
            id.with(("ui-button-color", "background")),
            fill(spec.variant, hovered, tokens),
        );
        let fade = Fade::new(ui);
        let target = if !spec.enabled {
            DISABLED_OPACITY
        } else if fade.is_inherited {
            ui.visuals().disabled_alpha
        } else {
            1.0
        };
        let opacity = BoxOpacity {
            opacity: if ui.is_sizing_pass() {
                target
            } else {
                animate_amount(ui.ctx(), id.with("ui-button-opacity"), target)
            },
            backdrop: spec.backdrop.unwrap_or_else(|| backdrop(ui, tokens)),
        };
        Self {
            radius: spec.size.radius(),
            parent_opacity: fade.parent,
            opacity,
            fill,
            foreground: opacity.content(foreground, fill),
        }
    }
}

fn fill(variant: Variant, hovered: bool, tokens: &Tokens) -> Color32 {
    match variant {
        Variant::Default if hovered => tokens.primary.gamma_multiply(HOVER_OPACITY),
        Variant::Default => tokens.primary,
        Variant::Destructive if hovered => tokens.destructive.gamma_multiply(HOVER_OPACITY),
        Variant::Destructive => tokens.destructive,
        Variant::Outline | Variant::Ghost if hovered => tokens.accent,
        Variant::Outline => tokens.background,
        Variant::Ghost => Color32::TRANSPARENT,
    }
}

/// Draws a shadcn `Button`: variant colors with `hover:` and the 150ms `transition-all`, the
/// outline `border shadow-xs`, `disabled:opacity-50` that ignores the pointer, and the
/// `focus-visible` border and 3px ring only when the focus came from the keyboard. The box is
/// `border-box` sized (content, size padding and the outline border) whatever widget expansion
/// and stroke the surrounding visuals carry.
pub fn show(ui: &mut Ui, spec: Spec<'_>, tokens: &Tokens) -> Response {
    let next = ui.next_auto_id();
    let paint = Paint::new(ui, next, &spec, tokens);
    let previous_padding = ui.spacing().button_padding;
    let padding = spec.inner_padding();
    ui.spacing_mut().button_padding = egui::vec2(padding, 0.0);
    let text_width = spec.width.map(|width| {
        let frame = padding + spec.variant.border();
        let icon = spec.icon.as_ref().map_or(0.0, |_| {
            spec.icon_size.unwrap_or(spec.size.icon()) + spec.size.gap()
        });
        (width - frame * SIDES - icon).max(0.0)
    });
    let text = spec
        .label
        .map(|label| label_galley(ui, label, spec.size, paint.foreground, text_width));
    let icon = spec.icon.map(|icon| {
        icon.tint(paint.foreground)
            .fit_to_exact_size(Vec2::splat(spec.icon_size.unwrap_or(spec.size.icon())))
    });
    let gap = if icon.is_some() && text.is_some() {
        spec.size.gap()
    } else {
        0.0
    };
    let mut atoms = egui::Atoms::new(egui::Atom::grow());
    if let Some(icon) = icon {
        atoms.push_right(icon);
    }
    atoms.push_right(egui::Atom {
        size: Some(egui::vec2(
            gap,
            spec.size.height() - spec.variant.border() * SIDES,
        )),
        ..Default::default()
    });
    if let Some(text) = text {
        atoms.push_right(WidgetText::from(line_text::centered(text)));
    }
    atoms.push_right(egui::Atom::grow());
    let button = egui::Button::new(atoms)
        .wrap_mode(egui::TextWrapMode::Extend)
        .fill(paint.opacity.fill(paint.fill))
        .stroke(if spec.variant == Variant::Outline {
            Stroke::new(BORDER_WIDTH, Color32::TRANSPARENT)
        } else {
            Stroke::NONE
        })
        .corner_radius(paint.radius)
        .gap(0.0)
        .min_size(egui::vec2(
            spec.width.unwrap_or_default(),
            spec.size.height(),
        ));
    let button = match spec.size {
        Size::IconXs => button.min_size(Vec2::splat(spec.size.height())),
        Size::Default | Size::Xs | Size::Sm | Size::Plain => button,
    };
    let enabled = spec.enabled;
    let previous_widgets = ui.visuals().widgets.clone();
    let widgets = &mut ui.visuals_mut().widgets;
    for visuals in [
        &mut widgets.noninteractive,
        &mut widgets.inactive,
        &mut widgets.hovered,
        &mut widgets.active,
        &mut widgets.open,
    ] {
        visuals.expansion = 0.0;
        visuals.bg_stroke = Stroke::NONE;
    }
    let response = add(ui, &paint, spec.variant, tokens, |ui| {
        ui.add_enabled(enabled, button)
    });
    ui.visuals_mut().widgets = previous_widgets;
    ui.spacing_mut().button_padding = previous_padding;
    response
}

fn label_galley(
    ui: &Ui,
    label: &str,
    size: Size,
    color: Color32,
    max_width: Option<f32>,
) -> Arc<Galley> {
    let (font, line_height) = size.text();
    let (wrap, width) = match max_width {
        Some(width) => (egui::TextWrapMode::Truncate, width),
        None => (egui::TextWrapMode::Extend, f32::INFINITY),
    };
    WidgetText::from(
        RichText::new(label)
            .size(font)
            .line_height(Some(line_height))
            .family(size.family(ui))
            .color(color),
    )
    .into_galley(ui, Some(wrap), width, egui::TextStyle::Button)
}

/// Draws the same button as [`show`] under the caller's fixed `id`, for controls that focus
/// return, tooltips and tests address by id (preview toolbars and status actions). `name` is the
/// accessible label: the text, or the `aria-label` of an icon-only button. The content is
/// centered like `justify-center`.
pub fn show_with_id(ui: &mut Ui, id: Id, name: &str, spec: Spec<'_>, tokens: &Tokens) -> Response {
    let paint = Paint::new(ui, id, &spec, tokens);
    let galley = spec
        .label
        .map(|label| label_galley(ui, label, spec.size, paint.foreground, None));
    let icon_side = spec
        .icon
        .as_ref()
        .map(|_| spec.icon_size.unwrap_or(spec.size.icon()));
    let gap = if icon_side.is_some() && galley.is_some() {
        spec.size.gap()
    } else {
        0.0
    };
    let content =
        icon_side.unwrap_or_default() + gap + galley.as_ref().map_or(0.0, |galley| galley.size().x);
    let padding = spec.inner_padding() + spec.variant.border();
    let minimum = match spec.size {
        Size::IconXs => spec.size.height(),
        Size::Default | Size::Xs | Size::Sm | Size::Plain => spec.width.unwrap_or_default(),
    };
    let size = egui::vec2((content + padding * SIDES).max(minimum), spec.size.height());
    let (enabled, icon) = (spec.enabled, spec.icon);
    add(ui, &paint, spec.variant, tokens, |ui| {
        ui.scope(|ui| {
            if !enabled {
                ui.disable();
            }
            let (_, rect) = ui.allocate_space(size);
            let response = ui.interact(rect, id, Sense::click());
            response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), name));
            if let Some(cursor) = ui.visuals().interact_cursor
                && response.hovered()
            {
                ui.ctx().set_cursor_icon(cursor);
            }
            ui.painter()
                .rect_filled(rect, paint.radius, paint.opacity.fill(paint.fill));
            let mut left = rect.center().x - content / 2.0;
            if let (Some(icon), Some(side)) = (icon, icon_side) {
                icon.tint(paint.foreground).paint_at(
                    ui,
                    Rect::from_min_size(
                        egui::pos2(left, rect.center().y - side / 2.0),
                        Vec2::splat(side),
                    ),
                );
                left += side + gap;
            }
            if let Some(galley) = galley {
                let top = rect.center().y - galley.size().y / 2.0;
                line_text::paint(
                    ui.painter(),
                    egui::pos2(left, top),
                    galley,
                    paint.foreground,
                );
            }
            response
        })
        .inner
    })
}

fn add(
    ui: &mut Ui,
    paint: &Paint,
    variant: Variant,
    tokens: &Tokens,
    widget: impl FnOnce(&mut Ui) -> Response,
) -> Response {
    let old_opacity = ui.opacity();
    let old_disabled_alpha = ui.visuals().disabled_alpha;
    ui.visuals_mut().disabled_alpha = 1.0;
    ui.set_opacity(paint.parent_opacity);
    let shadow_index = (variant == Variant::Outline).then(|| ui.painter().add(egui::Shape::Noop));
    let response = widget(ui);
    if let Some(shadow_index) = shadow_index {
        let shadow = egui::epaint::Shadow {
            color: paint.opacity.fill(shadow_xs().color),
            ..shadow_xs()
        };
        ui.painter()
            .set(shadow_index, shadow.as_shape(response.rect, paint.radius));
    }
    paint_focus(
        ui,
        &response,
        variant,
        paint.radius,
        tokens,
        (paint.opacity, paint.fill),
    );
    ui.set_opacity(old_opacity);
    ui.visuals_mut().disabled_alpha = old_disabled_alpha;
    response
}

fn paint_focus(
    ui: &Ui,
    response: &Response,
    variant: Variant,
    radius: f32,
    tokens: &Tokens,
    (opacity, fill): (BoxOpacity, Color32),
) {
    let visible = crate::ui_focus::is_visible(ui, response);
    if variant == Variant::Outline {
        let color = animate(
            ui.ctx(),
            response.id.with("ui-button-focus-border"),
            if visible { tokens.ring } else { tokens.border },
        );
        ui.painter().rect_stroke(
            response.rect,
            radius,
            Stroke::new(BORDER_WIDTH, opacity.content(color, fill)),
            StrokeKind::Inside,
        );
    }
    let halo = if variant == Variant::Destructive {
        tokens.destructive.gamma_multiply(DESTRUCTIVE_RING_OPACITY)
    } else {
        tokens.ring.gamma_multiply(FOCUS_RING_OPACITY)
    };
    let color = animate(
        ui.ctx(),
        response.id.with("ui-button-focus-ring-color"),
        if visible { halo } else { Color32::TRANSPARENT },
    );
    let width = FOCUS_RING_WIDTH
        * animate_amount(
            ui.ctx(),
            response.id.with("ui-button-focus-ring-width"),
            if visible { 1.0 } else { 0.0 },
        );
    if width <= 0.0 {
        return;
    }
    ui.painter().rect_stroke(
        response.rect,
        radius,
        Stroke::new(width, opacity.fill(color)),
        StrokeKind::Outside,
    );
}

#[cfg(test)]
#[path = "ui-button-tests.rs"]
mod tests;
