use egui::{
    self, Color32, FontId, Id, Key, PointerButton, Pos2, Rect, Response, RichText, Sense, Stroke,
    Ui,
};
use taide_model::{error::AppResult, locale::ResolvedLocale, theme::ResolvedTheme};

use crate::line_text;
use crate::presentation::{color, message};
use crate::settings_view::input::{self, PanelInput};
use crate::tooltips::motion::Motion;
use crate::ui_focus;
use crate::ui_tokens::{BORDER_WIDTH, RADIUS_SM, RADIUS_XS};

const SQUARE_SIZE: f32 = 176.0;
const HUE_HEIGHT: f32 = 14.0;
const POPUP_WIDTH: f32 = 208.0;
const POPUP_CONTENT_WIDTH: f32 =
    POPUP_WIDTH - (crate::ui_popover::PADDING as f32 + BORDER_WIDTH) * 2.0;
const POPUP_GAP: f32 = 12.0;
const LABEL_GAP: f32 = 4.0;
const SWATCH_SIZE: f32 = 16.0;
const TRIGGER_HEIGHT: f32 = 24.0;
const SQUARE_THUMB_SIZE: f32 = 12.0;
const HUE_THUMB_SIZE: f32 = 14.0;
const THUMB_STROKE: f32 = 2.0;
const THUMB_SHADOW_OFFSET: f32 = 1.0;
const THUMB_SHADOW: [u8; 3] = [20, 11, 4];
const HEX_FONT: f32 = 12.0;
const CORNER_STEPS: usize = 8;
const HUE_DEGREES: f64 = 360.0;
const HUE_SEGMENT: f64 = 60.0;
const HUE_KEY_STEP: f64 = 1.0;
const SV_KEY_STEP: f64 = 0.05;
const RGB_MAX: f64 = 255.0;
const PERCENT_MAX: f64 = 100.0;
const HALF: f32 = 0.5;
const TRIGGER_PADDING: f32 = 6.0;
const TRIGGER_PADDING_COUNT: f32 = 3.0;
const BORDER_SIDES: f32 = 2.0;
const VALUE_FONT: f32 = 11.0;
const VALUE_LINE_HEIGHT: f32 = 16.5;
const SLIDER_SEGMENTS: usize = 6;
const HSV_GREEN_OFFSET: f64 = 2.0;
const HSV_BLUE_OFFSET: f64 = 4.0;
const HEX_CHANNEL_LENGTH: usize = 2;
const HEX_RADIX: u32 = 16;
const SHORT_HEX: usize = 3;
const RGB_HEX: usize = 6;
const RGBA_HEX: usize = 8;
const HUE_STOPS: [Color32; 7] = [
    Color32::from_rgb(255, 0, 0),
    Color32::from_rgb(255, 255, 0),
    Color32::from_rgb(0, 255, 0),
    Color32::from_rgb(0, 255, 255),
    Color32::from_rgb(0, 0, 255),
    Color32::from_rgb(255, 0, 255),
    Color32::from_rgb(255, 0, 0),
];

pub struct Appearance {
    foreground: Color32,
    muted: Color32,
    border: Color32,
    input: Color32,
    input_border: Color32,
    error: Color32,
    focus: Color32,
}

