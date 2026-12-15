use egui::{
    Color32, Context, Event, FontId, Id, Key, Pos2, Rect, Sense, Stroke, StrokeKind, pos2, vec2,
};
use taide_native_editor::color::{DocumentColor, Hsva, Rgba};
use taide_native_editor::color_picker::{Model, PickerColor, Presentation};

const WIDTH: f32 = 302.0;
const HEADER_HEIGHT: f32 = 24.0;
const ORIGINAL_WIDTH: f32 = 74.0;
const CLOSE_BUTTON_WIDTH: f32 = 22.0;
const PADDING: f32 = 8.0;
const PADDED_SIDES: f32 = 2.0;
const STRIP_COUNT: f32 = 2.0;
const SATURATION_HEIGHT: f32 = 150.0;
const STRIP_WIDTH: f32 = 25.0;
const HOVER_STRIP_HEIGHT: f32 = 150.0;
const STANDALONE_STRIP_HEIGHT: f32 = 122.0;
const SLIDER_HEIGHT: f32 = 4.0;
const SLIDER_OVERHANG: f32 = 2.0;
const SLIDER_BORDER: Color32 = Color32::from_rgba_premultiplied(181, 181, 181, 181);
const SELECTION_RADIUS: f32 = 4.5;
const SELECTION_BORDER: f32 = 1.0;
const SELECTION_SHADOW: Color32 = Color32::from_rgba_premultiplied(0, 0, 0, 204);
const SELECTION_SHADOW_WIDTH: f32 = 2.0;
const INSERT_WIDTH: f32 = 58.0;
const INSERT_HEIGHT: f32 = 20.0;
const INSERT_RADIUS: f32 = 2.0;
const BORDER_WIDTH: f32 = 1.0;
const CHECKER_SIZE: f32 = 4.5;
const CHECKER_LIGHT: Color32 = Color32::WHITE;
const CHECKER_DARK: Color32 = Color32::from_gray(204);
const LABEL_FONT_SIZE: f32 = 13.0;
const LABEL_MARGIN: f32 = 5.0;
const HALF: f32 = 0.5;
const LIGHT_LABEL_ALPHA: f64 = 0.5;
const CLOSE_CROSS_INSET: f32 = 0.3;
const ALPHA_MAX: f64 = 255.0;
const FULL_HUE: f64 = 360.0;
const HUE_STOPS: [(f32, Color32); 7] = [
    (0.0, Color32::from_rgb(255, 0, 0)),
    (0.17, Color32::from_rgb(255, 255, 0)),
    (0.33, Color32::from_rgb(0, 255, 0)),
    (0.5, Color32::from_rgb(0, 255, 255)),
    (0.67, Color32::from_rgb(0, 0, 255)),
    (0.83, Color32::from_rgb(255, 0, 255)),
    (1.0, Color32::from_rgb(255, 0, 0)),
];
const FOCUS_PART: &str = "standalone-focus";
const PICKED_PART: &str = "picked";
const ORIGINAL_PART: &str = "original";
const CLOSE_PART: &str = "close";
const INSERT_PART: &str = "insert";
const SATURATION_PART: &str = "saturation";
const OPACITY_PART: &str = "opacity";
const HUE_PART: &str = "hue";
const PARTS: [&str; 7] = [
    PICKED_PART,
    ORIGINAL_PART,
    CLOSE_PART,
    INSERT_PART,
    SATURATION_PART,
    OPACITY_PART,
    HUE_PART,
];
const TOGGLE_TOOLTIP: &str = "Click to toggle color options (rgb/hsl/hex)";
const CLOSE_LABEL: &str = "Close";
const INSERT_LABEL: &str = "Insert";
const REPLACE_LABEL: &str = "Replace";
const ORIGINAL_LABEL: &str = "Original color";
const SATURATION_LABEL: &str = "Saturation and brightness";
const HUE_LABEL: &str = "Hue";
const OPACITY_LABEL: &str = "Opacity";

