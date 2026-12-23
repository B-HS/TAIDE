use egui::{Event, Modifiers, PointerButton, Pos2, pos2};

const HERE: Pos2 = pos2(300.0, 40.0);
const ELSEWHERE: Pos2 = pos2(60.0, 300.0);
const DELAY: f64 = 0.5;
const RELEASE_SECONDS: f64 = 0.02;

fn counts(clicks: &[(f64, Pos2)]) -> Vec<u8> {
    let context = egui::Context::default();
    context.options_mut(|options| options.input_options.max_double_click_delay = DELAY);
    let frame = |time, events| {
        let mut count = 0;
        let mut output = context.run_ui(
            egui::RawInput {
                time: Some(time),
                events,
                ..Default::default()
            },
            |ui| {
                count = ui.input(|input| {
                    let pointer = &input.pointer;
                    if pointer.button_triple_clicked(PointerButton::Primary) {
                        3
                    } else if pointer.button_double_clicked(PointerButton::Primary) {
                        2
                    } else {
                        u8::from(pointer.primary_clicked())
                    }
                });
            },
        );
        output.textures_delta.clear();
        count
    };
    clicks
        .iter()
        .map(|(time, pos)| {
            let button = |pressed| Event::PointerButton {
                pos: *pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            frame(*time, vec![Event::PointerMoved(*pos), button(true)]);
            frame(*time + RELEASE_SECONDS, vec![button(false)])
        })
        .collect()
}

#[test]
fn 다른_자리를_누른_직후의_두_번_누르기는_세_번_누르기로_세지_않고_브라우저처럼_새로_센다() {
    assert_eq!(
        counts(&[(1.0, ELSEWHERE), (1.2, HERE), (1.35, HERE)]),
        [1, 1, 2]
    );
}

#[test]
fn 같은_자리를_잇달아_누르면_세_번_누르기까지_세고_간격을_넘긴_누름은_새로_센다() {
    assert_eq!(
        counts(&[(1.0, HERE), (1.2, HERE), (1.4, HERE), (1.6, HERE)]),
        [1, 2, 3, 3]
    );
    assert_eq!(
        counts(&[(1.0, HERE), (1.4, HERE), (1.98, HERE), (2.3, HERE)]),
        [1, 2, 1, 2]
    );
    assert_eq!(counts(&[(1.0, HERE), (1.6, HERE), (1.9, HERE)]), [1, 1, 2]);
}
