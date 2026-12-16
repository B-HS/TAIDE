use super::*;
use egui::{Pos2, RawInput, Rect};

const SCREENS: [[f32; 2]; 2] = [[800.0, 600.0], [400.0, 600.0]];
const FRAME_SECONDS: f64 = 1.0 / 60.0;
const SETTLE_FRAMES: usize = 30;
const FOOTER_BUTTONS: usize = 3;

fn locale() -> ResolvedLocale {
    ResolvedLocale {
        id: "en".into(),
        name: "English".into(),
        messages: serde_json::from_str(include_str!(
            "../../../crates/taide-locale/resources/locales/en.json"
        ))
        .unwrap(),
        warnings: Vec::new(),
    }
}

#[test]
fn 닫기_확인_대화상자의_버튼은_원본_alert_dialog_footer처럼_내용이_상자_가운데이고_나란한_버튼은_가운데와_높이가_같다()
 {
    let locale = locale();
    let mut failures = Vec::new();
    for screen in SCREENS {
        for titles in [
            vec!["main.rs".to_owned()],
            vec!["main.rs".to_owned(), "lib.rs".to_owned()],
        ] {
            let case = format!("{screen:?} {} titles", titles.len());
            let context = egui::Context::default();
            context.enable_accesskit();
            let area = Rect::from_min_size(Pos2::ZERO, egui::vec2(screen[0], screen[1]));
            let mut output = egui::FullOutput::default();
            for frame in 1..=SETTLE_FRAMES {
                output = context.run_ui(
                    RawInput {
                        screen_rect: Some(area),
                        time: Some(frame as f64 * FRAME_SECONDS),
                        focused: true,
                        ..Default::default()
                    },
                    |ui| {
                        show_titles(ui.ctx(), &locale, &titles, false);
                    },
                );
                output.textures_delta.clear();
            }
            let buttons = crate::button_audit::buttons(&output, area);
            let measured = buttons
                .iter()
                .filter(|button| button.block().is_some())
                .count();
            if measured < FOOTER_BUTTONS {
                failures.push(format!("{case}: {measured} measured in {buttons:#?}"));
            }
            failures.extend(
                crate::button_audit::findings(&buttons, |_| true)
                    .into_iter()
                    .map(|finding| format!("{case}: {finding}")),
            );
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