impl Appearance {
    pub fn new(theme: &ResolvedTheme) -> AppResult<Self> {
        Ok(Self {
            foreground: color(theme, "app.foreground")?,
            muted: color(theme, "appSidebar.iconDefault")?,
            border: color(theme, "app.border")?,
            input: color(theme, "panel.inputBackground")?,
            input_border: color(theme, "panel.inputBorder")?,
            error: color(theme, "statusIndicator.error")?,
            focus: color(theme, "app.focusBorder")?,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Hsv {
    h: f64,
    s: f64,
    v: f64,
}

impl Hsv {
    fn from_color(value: &str) -> Option<Self> {
        let hex = value.trim().strip_prefix('#')?;
        if ![SHORT_HEX, RGB_HEX, RGBA_HEX].contains(&hex.len())
            || !hex.bytes().all(|byte| byte.is_ascii_hexdigit())
        {
            return None;
        }
        let mut channels = [0.0; 3];
        for (index, channel) in channels.iter_mut().enumerate() {
            let raw = if hex.len() == SHORT_HEX {
                hex[index..index + 1].repeat(HEX_CHANNEL_LENGTH)
            } else {
                hex[index * HEX_CHANNEL_LENGTH..index * HEX_CHANNEL_LENGTH + HEX_CHANNEL_LENGTH]
                    .into()
            };
            *channel = f64::from(u8::from_str_radix(&raw, HEX_RADIX).ok()?) / RGB_MAX;
        }
        let [r, g, b] = channels;
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let delta = max - min;
        let h = if delta == 0.0 {
            0.0
        } else if max == r {
            HUE_SEGMENT * (((g - b) / delta) % SLIDER_SEGMENTS as f64)
        } else if max == g {
            HUE_SEGMENT * ((b - r) / delta + HSV_GREEN_OFFSET)
        } else {
            HUE_SEGMENT * ((r - g) / delta + HSV_BLUE_OFFSET)
        };
        Some(Self {
            h: (h + HUE_DEGREES) % HUE_DEGREES,
            s: if max == 0.0 { 0.0 } else { delta / max },
            v: max,
        })
    }

    fn rgb(self) -> [u8; 3] {
        let c = self.v * self.s;
        let x = c * (1.0 - ((self.h / HUE_SEGMENT) % HSV_GREEN_OFFSET - 1.0).abs());
        let m = self.v - c;
        let channels = match ((self.h / HUE_SEGMENT).floor() as usize) % SLIDER_SEGMENTS {
            0 => [c, x, 0.0],
            1 => [x, c, 0.0],
            2 => [0.0, c, x],
            3 => [0.0, x, c],
            4 => [x, 0.0, c],
            _ => [c, 0.0, x],
        };
        channels.map(|channel| ((channel + m) * RGB_MAX).clamp(0.0, RGB_MAX).round() as u8)
    }

    fn hex(self) -> String {
        let [r, g, b] = self.rgb();
        format!("#{r:02x}{g:02x}{b:02x}")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Slider {
    Square,
    Hue,
}

pub struct Picker {
    stored: String,
    hex_input: String,
    hex_error: bool,
    open: bool,
    motion: Option<Motion>,
    moved_layer: Option<egui::LayerId>,
    composition: crate::modal::Composition,
    drag: Option<(Slider, Hsv)>,
    tooltip: Option<crate::tooltip_trigger::Trigger>,
    #[cfg(any(test, feature = "inspection"))]
    traces: [Option<(Id, Rect)>; 4],
}

impl Picker {
    pub fn take_tooltip(&mut self) -> Option<crate::tooltip_trigger::Trigger> {
        self.tooltip.take()
    }

    #[cfg(any(test, feature = "inspection"))]
    pub fn input_traces(&self) -> &[Option<(Id, Rect)>; 4] {
        &self.traces
    }

    pub fn trigger_width(ui: &Ui, value: &str, locale: &ResolvedLocale) -> f32 {
        let label = if value.trim().eq_ignore_ascii_case("transparent") {
            message(locale, "themeEditor.transparentLabel", &[])
        } else {
            value.into()
        };
        ui.painter()
            .layout_no_wrap(label, egui::FontId::monospace(VALUE_FONT), Color32::WHITE)
            .size()
            .x
            + SWATCH_SIZE
            + TRIGGER_PADDING * TRIGGER_PADDING_COUNT
            + BORDER_WIDTH * BORDER_SIDES
    }

    pub fn new(value: String) -> Self {
        Self {
            hex_input: value.clone(),
            stored: value,
            hex_error: false,
            open: false,
            motion: None,
            moved_layer: None,
            composition: crate::modal::Composition::default(),
            drag: None,
            tooltip: None,
            #[cfg(any(test, feature = "inspection"))]
            traces: [None; 4],
        }
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        id: Id,
        value: &str,
        locale: &ResolvedLocale,
        appearance: &Appearance,
    ) -> Option<String> {
        if self.stored != value {
            self.stored = value.into();
            self.hex_input = value.into();
        }
        let mut changed = None;
        ui.push_id(id, |ui| {
            let label = if value.trim().eq_ignore_ascii_case("transparent") {
                message(locale, "themeEditor.transparentLabel", &[])
            } else {
                value.into()
            };
            let title = message(locale, "themeEditor.pickColor", &[]);
            let font = FontId::monospace(VALUE_FONT);
            let mut job =
                egui::text::LayoutJob::simple_singleline(label, font, appearance.foreground);
            for section in &mut job.sections {
                section.format.line_height = Some(VALUE_LINE_HEIGHT);
            }
            let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
            let response = ui.allocate_response(
                egui::vec2(
                    galley.size().x
                        + SWATCH_SIZE
                        + TRIGGER_PADDING * TRIGGER_PADDING_COUNT
                        + BORDER_WIDTH * BORDER_SIDES,
                    TRIGGER_HEIGHT,
                ),
                Sense::click(),
            );
            #[cfg(any(test, feature = "inspection"))]
            {
                self.traces[0] = Some((response.id, response.rect));
            }
            ui.painter().rect_stroke(
                response.rect,
                RADIUS_SM,
                Stroke::new(BORDER_WIDTH, appearance.border),
                egui::StrokeKind::Inside,
            );
            ui_focus::paint_outline(ui, &response, response.rect, RADIUS_SM, appearance.focus);
            let swatch = Rect::from_min_size(
                Pos2::new(
                    response.rect.left() + BORDER_WIDTH + TRIGGER_PADDING,
                    response.rect.center().y - SWATCH_SIZE * HALF,
                ),
                egui::vec2(SWATCH_SIZE, SWATCH_SIZE),
            );
            let swatch_color = crate::presentation::parse_color(value, "theme picker swatch")
                .unwrap_or(appearance.input);
            ui.painter().rect(
                swatch,
                RADIUS_XS,
                swatch_color,
                Stroke::new(BORDER_WIDTH, appearance.border),
                egui::StrokeKind::Inside,
            );
            line_text::paint(
                ui.painter(),
                Pos2::new(
                    swatch.right() + TRIGGER_PADDING,
                    response.rect.center().y - galley.size().y * HALF,
                ),
                galley,
                appearance.foreground,
            );
            response.widget_info(|| {
                egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), &title)
            });
            self.tooltip = Some(crate::tooltip_trigger::Trigger {
                response: response.clone(),
                label: title,
                align: egui::RectAlign::BOTTOM,
                focus_target: None,
            });
            let was_open = self.open;
            if response.clicked() {
                response.request_focus();
                self.open = !self.open;
                if self.open {
                    self.hex_input = self.stored.clone();
                }
            }
            let is_opening = self.open && !was_open;
            if self.open {
                crate::ui_popover::guard_composition_escape(ui.ctx(), &mut self.composition);
            } else {
                self.composition.reset();
            }
            let now = ui.input(|input| input.time);
            let started = crate::ui_popover::transition_start(ui.ctx());
            if self.open && self.motion.is_none() {
                self.motion = Some(Motion::new(true, started));
            }
            if let Some(motion) = &mut self.motion {
                motion.target(self.open, started);
            }
            let popup = egui::Popup::from_response(&response)
                .align(egui::RectAlign::BOTTOM)
                .open(self.motion.is_some_and(|motion| motion.is_present(now)))
                .width(POPUP_WIDTH)
                .gap(crate::ui_popover::SIDE_OFFSET)
                .fade_in(false)
                .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                .frame(crate::ui_popover::frame(
                    &crate::ui_tokens::Tokens::resolve(ui.ctx()),
                ));
            let (pivot, _) = popup
                .get_best_align()
                .pivot_pos(&response.rect, crate::ui_popover::SIDE_OFFSET);
            let shown = popup.show(|ui| {
                ui.visuals_mut().override_text_color = Some(appearance.foreground);
                ui.spacing_mut().item_spacing.y = POPUP_GAP;
                ui.set_width(POPUP_CONTENT_WIDTH);
                if ui.input(|input| {
                    !input.focused
                        || input
                            .events
                            .iter()
                            .any(|event| matches!(event, egui::Event::PointerGone))
                }) {
                    self.drag = None;
                }
                let square = ui.allocate_response(
                    egui::vec2(POPUP_CONTENT_WIDTH, SQUARE_SIZE),
                    Sense::click_and_drag(),
                );
                #[cfg(any(test, feature = "inspection"))]
                {
                    self.traces[1] = Some((square.id, square.rect));
                }
                self.slider(ui, &square, Slider::Square, locale, &mut changed);
                let active = self.active();
                let [r, g, b] = Hsv {
                    h: active.h,
                    s: 1.0,
                    v: 1.0,
                }
                .rgb();
                ui.painter()
                    .rect_filled(square.rect, 0, Color32::from_rgb(r, g, b));
                gradient(
                    ui,
                    square.rect,
                    [
                        Color32::WHITE,
                        Color32::TRANSPARENT,
                        Color32::TRANSPARENT,
                        Color32::WHITE,
                    ],
                );
                gradient(
                    ui,
                    square.rect,
                    [
                        Color32::TRANSPARENT,
                        Color32::TRANSPARENT,
                        Color32::BLACK,
                        Color32::BLACK,
                    ],
                );
                let backdrop = crate::ui_tokens::Tokens::resolve(ui.ctx()).popover;
                round_corners(ui, square.rect, RADIUS_SM, backdrop);
                thumb(
                    ui,
                    Pos2::new(
                        square.rect.left() + active.s as f32 * square.rect.width(),
                        square.rect.top() + (1.0 - active.v) as f32 * square.rect.height(),
                    ),
                    SQUARE_THUMB_SIZE,
                    appearance.border,
                );
                ui_focus::paint_outline(ui, &square, square.rect, RADIUS_SM, appearance.focus);
                let hue = ui.allocate_response(
                    egui::vec2(POPUP_CONTENT_WIDTH, HUE_HEIGHT),
                    Sense::click_and_drag(),
                );
                #[cfg(any(test, feature = "inspection"))]
                {
                    self.traces[2] = Some((hue.id, hue.rect));
                }
                self.slider(ui, &hue, Slider::Hue, locale, &mut changed);
                let radius = HUE_HEIGHT * HALF;
                let segment = hue.rect.width() / (HUE_STOPS.len() - 1) as f32;
                for (index, stops) in HUE_STOPS.windows(HEX_CHANNEL_LENGTH).enumerate() {
                    let area = Rect::from_min_size(
                        hue.rect.min + egui::vec2(index as f32 * segment, 0.0),
                        egui::vec2(segment, HUE_HEIGHT),
                    );
                    gradient(ui, area, [stops[0], stops[1], stops[1], stops[0]]);
                }
                round_corners(ui, hue.rect, radius, backdrop);
                let active = self.active();
                thumb(
                    ui,
                    Pos2::new(
                        hue.rect.left() + (active.h / HUE_DEGREES) as f32 * hue.rect.width(),
                        hue.rect.top() + radius,
                    ),
                    HUE_THUMB_SIZE,
                    appearance.border,
                );
                ui_focus::paint_outline(ui, &hue, hue.rect, radius, appearance.focus);
                let is_invalid =
                    crate::presentation::parse_color(value, "theme picker value").is_err();
                ui.scope(|ui| {
                    ui.spacing_mut().item_spacing.y = LABEL_GAP;
                    let name = message(locale, "themeEditor.colorValuePlaceholder", &[]);
                    let label = ui.add(
                        line_text::Label::new(value_text(name, appearance.muted))
                            .selectable(false)
                            .sense(Sense::CLICK),
                    );
                    let id = ui.make_persistent_id((&self.stored, "hex"));
                    let (border, focus) = if self.hex_error {
                        (appearance.error, appearance.error)
                    } else {
                        (appearance.input_border, appearance.focus)
                    };
                    let input = input::show(
                        ui,
                        POPUP_CONTENT_WIDTH,
                        PanelInput {
                            placeholder: "#rrggbb",
                            font: FontId::monospace(HEX_FONT),
                            ..PanelInput::new(id, &mut self.hex_input)
                        },
                        input::Colors {
                            foreground: appearance.foreground,
                            background: appearance.input,
                            border,
                            focus,
                        },
                    );
                    #[cfg(any(test, feature = "inspection"))]
                    {
                        self.traces[3] = Some((input.id, input.rect));
                    }
                    if label.clicked() {
                        input.request_focus();
                    }
                    if is_opening {
                        input.request_focus();
                        let mut state =
                            egui::TextEdit::load_state(ui.ctx(), input.id).unwrap_or_default();
                        let end = egui::text::CCursor::new(self.hex_input.chars().count());
                        state
                            .cursor
                            .set_char_range(Some(egui::text::CCursorRange::two(
                                egui::text::CCursor::new(0),
                                end,
                            )));
                        state.store(ui.ctx(), input.id);
                    }
                    if input.lost_focus() {
                        let raw = self.hex_input.trim();
                        if raw.eq_ignore_ascii_case("transparent") {
                            self.hex_error = false;
                            changed = Some("transparent".into());
                        } else if Hsv::from_color(raw).is_some() {
                            self.hex_error = false;
                            changed = Some(raw.to_ascii_lowercase());
                        } else {
                            self.hex_error = true;
                        }
                    }
                    if self.hex_error {
                        invalid_color(ui, locale, appearance);
                    }
                });
                if is_invalid {
                    invalid_color(ui, locale, appearance);
                }
            });
            if !is_opening
                && shown
                    .as_ref()
                    .is_some_and(|shown| shown.response.should_close())
            {
                self.open = false;
            }
            if !self.open {
                self.drag = None;
            }
            if let Some(motion) = &mut self.motion {
                motion.target(self.open, started);
            }
            if let (Some(shown), Some(motion)) = (shown, self.motion) {
                let layer = shown.response.layer_id;
                self.moved_layer = Some(layer);
                crate::ui_popover::transition(
                    ui.ctx(),
                    layer,
                    &motion.sample_popup(now),
                    pivot.pos_in_rect(&shown.response.rect),
                );
            } else {
                self.motion = None;
                if let Some(layer) = self.moved_layer.take() {
                    ui.ctx()
                        .set_transform_layer(layer, egui::emath::TSTransform::IDENTITY);
                }
            }
        });
        changed
    }

    fn active(&self) -> Hsv {
        self.drag
            .map(|(_, hsv)| hsv)
            .or_else(|| Hsv::from_color(&self.stored))
            .unwrap_or(Hsv {
                h: 0.0,
                s: 1.0,
                v: 1.0,
            })
    }

    fn slider(
        &mut self,
        ui: &mut Ui,
        response: &Response,
        slider: Slider,
        locale: &ResolvedLocale,
        changed: &mut Option<String>,
    ) {
        let active = self.active();
        let label = match slider {
            Slider::Square => "themeEditor.saturationValueSliderLabel",
            Slider::Hue => "themeEditor.hueSliderLabel",
        };
        let value = match slider {
            Slider::Square => (active.v * PERCENT_MAX).round(),
            Slider::Hue => active.h.round(),
        };
        response.widget_info(|| {
            egui::WidgetInfo::slider(ui.is_enabled(), value, message(locale, label, &[]))
        });
        if !ui.is_enabled() || !ui.input(|input| input.focused) {
            return;
        }
        if response.is_pointer_button_down_on() && ui.input(|input| input.pointer.primary_down()) {
            response.request_focus();
            if let Some(position) = ui.input(|input| input.pointer.interact_pos()) {
                self.sample(slider, response.rect, position);
            }
        }
        let released = ui.input(|input| {
            input.events.iter().find_map(|event| match event {
                egui::Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed: false,
                    ..
                } => Some(*pos),
                _ => None,
            })
        });
        if self.drag.is_some_and(|(owner, _)| owner == slider)
            && let Some(position) = released
        {
            self.sample(slider, response.rect, position);
            *changed = self.drag.take().map(|(_, hsv)| hsv.hex());
        }
        if !response.has_focus() {
            return;
        }
        ui.memory_mut(|memory| {
            memory.set_focus_lock_filter(
                response.id,
                egui::EventFilter {
                    horizontal_arrows: true,
                    vertical_arrows: true,
                    ..Default::default()
                },
            )
        });
        let mut hsv = self.active();
        let mut stepped = false;
        ui.input_mut(|input| {
            for key in [
                Key::Home,
                Key::End,
                Key::ArrowLeft,
                Key::ArrowRight,
                Key::ArrowUp,
                Key::ArrowDown,
            ] {
                if !input.consume_key(egui::Modifiers::NONE, key) {
                    continue;
                }
                stepped = true;
                match (slider, key) {
                    (Slider::Square, Key::Home) => hsv.v = 0.0,
                    (Slider::Square, Key::End) => hsv.v = 1.0,
                    (Slider::Square, Key::ArrowLeft) => hsv.s = (hsv.s - SV_KEY_STEP).max(0.0),
                    (Slider::Square, Key::ArrowRight) => hsv.s = (hsv.s + SV_KEY_STEP).min(1.0),
                    (Slider::Square, Key::ArrowUp) => hsv.v = (hsv.v + SV_KEY_STEP).min(1.0),
                    (Slider::Square, Key::ArrowDown) => hsv.v = (hsv.v - SV_KEY_STEP).max(0.0),
                    (Slider::Hue, Key::Home) => hsv.h = 0.0,
                    (Slider::Hue, Key::End) => hsv.h = HUE_DEGREES,
                    (Slider::Hue, Key::ArrowLeft | Key::ArrowDown) => {
                        hsv.h = (hsv.h - HUE_KEY_STEP).max(0.0)
                    }
                    (Slider::Hue, Key::ArrowRight | Key::ArrowUp) => {
                        hsv.h = (hsv.h + HUE_KEY_STEP).min(HUE_DEGREES)
                    }
                    _ => {}
                }
            }
        });
        if stepped {
            *changed = Some(hsv.hex());
        }
    }

    fn sample(&mut self, slider: Slider, rect: Rect, position: Pos2) {
        if self.drag.is_some_and(|(owner, _)| owner != slider) {
            return;
        }
        let mut hsv = self.active();
        let x = f64::from(((position.x - rect.left()) / rect.width()).clamp(0.0, 1.0));
        match slider {
            Slider::Square => {
                hsv.s = x;
                hsv.v =
                    f64::from((1.0 - (position.y - rect.top()) / rect.height()).clamp(0.0, 1.0));
            }
            Slider::Hue => hsv.h = x * HUE_DEGREES,
        }
        self.drag = Some((slider, hsv));
    }
}

fn value_text(text: String, color: Color32) -> RichText {
    RichText::new(text)
        .size(VALUE_FONT)
        .line_height(Some(VALUE_LINE_HEIGHT))
        .color(color)
}

fn invalid_color(ui: &mut Ui, locale: &ResolvedLocale, appearance: &Appearance) {
    let text = message(locale, "themeEditor.invalidColor", &[]);
    ui.add(line_text::Label::new(value_text(text, appearance.error)).wrap());
}

fn thumb(ui: &Ui, center: Pos2, size: f32, color: Color32) {
    let painter = ui.painter();
    let below = center + egui::vec2(0.0, THUMB_SHADOW_OFFSET);
    for (step, alpha) in THUMB_SHADOW.into_iter().enumerate() {
        painter.circle_stroke(
            below,
            (size + BORDER_WIDTH) * HALF + step as f32 * BORDER_WIDTH,
            Stroke::new(BORDER_WIDTH, Color32::from_black_alpha(alpha)),
        );
    }
    painter.circle_stroke(
        center,
        (size - THUMB_STROKE) * HALF,
        Stroke::new(THUMB_STROKE, color),
    );
}

fn round_corners(ui: &Ui, rect: Rect, radius: f32, backdrop: Color32) {
    let feather = HALF / ui.pixels_per_point();
    let mut mesh = egui::epaint::Mesh::default();
    for (quarter, corner) in [
        rect.right_bottom(),
        rect.left_bottom(),
        rect.left_top(),
        rect.right_top(),
    ]
    .into_iter()
    .enumerate()
    {
        let center = rect.shrink(radius).clamp(corner);
        let tip = mesh.vertices.len() as u32;
        mesh.colored_vertex(corner, backdrop);
        for step in 0..=CORNER_STEPS {
            let turn = quarter as f32 + step as f32 / CORNER_STEPS as f32;
            let normal = egui::Vec2::angled(turn * std::f32::consts::FRAC_PI_2);
            let edge = center + normal * radius;
            mesh.colored_vertex(edge + normal * feather, backdrop);
            mesh.colored_vertex(edge - normal * feather, Color32::TRANSPARENT);
        }
        for step in 0..CORNER_STEPS as u32 {
            let outside = tip + 1 + step * 2;
            mesh.add_triangle(tip, outside, outside + 2);
            mesh.add_triangle(outside, outside + 1, outside + 3);
            mesh.add_triangle(outside, outside + 3, outside + 2);
        }
    }
    ui.painter().add(egui::Shape::mesh(mesh));
}

fn gradient(ui: &Ui, rect: Rect, colors: [Color32; 4]) {
    let mut mesh = egui::epaint::Mesh::default();
    for (pos, color) in [
        rect.left_top(),
        rect.right_top(),
        rect.right_bottom(),
        rect.left_bottom(),
    ]
    .into_iter()
    .zip(colors)
    {
        mesh.colored_vertex(pos, color);
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(egui::Shape::mesh(mesh));
}

#[cfg(all(test, feature = "native-host"))]
#[path = "theme-color-picker-tests.rs"]
mod tests;
