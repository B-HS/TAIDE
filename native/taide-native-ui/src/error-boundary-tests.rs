use super::*;
use egui::{RawInput, ViewportId, ViewportInfo, pos2, vec2};

const SCREEN: [f32; 2] = [400.0, 300.0];
const AUXILIARY: &str = "synthetic-auxiliary-window";
const OVERLAY_OUTPUT: u8 = 7;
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
    rendered(context, viewport).0
}

fn rendered(context: &egui::Context, viewport: ViewportId) -> (Seen, egui::FullOutput) {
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
    (seen.expect("boundary was drawn"), output)
}

const ORIGINAL_SCROLLBAR_SIZE: f32 = 10.0;
const ORIGINAL_SCROLLBAR_THUMB_RADIUS: u8 = 5;
const SCROLLBAR_THUMB: Color32 = Color32::from_rgb(45, 46, 47);
const TOLERANCE: f32 = 0.01;

#[test]
fn 개발_빌드의_stack이_넘치면_원본_pre_overflow_auto처럼_오른쪽_10px_둥근_세로_막대를_그린다() {
    let context = egui::Context::default();
    crate::ui_tokens::Tokens {
        scrollbar_thumb: SCROLLBAR_THUMB,
        ..crate::ui_tokens::Tokens::resolve(&context)
    }
    .store(&context);
    assert_eq!(render(&context, ViewportId::ROOT), Seen::Shown);
    inject_panic(&context, Region::SidebarPanel);
    assert_ne!(render(&context, ViewportId::ROOT), Seen::Shown);
    let (seen, output) = rendered(&context, ViewportId::ROOT);
    assert_eq!(seen, Seen::Fallback);
    let description = output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if text.galley.text() == DESCRIPTION_KEY => {
                Some(text.galley.rect.translate(text.pos.to_vec2()))
            }
            _ => None,
        })
        .expect("description");
    let thumbs = output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect) if rect.fill == SCROLLBAR_THUMB => Some(rect.clone()),
            _ => None,
        })
        .collect::<Vec<_>>();
    let vertical = thumbs
        .iter()
        .find(|thumb| (thumb.rect.width() - ORIGINAL_SCROLLBAR_SIZE).abs() < TOLERANCE)
        .unwrap_or_else(|| panic!("a vertical thumb on the stack: {thumbs:?}"));
    assert!(
        (vertical.rect.right() - SCREEN[0]).abs() < TOLERANCE
            && (vertical.rect.top() - (description.bottom() + GAP)).abs() < TOLERANCE,
        "the bar takes the right 10px of the max-w-full stack box below the description: \
         {vertical:?} {description:?}"
    );
    assert_eq!(
        vertical.corner_radius,
        egui::CornerRadius::same(ORIGINAL_SCROLLBAR_THUMB_RADIUS)
    );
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

#[test]
fn paint_point는_가장_안쪽_경계의_주입만_그_자리에서_터뜨리고_뒤의_출력과_바깥_경계를_남긴다() {
    let context = egui::Context::default();
    let inner = egui::Id::new("synthetic-inner-instance");
    let mut outer_seen = Vec::new();
    let mut inner_seen = Vec::new();
    let mut after_point = Vec::new();
    for armed in [false, true, false] {
        if armed {
            inject_paint_panic(&context, Region::SidebarPanel, inner);
            inject_paint_panic(&context, Region::App, egui::Id::NULL);
        }
        let mut output = context.run_ui(RawInput::default(), |ui| {
            let rect = ui.max_rect();
            let outer = show(ui, rect, Region::App, COLORS, &|key| key.to_owned(), |ui| {
                let inner = show_instance(
                    ui,
                    rect,
                    (Region::SidebarPanel, inner),
                    COLORS,
                    &|key| key.to_owned(),
                    |ui| {
                        paint_point(ui.ctx());
                        after_point.push(armed);
                    },
                );
                inner_seen.push(match inner {
                    Outcome::Shown(()) => Seen::Shown,
                    Outcome::Caught => Seen::Caught,
                    Outcome::Fallback => Seen::Fallback,
                });
            });
            outer_seen.push(matches!(outer, Outcome::Shown(())));
        });
        output.textures_delta.clear();
    }
    assert!(!after_point.contains(&true));
    assert_eq!(inner_seen.first(), Some(&Seen::Shown));
    assert!(inner_seen.contains(&Seen::Caught));
    assert_eq!(inner_seen.last(), Some(&Seen::Fallback));
    assert!(outer_seen.iter().all(|shown| *shown));
    assert_eq!(
        context.data_mut(|data| {
            data.remove_temp::<bool>(egui::Id::new((
                PAINT_INJECTION_KEY,
                Region::App,
                egui::Id::NULL,
            )))
        }),
        Some(true)
    );
}

#[test]
fn catch_outside는_panic을_그_경계의_실패로_기록해_같은_frame_다음_pass부터_fallback을_그리고_fallback_동안_건너뛰며_uncaught는_전파한다()
 {
    let context = egui::Context::default();
    let root = (Region::App, egui::Id::NULL);
    let mut passes = Vec::new();
    for should_panic in [false, true, false] {
        let mut output = context.run_ui(RawInput::default(), |ui| {
            let rect = ui.max_rect();
            let shown = match show_instance(ui, rect, root, COLORS, &|key| key.to_owned(), |_| ()) {
                Outcome::Shown(()) => Seen::Shown,
                Outcome::Caught => Seen::Caught,
                Outcome::Fallback => Seen::Fallback,
            };
            let mut is_painted = false;
            let painted = catch_outside(ui.ctx(), root, || {
                is_painted = true;
                assert!(!should_panic, "synthetic overlay panic");
                OVERLAY_OUTPUT
            });
            passes.push((should_panic, shown, is_painted, painted));
        });
        output.textures_delta.clear();
    }
    assert_eq!(
        passes,
        [
            (false, Seen::Shown, true, Some(OVERLAY_OUTPUT)),
            (true, Seen::Shown, true, None),
            (true, Seen::Fallback, false, None),
            (false, Seen::Fallback, false, None),
        ]
    );
    assert!(is_fallback_shown(&context, root));
    let other = (Region::App, egui::Id::new("synthetic-uncaught-window"));
    let escaped = std::panic::catch_unwind(AssertUnwindSafe(|| {
        catch_outside(&context, other, || {
            uncaught(|| panic!("synthetic host panic"))
        })
    }));
    assert!(escaped.is_err_and(|payload| is_uncaught(&*payload)));
    assert!(!is_fallback_shown(&context, other));
}
