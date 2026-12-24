use eframe::egui;
use taide_model::git::LogEntry;
use taide_native_ui::button_audit;

use super::base_tests::{
    Workspace, frame, has_text, nodes, settle, show_git, text, text_shapes, until,
};
use super::fixture;
use crate::application::NativeApplication;
use crate::application::domains::shell::shell_dividers_release_tests::row_divider;
use crate::application::domains::shell::shell_dividers_tests::{
    Axis, Surface, release_cases, release_findings,
};
use crate::application::inlay_hints_tests::key;
use crate::application::project_rail_tests::{isolated_state, launch};

const FILE: &str = "a.txt";
const FIRST: &str = "test(fixture): initial";
const SECOND: &str = "test(fixture): second";
const ONE: &str = "one\n";
const TWO: &str = "two\n";
const MISSING_REV: &str = "0123456789abcdef0123456789abcdef01234567";
const GRAPH_ID: &str = "graph";
const EDGE_PROBE: f32 = 2.0;
const PIXEL: f32 = 1.0;
const PRECISION: f32 = 0.1;
const ORIGINAL_W_96: f32 = 384.0;
const ORIGINAL_ENTRY_HEIGHT: f32 = 40.0;
const ORIGINAL_GRAPH_MIN: f32 = 120.0;
const ORIGINAL_GRAPH_COLLAPSED: f32 = 24.0;
const ORIGINAL_TEXT_SM: f32 = 14.0;

fn repository(name: &str) -> (Workspace, egui::Context) {
    let mut workspace = Workspace::new(name, &["alpha"]);
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    fixture::repository(&root, &empty, &[(FILE, ONE)]);
    std::fs::write(root.join(FILE), TWO).unwrap();
    workspace.git(0, &["commit", "-q", "-am", SECOND]);
    let state = workspace.state(isolated_state(workspace.data.clone()));
    let context = launch(&mut workspace.fixture, state);
    settle(workspace.fixture.application.as_mut().unwrap(), &context);
    (workspace, context)
}

fn button(output: &egui::FullOutput, label: &str) -> Option<egui::Rect> {
    nodes(output, label)
        .find(|(_, node)| node.role() == egui::accesskit::Role::Button)
        .map(|(rect, _)| rect)
}

fn drawer_id() -> egui::Id {
    egui::Id::new(("taide-file-history", egui::ViewportId::ROOT))
}

fn drawer(context: &egui::Context) -> egui::Rect {
    context
        .memory(|memory| memory.area_rect(drawer_id()))
        .expect("the file history panel")
}

fn drawer_only(
    output: &egui::FullOutput,
    drawer: egui::Rect,
    [title, message]: [&str; 2],
) -> egui::FullOutput {
    let painted = |wanted: &str| {
        output
            .shapes
            .iter()
            .position(|clipped| {
                matches!(&clipped.shape, egui::Shape::Text(text)
                    if text.galley.text() == wanted && drawer.contains(text.pos))
            })
            .unwrap_or_else(|| panic!("{wanted} in the panel"))
    };
    let mut shown = output.clone();
    shown.shapes = output.shapes[painted(title)..=painted(message)].to_vec();
    shown.platform_output.accesskit_update = None;
    shown
}

