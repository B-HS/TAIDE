use super::*;

#[test]
fn 저장_전에는_egui_visuals로_근사하고_저장하면_같은_토큰을_돌려준다() {
    let context = Context::default();
    assert!(Tokens::get(&context).is_none());
    let fallback = Tokens::resolve(&context);
    let visuals = context.global_style().visuals.clone();
    assert_eq!(fallback, Tokens::from_visuals(&visuals));
    assert_eq!(fallback.destructive, visuals.error_fg_color);
    let stored = Tokens {
        primary: Color32::from_rgb(1, 2, 3),
        ..fallback
    };
    stored.store(&context);
    assert_eq!(Tokens::get(&context), Some(stored));
    assert_eq!(Tokens::resolve(&context), stored);
}

#[test]
fn swap은_새_토큰을_저장하고_이전에_쓰던_토큰을_돌려주며_되돌리면_원래_토큰이다() {
    let context = Context::default();
    let fallback = Tokens::resolve(&context);
    let main = Tokens {
        primary: Color32::from_rgb(1, 2, 3),
        ..fallback
    };
    let window = Tokens {
        primary: Color32::from_rgb(4, 5, 6),
        ..fallback
    };
    assert_eq!(main.swap(&context), fallback);
    assert_eq!(Tokens::get(&context), Some(main));
    let restored = window.swap(&context);
    assert_eq!(restored, main);
    assert_eq!(Tokens::resolve(&context), window);
    assert_eq!(restored.swap(&context), window);
    assert_eq!(Tokens::get(&context), Some(main));
}

#[test]
fn 저장_전_swap을_visuals_교체_앞에서_부르면_돌려받은_토큰이_교체_전_visuals_근사다() {
    let context = Context::default();
    crate::presentation::apply_visuals(&context, &Visuals::dark());
    let window = Tokens {
        primary: Color32::from_rgb(7, 8, 9),
        ..Tokens::from_visuals(&Visuals::light())
    };
    let main = window.swap(&context);
    crate::presentation::apply_visuals(&context, &Visuals::light());
    assert_eq!(main, Tokens::from_visuals(&Visuals::dark()));
    assert_ne!(main, Tokens::from_visuals(&Visuals::light()));
    assert_eq!(Tokens::resolve(&context), window);
    crate::presentation::apply_visuals(&context, &Visuals::dark());
    assert_eq!(main.swap(&context), window);
    assert_eq!(Tokens::resolve(&context), main);
}

#[test]
fn 비활성은_원본_opacity_50이고_포커스_링은_ring의_50퍼센트다() {
    let color = Color32::from_rgb(200, 100, 50);
    assert_eq!(enabled_color(color, true), color);
    assert_eq!(
        enabled_color(color, false),
        color.gamma_multiply(DISABLED_OPACITY)
    );
    let tokens = Tokens {
        ring: color,
        ..Tokens::from_visuals(&Visuals::dark())
    };
    assert_eq!(
        tokens.focus_halo(),
        color.gamma_multiply(FOCUS_RING_OPACITY)
    );
}

