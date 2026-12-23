use super::*;

const SCREEN: egui::Vec2 = egui::vec2(800.0, 200.0);
const SETTLE_FRAMES: usize = 2;

fn locale() -> ResolvedLocale {
    catalog(
        "en",
        include_str!("../../../crates/taide-locale/resources/locales/en.json"),
    )
}

fn catalog(id: &str, messages: &str) -> ResolvedLocale {
    ResolvedLocale {
        id: id.into(),
        name: id.into(),
        warnings: Vec::new(),
        messages: serde_json::from_str(messages).unwrap(),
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

const ORIGINAL_PADDING_X: f32 = 12.0;
const ORIGINAL_PADDING_Y: f32 = 6.0;
const ORIGINAL_GAP: f32 = 8.0;
const ORIGINAL_ICON: f32 = 14.0;
const ORIGINAL_BUTTON: f32 = 24.0;
const NARROW: f32 = 380.0;
const CRAMPED: f32 = 200.0;
const CRAMPED_LINES: usize = 12;

#[test]
fn 배너의_아이콘과_글과_버튼은_원본_items_center처럼_같은_가운데이고_좁으면_글이_버튼_앞에서_줄을_바꿔_배너가_높아진다()
 {
    let locale = locale();
    let appearance = BannerAppearance {
        error: Color32::RED,
        warning: Color32::YELLOW,
    };
    let mut failures = Vec::new();
    for (width, variant) in [SCREEN.x, NARROW, CRAMPED].into_iter().flat_map(|width| {
        [
            BannerVariant::ChangedOnDisk,
            BannerVariant::MirrorRestored,
            BannerVariant::MirrorRestoredConflict,
        ]
        .map(|variant| (width, variant))
    }) {
        let what = format!("{width} {variant:?}");
        let key = match variant {
            BannerVariant::ChangedOnDisk => "editor.changedOnDisk",
            BannerVariant::MirrorRestored => "editor.mirrorRestored",
            BannerVariant::MirrorRestoredConflict => "editor.mirrorRestoredConflict",
        };
        let context = egui::Context::default();
        context.enable_accesskit();
        let screen = Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, SCREEN.y));
        let mut shown = None;
        let mut last = None;
        for _ in 0..SETTLE_FRAMES {
            let mut output = context.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    ..Default::default()
                },
                |ui| shown = Some(super::show(ui, &locale, &appearance, variant)),
            );
            output.textures_delta.clear();
            last = Some(output);
        }
        let (banner, output) = (shown.unwrap(), last.unwrap());
        let content = crate::button_audit::content(&output, banner.rect);
        let icons = content
            .iter()
            .filter(|content| content.kind == crate::button_audit::Kind::Icon)
            .collect::<Vec<_>>();
        let [icon] = icons[..] else {
            failures.push(format!("{what}: {} icon rasters", icons.len()));
            continue;
        };
        let first_button = banner
            .actions
            .iter()
            .map(|(_, rect)| rect.left())
            .fold(f32::INFINITY, f32::min);
        let message = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => Some(text),
                _ => None,
            })
            .find(|text| text.galley.text() == locale.messages[key])
            .expect("the message");
        let lines = message.galley.rows.len();
        let text = message.galley.rect.translate(message.pos.to_vec2());
        let center = banner.rect.center().y;
        for (name, actual, wanted) in [
            ("icon left", icon.rect.left(), ORIGINAL_PADDING_X),
            ("icon size", icon.rect.height(), ORIGINAL_ICON),
            ("icon center", icon.rect.center().y, center),
            ("text center", text.center().y, center),
            ("button center", banner.actions[0].1.center().y, center),
            (
                "text left",
                text.left(),
                ORIGINAL_PADDING_X + ORIGINAL_ICON + ORIGINAL_GAP,
            ),
            (
                "height",
                banner.rect.height(),
                2.0 * ORIGINAL_PADDING_Y + ORIGINAL_BUTTON.max(text.height()),
            ),
        ] {
            if (actual - wanted).abs() > crate::button_audit::TOLERANCE {
                failures.push(format!("{what} {name}: {actual} instead of {wanted}"));
            }
        }
        if text.right() > first_button - ORIGINAL_GAP + crate::button_audit::TOLERANCE {
            failures.push(format!("{what}: {text:?} runs under {first_button}"));
        }
        let is_longest = variant == BannerVariant::MirrorRestoredConflict;
        let wraps = width == CRAMPED || width == NARROW && is_longest;
        if wraps != (lines > 1) || lines > CRAMPED_LINES {
            failures.push(format!("{what}: {lines} line"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

const SPLIT_PANE: f32 = 550.0;
const CJK_FONT_NAME: &str = "cjk-fixture";
const KOREAN_FONT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../taide-native-app/tests/fixtures/fonts/NotoSansKR-Variable.ttf"
);
const JAPANESE_FONT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../taide-native-app/tests/fixtures/fonts/NotoSansJP-Variable.ttf"
);

#[test]
fn 띄어쓰기가_없는_일본어와_한국어_배너도_좁은_편집기_칸에서_글이_줄을_바꾸고_버튼은_칸_오른쪽_끝에_남는다()
 {
    let appearance = BannerAppearance {
        error: Color32::RED,
        warning: Color32::YELLOW,
    };
    let mut failures = Vec::new();
    for (locale, font) in [
        (
            catalog(
                "ja",
                include_str!("../../../crates/taide-locale/resources/locales/ja.json"),
            ),
            JAPANESE_FONT,
        ),
        (
            catalog(
                "ko",
                include_str!("../../../crates/taide-locale/resources/locales/ko.json"),
            ),
            KOREAN_FONT,
        ),
    ] {
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert(
            CJK_FONT_NAME.to_owned(),
            std::sync::Arc::new(egui::FontData::from_owned(std::fs::read(font).unwrap())),
        );
        fonts
            .families
            .entry(egui::FontFamily::Proportional)
            .or_default()
            .push(CJK_FONT_NAME.to_owned());
        for (width, variant, key) in [SPLIT_PANE, NARROW].into_iter().flat_map(|width| {
            [
                (BannerVariant::ChangedOnDisk, "editor.changedOnDisk"),
                (BannerVariant::MirrorRestored, "editor.mirrorRestored"),
                (
                    BannerVariant::MirrorRestoredConflict,
                    "editor.mirrorRestoredConflict",
                ),
            ]
            .map(|(variant, key)| (width, variant, key))
        }) {
            let what = format!("{} {width} {variant:?}", locale.id);
            let context = egui::Context::default();
            context.set_fonts(fonts.clone());
            let mut shown = None;
            let mut shapes = Vec::new();
            for _ in 0..SETTLE_FRAMES {
                let mut output = context.run_ui(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(width, SCREEN.y),
                        )),
                        ..Default::default()
                    },
                    |ui| shown = Some(super::show(ui, &locale, &appearance, variant)),
                );
                output.textures_delta.clear();
                shapes = output.shapes;
            }
            let banner = shown.unwrap();
            let text = shapes
                .iter()
                .find_map(|clipped| match &clipped.shape {
                    egui::Shape::Text(text) if text.galley.text() == locale.messages[key] => {
                        Some(text)
                    }
                    _ => None,
                })
                .expect("the message");
            let bounds = banner
                .actions
                .iter()
                .map(|(_, rect)| *rect)
                .reduce(Rect::union)
                .expect("the buttons");
            let end = width - ORIGINAL_PADDING_X;
            if (bounds.right() - end).abs() > crate::button_audit::TOLERANCE {
                failures.push(format!(
                    "{what}: buttons end at {}, not {end}",
                    bounds.right()
                ));
            }
            let text_right = text.pos.x + text.galley.rect.right();
            if text_right > bounds.left() - ORIGINAL_GAP + crate::button_audit::TOLERANCE {
                failures.push(format!(
                    "{what}: text ends at {text_right}, under {bounds:?}"
                ));
            }
            if width == NARROW
                && variant == BannerVariant::MirrorRestoredConflict
                && text.galley.rows.len() < 2
            {
                failures.push(format!("{what}: one line"));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
