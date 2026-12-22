use crate::application::NativeApplication;
use crate::application::project_rail_tests::{
    Fixture, insert_project, isolated_state, launch, node_rect, pointer, project_ref, step,
};
use eframe::egui;
use std::path::Path;
use std::time::{Duration, Instant};
use taide_model::error::AppError;
use taide_model::ids::{PaneId, ProjectId, ShellSlotId, TabId};
use taide_model::layout::{PaneNode, SplitDir, Tab, TabKind};
use taide_model::project::{ShellSlotEdge, ShellSlotTree};
use taide_native_ui::commands::{ShellIntent, ShellMutation};
use taide_native_ui::shell::{EXPLORER_DEFAULT_WIDTH, EXPLORER_MIN_WIDTH};
use taide_native_ui::toast::Kind;

const DEADLINE: Duration = Duration::from_secs(10);
const DRAG_DISTANCE: f32 = 40.0;
const CONTENT_PROBE: f32 = 80.0;
const EQUAL_HALF_PERCENT: f32 = 50.0;
const PERCENT_TOTAL: f32 = 100.0;
const PERCENT_TOLERANCE: f32 = 0.001;
const PROJECT_NAMES: [&str; 2] = ["alpha", "beta"];
const PANE_FILES: [&str; 2] = ["left.txt", "right.txt"];

pub(super) struct TwoSlots {
    pub(super) fixture: Fixture,
    pub(super) context: egui::Context,
    pub(super) projects: [ProjectId; 2],
    pub(super) slots: [ShellSlotId; 2],
    pub(super) split: PaneId,
    panes: [PaneId; 2],
}

fn file_leaf(path: &Path) -> PaneNode {
    let tab = Tab {
        id: TabId::new(),
        kind: TabKind::File {
            path: path.to_str().unwrap().into(),
        },
        title: path.file_name().unwrap().to_str().unwrap().into(),
        pinned: false,
        preview: false,
        dirty: false,
        view_state: None,
    };
    PaneNode::Leaf {
        id: PaneId::new(),
        active: Some(tab.id.clone()),
        tabs: vec![tab],
    }
}

fn pane_id(node: &PaneNode) -> PaneId {
    match node {
        PaneNode::Leaf { id, .. } | PaneNode::Split { id, .. } => id.clone(),
    }
}

/// Two projects side by side in two slots, the first focused and its editor split into two file
/// panes.
pub(super) fn two_slots(name: &str) -> TwoSlots {
    let mut fixture = Fixture {
        directory: std::env::temp_dir().join(format!("taide-native-{name}-{}", ProjectId::new())),
        application: None,
    };
    let data = fixture.directory.join("data");
    std::fs::create_dir_all(&data).unwrap();
    let roots = PROJECT_NAMES.map(|project| {
        let root = fixture.directory.join(project);
        std::fs::create_dir_all(&root).unwrap();
        root.canonicalize().unwrap()
    });
    let projects = [ProjectId::new(), ProjectId::new()];
    let slots = [ShellSlotId::new(), ShellSlotId::new()];
    let state = isolated_state(data);
    for ((id, root), project) in projects.iter().zip(&roots).zip(PROJECT_NAMES) {
        insert_project(&state, id, root, project, false);
    }
    let children: Vec<PaneNode> = PANE_FILES
        .iter()
        .map(|file| {
            let path = roots[0].join(file);
            std::fs::write(&path, file).unwrap();
            file_leaf(&path)
        })
        .collect();
    let panes = [pane_id(&children[0]), pane_id(&children[1])];
    let split = PaneId::new();
    {
        let mut layouts = state.layouts.write();
        let layout = layouts.get_mut(&projects[0]).unwrap();
        layout.root = PaneNode::Split {
            id: split.clone(),
            dir: SplitDir::Horizontal,
            children,
            sizes: vec![EQUAL_HALF_PERCENT, EQUAL_HALF_PERCENT],
        };
        layout.focused_pane = panes[0].clone();
    }
    {
        let mut session = state.session.write();
        session.projects = projects
            .iter()
            .zip(&roots)
            .zip(PROJECT_NAMES)
            .map(|((id, root), project)| project_ref(id, root, project))
            .collect();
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
            sizes: vec![EQUAL_HALF_PERCENT, EQUAL_HALF_PERCENT],
        });
        session.focused_shell_slot = Some(slots[0].clone());
    }
    let context = launch(&mut fixture, state);
    TwoSlots {
        fixture,
        context,
        projects,
        slots,
        split,
        panes,
    }
}

