use egui::{Color32, Event, Pos2, RawInput, Rect};

use super::*;

const SCREEN: [f32; 2] = [400.0, 300.0];
const FRAME_SECONDS: f64 = 1.0 / 60.0;

fn tokens() -> Tokens {
    Tokens {
        popover: Color32::from_rgb(20, 30, 40),
        popover_border: Color32::from_rgb(60, 70, 80),
        shadow: Color32::from_rgb(1, 2, 3),
        ..Tokens::from_visuals(&egui::Visuals::dark())
    }
}

#[test]
fn 틀은_popover_배경과_테두리_6px_반경_overlay_그림자와_16px_안쪽_여백이다() {
    let tokens = tokens();
    let frame = frame(&tokens);
    assert_eq!(frame.fill, tokens.popover);
    assert_eq!(
        frame.stroke,
        Stroke::new(BORDER_WIDTH, tokens.popover_border)
    );
    assert_eq!(
        frame.corner_radius,
        egui::CornerRadius::same(RADIUS_MD as u8)
    );
    assert_eq!(frame.inner_margin, egui::Margin::same(PADDING));
    assert_eq!(
        frame.shadow,
        Shadow {
            offset: SHADOW_OFFSET,
            blur: SHADOW_BLUR,
            spread: 0,
            color: tokens.shadow,
        }
    );
    assert_eq!(SIDE_OFFSET, 4.0);
}

#[test]
fn ime_조합을_취소하는_escape는_popup을_닫지_않고_조합이_끝나면_닫는다() {
    let context = egui::Context::default();
    let mut composition = Composition::default();
    let mut open = true;
    let mut time = 0.0;
    let mut run = |events: Vec<Event>, open: &mut bool, composition: &mut Composition| {
        time += FRAME_SECONDS;
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(SCREEN[0], SCREEN[1]),
                )),
                time: Some(time),
                focused: true,
                events,
                ..Default::default()
            },
            |ui| {
                let trigger = ui.button("trigger");
                guard_composition_escape(ui.ctx(), composition);
                egui::Popup::from_response(&trigger)
                    .open_bool(open)
                    .gap(SIDE_OFFSET)
                    .frame(frame(&tokens()))
                    .show(|ui| ui.label("content"));
            },
        );
        output.textures_delta.clear();
    };
    let escape = Event::Key {
        key: Key::Escape,
        physical_key: Some(Key::Escape),
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    run(Vec::new(), &mut open, &mut composition);
    run(
        vec![
            Event::Ime(egui::ImeEvent::Preedit {
                text: "가".into(),
                active_range_chars: None,
            }),
            escape.clone(),
        ],
        &mut open,
        &mut composition,
    );
    assert!(open, "the composition-cancelling Escape keeps the popover");
    run(vec![escape.clone()], &mut open, &mut composition);
    assert!(open, "Escape while the composition is still in flight");
    run(
        vec![Event::Ime(egui::ImeEvent::Commit("가".into()))],
        &mut open,
        &mut composition,
    );
    run(vec![escape], &mut open, &mut composition);
    assert!(!open);
}
