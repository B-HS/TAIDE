use crate::application::NativeApplication;
use crate::application::inlay_hints_tests::{body_view, fixture_with_language, key, paint};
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
const RELEASE_DELTA: f32 = 30.0;
const AWAY_DISTANCE: f32 = 60.0;
const MIN_LINE_LENGTH: f32 = 300.0;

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
        crate::idle_step::idle(&context);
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
    let surface = Surface::ROOT_COLUMNS;
    let resting = surface.hover(application, &context, editor.left_top());
    let line = vertical_line_colors(&resting, x);
    if !line.contains(&colors.border) {
        findings.push(format!("resting line {line:?}"));
    }
    for (label, position, color) in [
        ("center", center, colors.focus_border),
        (
            "editor side",
            center - egui::vec2(GRIP_OFFSET, 0.0),
            colors.border,
        ),
        (
            "preview side",
            center + egui::vec2(GRIP_OFFSET, 0.0),
            colors.border,
        ),
    ] {
        let output = surface.hover(application, &context, position);
        if output.platform_output.cursor_icon != egui::CursorIcon::ResizeColumn {
            findings.push(format!(
                "{label} hover cursor {:?}",
                output.platform_output.cursor_icon
            ));
        }
        let line = vertical_line_colors(&output, x);
        if !line.contains(&color) {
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

pub(in crate::application) type Painted = Option<(egui::Rect, egui::Color32)>;

#[derive(Clone, Copy)]
pub(in crate::application) enum Release {
    By(f32),
    At(f32),
}

type Locate<'a> = &'a dyn Fn(&NativeApplication, &egui::FullOutput) -> Painted;
type IsSettled<'a> = &'a dyn Fn(&NativeApplication) -> bool;
type Paint<'a> =
    &'a dyn Fn(&mut NativeApplication, &egui::Context, Vec<egui::Event>) -> egui::FullOutput;

#[derive(Clone, Copy)]
pub(in crate::application) enum Axis {
    Columns,
    Rows,
}

impl Axis {
    fn of(self, position: egui::Pos2) -> f32 {
        match self {
            Self::Columns => position.x,
            Self::Rows => position.y,
        }
    }

    fn offset(self, distance: f32) -> egui::Vec2 {
        match self {
            Self::Columns => egui::vec2(distance, 0.0),
            Self::Rows => egui::vec2(0.0, distance),
        }
    }

    fn back_key(self) -> egui::Key {
        match self {
            Self::Columns => egui::Key::ArrowLeft,
            Self::Rows => egui::Key::ArrowUp,
        }
    }
}

fn settled(
    application: &mut NativeApplication,
    context: &egui::Context,
    paint: Paint<'_>,
) -> egui::FullOutput {
    let deadline = Instant::now() + DEADLINE;
    loop {
        let output = paint(application, context, Vec::new());
        if !asks_for_frame(&output) {
            return output;
        }
        assert!(Instant::now() < deadline, "the frames settle");
        crate::idle_step::idle(context);
    }
}

fn asks_for_frame(output: &egui::FullOutput) -> bool {
    output
        .viewport_output
        .values()
        .any(|viewport| viewport.repaint_delay.is_zero())
}

pub(in crate::application) fn is_divider_color(
    color: egui::Color32,
    [border, ring]: [egui::Color32; 2],
) -> bool {
    let (color, border, ring) = (color.to_array(), border.to_array(), ring.to_array());
    (0..color.len()).all(|channel| {
        let (low, high) = (
            border[channel].min(ring[channel]),
            border[channel].max(ring[channel]),
        );
        (low..=high).contains(&color[channel])
    })
}

fn color_distance(left: egui::Color32, right: egui::Color32) -> u32 {
    left.to_array()
        .into_iter()
        .zip(right.to_array())
        .map(|(left, right)| u32::from(left.abs_diff(right)))
        .sum()
}

pub(in crate::application) struct Surface<'a> {
    pub(in crate::application) axis: Axis,
    pub(in crate::application) viewport: egui::ViewportId,
    pub(in crate::application) paint: Paint<'a>,
}

impl Surface<'_> {
    pub(in crate::application) const ROOT_COLUMNS: Self = Surface {
        axis: Axis::Columns,
        viewport: egui::ViewportId::ROOT,
        paint: &step,
    };

    fn hover(
        &self,
        application: &mut NativeApplication,
        context: &egui::Context,
        position: egui::Pos2,
    ) -> egui::FullOutput {
        (self.paint)(
            application,
            context,
            vec![egui::Event::PointerMoved(position)],
        );
        settled(application, context, self.paint)
    }

    fn is_focused(
        &self,
        context: &egui::Context,
        output: &egui::FullOutput,
        handle: egui::Id,
    ) -> bool {
        if self.viewport == egui::ViewportId::ROOT {
            return context.memory(|memory| memory.has_focus(handle));
        }
        output
            .platform_output
            .accesskit_update
            .as_ref()
            .is_some_and(|update| update.focus == handle.accesskit_id())
    }
}