fn paint_until(
    application: &mut NativeApplication,
    context: &egui::Context,
    phase: &str,
    ready: impl Fn(&NativeApplication, &egui::FullOutput) -> bool,
) -> egui::FullOutput {
    paint_until_described(application, context, phase, ready, |_| String::new())
}

fn paint_until_described(
    application: &mut NativeApplication,
    context: &egui::Context,
    phase: &str,
    ready: impl Fn(&NativeApplication, &egui::FullOutput) -> bool,
    describe: impl Fn(&NativeApplication) -> String,
) -> egui::FullOutput {
    let deadline = Instant::now() + DEADLINE;
    let mut frames = 0usize;
    loop {
        let output = step(application, context, Vec::new());
        frames += 1;
        if ready(application, &output) {
            return output;
        }
        assert!(
            Instant::now() < deadline,
            "phase={phase}; frames={frames}; {}",
            describe(application)
        );
        crate::idle_step::idle(context);
    }
}

fn input_blockers(application: &NativeApplication) -> String {
    format!(
        "closing={} usage_detail={} entry_delete={} deleting={} workspace_busy={} shutting_down={} tab_close={} missing_draft={} untitled={} disk_choice={}",
        application.closing.is_some(),
        application.shell_state.system_usage.detail_open,
        application
            .explorer_search_state
            .pending_entry_delete
            .is_some(),
        application.explorer_search_state.deleting_entry,
        application.workspace_busy(),
        application.services.state.is_shutting_down(),
        application.editor_state.pending_tab_close.is_some(),
        application.editor_state.saving_missing_draft.is_some(),
        application.editor_state.saving_untitled.is_some(),
        application.editor_state.pending_disk_choice.is_some(),
    )
}

