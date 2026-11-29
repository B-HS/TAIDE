use super::*;
use egui::{RawInput, ViewportId, ViewportInfo, pos2, vec2};

const SCREEN: [f32; 2] = [400.0, 300.0];
const AUXILIARY: &str = "synthetic-auxiliary-window";
const COLORS: FallbackColors = FallbackColors {
    background: Color32::BLACK,
    foreground: Color32::WHITE,
    muted: Color32::GRAY,
};

#[derive(Debug, PartialEq)]
enum Seen {
    Shown,
    Caught,
    Fallback,
}

fn render(context: &egui::Context, viewport: ViewportId) -> Seen {
    let mut seen = None;
    let mut output = context.run_ui(
        RawInput {
            viewport_id: viewport,
            viewports: std::iter::once((viewport, ViewportInfo::default())).collect(),
            screen_rect: Some(Rect::from_min_size(
                pos2(0.0, 0.0),
                vec2(SCREEN[0], SCREEN[1]),
            )),
            ..Default::default()
        },
        |ui| {
            let rect = ui.max_rect();
            seen = Some(
                match show(
                    ui,
                    rect,
                    Region::SidebarPanel,
                    COLORS,
                    &|key| key.to_owned(),
                    |_| (),
                ) {
                    Outcome::Shown(()) => Seen::Shown,
                    Outcome::Caught => Seen::Caught,
                    Outcome::Fallback => Seen::Fallback,
                },
            );
        },
    );
    output.textures_delta.clear();
    seen.expect("boundary was drawn")
}

#[test]
fn reset_viewport는_그_창의_fallback만_지우고_다른_창은_유지한다() {
    let context = egui::Context::default();
    let auxiliary = ViewportId::from_hash_of(AUXILIARY);
    for viewport in [ViewportId::ROOT, auxiliary] {
        assert_eq!(render(&context, viewport), Seen::Shown);
        inject_panic(&context, Region::SidebarPanel);
        assert_ne!(render(&context, viewport), Seen::Shown);
        assert_eq!(render(&context, viewport), Seen::Fallback);
    }

    reset_viewport(&context, ViewportId::ROOT);
    assert_eq!(render(&context, ViewportId::ROOT), Seen::Shown);
    assert_eq!(render(&context, auxiliary), Seen::Fallback);
    assert_eq!(render(&context, ViewportId::ROOT), Seen::Shown);

    reset_viewport(&context, auxiliary);
    assert_eq!(render(&context, auxiliary), Seen::Shown);
}
