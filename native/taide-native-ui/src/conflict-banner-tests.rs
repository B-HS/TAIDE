use super::*;

const SCREEN: egui::Vec2 = egui::vec2(800.0, 200.0);
const SETTLE_FRAMES: usize = 2;

fn locale() -> ResolvedLocale {
    ResolvedLocale {
        id: "en".into(),
        name: "English".into(),
        warnings: Vec::new(),
        messages: serde_json::from_str(include_str!(
            "../../../crates/taide-locale/resources/locales/en.json"
        ))
        .unwrap(),
    }
}

#[test]
fn 충돌_배너의_선택지_버튼은_원본_items_center_justify_center처럼_글자가_상자_가운데이고_나란한_버튼은_가운데와_높이가_같다()
 {
    let locale = locale();
    let appearance = BannerAppearance {
        error: Color32::RED,
        warning: Color32::YELLOW,
    };
    let screen = Rect::from_min_size(egui::Pos2::ZERO, SCREEN);
    let mut failures = Vec::new();
    for variant in [
        BannerVariant::ChangedOnDisk,
        BannerVariant::MirrorRestored,
        BannerVariant::MirrorRestoredConflict,
    ] {
        let context = egui::Context::default();
        context.enable_accesskit();
        let mut actions = 0;
        let mut last = None;
        for _ in 0..SETTLE_FRAMES {
            let mut output = context.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    ..Default::default()
                },
                |ui| actions = show(ui, &locale, &appearance, variant).actions.len(),
            );
            output.textures_delta.clear();
            last = Some(output);
        }
        let output = last.expect("a rendered frame");
        let buttons = crate::button_audit::buttons(&output, screen);
        let measured = buttons
            .iter()
            .filter(|button| button.block().is_some())
            .count();
        if actions == 0 || measured != actions {
            failures.push(format!("{variant:?}: {measured} of {actions} measured"));
        }
        failures.extend(
            crate::button_audit::findings(&buttons, |_| true)
                .into_iter()
                .map(|finding| format!("{variant:?}: {finding}")),
        );
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