/// Paints until the shell snapshot shows the session's slot tree and `project`'s layout revision,
/// so dividers and tabs are looked up where the next frame draws them.
fn settle(
    application: &mut NativeApplication,
    context: &egui::Context,
    project: &ProjectId,
) -> egui::FullOutput {
    paint_until(
        application,
        context,
        "snapshot catches up",
        |application, _| {
            let snapshot = application.controller.snapshot();
            let state = &application.services.state;
            snapshot.shell.tree == state.session.read().shell_slots
                && snapshot.layouts.get(project).map(|layout| layout.revision)
                    == state
                        .layouts
                        .read()
                        .get(project)
                        .map(|layout| layout.revision)
        },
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

/// Hovers `from` before pressing, like a pointer that reaches the divider first, so the press frame
/// carries no movement into the drag, then carries it by `distance` and releases.
fn drag_by(
    application: &mut NativeApplication,
    context: &egui::Context,
    divider: egui::Id,
    from: egui::Pos2,
    distance: egui::Vec2,
) -> Vec<String> {
    [
        vec![egui::Event::PointerMoved(from)],
        primary(from, true),
        vec![egui::Event::PointerMoved(from + distance)],
        primary(from + distance, false),
    ]
    .into_iter()
    .map(|events| {
        let output = step(application, context, events);
        let divider = context.read_response(divider);
        format!(
            "(dragged_id={:?} divider_rect={:?} hovered={:?} dragged={:?} drag_stopped={:?} blockers=[{}] toasts={} passes={})",
            context.dragged_id(),
            divider.as_ref().map(|response| response.rect),
            divider.as_ref().map(egui::Response::hovered),
            divider.as_ref().map(egui::Response::dragged),
            divider.as_ref().map(egui::Response::drag_stopped),
            input_blockers(application),
            application.toasts.inspection().len(),
            output.platform_output.num_completed_passes,
        )
    })
    .collect()
}

fn slot_sizes(application: &NativeApplication) -> Vec<f32> {
    match &application.services.state.session.read().shell_slots {
        Some(ShellSlotTree::Split { sizes, .. }) => sizes.clone(),
        _ => Vec::new(),
    }
}

fn pane_sizes(application: &NativeApplication, project: &ProjectId) -> Vec<f32> {
    match &application.services.state.layouts.read()[project].root {
        PaneNode::Split { sizes, .. } => sizes.clone(),
        PaneNode::Leaf { .. } => Vec::new(),
    }
}

fn focused_pane(application: &NativeApplication, project: &ProjectId) -> PaneId {
    application.services.state.layouts.read()[project]
        .focused_pane
        .clone()
}

fn is_widened(sizes: &[f32]) -> bool {
    matches!(sizes, [first, second]
        if *first > EQUAL_HALF_PERCENT
            && (first + second - PERCENT_TOTAL).abs() < PERCENT_TOLERANCE)
}

fn error_toasts(application: &NativeApplication) -> Vec<String> {
    application
        .toasts
        .inspection()
        .into_iter()
        .filter(|toast| toast.kind == Kind::Error)
        .map(|toast| toast.title)
        .collect()
}

#[test]
fn 실제_app_슬롯과_pane_분할선_끌기는_runtime_크기에_저장되고_다른_pane_누름은_그_pane으로_포커스를_옮긴다()
 {
    let TwoSlots {
        mut fixture,
        context,
        projects,
        split,
        panes,
        ..
    } = two_slots("shell-layout-resize");
    let application = fixture.application.as_mut().unwrap();
    let root: &[u32] = &[];
    let slot_divider = egui::Id::new(("shell-split", root)).with(0usize);
    let pane_divider = egui::Id::new(("pane-split", &projects[0], &split)).with(0usize);
    paint_until(application, &context, "two slots and panes", |_, output| {
        node_rect(output, PANE_FILES[1], egui::Rect::EVERYTHING).is_some()
            && context.read_response(slot_divider).is_some()
            && context.read_response(pane_divider).is_some()
    });

    settle(application, &context, &projects[0]);
    let start = context.read_response(slot_divider).unwrap().rect.center();
    let trace = drag_by(
        application,
        &context,
        slot_divider,
        start,
        egui::vec2(DRAG_DISTANCE, 0.0),
    );
    paint_until_described(
        application,
        &context,
        "slot sizes saved",
        |application, _| is_widened(&slot_sizes(application)),
        |application| {
            format!(
                "start={start:?}; slot_sizes={:?}; drag={trace:?}; error_toasts={:?}",
                slot_sizes(application),
                error_toasts(application)
            )
        },
    );

    settle(application, &context, &projects[0]);
    let start = context.read_response(pane_divider).unwrap().rect.center();
    let trace = drag_by(
        application,
        &context,
        pane_divider,
        start,
        egui::vec2(DRAG_DISTANCE, 0.0),
    );
    paint_until_described(
        application,
        &context,
        "pane sizes saved",
        |application, _| is_widened(&pane_sizes(application, &projects[0])),
        |application| {
            format!(
                "start={start:?}; pane_sizes={:?}; snapshot_revision={:?}; runtime_revision={:?}; drag={trace:?}; error_toasts={:?}",
                pane_sizes(application, &projects[0]),
                application
                    .controller
                    .snapshot()
                    .layouts
                    .get(&projects[0])
                    .map(|layout| layout.revision),
                application.services.state.layouts.read()[&projects[0]].revision,
                error_toasts(application)
            )
        },
    );
    assert!(is_widened(&slot_sizes(application)));

    for (pane, offset) in [(&panes[1], CONTENT_PROBE), (&panes[0], -CONTENT_PROBE)] {
        settle(application, &context, &projects[0]);
        let divider = context.read_response(pane_divider).unwrap().rect.center();
        step(
            application,
            &context,
            pointer(
                divider + egui::vec2(offset, 0.0),
                egui::PointerButton::Primary,
            ),
        );
        paint_until(application, &context, "pane focus", |application, _| {
            &focused_pane(application, &projects[0]) == pane
        });
    }
}

#[test]
fn 실제_app_상태바_problems_버튼은_포커스_slot의_문제_패널만_열고_닫는다() {
    let TwoSlots {
        mut fixture,
        context,
        slots,
        ..
    } = two_slots("shell-status-problems");
    let application = fixture.application.as_mut().unwrap();
    let label = taide_native_ui::presentation::message(
        &application.locale,
        "problems.toggleAriaLabel",
        &[],
    );
    let output = paint_until(application, &context, "status bar", |_, output| {
        node_rect(output, &label, egui::Rect::EVERYTHING).is_some()
    });
    let button = node_rect(&output, &label, egui::Rect::EVERYTHING).unwrap();
    for is_open in [true, false] {
        step(
            application,
            &context,
            pointer(button.center(), egui::PointerButton::Primary),
        );
        step(application, &context, Vec::new());
        assert_eq!(
            application.editor_state.problems.is_open(&slots[0]),
            is_open
        );
        assert!(!application.editor_state.problems.is_open(&slots[1]));
    }
}

#[test]
fn 실제_app_셸_mutation과_프로젝트_슬롯_열기가_실패하면_원본처럼_오류_toast를_띄운다() {
    let TwoSlots {
        mut fixture,
        context,
        projects,
        ..
    } = two_slots("shell-mutation-failure");
    let application = fixture.application.as_mut().unwrap();
    paint_until(application, &context, "shell snapshot", |application, _| {
        application.controller.snapshot().shell.tree
            == application.services.state.session.read().shell_slots
    });
    let tree = application
        .services
        .state
        .session
        .read()
        .shell_slots
        .clone();
    let frame = eframe::Frame::_new_kittest();

    let stale = ShellSlotId::new();
    let before = error_toasts(application);
    let snapshot = application.controller.snapshot();
    application.apply_shell_intent(
        ShellIntent::Mutate(ShellMutation::CloseSlot(stale.clone())),
        &frame,
        &snapshot,
    );
    paint_until(
        application,
        &context,
        "close slot failure",
        |application, _| error_toasts(application).len() > before.len(),
    );
    let expected = taide_native_ui::toast::describe_error(
        &application.locale,
        &AppError::NotFound(format!("shell slot not found: {stale}")),
    );
    assert_eq!(error_toasts(application).last(), Some(&expected));

    let before = error_toasts(application);
    let snapshot = application.controller.snapshot();
    application.apply_shell_intent(
        ShellIntent::OpenProjectInSlot {
            project: projects[1].clone(),
            slot: ShellSlotId::new(),
            edge: ShellSlotEdge::Right,
        },
        &frame,
        &snapshot,
    );
    paint_until(
        application,
        &context,
        "slot drop failure",
        |application, _| error_toasts(application).len() > before.len(),
    );
    assert_eq!(application.services.state.session.read().shell_slots, tree);
}

fn is_sidebar_collapsed(application: &NativeApplication, project: &ProjectId) -> bool {
    application.services.state.layouts.read()[project]
        .shell_view
        .sidebar_collapsed
}

#[test]
fn 실제_app_탐색기_분리선을_끌거나_enter와_더블클릭으로_접고_펼치면_그_slot_프로젝트의_접힘이_저장된다()
 {
    let TwoSlots {
        mut fixture,
        context,
        projects,
        slots,
        ..
    } = two_slots("shell-layout-explorer-collapse");
    let application = fixture.application.as_mut().unwrap();
    let separator = egui::Id::new(("explorer-separator", &slots[0]));
    paint_until(application, &context, "explorer separator", |_, _| {
        context.read_response(separator).is_some()
    });

    settle(application, &context, &projects[0]);
    let start = context.read_response(separator).unwrap().rect.center();
    drag_by(
        application,
        &context,
        separator,
        start,
        egui::vec2(-EXPLORER_DEFAULT_WIDTH, 0.0),
    );
    paint_until(application, &context, "collapse saved", |application, _| {
        is_sidebar_collapsed(application, &projects[0])
    });
    assert!(!is_sidebar_collapsed(application, &projects[1]));

    settle(application, &context, &projects[0]);
    let start = context.read_response(separator).unwrap().rect.center();
    drag_by(
        application,
        &context,
        separator,
        start,
        egui::vec2(EXPLORER_MIN_WIDTH, 0.0),
    );
    paint_until(application, &context, "expand saved", |application, _| {
        !is_sidebar_collapsed(application, &projects[0])
    });

    settle(application, &context, &projects[0]);
    assert_eq!(
        context.memory(|memory| memory.focused()),
        Some(separator),
        "pressing the separator focuses it"
    );
    step(
        application,
        &context,
        vec![egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    paint_until(
        application,
        &context,
        "keyboard collapse saved",
        |application, _| is_sidebar_collapsed(application, &projects[0]),
    );

    settle(application, &context, &projects[0]);
    let center = context.read_response(separator).unwrap().rect.center();
    for pressed in [true, false, true, false] {
        step(application, &context, primary(center, pressed));
    }
    paint_until(
        application,
        &context,
        "double-click expand saved",
        |application, _| !is_sidebar_collapsed(application, &projects[0]),
    );
    assert!(!is_sidebar_collapsed(application, &projects[1]));
}
