use std::collections::BTreeSet;

use taide_native_ui::ui_tokens::Tokens;

use super::settings_sections_tests::{Scene, missing_cli_agents, painted};
use super::*;

const LANGUAGES: [&str; 3] = ["en", "ko", "ja"];
const WINDOW_WIDTHS: [f32; 4] = [720.0, 800.0, 860.0, 1000.0];
const WINDOW_HEIGHT: f32 = 40_000.0;
const SECTION_COUNT: usize = 12;
const CARD_INSET: f32 = 21.0;
const PAGE_RIGHT: f32 = 16.0;
const EDGE_TOLERANCE: f32 = 0.6;
const SETTLE_FRAMES: usize = 4;
const CONTROL_ROLES: [egui::accesskit::Role; 6] = [
    egui::accesskit::Role::Button,
    egui::accesskit::Role::Switch,
    egui::accesskit::Role::TextInput,
    egui::accesskit::Role::PasswordInput,
    egui::accesskit::Role::ComboBox,
    egui::accesskit::Role::SpinButton,
];

fn cards(output: &egui::FullOutput, fill: egui::Color32) -> Vec<egui::Rect> {
    let mut pending = output
        .shapes
        .iter()
        .map(|shape| &shape.shape)
        .collect::<Vec<_>>();
    let mut cards = Vec::new();
    while let Some(shape) = pending.pop() {
        match shape {
            egui::Shape::Vec(shapes) => pending.extend(shapes),
            egui::Shape::Rect(rect)
                if rect.fill == fill
                    && f32::from(rect.corner_radius.nw)
                        == taide_native_ui::ui_tokens::RADIUS_LG =>
            {
                cards.push(rect.rect);
            }
            _ => (),
        }
    }
    cards
}

fn controls(output: &egui::FullOutput) -> Vec<(String, egui::Rect)> {
    output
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
                    Some((
                        format!("{:?} {}", node.role(), node.label().unwrap_or_default()),
                        egui::Rect::from_min_max(
                            egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                            egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
                        ),
                    ))
                })
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn 실제_app의_설정은_세_언어와_좁은_창에서_모든_카드의_폭이_같고_스위치와_단추와_글이_카드_안에_있다()
 {
    let mut found = BTreeSet::new();
    for language in LANGUAGES {
        let mut scene = Scene::launch(None, |state| {
            state.settings.write().language = language.into();
        });
        scene.ports(crate::settings_ports::Ports {
            detect_lsp_servers: Arc::new(|lsp_dir| {
                taide_lsp::service::detect_servers(lsp_dir, std::ffi::OsStr::new(""))
            }),
            agents: missing_cli_agents(),
            ..Default::default()
        });
        for layout in scene
            .application()
            .services
            .state
            .layouts
            .write()
            .values_mut()
        {
            layout.shell_view.sidebar_collapsed = false;
        }
        let servers = taide_lsp::manifest::servers()
            .into_iter()
            .map(|spec| spec.name)
            .collect::<Vec<_>>();
        for width in WINDOW_WIDTHS {
            scene.resize(egui::vec2(width, WINDOW_HEIGHT));
            scene.until("language server rows", |_, output| {
                let texts = painted(output);
                servers
                    .iter()
                    .all(|server| texts.iter().any(|(text, _)| text == server))
            });
            for _ in 0..SETTLE_FRAMES {
                scene.step(Vec::new());
            }
            let output = scene.step(Vec::new());
            let cards = cards(&output, Tokens::resolve(scene.context()).card);
            assert_eq!(cards.len(), SECTION_COUNT, "{language} {width}: {cards:?}");
            let left = cards[0].left();
            let mut problem = |what: String| {
                found.insert(format!("{language} {width}: {what}"));
            };
            for card in &cards {
                if (card.left() - left).abs() > EDGE_TOLERANCE
                    || (card.right() - (width - PAGE_RIGHT)).abs() > EDGE_TOLERANCE
                {
                    problem(format!("card {:?} at {}", card.x_range(), card.top()));
                }
            }
            let texts = painted(&output)
                .into_iter()
                .filter(|(text, _)| !text.trim().is_empty())
                .map(|(text, rect)| (format!("text {text}"), rect));
            for (name, rect) in controls(&output).into_iter().chain(texts) {
                let is_in_column = cards.iter().any(|card| {
                    card.y_range().contains(rect.center().y) && rect.right() > left - PAGE_RIGHT
                });
                if is_in_column
                    && (rect.left() < left + CARD_INSET - EDGE_TOLERANCE
                        || rect.right() > width - PAGE_RIGHT - CARD_INSET + EDGE_TOLERANCE)
                {
                    problem(format!("{name} spans {:?}", rect.x_range()));
                }
            }
        }
    }
    assert!(found.is_empty(), "{} {found:#?}", found.len());
}
