use egui::accesskit::Role;

use super::*;

const LANGUAGES: [&str; 3] = ["en", "ko", "ja"];
const PANE_WIDTHS: [f32; 8] = [424.0, 456.0, 504.0, 528.0, 564.0, 624.0, 704.0, 1000.0];
const CONTENT_LEFT: f32 = 16.0 + 192.0 + 32.0;
const PAGE_RIGHT: f32 = 16.0;
const CARD_INSET: f32 = 21.0;
const EDGE_TOLERANCE: f32 = 0.6;
const SETTLE_FRAMES: usize = 3;
const REPORTED: usize = 40;
const DOWNLOADED: f64 = 1_500_000.0;
const DOWNLOAD_SIZE: f64 = 24_000_000.0;
const CONTROL_ROLES: [Role; 8] = [
    Role::Button,
    Role::Switch,
    Role::TextInput,
    Role::PasswordInput,
    Role::ComboBox,
    Role::CheckBox,
    Role::SpinButton,
    Role::Label,
];

fn translated(mut scene: Scene, language: &str) -> Scene {
    let state = AppState::new(AppPaths::new(scene.directory.clone()));
    scene.locale =
        taide_runtime::locale_actions::locale_get_for_language(&state, language, language).unwrap();
    scene
}

fn busy_scene() -> Scene {
    let mut scene = full_scene(tokens(true, true, true));
    scene.set_cli(cli(true, true));
    let project = HookTarget {
        project: scene.projects[0].id.clone(),
        agent: "claude",
    };
    scene.set_hooks(project, hooks("claude", true));
    scene.data().record_progress(
        LspServerId::from("expert"),
        progress(
            LspInstallPhase::Downloading,
            DOWNLOADED,
            Some(DOWNLOAD_SIZE),
        ),
    );
    scene.statuses(Some(synced(Some(true), Some(SYNCED_AT))));
    scene
}

fn controls(drawing: &egui::FullOutput) -> Vec<(Role, String, Rect)> {
    drawing
        .platform_output
        .accesskit_update
        .as_ref()
        .map(|update| {
            update
                .nodes
                .iter()
                .filter(|(_, node)| CONTROL_ROLES.contains(&node.role()))
                .filter_map(|(_, node)| {
                    let bounds = node.bounds()?;
                    let label = node.label().or(node.value()).unwrap_or_default();
                    Some((
                        node.role(),
                        label.to_owned(),
                        Rect::from_min_max(
                            egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                            egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
                        ),
                    ))
                })
                .filter(|(_, _, rect)| {
                    rect.top() >= BODY_TOP && rect.right() > CONTENT_LEFT - PAGE_RIGHT
                })
                .collect()
        })
        .unwrap_or_default()
}

fn misplaced(scene: &mut Scene) -> Vec<String> {
    scene.screen.y = SCREEN[1] * 2.0;
    for _ in 0..SETTLE_FRAMES {
        scene.frame(Vec::new());
    }
    let (_, drawing) = scene.frame(Vec::new());
    let content = egui::Rangef::new(CONTENT_LEFT, scene.screen.x - PAGE_RIGHT);
    let inner = content.shrink(CARD_INSET);
    let is_inside = |rect: Rect, range: egui::Rangef| {
        rect.left() >= range.min - EDGE_TOLERANCE && rect.right() <= range.max + EDGE_TOLERANCE
    };
    let cards = rect_shapes(&drawing)
        .into_iter()
        .filter(|rect| {
            rect.fill == scene.appearance.tokens.card
                && rect.corner_radius == egui::CornerRadius::same(crate::ui_tokens::RADIUS_LG as u8)
        })
        .map(|rect| rect.rect)
        .collect::<Vec<_>>();
    let mut found = cards
        .iter()
        .filter(|card| {
            (card.left() - content.min).abs() > EDGE_TOLERANCE
                || (card.right() - content.max).abs() > EDGE_TOLERANCE
        })
        .map(|card| {
            format!(
                "card at {} spans {:?} instead of {content:?}",
                card.top(),
                card.x_range()
            )
        })
        .collect::<Vec<_>>();
    if cards.len() != ORIGINAL_TOC.len() {
        found.push(format!("{} cards", cards.len()));
    }
    let controls = controls(&drawing);
    found.extend(
        controls
            .iter()
            .filter(|(_, _, rect)| !is_inside(*rect, inner))
            .map(|(role, label, rect)| {
                format!("{role:?} {label} spans {:?} of {inner:?}", rect.x_range())
            }),
    );
    let buttons = controls
        .iter()
        .filter(|(role, ..)| *role == Role::Button)
        .collect::<Vec<_>>();
    let theme_kind = scene.text("settings.themeDark");
    for (index, (_, label, rect)) in buttons.iter().enumerate() {
        found.extend(
            buttons[index + 1..]
                .iter()
                .filter(|(_, _, other)| rect.shrink(EDGE_TOLERANCE).intersects(*other))
                .map(|(_, other, _)| format!("{label} overlaps {other}")),
        );
    }
    for (value, line) in all_lines(&drawing) {
        if value.trim().is_empty()
            || line.rect.top() < BODY_TOP
            || line.rect.right() < CONTENT_LEFT - PAGE_RIGHT
        {
            continue;
        }
        if !is_inside(line.rect, inner) {
            found.push(format!(
                "text {value} spans {:?} of {inner:?}",
                line.rect.x_range()
            ));
        }
        found.extend(
            buttons
                .iter()
                .filter(|(_, label, rect)| {
                    rect.shrink(EDGE_TOLERANCE).intersects(line.rect)
                        && !label.contains(&value)
                        && value != theme_kind
                })
                .map(|(_, label, _)| format!("text {value} runs under {label}")),
        );
    }
    found
}