/// The two widget layouts of Monaco's color picker (`ColorPickerWidgetType`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Hover,
    Standalone { found_in_editor: bool },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colors {
    pub background: Color32,
    pub foreground: Color32,
    pub border: Color32,
    pub button_background: Color32,
    pub button_foreground: Color32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Saturation,
    Opacity,
    Hue,
}

/// The interaction of one picker that lives across frames: the part under a held pointer.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct State {
    drag: Option<Part>,
}

impl State {
    pub fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Output {
    pub rect: Rect,
    /// The color was flushed: a strip or the box was released, or a header box was clicked.
    pub flushed: bool,
    pub inserted: bool,
    pub closed: bool,
}

pub fn focus_id(id: Id) -> Id {
    id.with(FOCUS_PART)
}

/// Whether the keyboard focus is on the picker or one of its boxes (the widget focus tracker).
pub fn has_focus(context: &Context, id: Id) -> bool {
    context
        .memory(|memory| memory.focused())
        .is_some_and(|focused| {
            std::iter::once(FOCUS_PART)
                .chain(PARTS)
                .any(|part| focused == id.with(part))
        })
}

fn color32(rgba: Rgba) -> Color32 {
    Color32::from_rgba_unmultiplied(rgba.r, rgba.g, rgba.b, (rgba.a * ALPHA_MAX).round() as u8)
}

fn checker(painter: &egui::Painter, rect: Rect) {
    painter.rect_filled(rect, 0.0, CHECKER_LIGHT);
    let columns = (rect.width() / CHECKER_SIZE).ceil() as usize;
    let rows = (rect.height() / CHECKER_SIZE).ceil() as usize;
    for row in 0..rows {
        for column in (row % 2..columns).step_by(2) {
            let min = pos2(
                rect.left() + column as f32 * CHECKER_SIZE,
                rect.top() + row as f32 * CHECKER_SIZE,
            );
            let tile = Rect::from_min_size(min, vec2(CHECKER_SIZE, CHECKER_SIZE)).intersect(rect);
            painter.rect_filled(tile, 0.0, CHECKER_DARK);
        }
    }
}

fn gradient(painter: &egui::Painter, rect: Rect, corners: [Color32; 4]) {
    let mut mesh = egui::epaint::Mesh::default();
    for (position, color) in [
        rect.left_top(),
        rect.right_top(),
        rect.right_bottom(),
        rect.left_bottom(),
    ]
    .into_iter()
    .zip(corners)
    {
        mesh.colored_vertex(position, color);
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(egui::Shape::mesh(mesh));
}

fn vertical_gradient(painter: &egui::Painter, rect: Rect, top: Color32, bottom: Color32) {
    gradient(painter, rect, [top, top, bottom, bottom]);
}

fn slider(painter: &egui::Painter, strip: Rect, value: f32) {
    let top = strip.top() + (1.0 - value) * (strip.height() - SLIDER_HEIGHT);
    painter.rect_stroke(
        Rect::from_min_max(
            pos2(strip.left() - SLIDER_OVERHANG, top),
            pos2(strip.right() + SLIDER_OVERHANG, top + SLIDER_HEIGHT),
        ),
        0.0,
        Stroke::new(BORDER_WIDTH, SLIDER_BORDER),
        StrokeKind::Inside,
    );
}

fn strip_value(strip: Rect, position: Pos2) -> f64 {
    f64::from((1.0 - (position.y - strip.top()) / (strip.height() - SLIDER_HEIGHT)).clamp(0.0, 1.0))
}

fn labeled(response: &egui::Response, label: &str) {
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
}

/// The size of the picker widget, header included (`.colorpicker-widget` 190px high).
pub fn size() -> egui::Vec2 {
    vec2(
        WIDTH,
        HEADER_HEIGHT + PADDING * PADDED_SIDES + SATURATION_HEIGHT,
    )
}

/// The widget id of a color picker and the screen position of its top left corner.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Anchor {
    pub id: Id,
    pub position: Pos2,
}

/// Shows Monaco's color picker widget at `position` and applies pointer changes to `model`,
/// refreshing its presentations through `presentations` when the color changes.
pub fn show(
    context: &Context,
    Anchor { id, position }: Anchor,
    kind: Kind,
    colors: Colors,
    model: &mut Model,
    state: &mut State,
    presentations: &dyn Fn(DocumentColor) -> Vec<Presentation>,
) -> Output {
    let mut output = Output {
        rect: Rect::NOTHING,
        flushed: false,
        inserted: false,
        closed: false,
    };
    let area = egui::Area::new(id)
        .order(egui::Order::Foreground)
        .fixed_pos(position)
        .movable(false)
        .constrain(false)
        .show(context, |ui| {
            let (frame, _) = ui.allocate_exact_size(size(), Sense::hover());
            let painter = ui.painter().clone();
            painter.rect_filled(frame, 0.0, colors.background);
            let header = Rect::from_min_size(frame.min, vec2(WIDTH, HEADER_HEIGHT));
            let standalone = matches!(kind, Kind::Standalone { .. });
            let saturation = Rect::from_min_size(
                pos2(frame.left() + PADDING, header.bottom() + PADDING),
                vec2(
                    WIDTH - PADDING * PADDED_SIDES - (STRIP_WIDTH + PADDING) * STRIP_COUNT,
                    SATURATION_HEIGHT,
                ),
            );
            let strip_height = if standalone {
                STANDALONE_STRIP_HEIGHT
            } else {
                HOVER_STRIP_HEIGHT
            };
            let opacity = Rect::from_min_size(
                pos2(saturation.right() + PADDING, saturation.top()),
                vec2(STRIP_WIDTH, strip_height),
            );
            let hue = Rect::from_min_size(
                pos2(opacity.right() + PADDING, saturation.top()),
                vec2(STRIP_WIDTH, strip_height),
            );
            let (picked_width, original_width) = if standalone {
                (
                    saturation.width() + PADDING,
                    WIDTH - saturation.width() - CLOSE_BUTTON_WIDTH - PADDING,
                )
            } else {
                (WIDTH - ORIGINAL_WIDTH, ORIGINAL_WIDTH)
            };
            let picked = Rect::from_min_size(header.min, vec2(picked_width, HEADER_HEIGHT));
            let original = Rect::from_min_size(
                pos2(picked.right(), header.top()),
                vec2(original_width, HEADER_HEIGHT),
            );
            let close = Rect::from_min_max(pos2(original.right(), header.top()), header.max);
            let insert = Rect::from_min_size(
                pos2(
                    frame.right() - PADDING - INSERT_WIDTH,
                    frame.bottom() - PADDING - INSERT_HEIGHT,
                ),
                vec2(INSERT_WIDTH, INSERT_HEIGHT),
            );
            let insert_label = if kind
                == (Kind::Standalone {
                    found_in_editor: true,
                }) {
                REPLACE_LABEL
            } else {
                INSERT_LABEL
            };
            let mut changed = false;
            let picked_response = ui.interact(picked, id.with(PICKED_PART), Sense::click());
            let label = model
                .presentation()
                .map_or_else(String::new, |presentation| presentation.label.clone());
            labeled(&picked_response, &label);
            if picked_response.clicked() {
                model.select_next_presentation();
                output.flushed = true;
            }
            picked_response
                .on_hover_text(TOGGLE_TOOLTIP)
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            let original_response = ui.interact(original, id.with(ORIGINAL_PART), Sense::click());
            labeled(&original_response, ORIGINAL_LABEL);
            if original_response.clicked() {
                changed |= model.restore_original();
                output.flushed = true;
            }
            original_response.on_hover_cursor(egui::CursorIcon::PointingHand);
            if standalone {
                let close_response = ui.interact(close, id.with(CLOSE_PART), Sense::click());
                labeled(&close_response, CLOSE_LABEL);
                output.closed |= close_response.clicked();
                close_response.on_hover_cursor(egui::CursorIcon::PointingHand);
                let insert_response = ui.interact(insert, id.with(INSERT_PART), Sense::click());
                labeled(&insert_response, insert_label);
                output.inserted |= insert_response.clicked();
                insert_response.on_hover_cursor(egui::CursorIcon::PointingHand);
            }
            for (rect, part, label, cursor) in [
                (
                    saturation,
                    SATURATION_PART,
                    SATURATION_LABEL,
                    egui::CursorIcon::Default,
                ),
                (opacity, OPACITY_PART, OPACITY_LABEL, egui::CursorIcon::Grab),
                (hue, HUE_PART, HUE_LABEL, egui::CursorIcon::Grab),
            ] {
                let response = ui.interact(rect, id.with(part), Sense::click_and_drag());
                labeled(&response, label);
                response.on_hover_cursor(cursor);
            }
            let events = ui.input(|input| input.events.clone());
            let sample = |part: Part, position: Pos2, model: &mut Model| match part {
                Part::Saturation => model.set_saturation_value(
                    f64::from(
                        ((position.x - saturation.left()) / saturation.width()).clamp(0.0, 1.0),
                    ),
                    f64::from(
                        (1.0 - (position.y - saturation.top()) / saturation.height())
                            .clamp(0.0, 1.0),
                    ),
                ),
                Part::Opacity => model.set_opacity(strip_value(opacity, position)),
                Part::Hue => model.set_hue(strip_value(hue, position)),
            };
            for event in &events {
                match event {
                    Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed: true,
                        ..
                    } => {
                        state.drag = [
                            (Part::Saturation, saturation),
                            (Part::Opacity, opacity),
                            (Part::Hue, hue),
                        ]
                        .into_iter()
                        .find(|(_, rect)| rect.contains(*pos))
                        .map(|(part, _)| part);
                        if let Some(part) = state.drag {
                            changed |= sample(part, *pos, model);
                        }
                    }
                    Event::PointerMoved(pos) => {
                        if let Some(part) = state.drag {
                            changed |= sample(part, *pos, model);
                        }
                    }
                    Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed: false,
                        ..
                    } => {
                        if let Some(part) = state.drag.take() {
                            changed |= sample(part, *pos, model);
                            output.flushed = true;
                        }
                    }
                    Event::PointerGone => state.drag = None,
                    _ => {}
                }
            }
            if matches!(state.drag, Some(Part::Opacity | Part::Hue)) {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
            }
            if standalone {
                let focus = focus_id(id);
                if has_focus(ui.ctx(), id) {
                    output.inserted |=
                        ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, Key::Enter));
                    output.closed |=
                        ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, Key::Escape));
                }
                ui.interact(frame, focus, Sense::focusable_noninteractive());
            }
            if changed {
                model.set_presentations(presentations(model.color().to_document()));
            }
            let color = model.color();
            let hsva = color.hsva();
            checker(&painter, header);
            painter.rect_filled(picked, 0.0, color32(color.rgba));
            let light = if color.rgba.a < LIGHT_LABEL_ALPHA {
                Rgba::new(
                    f64::from(colors.background.r()),
                    f64::from(colors.background.g()),
                    f64::from(colors.background.b()),
                    1.0,
                )
                .is_lighter()
            } else {
                color.rgba.is_lighter()
            };
            let label = model
                .presentation()
                .map_or_else(String::new, |presentation| presentation.label.clone());
            let text_color = if light {
                Color32::BLACK
            } else {
                Color32::WHITE
            };
            let galley =
                painter.layout_no_wrap(label, FontId::proportional(LABEL_FONT_SIZE), text_color);
            let label_rect = picked.shrink2(vec2(LABEL_MARGIN, 0.0));
            painter.with_clip_rect(label_rect).galley(
                pos2(
                    (picked.center().x - galley.size().x * HALF).max(label_rect.left()),
                    picked.center().y - galley.size().y * HALF,
                ),
                galley,
                text_color,
            );
            painter.rect_filled(original, 0.0, color32(model.original.rgba));
            if standalone {
                painter.rect_filled(close, 0.0, colors.background);
                painter.line_segment(
                    [close.left_top(), close.left_bottom()],
                    Stroke::new(BORDER_WIDTH, colors.border),
                );
                let cross = close.shrink(close.width() * CLOSE_CROSS_INSET);
                for (from, to) in [
                    (cross.left_top(), cross.right_bottom()),
                    (cross.right_top(), cross.left_bottom()),
                ] {
                    painter.line_segment([from, to], Stroke::new(BORDER_WIDTH, colors.foreground));
                }
            }
            let saturated = PickerColor::from_hsva(Hsva::new(f64::from(hsva.h), 1.0, 1.0, 1.0));
            painter.rect_filled(saturation, 0.0, color32(saturated.rgba));
            gradient(
                &painter,
                saturation,
                [
                    Color32::WHITE,
                    Color32::TRANSPARENT,
                    Color32::TRANSPARENT,
                    Color32::WHITE,
                ],
            );
            vertical_gradient(&painter, saturation, Color32::TRANSPARENT, Color32::BLACK);
            let selection = pos2(
                saturation.left() + hsva.s as f32 * saturation.width(),
                saturation.bottom() - hsva.v as f32 * saturation.height(),
            );
            painter.circle_stroke(
                selection,
                SELECTION_RADIUS + SELECTION_BORDER,
                Stroke::new(SELECTION_SHADOW_WIDTH, SELECTION_SHADOW),
            );
            painter.circle_stroke(
                selection,
                SELECTION_RADIUS,
                Stroke::new(SELECTION_BORDER, Color32::WHITE),
            );
            checker(&painter, opacity);
            let opaque = Rgba {
                a: 1.0,
                ..color.rgba
            };
            let transparent = Rgba {
                a: 0.0,
                ..color.rgba
            };
            vertical_gradient(&painter, opacity, color32(opaque), color32(transparent));
            slider(&painter, opacity, hsva.a as f32);
            for pair in HUE_STOPS.windows(2) {
                let (from, top) = pair[0];
                let (to, bottom) = pair[1];
                vertical_gradient(
                    &painter,
                    Rect::from_min_max(
                        pos2(hue.left(), hue.top() + from * hue.height()),
                        pos2(hue.right(), hue.top() + to * hue.height()),
                    ),
                    top,
                    bottom,
                );
            }
            slider(&painter, hue, (1.0 - f64::from(hsva.h) / FULL_HUE) as f32);
            if standalone {
                painter.rect_filled(insert, INSERT_RADIUS, colors.button_background);
                painter.text(
                    insert.center(),
                    egui::Align2::CENTER_CENTER,
                    insert_label,
                    FontId::proportional(LABEL_FONT_SIZE),
                    colors.button_foreground,
                );
            }
            painter.rect_stroke(
                frame,
                0.0,
                Stroke::new(BORDER_WIDTH, colors.border),
                StrokeKind::Outside,
            );
            frame
        });
    output.rect = area.inner;
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: f32 = 800.0;
    const PICKER_POSITION: Pos2 = pos2(10.0, 10.0);
    const OUTSIDE: Pos2 = pos2(700.0, 700.0);

    fn draw(
        context: &Context,
        kind: Kind,
        model: &mut Model,
        state: &mut State,
        events: Vec<Event>,
    ) -> egui::CursorIcon {
        let mut output = context.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(SCREEN, SCREEN))),
                events,
                ..Default::default()
            },
            |ui| {
                show(
                    ui.ctx(),
                    Anchor {
                        id: Id::new("picker-cursor"),
                        position: PICKER_POSITION,
                    },
                    kind,
                    Colors {
                        background: Color32::BLACK,
                        foreground: Color32::WHITE,
                        border: Color32::GRAY,
                        button_background: Color32::BLUE,
                        button_foreground: Color32::WHITE,
                    },
                    model,
                    state,
                    &|_| Vec::new(),
                );
            },
        );
        output.textures_delta.clear();
        output.platform_output.cursor_icon
    }

    #[test]
    fn 색_선택기의_머리_상자와_단추는_손가락이고_띠는_grab_끄는_동안_밖에서도_grabbing이며_채도_상자는_화살표다()
     {
        let mut failures = Vec::new();
        for (kind, parts) in [
            (
                Kind::Hover,
                [
                    (PICKED_PART, egui::CursorIcon::PointingHand),
                    (ORIGINAL_PART, egui::CursorIcon::PointingHand),
                    (SATURATION_PART, egui::CursorIcon::Default),
                    (OPACITY_PART, egui::CursorIcon::Grab),
                    (HUE_PART, egui::CursorIcon::Grab),
                ]
                .as_slice(),
            ),
            (
                Kind::Standalone {
                    found_in_editor: true,
                },
                [
                    (CLOSE_PART, egui::CursorIcon::PointingHand),
                    (INSERT_PART, egui::CursorIcon::PointingHand),
                ]
                .as_slice(),
            ),
        ] {
            let context = Context::default();
            let mut model = Model::new(
                PickerColor::from_rgba(Rgba {
                    r: 255,
                    g: 0,
                    b: 0,
                    a: 1.0,
                }),
                Vec::new(),
                "#ff0000",
            );
            let mut state = State::default();
            draw(&context, kind, &mut model, &mut state, Vec::new());
            for (part, expected) in parts {
                let center = context
                    .read_response(Id::new("picker-cursor").with(*part))
                    .unwrap_or_else(|| panic!("{part} was not shown"))
                    .rect
                    .center();
                draw(
                    &context,
                    kind,
                    &mut model,
                    &mut state,
                    vec![Event::PointerMoved(center)],
                );
                let cursor = draw(&context, kind, &mut model, &mut state, Vec::new());
                if cursor != *expected {
                    failures.push(format!(
                        "{kind:?} {part}: {cursor:?}, expected {expected:?}"
                    ));
                }
            }
        }
        let context = Context::default();
        let mut model = Model::new(
            PickerColor::from_rgba(Rgba {
                r: 0,
                g: 0,
                b: 255,
                a: 1.0,
            }),
            Vec::new(),
            "#0000ff",
        );
        let mut state = State::default();
        draw(&context, Kind::Hover, &mut model, &mut state, Vec::new());
        let hue = context
            .read_response(Id::new("picker-cursor").with(HUE_PART))
            .unwrap()
            .rect
            .center();
        let button = |pos, pressed| Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        draw(
            &context,
            Kind::Hover,
            &mut model,
            &mut state,
            vec![Event::PointerMoved(hue), button(hue, true)],
        );
        let dragging = draw(
            &context,
            Kind::Hover,
            &mut model,
            &mut state,
            vec![Event::PointerMoved(OUTSIDE)],
        );
        if dragging != egui::CursorIcon::Grabbing {
            failures.push(format!(
                "dragging the hue strip outside the picker: {dragging:?}"
            ));
        }
        draw(
            &context,
            Kind::Hover,
            &mut model,
            &mut state,
            vec![button(OUTSIDE, false)],
        );
        let released = draw(&context, Kind::Hover, &mut model, &mut state, Vec::new());
        if released != egui::CursorIcon::Default {
            failures.push(format!(
                "after releasing the hue strip outside: {released:?}"
            ));
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }
}
