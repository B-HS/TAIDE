use std::time::{Duration, Instant};

use eframe::egui::{self, Color32, Rect, Shape, accesskit};
use taide_model::ids::ProjectId;
use taide_native_ui::command_registry::PaletteEntry;

use crate::application::NativeApplication;
use crate::application::project_rail_tests::{Fixture, isolated_state, launch, step};

const DEADLINE: Duration = Duration::from_secs(10);
const MIN_TEXTS: usize = 5;
const CHANGING_USAGE: &str = "CPU ";

#[derive(Clone, Debug, PartialEq)]
struct Painted {
    text: String,
    rect: Rect,
    color: Color32,
}

fn shell_texts(output: &egui::FullOutput) -> Vec<Painted> {
    fn collect(shape: &Shape, found: &mut Vec<Painted>) {
        match shape {
            Shape::Text(text) => {
                let Some(vertex) = text
                    .galley
                    .rows
                    .iter()
                    .find_map(|row| row.row.visuals.mesh.vertices.first())
                else {
                    return;
                };
                let color = if vertex.color == Color32::PLACEHOLDER {
                    text.fallback_color
                } else {
                    vertex.color
                };
                found.push(Painted {
                    text: text.galley.text().to_owned(),
                    rect: text.galley.rect.translate(text.pos.to_vec2()),
                    color: color.gamma_multiply(text.opacity_factor),
                });
            }
            Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, found)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    for clipped in &output.shapes {
        collect(&clipped.shape, &mut found);
    }
    found
}

fn settled(application: &mut NativeApplication, context: &egui::Context) -> egui::FullOutput {
    let deadline = Instant::now() + DEADLINE;
    let mut previous = Vec::new();
    loop {
        let output = step(application, context, Vec::new());
        let texts = shell_texts(&output);
        if texts.len() >= MIN_TEXTS && texts == previous {
            return output;
        }
        previous = texts;
        assert!(
            Instant::now() < deadline,
            "the window settled: {previous:?}"
        );
        crate::idle_step::idle(context);
    }
}

#[test]
fn 실제_app은_모달이_떠도_뒤_셸을_원본처럼_불투명하게_그리고_가림막만_덮으며_입력은_막는다() {
    let mut fixture = Fixture {
        directory: std::env::temp_dir()
            .join(format!("taide-native-modal-backdrop-{}", ProjectId::new())),
        application: None,
    };
    let data = fixture.directory.join("data");
    std::fs::create_dir_all(&data).unwrap();
    let context = launch(&mut fixture, isolated_state(data));
    let application = fixture.application.as_mut().unwrap();
    let mut shell = shell_texts(&settled(application, &context));
    shell.retain(|painted| !painted.text.starts_with(CHANGING_USAGE));
    let assert_shell_is_opaque = |output: &egui::FullOutput, modal: &str| {
        let behind = shell_texts(output);
        for text in &shell {
            assert!(
                behind.contains(text),
                "{modal}: {text:?} faded in {behind:#?}"
            );
        }
    };

    let controls = clickable_controls(&settled(application, &context));
    assert!(!controls.is_empty());
    let assert_shell_is_disabled = |output: &egui::FullOutput, modal: &str| {
        let nodes = accessible_nodes(output);
        for (id, label) in &controls {
            let node = nodes.iter().find(|(node, _)| node == id);
            assert!(
                node.is_some_and(|(_, node)| node.is_disabled()),
                "{modal}: {label:?} behind the modal still takes input"
            );
        }
    };

    application
        .commands_state
        .palette
        .open(&context, PaletteEntry::Commands);
    step(application, &context, Vec::new());
    let output = step(application, &context, Vec::new());
    assert!(application.commands_state.palette.is_open());
    assert_shell_is_opaque(&output, "palette");
    assert_shell_is_disabled(&output, "palette");
    let new_project = shell
        .iter()
        .find(|painted| painted.text == application_text(application, "app.openFolder"))
        .unwrap_or_else(|| panic!("no welcome button in {shell:?}"))
        .rect;
    assert!(
        context
            .layer_id_at(new_project.center())
            .is_some_and(|layer| layer.order != egui::Order::Background),
        "the shell behind the modal takes the pointer"
    );
    application.commands_state.palette.dismiss(&context);
    let released = clickable_controls(&settled(application, &context));
    let ids = |controls: &[(accesskit::NodeId, String)]| {
        controls.iter().map(|(id, _)| *id).collect::<Vec<_>>()
    };
    assert_eq!(
        ids(&released),
        ids(&controls),
        "the shell takes input again: {released:?}"
    );

    application.shell_state.system_usage.detail_open = true;
    step(application, &context, Vec::new());
    let output = step(application, &context, Vec::new());
    assert_shell_is_opaque(&output, "system usage");
    assert_shell_is_disabled(&output, "system usage");
}

fn accessible_nodes(output: &egui::FullOutput) -> &[(accesskit::NodeId, accesskit::Node)] {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .map_or(&[], |update| &update.nodes)
}

fn clickable_controls(output: &egui::FullOutput) -> Vec<(accesskit::NodeId, String)> {
    accessible_nodes(output)
        .iter()
        .filter(|(_, node)| node.supports_action(accesskit::Action::Click) && !node.is_disabled())
        .map(|(id, node)| (*id, node.label().unwrap_or_default().to_owned()))
        .collect()
}

fn application_text(application: &NativeApplication, key: &str) -> String {
    crate::presentation::message(&application.locale, key, &[])
}