#[test]
fn 좁은_창에서도_모든_설정_카드는_원본_min_w_0처럼_보이는_폭과_같고_스위치와_단추와_글이_카드_안에서_서로_겹치지_않는다()
 {
    let mut found = Vec::new();
    for language in LANGUAGES {
        for (name, scene) in [
            ("unconfigured", unconfigured_scene()),
            ("busy", busy_scene()),
        ] {
            let mut scene = translated(scene, language);
            for width in PANE_WIDTHS {
                scene.screen.x = width;
                found.extend(
                    misplaced(&mut scene)
                        .into_iter()
                        .map(|problem| format!("{language} {name} {width}: {problem}")),
                );
            }
        }
    }
    assert!(
        found.is_empty(),
        "{} {:#?}",
        found.len(),
        &found[..found.len().min(REPORTED)]
    );
}

#[test]
fn 좁은_창의_설정에서도_이름_글과_테마_이름은_읽을_수_있고_넓은_창에서는_원본_폭을_지킨다() {
    const MIN_NAME: f32 = 48.0;
    const MIN_THEME_NAME: f32 = 64.0;
    const ORIGINAL_TEXT_FIELD: f32 = 224.0;
    const ORIGINAL_OPTION: f32 = 128.0;
    const ORIGINAL_THEME_COLUMNS: usize = 3;
    let mut scene = unconfigured_scene();
    for width in PANE_WIDTHS {
        scene.screen.x = width;
        scene.screen.y = SCREEN[1] * 2.0;
        scene.frame(Vec::new());
        let (output, drawing) = scene.frame(Vec::new());
        let inner = width - PAGE_RIGHT - CONTENT_LEFT - CARD_INSET * 2.0;
        let field = traces(&output, Text::Rulers.label())[0].rect;
        let option = controls(&drawing)
            .into_iter()
            .find(|(role, label, _)| {
                *role == Role::ComboBox && *label == scene.text("settings.editorCursorStyle")
            })
            .expect("the cursor picker")
            .2;
        for control in [field, option] {
            assert!(
                inner - control.width() >= MIN_NAME,
                "{width}: {control:?} leaves no room for its name"
            );
        }
        let theme = controls(&drawing)
            .into_iter()
            .filter(|(_, label, _)| label == "Nord")
            .map(|(_, _, rect)| rect.width())
            .fold(0.0, f32::max);
        assert!(theme >= MIN_THEME_NAME, "{width}: Nord is {theme} wide");
    }
    let field = traces(&scene.frame(Vec::new()).0, Text::Rulers.label())[0].rect;
    assert!((field.width() - ORIGINAL_TEXT_FIELD).abs() <= EDGE_TOLERANCE);
    let (_, drawing) = scene.frame(Vec::new());
    let option = controls(&drawing)
        .into_iter()
        .find(|(role, label, _)| {
            *role == Role::ComboBox && *label == scene.text("settings.editorCursorStyle")
        })
        .unwrap()
        .2;
    assert!((option.width() - ORIGINAL_OPTION).abs() <= EDGE_TOLERANCE);
    let theme_row = |scene: &mut Scene, width: f32| {
        scene.screen.x = width;
        scene.frame(Vec::new());
        let (_, drawing) = scene.frame(Vec::new());
        let inner = width - PAGE_RIGHT - CONTENT_LEFT - CARD_INSET * 2.0;
        let card = rect_shapes(&drawing)
            .into_iter()
            .find(|rect| (rect.rect.height() - 50.0).abs() <= PIXEL && rect.rect.width() > 1.0)
            .expect("a theme card")
            .rect
            .width();
        ((inner + GAP_2) / (card + GAP_2)).round() as usize
    };
    assert_eq!(theme_row(&mut scene, 704.0), ORIGINAL_THEME_COLUMNS);
    assert_eq!(theme_row(&mut scene, 1000.0), ORIGINAL_THEME_COLUMNS);
}
