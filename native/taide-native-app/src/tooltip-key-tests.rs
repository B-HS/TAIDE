use super::*;
use eframe::egui::{self, Color32, Context, Event, Pos2, Rect, ViewportId};

const SCREEN: egui::Vec2 = egui::vec2(640.0, 480.0);

#[test]
fn tooltip_document_capture는_button_window_escape_취소를_존중하고_target_소비와_구분한다() {
    for mode in ["unbound", "window", "target", "prefix"] {
        let context = Context::default();
        let provider = Provider::default();
        let appearance = Appearance::inspection_new(Color32::BLACK, Color32::GRAY, Color32::WHITE);
        let mut routes = crate::terminal_surface::Views::default();
        let mut actions = Vec::new();
        let overrides = serde_json::json!([
            {"actionId": "toggle-sidebar", "key": if mode == "prefix" { "Enter" } else { "Escape" }, "mods": []}
        ]).to_string();
        let mut render = |events, overrides: Option<&str>| {
            let mut result = None;
            let mut output = context.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
                    events,
                    ..Default::default()
                },
                |ui| {
                    routes
                        .capture_window_keymap(ui.ctx(), overrides, &mut actions, false, |_| None)
                        .unwrap();
                    provider.begin_frame(ui.ctx());
                    if mode == "target" {
                        ui.input_mut(|input| {
                            input.consume_key(egui::Modifiers::NONE, egui::Key::Escape);
                        });
                    }
                    let button = ui.button("Synthetic action");
                    provider.show(
                        &button,
                        "Synthetic description",
                        egui::RectAlign::BOTTOM,
                        &appearance,
                    );
                    provider.finish_frame(ui.ctx());
                    let open = provider.inspection_open_trigger(ViewportId::ROOT).unwrap()
                        == Some(button.id);
                    let remaining = ui.input(|input| input.events.clone());
                    result = Some((button, open, remaining));
                },
            );
            output.textures_delta.clear();
            result.unwrap()
        };
        let (button, _, _) = render(Vec::new(), None);
        context.memory_mut(|memory| memory.request_focus(button.id));
        assert!(render(Vec::new(), None).1);
        let key = |key, pressed| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        let mut events = vec![key(egui::Key::Escape, true)];
        if mode == "prefix" {
            events.insert(0, key(egui::Key::Enter, true));
            events.push(key(egui::Key::Space, false));
        }
        let (button, open, remaining) = render(
            events,
            matches!(mode, "window" | "prefix").then_some(overrides.as_str()),
        );
        assert!(!button.clicked(), "mode={mode}");
        assert_eq!(open, mode == "window", "mode={mode}");
        assert!(
            !remaining.iter().any(|event| matches!(
                event,
                Event::Key {
                    key: egui::Key::Escape,
                    pressed: true,
                    ..
                }
            )),
            "mode={mode}: document or window must consume Escape"
        );
        if mode == "prefix" {
            assert!(
                remaining.iter().any(|event| matches!(
                    event,
                    Event::Key {
                        key: egui::Key::Space,
                        pressed: false,
                        ..
                    }
                )),
                "consumed raw indices must not delete the neighboring surviving keyup"
            );
        }
        let expected = usize::from(matches!(mode, "window" | "prefix"));
        assert_eq!(actions.len(), expected, "mode={mode}");
    }
}
