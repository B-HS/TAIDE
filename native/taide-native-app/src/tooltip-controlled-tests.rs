use super::*;
use eframe::egui::{self, Color32, Context, Event, Id, Pos2, Rect, ViewportId};
use std::collections::HashMap;

const SCREEN: egui::Vec2 = egui::vec2(640.0, 480.0);
const NORMAL: Rect = Rect::from_min_max(egui::pos2(80.0, 80.0), egui::pos2(104.0, 104.0));
const INPUT: Rect = Rect::from_min_max(egui::pos2(240.0, 200.0), egui::pos2(360.0, 224.0));
const OPENED: f64 = 0.4;
const FOCUSED: f64 = 0.5;

#[test]
fn controlled_tooltip은_오류없는_input의_focus_열기시도로_기존_tooltip을_닫는다() {
    let context = Context::default();
    context.enable_accesskit();
    let provider = Provider::default();
    let appearance = Appearance::inspection_new(Color32::BLACK, Color32::GRAY, Color32::WHITE);
    let normal = Id::new("controlled-graph-normal");
    let input = Id::new("controlled-graph-input");
    let locale = taide_model::locale::ResolvedLocale {
        id: "en".into(),
        name: "English".into(),
        warnings: Vec::new(),
        messages: Default::default(),
    };
    let render = |time, events| {
        let mut output = context.run_ui(
            egui::RawInput {
                time: Some(time),
                events,
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
                ..Default::default()
            },
            |ui| {
                provider.begin_frame(ui.ctx());
                let response = ui.interact(NORMAL, normal, egui::Sense::click());
                provider.show(
                    &response,
                    "Normal tooltip",
                    egui::RectAlign::TOP,
                    &appearance,
                );
                let response = ui.interact(INPUT, input, egui::Sense::click());
                response.widget_info(|| egui::WidgetInfo::text_edit(true, "", "", ""));
                crate::explorer_toolbar::show_tooltips(
                    &crate::explorer::Output {
                        actions: Vec::new(),
                        rows: HashMap::new(),
                        icons: HashMap::new(),
                        draft_icon: None,
                        icon_error: None,
                        input: Some(response),
                        validation_error: None,
                        toolbar: HashMap::new(),
                        menu: HashMap::new(),
                        blank: None,
                        reopen: None,
                    },
                    &locale,
                    &provider,
                    &appearance,
                );
                provider.finish_frame(ui.ctx());
            },
        );
        output.textures_delta.clear();
        output
    };
    render(0.0, Vec::new());
    render(0.0, vec![Event::PointerMoved(NORMAL.center())]);
    render(OPENED, Vec::new());
    assert_eq!(
        provider.inspection_open_trigger(ViewportId::ROOT).unwrap(),
        Some(normal)
    );
    context.memory_mut(|memory| memory.request_focus(input));
    let output = render(FOCUSED, Vec::new());
    assert!(
        provider
            .inspection_open_trigger(ViewportId::ROOT)
            .unwrap()
            .is_none(),
        "controlled open=false still emits a global open attempt on focus"
    );
    let nodes = &output
        .platform_output
        .accesskit_update
        .as_ref()
        .unwrap()
        .nodes;
    let node = &nodes
        .iter()
        .find(|(id, _)| *id == input.accesskit_id())
        .unwrap()
        .1;
    assert!(node.described_by().is_empty());
    let normal_node = &nodes
        .iter()
        .find(|(id, _)| *id == normal.accesskit_id())
        .unwrap()
        .1;
    assert!(
        normal_node.described_by().is_empty(),
        "global close must update the already-registered trigger in the same pass"
    );
    assert!(
        !nodes
            .iter()
            .any(|(_, node)| node.role() == egui::accesskit::Role::Tooltip
                && node.label() == Some("Validation error"))
    );
}