#[test]
fn 실제_app_파일_이력에서_고른_커밋의_diff가_실패하면_원본_commit_file_diff처럼_편집기_배경_위_본문_가운데에_안내를_놓고_로딩도_편집기_배경이다()
 {
    let (mut workspace, context) = repository("history-failure");
    let project = workspace.projects[0].clone();
    let path = workspace.roots[0]
        .canonicalize()
        .unwrap()
        .join(FILE)
        .to_str()
        .unwrap()
        .to_owned();
    let application = workspace.fixture.application.as_mut().unwrap();
    let window = egui::ViewportId::ROOT;
    application.git_state.histories.open(window, project, path);
    let layer = taide_native_ui::modal::layer_id(drawer_id());
    until(application, &context, "history entries", |_, output| {
        context
            .layer_transform_to_global(layer)
            .is_none_or(|transform| transform == egui::emath::TSTransform::IDENTITY)
            && [FIRST, SECOND]
                .iter()
                .all(|summary| button(output, summary).is_some())
    });
    let output = settle(application, &context);
    let mut findings = Vec::new();
    let [newest, oldest] = [SECOND, FIRST].map(|summary| button(&output, summary).unwrap());
    if (newest.height() - ORIGINAL_ENTRY_HEIGHT).abs() > PIXEL
        || (oldest.top() - newest.top() - ORIGINAL_ENTRY_HEIGHT).abs() > f32::EPSILON
    {
        findings.push(format!("h-10 entries are stacked at {newest:?} {oldest:?}"));
    }

    application.git_state.histories.apply(
        window,
        crate::git_history::Action::Select(LogEntry {
            id: MISSING_REV.into(),
            parents: Vec::new(),
            summary: SECOND.into(),
            author: String::new(),
            time_unix: 0.0,
            refs: Vec::new(),
        }),
    );
    let failed = text(application, "editor.diffLoadFailed");
    let background = application.git_state.diff_appearance.unwrap().background;
    let loading = frame(application, &context, Vec::new());
    assert!(!has_text(&loading, &failed), "the diff is still loading");
    until(application, &context, "failed diff", |_, output| {
        has_text(output, &failed)
    });
    let output = settle(application, &context);
    let screen = context.content_rect();
    let border_box = egui::Rect::from_min_max(
        egui::pos2(screen.right() - ORIGINAL_W_96, screen.top()),
        screen.max,
    );
    let panel = drawer(&context);
    if (panel.min - border_box.min).length() > PRECISION
        || (panel.max - border_box.max).length() > PRECISION
    {
        findings.push(format!("w-96 h-full border-box is {panel:?}"));
    }
    let body = egui::Rect::from_min_max(
        border_box.min + egui::vec2(PIXEL, PIXEL + crate::git_history::HEADER_HEIGHT),
        border_box.max - egui::Vec2::splat(PIXEL),
    );
    for (phase, output) in [("loading", &loading), ("failure", &output)] {
        if !output.shapes.iter().any(|clipped| {
            matches!(&clipped.shape, egui::Shape::Rect(rect)
                if rect.fill == background
                    && (rect.rect.min - body.min).length() <= PRECISION
                    && (rect.rect.max - body.max).length() <= PRECISION)
        }) {
            findings.push(format!("{phase}: no bg-editor-background over {body:?}"));
        }
    }
    findings.extend(button_audit::empty_state_findings(
        &drawer_only(&output, panel, [FILE, &failed]),
        body,
    ));
    let size = text_shapes(&output, &failed)
        .next()
        .unwrap()
        .galley
        .job
        .sections[0]
        .format
        .font_id
        .size;
    if size != ORIGINAL_TEXT_SM {
        findings.push(format!("text-sm is {size}"));
    }
    assert!(findings.is_empty(), "{findings:#?}");
}

fn graph_size(application: &NativeApplication) -> u32 {
    application
        .services
        .state
        .settings
        .read()
        .git_graph_panel_size_px
}

fn is_graph_collapsed(application: &NativeApplication) -> bool {
    application
        .services
        .state
        .settings
        .read()
        .git_sections_collapsed
        .iter()
        .any(|id| id == GRAPH_ID)
}

fn is_saved(application: &NativeApplication) -> bool {
    application
        .git_state
        .panels
        .next_resize(crate::git_scm::Instant::now())
        .is_none()
}