#[cfg(feature = "native-host")]
#[test]
fn 번들_테마는_shadcn_별칭을_원본_테마_키로_해석하고_키가_없으면_실패한다() {
    use taide_model::ids::ProjectId;
    use taide_model::paths::AppPaths;

    let directory = std::env::temp_dir().join(format!("taide-ui-tokens-{}", ProjectId::new()));
    let state = taide_runtime::AppState::new(AppPaths::new(directory.clone()));
    for summary in taide_runtime::theme_actions::theme_list(&state)
        .unwrap()
        .into_iter()
        .filter(|theme| theme.builtin)
    {
        let mut theme = taide_runtime::theme_actions::theme_get(&state, summary.id).unwrap();
        let tokens = Tokens::new(&theme).unwrap();
        for (value, key) in [
            (tokens.background, "app.background"),
            (tokens.foreground, "app.foreground"),
            (tokens.card, "panel.background"),
            (tokens.popover, "popover.background"),
            (tokens.popover_border, "popover.border"),
            (tokens.primary, "button.primaryBackground"),
            (tokens.primary_foreground, "button.primaryForeground"),
            (tokens.muted, "appSidebar.itemHover"),
            (tokens.muted_foreground, "appSidebar.iconDefault"),
            (tokens.accent, "list.hoverBackground"),
            (tokens.accent_foreground, "list.foreground"),
            (tokens.destructive, "statusIndicator.error"),
            (tokens.border, "app.border"),
            (tokens.input, "input.border"),
            (tokens.ring, "app.focusBorder"),
            (tokens.scrollbar_thumb, "scrollbar.thumb"),
            (tokens.scrollbar_thumb_hover, "scrollbar.thumbHover"),
            (tokens.scrollbar_track, "scrollbar.track"),
            (tokens.shadow, "app.shadow"),
            (tokens.modal_background, "modal.background"),
            (tokens.modal_border, "modal.border"),
            (tokens.modal_item_hover, "modal.itemHover"),
            (tokens.popover_separator, "popover.separator"),
            (tokens.menu_background, "menu.background"),
            (tokens.menu_border, "menu.border"),
            (tokens.menu_item_hover, "menu.itemHover"),
            (tokens.menu_separator, "menu.separator"),
            (tokens.list_active_background, "list.activeBackground"),
            (tokens.accent_ring, "app.accent"),
        ] {
            assert_eq!(value, color(&theme, key).unwrap(), "{} {key}", theme.id);
        }
        theme.colors.remove("input.border");
        assert!(Tokens::new(&theme).is_err(), "{}", theme.id);
    }
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn placeholder는_원본_preflight처럼_입력_글자색의_절반이다() {
    let tokens = Tokens {
        foreground: Color32::from_rgb(0xcd, 0xd6, 0xf4),
        ..Tokens::from_visuals(&Visuals::dark())
    };
    let shown = Color32::from_rgb(0x1e, 0x1e, 0x2e).blend(tokens.placeholder());
    for (shown, original) in shown.to_array().into_iter().zip([0x76, 0x7a, 0x91]) {
        assert!(
            shown.abs_diff(original) <= 1,
            "{shown} instead of {original}"
        );
    }
}

#[test]
fn box_opacity는_상자를_먼저_합성한_뒤_배경과_섞은_색을_돌려준다() {
    let [backdrop, fill, text] = [
        Color32::from_rgb(20, 40, 60),
        Color32::from_rgb(120, 140, 160),
        Color32::from_rgb(220, 0, 100),
    ];
    let half = BoxOpacity {
        opacity: DISABLED_OPACITY,
        backdrop,
    };
    let is_mix = |shown: Color32, top: Color32| {
        shown
            .to_array()
            .into_iter()
            .zip(top.to_array())
            .zip(backdrop.to_array())
            .all(|((shown, top), under)| {
                (f32::from(shown) - (f32::from(top) + f32::from(under)) / 2.0).abs() <= 1.5
            })
    };
    assert!(is_mix(backdrop.blend(half.fill(fill)), fill));
    let on_fill = half.content(text, fill);
    assert!(on_fill.is_opaque() && is_mix(on_fill, text), "{on_fill:?}");
    let without_fill = half.content(text, Color32::TRANSPARENT);
    assert_eq!(without_fill, text.gamma_multiply(DISABLED_OPACITY));
    let full = BoxOpacity {
        opacity: 1.0,
        backdrop,
    };
    assert_eq!(full.content(text, fill), text);
}

#[test]
fn css_shadow는_원본_box_shadow의_gaussian_가장자리를_가장_가까운_곧은_경사로_옮긴다() {
    const BLURS: [u8; 3] = [8, 12, 24];
    const STEPS: usize = 48;
    const INTEGRATION: usize = 200;
    const LARGEST_GAP: f32 = 0.11;
    let gaussian = |distance: f32, deviation: f32| {
        let width = distance / INTEGRATION as f32;
        let area: f32 = (0..INTEGRATION)
            .map(|index| {
                let at = (index as f32 + 0.5) * width / deviation;
                (-at * at / 2.0).exp() * width / deviation
            })
            .sum();
        0.5 - area / std::f32::consts::TAU.sqrt()
    };
    for blur in BLURS {
        let shadow = css_shadow([0, 2], blur, Color32::BLACK);
        assert_eq!((shadow.offset, shadow.spread), ([0, 2], 0));
        for step in 0..=STEPS {
            let distance = f32::from(blur) * 2.0 * step as f32 / STEPS as f32;
            let ramp = (0.5 - distance / f32::from(shadow.blur)).max(0.0);
            let wanted = gaussian(distance, f32::from(blur) / 2.0);
            assert!(
                (ramp - wanted).abs() <= LARGEST_GAP,
                "blur {blur} at {distance}: {ramp} instead of {wanted}"
            );
        }
    }
}
