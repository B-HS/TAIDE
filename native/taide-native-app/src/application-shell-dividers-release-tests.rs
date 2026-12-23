use super::shell_dividers_tests::{
    Axis, Painted, Surface, is_divider_color, leftmost, release_cases, release_findings,
    tall_dividers,
};
use super::shell_layout_tests::{TwoSlots, two_slots};
use crate::application::NativeApplication;
use crate::application::auxiliary_window_tests::{SingleWindow, single_window, viewport_of};
use crate::application::project_rail_tests::{node_rect, pointer, step};
use eframe::egui;
use std::time::{Duration, Instant};
use taide_native_ui::split::RESIZE_HIT_SIZE;

const DEADLINE: Duration = Duration::from_secs(10);
const EDGE_PROBE: f32 = 2.0;
const SAME_SPAN: f32 = 1.0;
const AUXILIARY_SLOT: u32 = 1;

pub(in crate::application) fn row_divider(
    context: &egui::Context,
    output: &egui::FullOutput,
    colors: [egui::Color32; 2],
    handle: egui::Id,
) -> Painted {
    let span = context.read_response(handle)?.rect.x_range();
    let lines = output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(shape)
                if is_divider_color(shape.fill, colors)
                    && shape.rect.height() <= RESIZE_HIT_SIZE
                    && (shape.rect.left() - span.min).abs() <= SAME_SPAN
                    && (shape.rect.right() - span.max).abs() <= SAME_SPAN =>
            {
                Some((shape.rect, shape.fill))
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    let [line] = lines[..] else {
        return None;
    };
    Some(line)
}

fn paint_until(
    application: &mut NativeApplication,
    context: &egui::Context,
    phase: &str,
    ready: impl Fn(&NativeApplication, &egui::FullOutput) -> bool,
) -> egui::FullOutput {
    let deadline = Instant::now() + DEADLINE;
    loop {
        let output = step(application, context, Vec::new());
        if ready(application, &output) {
            return output;
        }
        assert!(Instant::now() < deadline, "phase={phase}");
        crate::idle_step::idle(context);
    }
}

fn ring_colors(application: &NativeApplication) -> [egui::Color32; 2] {
    [
        application.shell.colors.border,
        application.shell.colors.focus_border,
    ]
}

#[test]
fn 실제_app_편집기_pane_분할선은_끌었다_놓으면_포인터가_선_위일때만_ring_색이고_누름이_준_초점으로_화살표_조절이_이어진다()
 {
    let TwoSlots {
        mut fixture,
        context,
        projects,
        split,
        ..
    } = two_slots("pane-divider-release");
    let application = fixture.application.as_mut().unwrap();
    let handle = egui::Id::new(("pane-split", &projects[0], &split)).with(0usize);
    let is_settled = |application: &NativeApplication| {
        application
            .controller
            .snapshot()
            .layouts
            .get(&projects[0])
            .is_some_and(|layout| {
                layout.revision == application.services.state.layouts.read()[&projects[0]].revision
            })
    };
    paint_until(application, &context, "two panes", |application, _| {
        context.read_response(handle).is_some() && is_settled(application)
    });
    let colors = ring_colors(application);
    let line = |_: &NativeApplication, output: &egui::FullOutput| {
        leftmost(tall_dividers(output, colors, true))
    };
    let resting = step(application, &context, Vec::new());
    let (painted, _) = line(application, &resting).expect("the pane divider");
    let hit = context.read_response(handle).unwrap().rect;
    assert!(
        (painted.center().x - hit.center().x).abs() <= SAME_SPAN,
        "the measured line is the pane divider: {painted:?} {hit:?}"
    );
    let far = context.content_rect().right() - EDGE_PROBE;
    let mut findings = Vec::new();
    for case in release_cases(far) {
        findings.extend(release_findings(
            application,
            &context,
            &Surface::ROOT_COLUMNS,
            (&line, &is_settled),
            (colors, handle),
            case,
        ));
    }
    assert!(findings.is_empty(), "{findings:#?}");
}

#[test]
fn 실제_app_problems_위_분리선은_끌었다_놓으면_포인터가_선_위일때만_ring_색이고_누름이_준_초점으로_화살표_조절이_이어진다()
 {
    let TwoSlots {
        mut fixture,
        context,
        slots,
        ..
    } = two_slots("problems-divider-release");
    let application = fixture.application.as_mut().unwrap();
    let label = taide_native_ui::presentation::message(
        &application.locale,
        "problems.toggleAriaLabel",
        &[],
    );
    let output = paint_until(application, &context, "status bar", |_, output| {
        node_rect(output, &label, egui::Rect::EVERYTHING).is_some()
    });
    let toggle = node_rect(&output, &label, egui::Rect::EVERYTHING).unwrap();
    step(
        application,
        &context,
        pointer(toggle.center(), egui::PointerButton::Primary),
    );
    let handle = egui::Id::new(("problems-divider", &slots[0]));
    paint_until(application, &context, "problems panel", |application, _| {
        application.editor_state.problems.is_open(&slots[0])
            && context.read_response(handle).is_some()
    });
    let colors = ring_colors(application);
    let line = |_: &NativeApplication, output: &egui::FullOutput| {
        row_divider(&context, output, colors, handle)
    };
    let surface = Surface {
        axis: Axis::Rows,
        viewport: egui::ViewportId::ROOT,
        paint: &step,
    };
    let far = context.content_rect().bottom() - EDGE_PROBE;
    let always = |_: &NativeApplication| true;
    let mut findings = Vec::new();
    for case in release_cases(far) {
        findings.extend(release_findings(
            application,
            &context,
            &surface,
            (&line, &always),
            (colors, handle),
            case,
        ));
    }
    assert!(findings.is_empty(), "{findings:#?}");
}

#[test]
fn 실제_app_보조_창_탐색기_분리선은_끌었다_놓으면_포인터가_선_위일때만_ring_색이고_누름이_준_초점으로_화살표_조절이_이어진다()
 {
    let SingleWindow {
        mut fixture,
        context,
        viewports,
        project,
        ..
    } = single_window("explorer-divider-release");
    let application = fixture.application.as_mut().unwrap();
    let viewport = viewport_of(application, &project, AUXILIARY_SLOT);
    let handle = egui::Id::new(("auxiliary-explorer-separator", &project, AUXILIARY_SLOT));
    let paint =
        |application: &mut NativeApplication, context: &egui::Context, events: Vec<egui::Event>| {
            viewports.borrow_mut().events.insert(viewport, events);
            let root = step(application, context, Vec::new());
            let mut output = viewports.borrow().outputs[&viewport].clone();
            output.viewport_output = root.viewport_output;
            output
        };
    let colors = ring_colors(application);
    let line = |_: &NativeApplication, output: &egui::FullOutput| {
        leftmost(tall_dividers(output, colors, false))
    };
    let resting = paint(application, &context, Vec::new());
    assert!(
        line(application, &resting).is_some(),
        "the auxiliary explorer separator is painted"
    );
    let surface = Surface {
        axis: Axis::Columns,
        viewport,
        paint: &paint,
    };
    let far = resting
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update
                .nodes
                .iter()
                .filter_map(|(_, node)| node.bounds())
                .map(|bounds| bounds.x1 as f32)
                .reduce(f32::max)
        })
        .expect("the auxiliary window's right edge")
        - EDGE_PROBE;
    let always = |_: &NativeApplication| true;
    let mut findings = Vec::new();
    for case in release_cases(far) {
        findings.extend(release_findings(
            application,
            &context,
            &surface,
            (&line, &always),
            (colors, handle),
            case,
        ));
    }
    assert!(findings.is_empty(), "{findings:#?}");
}
