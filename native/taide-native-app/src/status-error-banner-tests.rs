use super::*;
use taide_model::ids::ProjectId;
use taide_model::paths::AppPaths;
use taide_native_ui::button_audit::{self, Kind};

const HEIGHT: f32 = 400.0;
const WIDE: f32 = 1000.0;
const NARROW: f32 = 260.0;
const SCALE: f32 = 2.0;
const PRECISION: f32 = 0.3;
const SETTLE_FRAMES: usize = 3;
const ORIGINAL_PADDING_X: f32 = 12.0;
const ORIGINAL_PADDING_Y: f32 = 6.0;
const ORIGINAL_GAP: f32 = 8.0;
const ORIGINAL_ICON: f32 = 14.0;
const ORIGINAL_LINE: f32 = 16.0;
const ORIGINAL_STACK: f32 = 32.0;
const BANNERS: usize = 2;
const MEASURED: usize = 12;

#[test]
fn status_error_banner의_두_띠는_원본_flex_items_center_gap_2_px_3_py_1_5처럼_아이콘_14_글_다시_시도가_띠_가운데이고_글이_접혀도_가운데다()
 {
    let state = AppState::new(AppPaths::new(
        std::env::temp_dir().join(format!("taide-native-banner-{}", ProjectId::new())),
    ));
    let theme = theme_actions::theme_get(&state, FALLBACK_THEME_ID.into()).unwrap();
    let locale = locale_actions::locale_get(&state, FALLBACK_LOCALE_ID.into()).unwrap();
    let error = crate::presentation::color(&theme, ERROR_COLOR).unwrap();
    let retry = crate::presentation::message(&locale, RETRY, &[]);
    let theme_message = crate::presentation::message(&locale, THEME_MESSAGE, &[]);
    let mut found = Vec::new();
    let mut measured = 0;
    for width in [WIDE, NARROW] {
        let context = egui::Context::default();
        context.enable_accesskit();
        context.set_pixels_per_point(SCALE);
        let mut icons = Icons::new().unwrap();
        let mut output = egui::FullOutput::default();
        for _ in 0..SETTLE_FRAMES {
            output = context.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(width, HEIGHT))),
                    ..Default::default()
                },
                |ui| {
                    show(
                        ui.ctx(),
                        Failures {
                            theme: true,
                            locale: true,
                        },
                        &theme,
                        &locale,
                        &mut icons,
                        true,
                    )
                    .unwrap();
                },
            );
            output.textures_delta.clear();
        }
        let mut bands = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect)
                    if rect.fill == error.gamma_multiply(BACKGROUND_OPACITY) =>
                {
                    Some(rect.rect)
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        bands.sort_by(|a, b| a.top().total_cmp(&b.top()));
        assert_eq!(bands.len(), BANNERS, "{bands:?}");
        for (index, (band, message)) in bands
            .into_iter()
            .zip([LOCALE_MESSAGE, &theme_message])
            .enumerate()
        {
            let what = format!("{width} {index}");
            let mut expect = |side: &str, actual: f32, wanted: f32| {
                if (actual - wanted).abs() > PRECISION {
                    found.push(format!("{what} {side}: {actual} instead of {wanted}"));
                }
            };
            let texts = output
                .shapes
                .iter()
                .filter_map(|clipped| match &clipped.shape {
                    egui::Shape::Text(text) => Some((
                        text.galley.text(),
                        text.galley.rect.translate(text.pos.to_vec2()),
                    )),
                    _ => None,
                })
                .filter(|(_, rect)| band.contains_rect(*rect))
                .collect::<Vec<_>>();
            let named = |wanted: &str| {
                texts
                    .iter()
                    .find(|(text, _)| *text == wanted)
                    .unwrap_or_else(|| panic!("no {wanted:?} in {texts:?}"))
                    .1
            };
            let (text, button) = (named(message), named(&retry));
            let icon = button_audit::content(&output, band)
                .into_iter()
                .find(|content| content.kind == Kind::Icon && band.contains_rect(content.rect))
                .expect("the alert icon");
            measured += 3;
            expect("top", band.top(), index as f32 * ORIGINAL_STACK);
            expect("width", band.width(), width);
            expect(
                "height",
                band.height(),
                text.height() + 2.0 * ORIGINAL_PADDING_Y,
            );
            for (part, rect) in [("icon", icon.rect), ("message", text), ("retry", button)] {
                expect(&format!("{part} center"), rect.center().y, band.center().y);
            }
            expect(
                "icon left",
                icon.rect.left(),
                band.left() + ORIGINAL_PADDING_X,
            );
            expect("icon width", icon.rect.width(), ORIGINAL_ICON);
            expect(
                "message left",
                text.left(),
                icon.rect.right() + ORIGINAL_GAP,
            );
            expect(
                "retry right",
                button.right(),
                band.right() - ORIGINAL_PADDING_X,
            );
            expect("retry line", button.height(), ORIGINAL_LINE);
            expect(
                "message right limit",
                text.right().max(button.left() - ORIGINAL_GAP),
                button.left() - ORIGINAL_GAP,
            );
            if width == WIDE {
                expect("message line", text.height(), ORIGINAL_LINE);
            }
            assert_eq!(icon.color, error);
        }
    }
    assert_eq!(measured, MEASURED);
    assert!(found.is_empty(), "{found:#?}");
}
