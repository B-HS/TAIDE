use crate::application::NativeApplication;
use crate::application::inlay_hints_tests::{body_view, fixture_with_language, paint};
use crate::application::project_rail_tests::{
    Fixture, insert_project, isolated_state, launch, project_ref, step,
};
use eframe::egui;
use std::time::{Duration, Instant};
use taide_model::ids::{PaneId, ProjectId, ShellSlotId};
use taide_model::layout::SplitDir;
use taide_model::project::ShellSlotTree;

const DEADLINE: Duration = Duration::from_secs(10);
const PROJECT_NAMES: [&str; 2] = ["alpha", "beta"];
const EVEN_SLOTS: [f32; 2] = [50.0, 50.0];
const GRIP_OFFSET: f32 = 3.0;
const EDGE_PROBE: f32 = 2.0;
const LINE_TOLERANCE: f32 = 0.01;
const GEOMETRY_FRAMES: usize = 16;
const MARKDOWN: &str = "# Divider\n\nplain words beside the preview\n";

fn hover(
    application: &mut NativeApplication,
    context: &egui::Context,
    position: egui::Pos2,
) -> egui::FullOutput {
    step(
        application,
        context,
        vec![egui::Event::PointerMoved(position)],
    );
    step(application, context, Vec::new())
}

fn primary(position: egui::Pos2, pressed: bool) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(position),
        egui::Event::PointerButton {
            pos: position,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}

fn hold_at(
    application: &mut NativeApplication,
    context: &egui::Context,
    from: egui::Pos2,
    to: egui::Pos2,
) -> egui::FullOutput {
    step(application, context, primary(from, true));
    step(application, context, vec![egui::Event::PointerMoved(to)]);
    step(application, context, Vec::new())
}

fn vertical_line_colors(output: &egui::FullOutput, x: f32) -> Vec<egui::Color32> {
    output
        .shapes
        .iter()
        .flat_map(|clipped| match &clipped.shape {
            egui::Shape::Vec(shapes) => shapes.iter().collect::<Vec<_>>(),
            shape => vec![shape],
        })
        .filter_map(|shape| match shape {
            egui::Shape::LineSegment { points, stroke }
                if points[0].x == points[1].x && (points[0].x - x).abs() <= LINE_TOLERANCE =>
            {
                Some(stroke.color)
            }
            _ => None,
        })
        .collect()
}

fn two_projects_side_by_side(name: &str) -> (Fixture, egui::Context) {
    let mut fixture = Fixture {
        directory: std::env::temp_dir().join(format!("taide-native-{name}-{}", ProjectId::new())),
        application: None,
    };
    let data = fixture.directory.join("data");
    std::fs::create_dir_all(&data).unwrap();
    let projects = [ProjectId::new(), ProjectId::new()];
    let slots = [ShellSlotId::new(), ShellSlotId::new()];
    let state = isolated_state(data);
    let mut references = Vec::new();
    for (id, project) in projects.iter().zip(PROJECT_NAMES) {
        let root = fixture.directory.join(project);
        std::fs::create_dir_all(&root).unwrap();
        let root = root.canonicalize().unwrap();
        insert_project(&state, id, &root, project, false);
        references.push(project_ref(id, &root, project));
    }
    {
        let mut session = state.session.write();
        session.projects = references;
        session.active_project = Some(projects[0].clone());
        session.shell_slots = Some(ShellSlotTree::Split {
            dir: SplitDir::Horizontal,
            children: projects
                .iter()
                .zip(&slots)
                .map(|(project, slot)| ShellSlotTree::Leaf {
                    slot_id: slot.clone(),
                    project_id: project.clone(),
                })
                .collect(),
            sizes: EVEN_SLOTS.to_vec(),
        });
        session.focused_shell_slot = Some(slots[0].clone());
    }
    let context = launch(&mut fixture, state);
    (fixture, context)
}

