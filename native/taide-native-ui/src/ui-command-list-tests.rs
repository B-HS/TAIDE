use egui::{Color32, Pos2, RawInput};

use super::*;
use crate::ui_tokens::DISABLED_OPACITY;

const ROWS: usize = 3;
const ROW: Rect = Rect {
    min: Pos2::new(10.0, 10.0),
    max: Pos2::new(110.0, 42.0),
};

#[test]
fn 이동은_끝에서_순환하지_않고_처음과_끝으로_뛴다() {
    assert_eq!(target(None, ROWS, Navigation::Next), Some(0));
    assert_eq!(target(Some(0), ROWS, Navigation::Next), Some(1));
    assert_eq!(target(Some(ROWS - 1), ROWS, Navigation::Next), None);
    assert_eq!(target(Some(0), ROWS, Navigation::Previous), None);
    assert_eq!(target(None, ROWS, Navigation::Previous), None);
    assert_eq!(target(Some(1), ROWS, Navigation::First), Some(0));
    assert_eq!(target(Some(0), ROWS, Navigation::Last), Some(ROWS - 1));
    assert_eq!(target(Some(0), 0, Navigation::Next), None);
    assert_eq!(target(Some(0), ROWS, Navigation::Activate), None);
}

#[test]
fn 키는_화살표_cmd_끝_vim_결합_home_end_enter_escape로_바뀐다() {
    let ctrl = Modifiers::CTRL;
    let cmd = Modifiers {
        mac_cmd: true,
        command: true,
        ..Modifiers::NONE
    };
    assert_eq!(
        navigation(Key::ArrowDown, Modifiers::NONE),
        Some(Navigation::Next)
    );
    assert_eq!(
        navigation(Key::ArrowUp, Modifiers::NONE),
        Some(Navigation::Previous)
    );
    assert_eq!(navigation(Key::ArrowDown, cmd), Some(Navigation::Last));
    assert_eq!(navigation(Key::ArrowUp, cmd), Some(Navigation::First));
    for key in [Key::N, Key::J] {
        assert_eq!(navigation(key, ctrl), Some(Navigation::Next));
    }
    for key in [Key::P, Key::K] {
        assert_eq!(navigation(key, ctrl), Some(Navigation::Previous));
    }
    assert_eq!(navigation(Key::N, Modifiers::NONE), None);
    assert_eq!(navigation(Key::N, ctrl | Modifiers::SHIFT), None);
    assert_eq!(
        navigation(Key::Home, Modifiers::NONE),
        Some(Navigation::First)
    );
    assert_eq!(
        navigation(Key::End, Modifiers::NONE),
        Some(Navigation::Last)
    );
    assert_eq!(
        navigation(Key::Enter, Modifiers::NONE),
        Some(Navigation::Activate)
    );
    assert_eq!(
        navigation(Key::Escape, Modifiers::NONE),
        Some(Navigation::Dismiss)
    );
}

fn pressed(key: Key, modifiers: Modifiers) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

#[test]
fn 목록_키만_입력에서_꺼내고_받지_않은_키와_글자는_남긴다() {
    let context = egui::Context::default();
    let events = vec![
        pressed(Key::ArrowDown, Modifiers::NONE),
        pressed(Key::A, Modifiers::NONE),
        pressed(Key::Enter, Modifiers::NONE),
        pressed(Key::J, Modifiers::CTRL),
        egui::Event::Text("j".into()),
    ];
    let mut taken = Vec::new();
    let mut remaining = Vec::new();
    let mut output = context.run_ui(
        RawInput {
            events,
            ..Default::default()
        },
        |ui| {
            taken = take(ui.ctx(), |step| {
                !matches!(step, Navigation::Activate | Navigation::Dismiss)
            });
            remaining = ui.input(|input| input.events.clone());
        },
    );
    output.textures_delta.clear();
    assert_eq!(taken, vec![Navigation::Next, Navigation::Next]);
    assert_eq!(
        remaining,
        vec![
            pressed(Key::A, Modifiers::NONE),
            pressed(Key::Enter, Modifiers::NONE),
            egui::Event::Text("j".into()),
        ]
    );
}

#[test]
fn 선택_행은_list_active_배경과_1px_안쪽_accent_링_두_단서를_4px_반경으로_그린다() {
    let tokens = Tokens {
        list_active_background: Color32::from_rgb(40, 50, 60),
        accent_ring: Color32::from_rgb(200, 100, 0),
        ..Tokens::from_visuals(&egui::Visuals::dark())
    };
    let context = egui::Context::default();
    for (opacity, background, ring) in [
        (1.0, tokens.list_active_background, tokens.accent_ring),
        (
            DISABLED_OPACITY,
            tokens
                .list_active_background
                .gamma_multiply(DISABLED_OPACITY),
            tokens.accent_ring.gamma_multiply(DISABLED_OPACITY),
        ),
    ] {
        let mut output = context.run_ui(RawInput::default(), |ui| {
            paint_selected(ui.painter(), ROW, opacity, &tokens)
        });
        output.textures_delta.clear();
        let shape = output
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect) if rect.rect == ROW => Some(rect.clone()),
                _ => None,
            })
            .unwrap();
        assert_eq!(shape.fill, background);
        assert_eq!(shape.stroke, Stroke::new(BORDER_WIDTH, ring));
        assert_eq!(shape.stroke_kind, StrokeKind::Inside);
        assert_eq!(
            shape.corner_radius,
            egui::CornerRadius::same(RADIUS_SM as u8)
        );
    }
}
