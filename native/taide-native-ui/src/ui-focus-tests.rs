use egui::{Event, Key, Modifiers, Pos2, RawInput, Sense, Shape, ViewportId, pos2, vec2};

use super::*;

const SCREEN: [f32; 2] = [200.0, 100.0];
const ROW: Rect = Rect::from_min_max(pos2(20.0, 20.0), pos2(120.0, 42.0));
const RADIUS: f32 = 4.0;
const COLOR: Color32 = Color32::from_rgb(10, 200, 30);
const ROW_ID: &str = "synthetic-focus-row";

fn frame(
    context: &Context,
    events: Vec<Event>,
    is_row_shown: bool,
) -> Vec<egui::epaint::RectShape> {
    let mut output = context.run_ui(
        RawInput {
            viewport_id: ViewportId::ROOT,
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(SCREEN[0], SCREEN[1]))),
            focused: true,
            events,
            ..Default::default()
        },
        |ui| {
            if !is_row_shown {
                return;
            }
            let response = ui.interact(ROW, Id::new(ROW_ID), Sense::click());
            if !response.has_focus() {
                response.request_focus();
            }
            paint_outline(ui, &response, ROW, RADIUS, COLOR);
        },
    );
    output.textures_delta.clear();
    output
        .shapes
        .into_iter()
        .filter_map(|clipped| match clipped.shape {
            Shape::Rect(rect) if rect.stroke.color == COLOR => Some(rect),
            _ => None,
        })
        .collect()
}

fn press(key: Key) -> Vec<Event> {
    [true, false]
        .map(|pressed| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        })
        .to_vec()
}

fn click() -> Vec<Event> {
    [true, false]
        .map(|pressed| Event::PointerButton {
            pos: pos2(1.0, 1.0),
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        })
        .to_vec()
}

#[test]
fn 화면이_묻지_않던_frame의_누름도_기억해_나중에_준_초점의_테두리를_정하고_키를_누르면_그린다() {
    let context = Context::default();
    install(&context);
    frame(&context, Vec::new(), false);
    frame(&context, click(), false);
    frame(&context, Vec::new(), false);
    assert!(frame(&context, Vec::new(), true).is_empty());
    assert!(frame(&context, Vec::new(), true).is_empty());

    let outlines = frame(&context, press(Key::ArrowDown), true);
    let [outline] = &outlines[..] else {
        panic!("one outline: {outlines:?}");
    };
    assert_eq!(outline.rect, ROW);
    assert_eq!(outline.stroke, Stroke::new(BORDER_WIDTH, COLOR));
    assert_eq!(outline.stroke_kind, StrokeKind::Inside);
    assert_eq!(
        outline.corner_radius,
        egui::CornerRadius::same(RADIUS as u8)
    );
}

#[test]
fn 키보드로_옮긴_초점은_바로_테두리를_그린다() {
    let context = Context::default();
    install(&context);
    frame(&context, click(), false);
    frame(&context, press(Key::Enter), false);
    frame(&context, Vec::new(), true);
    assert_eq!(frame(&context, Vec::new(), true).len(), 1);
}