#[test]
fn 실제_app_나란히_연_두_프로젝트_사이_분할선은_hover와_옆_탐색기_위_누름영역과_끄는_동안_col_resize_커서를_낸다()
 {
    let (mut fixture, context) = two_projects_side_by_side("shell-divider-cursor");
    let application = fixture.application.as_mut().unwrap();
    let root: &[u32] = &[];
    let divider = egui::Id::new(("shell-split", root)).with(0usize);
    let deadline = Instant::now() + DEADLINE;
    while !(context.read_response(divider).is_some()
        && application.controller.snapshot().shell.tree
            == application.services.state.session.read().shell_slots)
    {
        assert!(Instant::now() < deadline, "the two slots are shown");
        step(application, &context, Vec::new());
    }
    step(application, &context, Vec::new());
    let target = context.read_response(divider).unwrap().rect;
    let mut findings = Vec::new();
    for (label, position) in [
        ("center", target.center()),
        (
            "beta explorer",
            target.center() + egui::vec2(GRIP_OFFSET, 0.0),
        ),
        (
            "alpha editor",
            target.center() - egui::vec2(GRIP_OFFSET, 0.0),
        ),
    ] {
        let cursor = hover(application, &context, position)
            .platform_output
            .cursor_icon;
        if cursor != egui::CursorIcon::ResizeColumn {
            findings.push(format!("{label} hover cursor {cursor:?}"));
        }
    }
    let leave = egui::pos2(
        context.content_rect().right() - EDGE_PROBE,
        target.center().y,
    );
    let over_beta_explorer = target.center() + egui::vec2(GRIP_OFFSET, 0.0);
    let held = hold_at(application, &context, over_beta_explorer, leave);
    step(application, &context, Vec::new());
    let moved = context.read_response(divider).unwrap().rect;
    assert!(
        moved.center().x > target.center().x && !moved.contains(leave),
        "the divider follows and stops short of the pointer: {target:?} -> {moved:?}, pointer {leave:?}"
    );
    if held.platform_output.cursor_icon != egui::CursorIcon::ResizeColumn {
        findings.push(format!(
            "dragged outside cursor {:?}",
            held.platform_output.cursor_icon
        ));
    }
    step(application, &context, primary(leave, false));
    assert!(findings.is_empty(), "{findings:#?}");
}

fn toggle_preview(application: &mut NativeApplication, context: &egui::Context, pane: &PaneId) {
    let position = application
        .editor_state
        .editor_markdown
        .geometry(context.viewport_id(), pane)
        .0
        .center();
    for pressed in [true, false] {
        paint(application, context, primary(position, pressed));
    }
    paint(application, context, Vec::new());
}

#[test]
fn 실제_app_markdown_편집기와_미리보기_사이_분할선은_hover와_양옆_누름영역과_끄는_동안_col_resize_커서와_ring_색을_낸다()
 {
    let mut fixture = fixture_with_language(MARKDOWN, "md");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let pane = application
        .store
        .views()
        .get(view)
        .unwrap()
        .key
        .pane
        .clone();
    assert!(
        (0..GEOMETRY_FRAMES).any(|_| {
            paint(application, &context, Vec::new());
            application
                .editor_state
                .surface
                .links
                .geometry(view)
                .is_some()
        }),
        "the editor is laid out"
    );
    toggle_preview(application, &context, &pane);
    let divider_x = |application: &NativeApplication| {
        let (_, editor, preview) = application
            .editor_state
            .editor_markdown
            .geometry(context.viewport_id(), &pane);
        let preview = preview.expect("the preview is open");
        (editor.right() + preview.left()) / 2.0
    };
    let (_, editor, _) = application
        .editor_state
        .editor_markdown
        .geometry(context.viewport_id(), &pane);
    let x = divider_x(application);
    let center = egui::pos2(x, editor.center().y);
    let colors = application.shell.colors;
    let mut findings = Vec::new();
    let resting = hover(application, &context, editor.left_top());
    let line = vertical_line_colors(&resting, x);
    if !line.contains(&colors.border) {
        findings.push(format!("resting line {line:?}"));
    }
    for (label, position) in [
        ("center", center),
        ("editor side", center - egui::vec2(GRIP_OFFSET, 0.0)),
        ("preview side", center + egui::vec2(GRIP_OFFSET, 0.0)),
    ] {
        let output = hover(application, &context, position);
        if output.platform_output.cursor_icon != egui::CursorIcon::ResizeColumn {
            findings.push(format!(
                "{label} hover cursor {:?}",
                output.platform_output.cursor_icon
            ));
        }
        let line = vertical_line_colors(&output, x);
        if !line.contains(&colors.focus_border) {
            findings.push(format!("{label} hover line {line:?}"));
        }
    }
    let leave = egui::pos2(editor.left() + EDGE_PROBE, center.y);
    let over_editor = center - egui::vec2(GRIP_OFFSET, 0.0);
    let held = hold_at(application, &context, over_editor, leave);
    let moved = divider_x(application);
    assert!(
        moved < x && (moved - leave.x).abs() > taide_native_ui::split::RESIZE_HIT_SIZE,
        "the divider follows and stops short of the pointer: {x} -> {moved}, pointer {leave:?}"
    );
    if held.platform_output.cursor_icon != egui::CursorIcon::ResizeColumn {
        findings.push(format!(
            "dragged outside cursor {:?}",
            held.platform_output.cursor_icon
        ));
    }
    paint(application, &context, primary(leave, false));
    assert!(findings.is_empty(), "{findings:#?}");
}