pub(in crate::application) fn tall_dividers(
    output: &egui::FullOutput,
    colors: [egui::Color32; 2],
    is_line: bool,
) -> Vec<(egui::Rect, egui::Color32)> {
    output
        .shapes
        .iter()
        .flat_map(|clipped| match &clipped.shape {
            egui::Shape::Vec(shapes) => shapes.iter().collect::<Vec<_>>(),
            shape => vec![shape],
        })
        .filter_map(|shape| match shape {
            egui::Shape::LineSegment { points, stroke }
                if is_line && points[0].x == points[1].x =>
            {
                Some((
                    egui::Rect::from_x_y_ranges(
                        points[0].x - stroke.width / 2.0..=points[0].x + stroke.width / 2.0,
                        points[0].y.min(points[1].y)..=points[0].y.max(points[1].y),
                    ),
                    stroke.color,
                ))
            }
            egui::Shape::Rect(shape) if !is_line && shape.rect.width() < shape.rect.height() => {
                Some((shape.rect, shape.fill))
            }
            _ => None,
        })
        .filter(|(rect, color)| {
            is_divider_color(*color, colors)
                && rect.height() > MIN_LINE_LENGTH
                && rect.left() > taide_native_ui::shell::PROJECT_RAIL_WIDTH
        })
        .collect()
}

pub(in crate::application) fn leftmost(dividers: Vec<(egui::Rect, egui::Color32)>) -> Painted {
    dividers
        .into_iter()
        .min_by(|left, right| left.0.left().total_cmp(&right.0.left()))
}

fn settled_slots(application: &NativeApplication) -> bool {
    application.controller.snapshot().shell.tree
        == application.services.state.session.read().shell_slots
}

pub(in crate::application) fn release_findings(
    application: &mut NativeApplication,
    context: &egui::Context,
    surface: &Surface<'_>,
    (locate, is_settled): (Locate<'_>, IsSettled<'_>),
    ([border, ring], handle): ([egui::Color32; 2], egui::Id),
    (label, offset, release): (&str, f32, Release),
) -> Vec<String> {
    let mut findings = Vec::new();
    let (axis, paint) = (surface.axis, surface.paint);
    let check = |findings: &mut Vec<String>,
                 phase: &str,
                 application: &NativeApplication,
                 output: &egui::FullOutput,
                 (pointer, before): (egui::Pos2, Option<egui::Color32>)| {
        let Some((line, color)) = locate(application, output) else {
            findings.push(format!("{label} {phase}: no divider painted"));
            return None;
        };
        let expected = if line.contains(pointer) { ring } else { border };
        let is_right = match before {
            Some(before) => color_distance(color, expected) <= color_distance(before, expected),
            None => color == expected,
        };
        if !is_right {
            findings.push(format!(
                "{label} {phase}: {color:?} after {before:?} for pointer {pointer:?} and line {line:?}"
            ));
        }
        Some((line, color))
    };
    let resting = paint(application, context, Vec::new());
    let (line, _) = locate(application, &resting).expect("the divider is painted");
    let press = line.center() + axis.offset(offset);
    let release = press
        + axis.offset(match release {
            Release::By(delta) => delta,
            Release::At(position) => position - axis.of(press),
        });
    surface.hover(application, context, press);
    paint(application, context, primary(press, true));
    paint(
        application,
        context,
        vec![egui::Event::PointerMoved(release)],
    );
    let deadline = Instant::now() + DEADLINE;
    loop {
        let held = paint(application, context, Vec::new());
        if locate(application, &held).is_some_and(|(_, color)| color == ring) {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "{label}: the held divider takes the ring color"
        );
        crate::idle_step::idle(context);
    }
    let mut output = paint(application, context, primary(release, false));
    let mut drawn = check(
        &mut findings,
        "release frame",
        application,
        &output,
        (release, Some(ring)),
    );
    let deadline = Instant::now() + DEADLINE;
    let mut frames = 0;
    while asks_for_frame(&output) || !is_settled(application) {
        assert!(
            Instant::now() < deadline,
            "{label}: frames after the release"
        );
        output = paint(application, context, Vec::new());
        frames += 1;
        drawn = check(
            &mut findings,
            &format!("frame {frames} after the release"),
            application,
            &output,
            (release, drawn.map(|(_, color)| color).or(Some(ring))),
        );
        crate::idle_step::idle(context);
    }
    let extra = paint(application, context, Vec::new());
    let next = check(
        &mut findings,
        "next frame",
        application,
        &extra,
        (release, None),
    );
    if drawn.map(|(_, color)| color) != next.map(|(_, color)| color) {
        findings.push(format!(
            "{label}: the last frame drawn shows {drawn:?} but the next one {next:?}"
        ));
    }
    if !surface.is_focused(context, &extra, handle) {
        findings.push(format!("{label}: the press left the divider unfocused"));
    }
    let before = next.map(|(line, _)| axis.of(line.center()));
    let back = axis.back_key();
    paint(application, context, key(back, egui::Modifiers::NONE));
    let deadline = Instant::now() + DEADLINE;
    loop {
        let output = paint(application, context, Vec::new());
        let now = locate(application, &output).map(|(line, _)| axis.of(line.center()));
        if now.zip(before).is_some_and(|(now, before)| now < before) && is_settled(application) {
            break;
        }
        if Instant::now() >= deadline {
            findings.push(format!(
                "{label}: {back:?} after the release did not resize from {before:?}"
            ));
            break;
        }
        crate::idle_step::idle(context);
    }
    let output = paint(application, context, Vec::new());
    let Some((line, _)) = locate(application, &output) else {
        findings.push(format!("{label}: no divider after {back:?}"));
        return findings;
    };
    let away = release + axis.offset(axis.of(line.min) - AWAY_DISTANCE - axis.of(release));
    let output = surface.hover(application, context, away);
    check(
        &mut findings,
        "pointer moved away",
        application,
        &output,
        (away, None),
    );
    findings
}

