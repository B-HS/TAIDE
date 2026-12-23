use crate::application::project_rail_tests::{Fixture, isolated_state, launch, step};
use eframe::egui::{self, Color32, Id, Rect, Sense, Shape, pos2};
use taide_model::ids::ProjectId;

const BLANK: egui::Pos2 = pos2(700.0, 500.0);
const FOCUS_COLOR: Color32 = Color32::from_rgb(1, 200, 3);
const ROW: Rect = Rect::from_min_max(pos2(10.0, 10.0), pos2(60.0, 30.0));

fn launched(name: &str) -> (Fixture, egui::Context) {
    let mut fixture = Fixture {
        directory: std::env::temp_dir().join(format!("taide-native-{name}-{}", ProjectId::new())),
        application: None,
    };
    let data = fixture.directory.join("data");
    std::fs::create_dir_all(&data).unwrap();
    let context = launch(&mut fixture, isolated_state(data));
    (fixture, context)
}

#[test]
fn 실제_app의_모든_창_style은_글자를_원본처럼_덮인_만큼만_칠한다() {
    let (mut fixture, context) = launched("text-weight");
    step(fixture.application.as_mut().unwrap(), &context, Vec::new());
    for theme in [egui::Theme::Dark, egui::Theme::Light] {
        assert_eq!(
            context
                .style_of(theme)
                .visuals
                .text_options
                .color_transfer_function,
            egui::epaint::FontColorTransferFunction::Off,
            "{theme:?}"
        );
    }
}

#[test]
fn 실제_app의_스크롤_영역은_원본_scroll_container처럼_가장자리를_흐리지_않는다() {
    let (mut fixture, context) = launched("scroll-fade");
    step(fixture.application.as_mut().unwrap(), &context, Vec::new());
    for theme in [egui::Theme::Dark, egui::Theme::Light] {
        assert_eq!(
            context.style_of(theme).spacing.scroll.fade.strength,
            0.0,
            "{theme:?}"
        );
    }
}

#[test]
fn 실제_app은_시작부터_누름과_키를_따라가_마우스_뒤에_준_초점에는_테두리를_그리지_않는다() {
    let (mut fixture, context) = launched("focus-visible");
    let application = fixture.application.as_mut().unwrap();
    let outlines = |context: &egui::Context, name: &str| {
        let mut output = context.run_ui(egui::RawInput::default(), |ui| {
            let response = ui.interact(ROW, Id::new(name), Sense::click());
            response.request_focus();
            taide_native_ui::ui_focus::paint_outline(ui, &response, ROW, 0.0, FOCUS_COLOR);
        });
        output.textures_delta.clear();
        output
            .shapes
            .iter()
            .filter(|clipped| {
                matches!(&clipped.shape, Shape::Rect(rect) if rect.stroke.color == FOCUS_COLOR)
            })
            .count()
    };
    let press = |pressed| egui::Event::PointerButton {
        pos: BLANK,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    step(application, &context, Vec::new());
    step(
        application,
        &context,
        vec![egui::Event::PointerMoved(BLANK), press(true)],
    );
    step(application, &context, vec![press(false)]);
    outlines(&context, "after-pointer");
    assert_eq!(outlines(&context, "after-pointer"), 0);

    step(
        application,
        &context,
        [true, false]
            .map(|pressed| egui::Event::Key {
                key: egui::Key::Tab,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            })
            .to_vec(),
    );
    outlines(&context, "after-key");
    assert_eq!(outlines(&context, "after-key"), 1);
}
