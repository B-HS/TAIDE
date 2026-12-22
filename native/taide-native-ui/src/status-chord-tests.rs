use egui::Shape;

use super::*;

#[test]
fn 연속_단축키_대기는_원본_lucide_keyboard를_size_3으로_글_왼쪽_4px에_상태_색으로_그린다() {
    let appearance = Appearance {
        warning: Color32::YELLOW,
        error: Color32::RED,
    };
    let locale = ResolvedLocale {
        id: "en".into(),
        name: "English".into(),
        messages: serde_json::from_str(include_str!(
            "../../../crates/taide-locale/resources/locales/en.json"
        ))
        .unwrap(),
        warnings: Vec::new(),
    };
    for (status, color) in [
        (
            ChordStatus {
                shortcut: Some("⌘K".into()),
                no_match: false,
            },
            appearance.warning,
        ),
        (
            ChordStatus {
                shortcut: None,
                no_match: true,
            },
            appearance.error,
        ),
    ] {
        let context = egui::Context::default();
        let mut output = context.run_ui(egui::RawInput::default(), |ui| {
            show(ui, &locale, &appearance, &status).unwrap();
        });
        output.textures_delta.clear();
        let texture = lucide_icons::texture(&context, Lucide::Keyboard, ICON_SIZE).unwrap();
        let icon = output
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                Shape::Mesh(mesh) if mesh.texture_id == texture => Some(mesh),
                _ => None,
            })
            .expect("the lucide keyboard");
        assert_eq!(icon.calc_bounds().size(), vec2(ICON_SIZE, ICON_SIZE));
        assert!(icon.vertices.iter().all(|vertex| vertex.color == color));
        let text = output
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                Shape::Text(text) => Some(text),
                _ => None,
            })
            .unwrap();
        assert!((text.pos.x - icon.calc_bounds().right() - ICON_GAP).abs() <= 0.5);
    }
}
