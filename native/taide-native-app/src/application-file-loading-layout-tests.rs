use crate::application::inlay_hints_tests::{
    fixture_with_view_state, paint, quiesce_file_observations, wait,
};
use crate::application::project_rail_tests::node_rect;
use crate::application::*;
use taide_native_ui::button_audit;
use taide_native_ui::shell::{STATUS_HEIGHT, TAB_HEIGHT};

const TEXT: &str = "synthetic\n";
const BINARY: &[u8] = b"synthetic\0binary";
const WINDOW_HEIGHT: f32 = 700.0;
const TAB_BAR_BORDER_PROBE: f32 = 1.0;
const TAB_BAR_BORDER_WIDTH: f32 = 1.0;
const STACK_GAP: f32 = 8.0;
const TOLERANCE: f32 = 0.5;

fn pane(output: &egui::FullOutput, new_tab: &str) -> Option<egui::Rect> {
    let add = node_rect(output, new_tab, egui::Rect::EVERYTHING)?;
    let border = add.center().y + TAB_HEIGHT / 2.0;
    output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::LineSegment { points, .. }
                if points[0].y == points[1].y
                    && (points[0].y - border).abs() <= TAB_BAR_BORDER_PROBE
                    && points[0].x.min(points[1].x) < add.center().x
                    && points[0].x.max(points[1].x) > add.center().x =>
            {
                Some(egui::Rect::from_min_max(
                    egui::pos2(
                        points[0].x.min(points[1].x),
                        points[0].y + TAB_BAR_BORDER_WIDTH / 2.0,
                    ),
                    egui::pos2(points[0].x.max(points[1].x), WINDOW_HEIGHT - STATUS_HEIGHT),
                ))
            }
            _ => None,
        })
}

fn text_rect(output: &egui::FullOutput, text: &str) -> Option<egui::Rect> {
    output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(shape) if shape.galley.text() == text => {
                Some(shape.galley.rect.translate(shape.pos.to_vec2()))
            }
            _ => None,
        })
}

#[test]
fn 실제_app_바이너리_파일_탭은_원본_editor_pane처럼_안내_두_줄과_외부_열기_버튼을_탭_줄_아래_pane_가로세로_가운데에_8px_간격으로_그린다()
 {
    let mut fixture =
        fixture_with_view_state("--native-inlay-hints", false, |_, _, _| true, None, TEXT);
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    context.enable_accesskit();
    quiesce_file_observations(application, context, &fixture.project);
    std::fs::write(&fixture.peek_path, BINARY).unwrap();
    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::OpenFileTab {
            project: fixture.project.clone(),
            pane: None,
            path: fixture.peek_path.clone(),
            preview: false
        }
    )));
    wait(application, context, "refused", |application| {
        application
            .editor_state
            .refused
            .contains(&fixture.peek_path)
    });
    let message = |key: &str| presentation::message(&application.locale, key, &[]);
    let (cannot_open, detail, open_externally, new_tab) = (
        message("editor.cannotOpen"),
        message("editor.binaryOrTooLarge"),
        message("editor.openExternally"),
        message("tab.newTabMenu"),
    );
    paint(application, context, Vec::new());
    let output = paint(application, context, Vec::new());
    let area = pane(&output, &new_tab).expect("the pane below the tab bar");
    let findings = button_audit::empty_state_findings(&output, area);
    assert!(findings.is_empty(), "{area:?}: {findings:#?}");
    let button = button_audit::buttons(&output, area)
        .into_iter()
        .find(|button| button.label == open_externally)
        .expect("the Open Externally button inside the pane");
    let (Some(title), Some(detail)) = (
        text_rect(&output, &cannot_open),
        text_rect(&output, &detail),
    ) else {
        panic!("the two notice lines are drawn");
    };
    assert!(
        (detail.top() - title.bottom() - STACK_GAP).abs() <= TOLERANCE
            && (button.rect.top() - detail.bottom() - STACK_GAP).abs() <= TOLERANCE,
        "gap-2: {title:?} {detail:?} {:?}",
        button.rect
    );
    let block = title.union(detail).union(button.rect);
    assert!(
        (block.center() - area.center()).length() <= TOLERANCE,
        "{block:?} in {area:?}"
    );
}