pub(in crate::application) fn release_cases(far: f32) -> [(&'static str, f32, Release); 3] {
    [
        ("off the line", GRIP_OFFSET, Release::By(RELEASE_DELTA)),
        ("on the line", 0.0, Release::By(RELEASE_DELTA)),
        ("past the limit", 0.0, Release::At(far)),
    ]
}

#[test]
fn 실제_app_프로젝트_사이_분할선과_탐색기_분리선은_끌었다_놓으면_포인터가_선_위일때만_ring_색이고_누름이_준_초점으로_화살표_조절이_이어진다()
 {
    let (mut fixture, context) = two_projects_side_by_side("shell-divider-release");
    let application = fixture.application.as_mut().unwrap();
    let deadline = Instant::now() + DEADLINE;
    while !settled_slots(application) {
        assert!(Instant::now() < deadline, "the two slots are shown");
        step(application, &context, Vec::new());
        crate::idle_step::idle(&context);
    }
    let colors = [
        application.shell.colors.border,
        application.shell.colors.focus_border,
    ];
    let root: &[u32] = &[];
    let slot_divider = egui::Id::new(("shell-split", root)).with(0usize);
    let alpha_slot = application
        .controller
        .snapshot()
        .shell
        .focused
        .clone()
        .unwrap();
    let explorer_separator = egui::Id::new(("explorer-separator", &alpha_slot));
    let far = context.content_rect().right() - EDGE_PROBE;
    let slot_line = |_: &NativeApplication, output: &egui::FullOutput| {
        leftmost(tall_dividers(output, colors, true))
    };
    let separator = |_: &NativeApplication, output: &egui::FullOutput| {
        leftmost(tall_dividers(output, colors, false))
    };
    let always = |_: &NativeApplication| true;
    let mut findings = Vec::new();
    for case in release_cases(far) {
        findings.extend(release_findings(
            application,
            &context,
            &Surface::ROOT_COLUMNS,
            (&slot_line, &settled_slots),
            (colors, slot_divider),
            case,
        ));
    }
    for case in release_cases(far) {
        findings.extend(release_findings(
            application,
            &context,
            &Surface::ROOT_COLUMNS,
            (&separator, &always),
            (colors, explorer_separator),
            case,
        ));
    }
    assert!(findings.is_empty(), "{findings:#?}");
}

#[test]
fn 실제_app_markdown_편집기와_미리보기_사이_분할선은_끌었다_놓으면_포인터가_선_위일때만_ring_색이고_누름이_준_초점으로_화살표_조절이_이어진다()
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
    let colors = [
        application.shell.colors.border,
        application.shell.colors.focus_border,
    ];
    let viewport = context.viewport_id();
    let divider = |application: &NativeApplication, output: &egui::FullOutput| {
        let (_, editor, preview) = application
            .editor_state
            .editor_markdown
            .geometry(viewport, &pane);
        let line = egui::Rect::from_x_y_ranges(editor.right()..=preview?.left(), editor.y_range());
        let [color] = vertical_line_colors(output, line.center().x)[..] else {
            return None;
        };
        Some((line, color))
    };
    let handle = egui::Id::new(("markdown-divider", (viewport, pane.clone())));
    let far = context.content_rect().right() - EDGE_PROBE;
    let always = |_: &NativeApplication| true;
    let mut findings = Vec::new();
    for case in release_cases(far) {
        findings.extend(release_findings(
            application,
            &context,
            &Surface::ROOT_COLUMNS,
            (&divider, &always),
            (colors, handle),
            case,
        ));
    }
    assert!(findings.is_empty(), "{findings:#?}");
}
