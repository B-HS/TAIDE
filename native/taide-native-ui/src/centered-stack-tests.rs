use super::*;
use egui::{Pos2, Sense, pos2, vec2};

const SCREEN: egui::Vec2 = vec2(640.0, 480.0);
const GAP: f32 = 8.0;
const TOLERANCE: f32 = 0.5;

#[test]
fn rows는_원본_flex_col_justify_center처럼_간격을_둔_묶음의_가운데를_영역_가운데에_두고_넘치면_양쪽으로_넘친다()
 {
    for (area, heights) in [
        (
            Rect::from_min_size(pos2(40.0, 30.0), vec2(500.0, 400.0)),
            [20.0, 16.0, 24.0],
        ),
        (
            Rect::from_min_size(pos2(0.0, 0.0), vec2(120.0, 40.0)),
            [20.0, 16.0, 24.0],
        ),
    ] {
        let rows = rows(area, heights, GAP);
        for (row, height) in rows.iter().zip(heights) {
            assert_eq!(row.x_range(), area.x_range());
            assert!((row.height() - height).abs() <= TOLERANCE, "{rows:?}");
        }
        for pair in rows.windows(2) {
            assert!(
                (pair[1].top() - pair[0].bottom() - GAP).abs() <= TOLERANCE,
                "{rows:?}"
            );
        }
        let block = rows[0].union(rows[2]);
        assert!(
            (block.center().y - area.center().y).abs() <= TOLERANCE,
            "{block:?} in {area:?}"
        );
    }
    assert_eq!(rows(Rect::from_min_size(Pos2::ZERO, SCREEN), [], GAP), []);
}

fn label_frame(context: &egui::Context, area: Rect, layout: Layout) -> egui::FullOutput {
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
            ..Default::default()
        },
        |ui| {
            ui.scope_builder(UiBuilder::new().max_rect(area).layout(layout), |ui| {
                ui.label(RichText::new("synthetic centered notice").size(14.0));
            });
        },
    );
    output.textures_delta.clear();
    output
}

#[test]
fn egui_top_down_가운데_main_align은_세로로_가운데가_아니라_위에_붙이고_centered_and_justified_글은_가운데에_둔다()
 {
    let context = egui::Context::default();
    let mut failures = Vec::new();
    for area in [
        Rect::from_min_size(pos2(40.0, 30.0), vec2(500.0, 400.0)),
        Rect::from_min_size(pos2(10.0, 20.0), vec2(200.0, 90.0)),
    ] {
        let top_down = Layout::top_down(Align::Center).with_main_align(Align::Center);
        let output = label_frame(&context, area, top_down);
        let block = crate::button_audit::content_block(&output, area);
        if block.is_none_or(|block| block.top() != area.top()) {
            failures.push(format!("top_down main_align center {block:?} in {area:?}"));
        }
        let justified = Layout::centered_and_justified(egui::Direction::TopDown);
        let output = label_frame(&context, area, justified);
        failures.extend(
            crate::button_audit::empty_state_findings(&output, area)
                .into_iter()
                .map(|finding| format!("centered_and_justified: {finding}")),
        );
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn place는_줄_안의_위젯을_가로_가운데에_두고_galley는_넘치는_글을_text_center로_줄바꿈한다() {
    let context = egui::Context::default();
    let row = Rect::from_min_size(pos2(100.0, 50.0), vec2(300.0, 24.0));
    let mut placed = None;
    let mut wrapped = None;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
            ..Default::default()
        },
        |ui| {
            placed = Some(place(ui, row, |ui| {
                ui.allocate_exact_size(vec2(60.0, 24.0), Sense::click()).0
            }));
            wrapped = Some(galley(
                ui,
                RichText::new("synthetic words that wrap inside a narrow row").size(12.0),
                120.0,
            ));
        },
    );
    output.textures_delta.clear();
    let placed = placed.unwrap();
    assert!(
        (placed.center().x - row.center().x).abs() <= TOLERANCE,
        "{placed:?}"
    );
    assert_eq!(placed.top(), row.top());
    let wrapped = wrapped.unwrap();
    assert!(wrapped.rows.len() > 1, "{:?}", wrapped.rect);
    assert!(wrapped.rect.width() <= 120.0 + TOLERANCE);
    assert_eq!(wrapped.job.halign, Align::Center);
}
