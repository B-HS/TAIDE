use egui::text::{LayoutJob, TextFormat};
use egui::{Color32, FontId, Rect, Response, Sense, Ui, Vec2, WidgetInfo, WidgetType, pos2, vec2};

use crate::line_text;
use crate::ui_command_list::TextSize;
use crate::ui_tokens::{Tokens, paint_disc};

/// The box of an `<input type='radio'>`, which WebKit draws the same in every theme.
pub const SIZE: f32 = 12.0;
/// `gap-1.5` between the radio and its label.
pub const LABEL_GAP: f32 = 6.0;
const RADIUS: f32 = SIZE / 2.0;
const RING_WIDTH: f32 = 1.0;
const RING: Color32 = Color32::from_black_alpha(128);
const RIM: Color32 = Color32::from_gray(0xb8);
const FACE: Color32 = Color32::WHITE;
const CHECKED_FACE: Color32 = Color32::from_gray(0xf3);
const CHECKED_DOT: Color32 = Color32::from_gray(0x25);
const CHECKED_DOT_RADIUS: f32 = 2.0;

fn paint(ui: &Ui, rect: Rect, is_checked: bool) {
    let painter = ui.painter();
    let center = rect.center();
    if is_checked {
        paint_disc(painter, center, RADIUS, CHECKED_FACE);
        paint_disc(painter, center, CHECKED_DOT_RADIUS, CHECKED_DOT);
        return;
    }
    paint_disc(painter, center, RADIUS, RING);
    paint_disc(painter, center, RADIUS - RING_WIDTH, RIM);
    paint_disc(painter, center, RADIUS - RING_WIDTH * 2.0, FACE);
}

/// An unstyled `<label><input type='radio' />text</label>`: the WebKit radio beside one line of
/// `size` in `color`, pressed anywhere on the row. The keyboard focus outline is on the radio.
pub fn show(
    ui: &mut Ui,
    is_checked: bool,
    label: &str,
    size: TextSize,
    color: Color32,
) -> Response {
    let galley = ui.fonts_mut(|fonts| {
        fonts.layout_job(LayoutJob::single_section(
            label.to_owned(),
            TextFormat {
                line_height: Some(size.line_height()),
                ..TextFormat::simple(FontId::proportional(size.font_size()), color)
            },
        ))
    });
    let (rect, response) = ui.allocate_exact_size(
        vec2(
            SIZE + LABEL_GAP + galley.size().x,
            galley.size().y.max(SIZE),
        ),
        Sense::click(),
    );
    response.widget_info(|| {
        WidgetInfo::selected(WidgetType::RadioButton, ui.is_enabled(), is_checked, label)
    });
    let mark = Rect::from_center_size(
        pos2(rect.left() + RADIUS, rect.center().y),
        Vec2::splat(SIZE),
    );
    paint(ui, mark, is_checked);
    crate::ui_focus::paint_outline(ui, &response, mark, RADIUS, Tokens::resolve(ui.ctx()).ring);
    line_text::paint(
        ui.painter(),
        pos2(
            mark.right() + LABEL_GAP,
            rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        color,
    );
    response
}