fn open_graph(
    application: &mut NativeApplication,
    context: &egui::Context,
) -> (egui::Id, egui::FullOutput) {
    show_git(application, context);
    let graph = text(application, "git.graph");
    until(application, context, "graph rows", |_, output| {
        button(output, &graph).is_some() && button(output, SECOND).is_some()
    });
    let output = settle(application, context);
    let header = button(&output, &graph).unwrap();
    let position = egui::pos2(header.center().x, header.top() - PIXEL / 2.0);
    frame(
        application,
        context,
        vec![egui::Event::PointerMoved(position)],
    );
    let output = settle(application, context);
    let handle = context
        .interaction_snapshot(|snapshot| snapshot.hovered.iter().copied().collect::<Vec<_>>())
        .into_iter()
        .find(|id| {
            context
                .read_response(*id)
                .is_some_and(|response| response.sense.senses_drag())
        })
        .expect("the graph separator is under the pointer");
    (handle, output)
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

#[test]
fn 실제_app_그래프_분리선은_누르기만_하면_저장하지_않고_초점을_얻어_화살표_높이를_120ms_뒤_저장하며_키보드_접힘은_접힘만_기록한다()
 {
    let (mut workspace, context) = repository("graph-keyboard");
    let application = workspace.fixture.application.as_mut().unwrap();
    let (handle, output) = open_graph(application, &context);
    let graph = text(application, "git.graph");
    let initial = graph_size(application);
    let resting = button(&output, &graph).unwrap();
    let bottom = resting.top() + initial as f32;
    let position = context.read_response(handle).unwrap().rect.center();
    let mut findings = Vec::new();

    frame(application, &context, primary(position, true));
    frame(application, &context, primary(position, false));
    if !is_saved(application) {
        findings.push("a press without a move waits to save the same height".to_owned());
    }
    settle(application, &context);
    if !context.memory(|memory| memory.has_focus(handle)) {
        findings.push("the press left the separator unfocused".to_owned());
        context.memory_mut(|memory| memory.request_focus(handle));
        settle(application, &context);
    }

    let mut press = |application: &mut NativeApplication, pressed: egui::Key| {
        frame(application, &context, key(pressed, egui::Modifiers::NONE));
        let is_waiting = !is_saved(application);
        let output = settle(application, &context);
        if !context.memory(|memory| memory.has_focus(handle)) {
            findings.push(format!("{pressed:?} moved the focus"));
            context.memory_mut(|memory| memory.request_focus(handle));
            settle(application, &context);
        }
        (bottom - button(&output, &graph).unwrap().top(), is_waiting)
    };
    let (raised, is_waiting) = press(application, egui::Key::ArrowUp);
    until(application, &context, "raised height", |application, _| {
        graph_size(application) != initial
    });
    let after_up = (raised, is_waiting, graph_size(application));
    let (collapsed, _) = press(application, egui::Key::End);
    until(application, &context, "collapse", |application, _| {
        is_saved(application) && is_graph_collapsed(application)
    });
    let after_end = (
        collapsed,
        is_graph_collapsed(application),
        graph_size(application),
    );
    let (expanded, _) = press(application, egui::Key::ArrowUp);
    until(application, &context, "expansion", |application, _| {
        is_saved(application) && !is_graph_collapsed(application)
    });
    let after_expand = (
        expanded,
        is_graph_collapsed(application),
        graph_size(application),
    );

    let step = raised - initial as f32;
    if step <= PIXEL || !after_up.1 || after_up.2 != raised.round() as u32 {
        findings.push(format!("ArrowUp from {initial}: {after_up:?}"));
    }
    if (after_end.0 - ORIGINAL_GRAPH_COLLAPSED).abs() > PIXEL
        || !after_end.1
        || after_end.2 != after_up.2
    {
        findings.push(format!("End records only the collapse: {after_end:?}"));
    }
    if (expanded - ORIGINAL_GRAPH_MIN.max(step)).abs() > PIXEL
        || after_expand.1
        || after_expand.2 != after_up.2
    {
        findings.push(format!(
            "ArrowUp from the collapse opens at the minimum and records only that: {after_expand:?}"
        ));
    }
    assert!(findings.is_empty(), "{findings:#?}");
}

#[test]
fn 실제_app_그래프_분리선은_끌었다_놓으면_포인터가_선_위일때만_ring_색이고_누름이_준_초점으로_화살표_조절이_이어진다()
 {
    let (mut workspace, context) = repository("graph-release");
    let application = workspace.fixture.application.as_mut().unwrap();
    let (handle, _) = open_graph(application, &context);
    let colors = [
        application.shell.colors.border,
        application.shell.colors.focus_border,
    ];
    let line = |_: &NativeApplication, output: &egui::FullOutput| {
        row_divider(&context, output, colors, handle)
    };
    let surface = Surface {
        axis: Axis::Rows,
        viewport: egui::ViewportId::ROOT,
        paint: &frame,
    };
    let far = context.content_rect().bottom() - EDGE_PROBE;
    let mut findings = Vec::new();
    for case in release_cases(far) {
        findings.extend(release_findings(
            application,
            &context,
            &surface,
            (&line, &is_saved),
            (colors, handle),
            case,
        ));
    }
    assert!(findings.is_empty(), "{findings:#?}");
}
