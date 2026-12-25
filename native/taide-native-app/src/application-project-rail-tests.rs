use super::inlay_hints_tests::paint;
use super::*;
use taide_infra::trash::DirectoryTrash;
use taide_model::agent::{AgentActivity, DetectedAgent};
use taide_model::ids::{ProjectGroupId, ShellSlotId};
use taide_model::paths::AppPaths;
use taide_model::project::{Project, ProjectDisplay, ProjectGroup, ProjectRef, ShellSlotTree};

const DEADLINE: Duration = Duration::from_secs(10);
const WATCHER_ATTACH_DEADLINE: Duration = Duration::from_secs(60);
const RAIL_ICON_TEXTURE_PREFIX: &str = "native-glyph-Rocket-";
const DIALOG_SETTLE_FRAMES: usize = 8;
const MIRROR_DEBOUNCE_HOLD: Duration = Duration::from_secs(60);
const UNSAVED_DRAFT: &str = "unsaved beta draft";
const ISOLATED_TRASH_DIR: &str = "synthetic-trash";
const PROJECT_FILE_BLOCKER: &str = "blocker";

pub(super) struct Fixture {
    pub(super) directory: PathBuf,
    pub(super) application: Option<NativeApplication>,
}

impl Drop for Fixture {
    fn drop(&mut self) {
        if let Some(application) = &mut self.application {
            eframe::App::on_exit(application);
        }
        drop(self.application.take());
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}

fn has_label(output: &egui::FullOutput, label: &str) -> bool {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .is_some_and(|update| {
            update
                .nodes
                .iter()
                .any(|(_, node)| node.label() == Some(label))
        })
}

fn has_text(output: &egui::FullOutput, text: &str) -> bool {
    output.shapes.iter().any(
        |clipped| matches!(&clipped.shape, egui::Shape::Text(shape) if shape.galley.text() == text),
    )
}

fn paint_until(
    application: &mut NativeApplication,
    context: &egui::Context,
    phase: &str,
    before: impl Fn(&NativeApplication),
    ready: impl Fn(&egui::FullOutput) -> bool,
) -> egui::FullOutput {
    let deadline = Instant::now() + DEADLINE;
    loop {
        eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
        before(application);
        let output = paint(application, context, Vec::new());
        if ready(&output) {
            return output;
        }
        assert!(Instant::now() < deadline, "phase={phase}");
        crate::idle_step::idle(context);
    }
}

pub(super) fn project_ref(id: &ProjectId, root: &std::path::Path, name: &str) -> ProjectRef {
    ProjectRef {
        id: id.clone(),
        root: root.to_str().unwrap().into(),
        name: name.into(),
        display: ProjectDisplay::default(),
        root_missing: false,
    }
}

/// Synthetic app data with the IDE server and agent hooks off, deleting into [`isolated_trash`]
/// instead of the user's trash.
pub(super) fn isolated_state(data: PathBuf) -> AppState {
    let trash = Arc::new(DirectoryTrash::new(data.join(ISOLATED_TRASH_DIR)));
    let state = AppState::with_trash(AppPaths::new(data), trash);
    {
        let mut settings = state.settings.write();
        settings.ide_integration_enabled = false;
        settings.agent_hooks_enabled = false;
        std::fs::write(
            state.paths.settings_file(),
            serde_json::to_vec(&*settings).unwrap(),
        )
        .unwrap();
    }
    state
}

/// The trash an [`isolated_state`] moves deleted entries into.
pub(super) fn isolated_trash(state: &AppState) -> DirectoryTrash {
    DirectoryTrash::new(state.paths.data_dir.join(ISOLATED_TRASH_DIR))
}

pub(super) fn insert_project(
    state: &AppState,
    id: &ProjectId,
    root: &std::path::Path,
    name: &str,
    root_missing: bool,
) {
    state.projects.write().insert(
        id.clone(),
        Project {
            id: id.clone(),
            root: root.to_str().unwrap().into(),
            name: name.into(),
            capabilities: Vec::new(),
            root_missing,
            last_opened_at: 0.0,
            display: Default::default(),
        },
    );
    state
        .layouts
        .write()
        .insert(id.clone(), taide_layout::service::default_layout());
}

pub(super) fn launch(fixture: &mut Fixture, state: AppState) -> egui::Context {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();
    let tasks = TaskSupervisor::new(runtime.handle().clone());
    let context = egui::Context::default();
    context.enable_accesskit();
    fixture.application = Some(
        NativeApplication::new(
            &eframe::CreationContext::_new_kittest(context.clone()),
            runtime,
            state,
            tasks,
            fixture.directory.join("bin/taide"),
            Vec::new(),
        )
        .unwrap(),
    );
    context
}

pub(super) fn step(
    application: &mut NativeApplication,
    context: &egui::Context,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
    paint(application, context, events)
}

/// The accessible widget named `label` inside `within`: the rail and a project's slot header both
/// carry the project name, and the Welcome card and the dialog both show "Save".
pub(super) fn node_rect(
    output: &egui::FullOutput,
    label: &str,
    within: egui::Rect,
) -> Option<egui::Rect> {
    output
        .platform_output
        .accesskit_update
        .as_ref()?
        .nodes
        .iter()
        .filter(|(_, node)| node.label() == Some(label))
        .filter_map(|(_, node)| node.bounds())
        .map(|bounds| {
            egui::Rect::from_min_max(
                egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
            )
        })
        .find(|rect| within.contains_rect(*rect))
}

fn rail_area() -> egui::Rect {
    egui::Rect::from_min_max(
        egui::Pos2::ZERO,
        egui::pos2(taide_native_ui::shell::PROJECT_RAIL_WIDTH, f32::INFINITY),
    )
}

fn dialog_area(context: &egui::Context) -> egui::Rect {
    context
        .memory(|memory| {
            memory.area_rect(egui::Id::new(
                taide_native_ui::project_display_dialog::DIALOG_ID,
            ))
        })
        .expect("project display dialog is shown")
}

pub(super) fn pointer(position: egui::Pos2, button: egui::PointerButton) -> Vec<egui::Event> {
    [true, false]
        .into_iter()
        .map(|pressed| egui::Event::PointerButton {
            pos: position,
            button,
            pressed,
            modifiers: egui::Modifiers::NONE,
        })
        .fold(
            vec![egui::Event::PointerMoved(position)],
            |mut events, event| {
                events.push(event);
                events
            },
        )
}

/// Paints until no menu is in its open or close transition, so an item is pressed where it stays.
pub(super) fn settle_menus(
    application: &mut NativeApplication,
    context: &egui::Context,
) -> egui::FullOutput {
    let deadline = Instant::now() + DEADLINE;
    loop {
        let output = step(application, context, Vec::new());
        if !taide_native_ui::ui_menu::is_moving(context) {
            return output;
        }
        assert!(Instant::now() < deadline, "the menu settles");
        crate::idle_step::idle(context);
    }
}

pub(super) fn click_label(
    application: &mut NativeApplication,
    context: &egui::Context,
    label: &str,
    within: impl Fn(&egui::Context) -> egui::Rect,
) {
    let output = settle_menus(application, context);
    let target = node_rect(&output, label, within(context)).unwrap_or_else(|| panic!("{label}"));
    step(
        application,
        context,
        pointer(target.center(), egui::PointerButton::Primary),
    );
}

/// Paints until the shell snapshot has caught up with the session, so a rail button is looked up
/// where the next frame draws it, and until no closing dialog still covers the rail.
fn settle_snapshot(application: &mut NativeApplication, context: &egui::Context) {
    let deadline = Instant::now() + DEADLINE;
    loop {
        step(application, context, Vec::new());
        let snapshot = application.controller.snapshot();
        let session = application.services.state.session.read().clone();
        if snapshot.projects == session.projects
            && snapshot.groups == session.groups
            && snapshot.shell.tree == session.shell_slots
            && context.memory(|memory| memory.top_modal_layer()).is_none()
        {
            return;
        }
        assert!(Instant::now() < deadline, "shell snapshot catches up");
        crate::idle_step::idle(context);
    }
}

pub(super) fn choose_rail_menu(
    application: &mut NativeApplication,
    context: &egui::Context,
    project: &str,
    key: &str,
) {
    settle_snapshot(application, context);
    let output = step(application, context, Vec::new());
    let button = node_rect(&output, project, rail_area()).unwrap_or_else(|| panic!("{project}"));
    step(
        application,
        context,
        pointer(button.center(), egui::PointerButton::Secondary),
    );
    let label = presentation::message(&application.locale, key, &[]);
    click_label(application, context, &label, |_| egui::Rect::EVERYTHING);
}

#[test]
fn 실제_app_rail은_표시_glyph와_폴링된_에이전트_상태와_배지_설정을_반영한다() {
    let mut fixture = Fixture {
        directory: std::env::temp_dir()
            .join(format!("taide-native-project-rail-{}", ProjectId::new())),
        application: None,
    };
    let data = fixture.directory.join("data");
    let alpha_root = fixture.directory.join("alpha");
    let beta_root = fixture.directory.join("beta");
    for directory in [&data, &alpha_root] {
        std::fs::create_dir_all(directory).unwrap();
    }
    let alpha = ProjectId::new();
    let beta = ProjectId::new();
    let state = isolated_state(data);
    for (id, root, name) in [(&alpha, &alpha_root, "alpha"), (&beta, &beta_root, "beta")] {
        insert_project(&state, id, root, name, id == &beta);
    }
    {
        let mut session = state.session.write();
        let mut labelled = project_ref(&alpha, &alpha_root, "alpha");
        labelled.display = ProjectDisplay {
            icon: None,
            label: Some("AL".into()),
            color: Some("lane2".into()),
        };
        let mut missing = project_ref(&beta, &beta_root, "beta");
        missing.display.icon = Some("rocket".into());
        missing.root_missing = true;
        session.projects = vec![labelled, missing];
        session.active_project = Some(alpha.clone());
    }
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    let services = application.services.clone();
    let output = paint_until(
        application,
        &context,
        "display",
        |_| {},
        |output| has_label(output, "alpha") && has_label(output, "beta"),
    );
    assert!(has_text(&output, "AL"));
    assert!(
        context
            .tex_manager()
            .read()
            .allocated()
            .any(|(_, meta)| meta.name.starts_with(RAIL_ICON_TEXTURE_PREFIX))
    );
    let working = DetectedAgent {
        session_id: "synthetic-rail-session".into(),
        name: "claude".into(),
        pid: 1,
        activity: AgentActivity::Working,
        blocked_reason: None,
    };
    let inject = |application: &NativeApplication| {
        application
            .services
            .agents
            .diff(&alpha, std::slice::from_ref(&working));
    };
    let working_label = format!(
        "alpha — {}",
        presentation::message(&application.locale, "agent.status.working", &[])
    );
    paint_until(application, &context, "agent badge", inject, |output| {
        has_label(output, &working_label)
    });
    services.state.settings.write().agent_status_badge_enabled = false;
    let output = paint_until(application, &context, "badge disabled", inject, |output| {
        has_label(output, "alpha") && !services.agents.agents_for(&alpha).is_empty()
    });
    assert!(!has_label(&output, &working_label));
}

const CSS_BORDER_WIDTH: f32 = 1.0;
const RETINA_PIXELS_PER_POINT: f32 = 2.0;

fn flat_shapes(output: &egui::FullOutput) -> Vec<&egui::Shape> {
    output
        .shapes
        .iter()
        .flat_map(|clipped| match &clipped.shape {
            egui::Shape::Vec(shapes) => shapes.iter().collect::<Vec<_>>(),
            shape => vec![shape],
        })
        .collect()
}

#[test]
fn 실제_app_rail_오른쪽_경계선은_테마_app_border로_rail_안_마지막_1px에_남고_옆_탐색기_배경에_덮이지_않는다()
 {
    let mut fixture = Fixture {
        directory: std::env::temp_dir()
            .join(format!("taide-native-rail-border-{}", ProjectId::new())),
        application: None,
    };
    let data = fixture.directory.join("data");
    let root = fixture.directory.join("alpha");
    for directory in [&data, &root] {
        std::fs::create_dir_all(directory).unwrap();
    }
    let alpha = ProjectId::new();
    let slot = ShellSlotId::new();
    let state = isolated_state(data);
    insert_project(&state, &alpha, &root, "alpha", false);
    {
        let mut session = state.session.write();
        session.projects = vec![project_ref(&alpha, &root, "alpha")];
        session.active_project = Some(alpha.clone());
        session.shell_slots = Some(ShellSlotTree::Leaf {
            slot_id: slot.clone(),
            project_id: alpha.clone(),
        });
        session.focused_shell_slot = Some(slot);
    }
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    let border = application.shell.colors.border;
    let rail = taide_native_ui::shell::PROJECT_RAIL_WIDTH;
    let output = paint_until(
        application,
        &context,
        "rail and explorer",
        |_| {},
        |output| {
            has_label(output, "alpha")
            && flat_shapes(output).iter().any(|shape| {
                matches!(shape, egui::Shape::Rect(rect) if rect.rect.left() == rail && rect.fill.a() > 0)
            })
        },
    );
    assert!(context.tessellation_options(|options| options.round_line_segments_to_pixels));
    let shapes = flat_shapes(&output);
    let borders = shapes
        .iter()
        .enumerate()
        .filter_map(|(index, shape)| match shape {
            egui::Shape::LineSegment { points, stroke }
                if stroke.color == border
                    && points[0].x == points[1].x
                    && (points[0].x - rail).abs() <= CSS_BORDER_WIDTH =>
            {
                Some((index, *points, *stroke))
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    let [(index, points, stroke)] = borders.as_slice() else {
        panic!("one rail right border: {borders:?}")
    };
    assert_eq!(stroke.width, CSS_BORDER_WIDTH);
    let line = egui::Rangef::new(points[0].y, points[1].y).as_positive();
    let inside = egui::Rangef::new(rail - CSS_BORDER_WIDTH, rail);
    let mut failures = Vec::new();
    for pixels_per_point in [1.0, RETINA_PIXELS_PER_POINT] {
        let mut center = points[0].x;
        stroke.round_center_to_pixel(pixels_per_point, &mut center);
        let columns = egui::Rangef::new(center - stroke.width / 2.0, center + stroke.width / 2.0);
        if columns != inside {
            failures.push(format!("ppp={pixels_per_point}: columns {columns:?}"));
        }
        let covering = shapes[index + 1..]
            .iter()
            .filter_map(|shape| match shape {
                egui::Shape::Rect(rect)
                    if rect.fill.a() > 0
                        && rect.rect.x_range().intersection(columns).span() > 0.0
                        && rect.rect.y_range().intersection(line).span() > 0.0 =>
                {
                    Some(rect.rect)
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        if !covering.is_empty() {
            failures.push(format!("ppp={pixels_per_point}: covered by {covering:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 실제_app_rail_메뉴는_슬롯열기_그룹제거_표시초기화_표시dialog_저장과_프로젝트_닫기를_runtime에_반영한다()
 {
    let mut fixture = Fixture {
        directory: std::env::temp_dir()
            .join(format!("taide-native-project-menu-{}", ProjectId::new())),
        application: None,
    };
    let data = fixture.directory.join("data");
    let alpha_root = fixture.directory.join("alpha");
    let beta_root = fixture.directory.join("beta");
    for directory in [&data, &alpha_root, &beta_root] {
        std::fs::create_dir_all(directory).unwrap();
    }
    let alpha = ProjectId::new();
    let beta = ProjectId::new();
    let slot = ShellSlotId::new();
    let group = ProjectGroupId::new();
    let state = isolated_state(data);
    for (id, root, name) in [(&alpha, &alpha_root, "alpha"), (&beta, &beta_root, "beta")] {
        insert_project(&state, id, root, name, false);
    }
    {
        let mut session = state.session.write();
        let mut labelled = project_ref(&alpha, &alpha_root, "alpha");
        labelled.display.label = Some("AL".into());
        session.projects = vec![labelled, project_ref(&beta, &beta_root, "beta")];
        session.active_project = Some(alpha.clone());
        session.shell_slots = Some(ShellSlotTree::Leaf {
            slot_id: slot.clone(),
            project_id: alpha.clone(),
        });
        session.focused_shell_slot = Some(slot.clone());
        session.groups = vec![ProjectGroup {
            id: group.clone(),
            name: "team".into(),
            color: None,
            members: vec![beta.clone()],
            collapsed: false,
        }];
    }
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    let services = application.services.clone();
    paint_until(
        application,
        &context,
        "rail",
        |_| {},
        |output| has_label(output, "alpha") && has_label(output, "beta"),
    );
    let session = || services.state.session.read().clone();
    let is_split_right = || {
        matches!(
            &session().shell_slots,
            Some(ShellSlotTree::Split { children, .. })
                if matches!(
                    children.as_slice(),
                    [
                        ShellSlotTree::Leaf { project_id: left, .. },
                        ShellSlotTree::Leaf { project_id: right, .. },
                    ] if left == &alpha && right == &beta
                )
        )
    };
    let is_group_empty = || {
        session()
            .groups
            .iter()
            .any(|candidate| candidate.id == group && candidate.members.is_empty())
    };
    let alpha_display = || {
        session()
            .projects
            .into_iter()
            .find(|project| project.id == alpha)
            .map(|project| project.display)
    };
    let saved_display = ProjectDisplay {
        icon: None,
        label: Some("QA".into()),
        color: None,
    };
    let is_beta_closed = || {
        !services.state.projects.read().contains_key(&beta)
            && session().projects.iter().all(|project| project.id != beta)
    };

    choose_rail_menu(application, &context, "beta", "shellSlot.openToTheRight");
    paint_until(
        application,
        &context,
        "open right",
        |_| {},
        |_| is_split_right(),
    );
    choose_rail_menu(application, &context, "beta", "projectGroup.removeFrom");
    paint_until(
        application,
        &context,
        "ungroup",
        |_| {},
        |_| is_group_empty(),
    );
    let is_reset = || alpha_display() == Some(ProjectDisplay::default());
    choose_rail_menu(application, &context, "alpha", "project.displayReset");
    paint_until(
        application,
        &context,
        "display reset",
        |_| {},
        |_| is_reset(),
    );

    choose_rail_menu(application, &context, "alpha", "project.displayMenu");
    for _ in 0..DIALOG_SETTLE_FRAMES {
        step(application, &context, Vec::new());
    }
    assert!(application.shell_state.project_display_dialog.is_open());
    let text = |key: &str| presentation::message(&application.locale, key, &[]);
    let (icon_mode, icon_search) = (
        text("project.displayModeIcon"),
        text("project.displayIconSearch"),
    );
    let (mode, save) = (text("project.displayModeLabel"), text("common.save"));
    click_label(application, &context, &icon_mode, dialog_area);
    let mut output = step(application, &context, Vec::new());
    for _ in 0..DIALOG_SETTLE_FRAMES {
        output = step(application, &context, Vec::new());
    }
    let search_icon = taide_native_ui::lucide_icons::texture(
        &context,
        taide_native_ui::lucide_icons::Lucide::Search,
        taide_native_ui::ui_command_list::INPUT_ICON_SIZE,
    );
    assert!(
        output.shapes.iter().any(|clipped| matches!(
            &clipped.shape,
            egui::Shape::Text(shape) if shape.galley.text() == icon_search
        )) && output.shapes.iter().any(|clipped| matches!(
            &clipped.shape,
            egui::Shape::Mesh(mesh) if Some(mesh.texture_id) == search_icon
        )),
        "icon mode shows the shared cmdk search row"
    );
    click_label(application, &context, &mode, dialog_area);
    for _ in 0..DIALOG_SETTLE_FRAMES {
        step(application, &context, Vec::new());
    }
    step(application, &context, vec![egui::Event::Text("QA".into())]);
    click_label(application, &context, &save, dialog_area);
    let is_saved = || alpha_display().as_ref() == Some(&saved_display);
    paint_until(application, &context, "dialog save", |_| {}, |_| is_saved());
    let deadline = Instant::now() + DEADLINE;
    while application.shell_state.project_display_dialog.is_open() {
        assert!(Instant::now() < deadline, "saved display dialog closes");
        step(application, &context, Vec::new());
        crate::idle_step::idle(&context);
    }

    let pane = services.state.layouts.read()[&beta].focused_pane.clone();
    let beta_untitled = |application: &NativeApplication| {
        application
            .controller
            .snapshot()
            .layouts
            .get(&beta)
            .into_iter()
            .flat_map(taide_layout::service::all_roots)
            .flat_map(crate::tabs::tabs_in)
            .find(|tab| matches!(tab.kind, TabKind::Untitled { .. }))
            .map(|tab| tab.id.clone())
    };
    assert!(beta_untitled(application).is_none());
    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::NewUntitled {
            project: beta.clone(),
            pane,
        }
    )));
    let deadline = Instant::now() + DEADLINE;
    let tab = loop {
        step(application, &context, Vec::new());
        if let Some(tab) = beta_untitled(application) {
            break tab;
        }
        assert!(Instant::now() < deadline, "beta untitled tab");
        crate::idle_step::idle(&context);
    };
    let document = application
        .store
        .open_untitled(tab.clone(), UNSAVED_DRAFT, "plaintext".into())
        .unwrap();
    while !application.untitled.contains_key(&tab) {
        assert!(Instant::now() < deadline, "beta untitled document");
        step(application, &context, Vec::new());
        crate::idle_step::idle(&context);
    }
    let revision = application
        .store
        .documents()
        .snapshot(document)
        .unwrap()
        .revision;
    application.editor_state.persistence.changed(
        document,
        revision,
        Instant::now() + MIRROR_DEBOUNCE_HOLD,
        true,
        Duration::ZERO,
    );

    choose_rail_menu(application, &context, "beta", "project.close");
    paint_until(application, &context, "close", |_| {}, |_| is_beta_closed());
    let mirrors = taide_file::service::list_untitled_mirrors(&services.state.paths, &beta).unwrap();
    assert!(
        mirrors
            .iter()
            .any(|mirror| mirror.tab_id == tab && mirror.content == UNSAVED_DRAFT),
        "the close mirrors a draft whose debounce has not elapsed"
    );
    let deadline = Instant::now() + DEADLINE;
    while application.untitled.contains_key(&tab) {
        assert!(
            Instant::now() < deadline,
            "closed project releases its documents"
        );
        step(application, &context, Vec::new());
        crate::idle_step::idle(&context);
    }
    assert!(application.store.documents().snapshot(document).is_err());
    assert!(
        application
            .drafts()
            .iter()
            .all(|draft| draft.project != beta)
    );
}

fn label(application: &NativeApplication, key: &str) -> String {
    presentation::message(&application.locale, key, &[])
}

fn modal_area(id: &'static str) -> impl Fn(&egui::Context) -> egui::Rect {
    move |context| {
        context
            .memory(|memory| memory.area_rect(egui::Id::new(id)))
            .unwrap_or_else(|| panic!("{id} is shown"))
    }
}

/// The accessible menu entry whose name starts with `label` (a submenu trigger also names its
/// arrow): a group's name is also its rail header, which the rail contains and a menu does not.
fn menu_entry(output: &egui::FullOutput, label: &str) -> Option<egui::Rect> {
    output
        .platform_output
        .accesskit_update
        .as_ref()?
        .nodes
        .iter()
        .filter(|(_, node)| node.label().is_some_and(|name| name.starts_with(label)))
        .filter_map(|(_, node)| node.bounds())
        .map(|bounds| {
            egui::Rect::from_min_max(
                egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
            )
        })
        .find(|rect| !rail_area().contains_rect(*rect))
}

fn choose_group_submenu(
    application: &mut NativeApplication,
    context: &egui::Context,
    project: &str,
    entry: &str,
) {
    settle_snapshot(application, context);
    let output = step(application, context, Vec::new());
    let button = node_rect(&output, project, rail_area()).unwrap_or_else(|| panic!("{project}"));
    step(
        application,
        context,
        pointer(button.center(), egui::PointerButton::Secondary),
    );
    let add_to = label(application, "projectGroup.addTo");
    let output = settle_menus(application, context);
    let trigger = menu_entry(&output, &add_to).expect("group submenu trigger");
    step(
        application,
        context,
        vec![egui::Event::PointerMoved(trigger.center())],
    );
    paint_until(
        application,
        context,
        "group submenu",
        |_| {},
        |output| menu_entry(output, entry).is_some(),
    );
    let output = settle_menus(application, context);
    let target = menu_entry(&output, entry).unwrap();
    step(
        application,
        context,
        pointer(target.center(), egui::PointerButton::Primary),
    );
}

fn settle_frames(application: &mut NativeApplication, context: &egui::Context) {
    for _ in 0..DIALOG_SETTLE_FRAMES {
        step(application, context, Vec::new());
    }
}

#[test]
fn 실제_app_그룹은_새그룹_생성_그룹추가_수정_열기결과_toast와_삭제확인을_runtime에_반영한다() {
    let mut fixture = Fixture {
        directory: std::env::temp_dir()
            .join(format!("taide-native-project-groups-{}", ProjectId::new())),
        application: None,
    };
    let data = fixture.directory.join("data");
    let names = ["alpha", "beta", "gamma"];
    let roots = names.map(|name| fixture.directory.join(name));
    std::fs::create_dir_all(&data).unwrap();
    for root in &roots {
        std::fs::create_dir_all(root).unwrap();
    }
    let ids = [ProjectId::new(), ProjectId::new(), ProjectId::new()];
    let slot = ShellSlotId::new();
    let state = isolated_state(data);
    for ((id, root), name) in ids.iter().zip(&roots).zip(names) {
        let record = Project {
            id: id.clone(),
            root: std::fs::canonicalize(root)
                .unwrap()
                .to_str()
                .unwrap()
                .into(),
            name: name.into(),
            capabilities: Vec::new(),
            root_missing: false,
            last_opened_at: 0.0,
            display: Default::default(),
        };
        let file = state.paths.project_file(id);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, serde_json::to_vec(&record).unwrap()).unwrap();
    }
    for index in 0..2 {
        insert_project(&state, &ids[index], &roots[index], names[index], false);
    }
    {
        let mut session = state.session.write();
        session.projects = (0..2)
            .map(|index| project_ref(&ids[index], &roots[index], names[index]))
            .collect();
        session.active_project = Some(ids[0].clone());
        session.shell_slots = Some(ShellSlotTree::Leaf {
            slot_id: slot.clone(),
            project_id: ids[0].clone(),
        });
        session.focused_shell_slot = Some(slot);
    }
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    let services = application.services.clone();
    paint_until(
        application,
        &context,
        "rail",
        |_| {},
        |output| has_label(output, "alpha") && has_label(output, "beta"),
    );
    let groups = || services.state.session.read().groups.clone();
    let group_dialog = modal_area(taide_native_ui::project_group_dialog::DIALOG_ID);
    let delete_dialog = modal_area(taide_native_ui::project_group_dialog::DELETE_DIALOG_ID);
    let lane_three = format!("{} 3", label(application, "projectGroup.color"));

    let new_group = label(application, "projectGroup.newGroup");
    choose_group_submenu(application, &context, "alpha", &new_group);
    settle_frames(application, &context);
    assert!(application.shell_state.project_group_dialog.is_open());
    step(
        application,
        &context,
        vec![egui::Event::Text("QA team".into())],
    );
    click_label(application, &context, &lane_three, &group_dialog);
    let create = label(application, "projectGroup.create");
    click_label(application, &context, &create, &group_dialog);
    paint_until(
        application,
        &context,
        "group create",
        |_| {},
        |_| {
            matches!(groups().as_slice(), [group]
                if group.name == "QA team"
                    && group.color.as_deref() == Some("lane3")
                    && group.members == [ids[0].clone()])
        },
    );
    let deadline = Instant::now() + DEADLINE;
    while application.shell_state.project_group_dialog.is_open() {
        assert!(Instant::now() < deadline, "created group dialog closes");
        step(application, &context, Vec::new());
        crate::idle_step::idle(&context);
    }
    let group = groups()[0].id.clone();

    choose_group_submenu(application, &context, "beta", "QA team");
    paint_until(
        application,
        &context,
        "add to group",
        |_| {},
        |_| groups()[0].members == [ids[0].clone(), ids[1].clone()],
    );

    choose_rail_menu(application, &context, "QA team", "projectGroup.edit");
    settle_frames(application, &context);
    assert!(application.shell_state.project_group_dialog.is_open());
    step(application, &context, vec![egui::Event::Text(" 2".into())]);
    click_label(application, &context, &lane_three, &group_dialog);
    let save = label(application, "common.save");
    click_label(application, &context, &save, &group_dialog);
    paint_until(
        application,
        &context,
        "group edit",
        |_| {},
        |_| {
            let groups = groups();
            groups[0].name == "QA team 2" && groups[0].color.is_none()
        },
    );
    let deadline = Instant::now() + DEADLINE;
    while application.shell_state.project_group_dialog.is_open() {
        assert!(Instant::now() < deadline, "edited group dialog closes");
        step(application, &context, Vec::new());
        crate::idle_step::idle(&context);
    }

    assert!(application.submit(HostCommand::Shell(
        crate::domains::shell::Command::SetProjectGroupMembers {
            group: group.clone(),
            members: ids.to_vec(),
        }
    )));
    paint_until(
        application,
        &context,
        "closed member",
        |_| {},
        |_| groups()[0].members == ids,
    );
    let _os_watch_registration = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap()
        .block_on(crate::projects::NativeProjects::exclusive_os_watch_registration());
    choose_rail_menu(application, &context, "QA team 2", "projectGroup.open");
    let result = presentation::message(
        &application.locale,
        "projectGroup.openResult",
        &[("opened", "1"), ("skipped", "2")],
    );
    let deadline = Instant::now() + WATCHER_ATTACH_DEADLINE;
    let mut seen = HashSet::new();
    while !application
        .toasts
        .is_showing(taide_native_ui::toast::Kind::Success, &result)
    {
        seen.extend(
            application
                .toasts
                .inspection()
                .into_iter()
                .map(|toast| toast.title),
        );
        assert!(
            Instant::now() < deadline,
            "group open result toast {result:?}: {seen:?} open={}",
            services.state.projects.read().len()
        );
        step(application, &context, Vec::new());
        crate::idle_step::idle(&context);
    }
    assert!(services.state.projects.read().contains_key(&ids[2]));
    assert!(services.state.watchers.read().contains_key(&ids[2]));

    choose_rail_menu(application, &context, "QA team 2", "projectGroup.delete");
    settle_frames(application, &context);
    assert!(application.shell_state.project_group_delete.is_open());
    let delete = label(application, "projectGroup.delete");
    click_label(application, &context, &delete, &delete_dialog);
    paint_until(
        application,
        &context,
        "group delete",
        |_| {},
        |_| groups().is_empty(),
    );
    assert!(!application.shell_state.project_group_delete.is_open());
    assert!(
        ids.iter()
            .all(|id| services.state.projects.read().contains_key(id)),
        "deleting a group leaves its members open"
    );
}

const DRAG_ACTIVATION_PROBE: f32 = 6.0;
const SLOT_EDGE_INSET: f32 = 10.0;

fn primary_button(position: egui::Pos2, pressed: bool) -> Vec<egui::Event> {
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

/// Presses the rail entry named `label`, carries it past the activation distance to `target`
/// and releases there.
fn drag_rail_entry(
    application: &mut NativeApplication,
    context: &egui::Context,
    label: &str,
    target: impl Fn(&egui::FullOutput) -> egui::Pos2,
) {
    drag_from(
        application,
        context,
        (
            |output: &egui::FullOutput| {
                node_rect(output, label, rail_area()).unwrap_or_else(|| panic!("{label}"))
            },
            target,
        ),
        |_| {},
    );
}

fn slot_header_name(output: &egui::FullOutput, name: &str) -> egui::Rect {
    output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(shape)
                if shape.galley.text() == name
                    && shape.pos.x >= taide_native_ui::shell::PROJECT_RAIL_WIDTH
                    && shape.pos.y >= taide_native_ui::shell::TITLE_HEIGHT =>
            {
                Some(shape.visual_bounding_rect())
            }
            _ => None,
        })
        .min_by(|left, right| left.top().total_cmp(&right.top()))
        .unwrap_or_else(|| panic!("slot header {name}"))
}

fn drag_from(
    application: &mut NativeApplication,
    context: &egui::Context,
    (source, target): (
        impl Fn(&egui::FullOutput) -> egui::Rect,
        impl Fn(&egui::FullOutput) -> egui::Pos2,
    ),
    held: impl FnOnce(&NativeApplication),
) {
    settle_snapshot(application, context);
    let output = step(application, context, Vec::new());
    let source = source(&output);
    let target = target(&output);
    step(application, context, primary_button(source.center(), true));
    for point in [
        source.center() + egui::vec2(0.0, DRAG_ACTIVATION_PROBE),
        target,
    ] {
        step(application, context, vec![egui::Event::PointerMoved(point)]);
    }
    held(application);
    step(application, context, primary_button(target, false));
}

#[test]
fn 실제_app_rail_drag는_프로젝트_순서_그룹_순서와_슬롯_분할을_runtime에_반영한다() {
    let mut fixture = Fixture {
        directory: std::env::temp_dir()
            .join(format!("taide-native-project-drag-{}", ProjectId::new())),
        application: None,
    };
    let data = fixture.directory.join("data");
    let names = ["alpha", "beta", "gamma"];
    let roots = names.map(|name| fixture.directory.join(name));
    std::fs::create_dir_all(&data).unwrap();
    for root in &roots {
        std::fs::create_dir_all(root).unwrap();
    }
    let ids = [ProjectId::new(), ProjectId::new(), ProjectId::new()];
    let groups = [ProjectGroupId::new(), ProjectGroupId::new()];
    let slot = ShellSlotId::new();
    let state = isolated_state(data);
    for ((id, root), name) in ids.iter().zip(&roots).zip(names) {
        insert_project(&state, id, root, name, false);
    }
    {
        let mut session = state.session.write();
        session.projects = ids
            .iter()
            .zip(&roots)
            .zip(names)
            .map(|((id, root), name)| project_ref(id, root, name))
            .collect();
        session.active_project = Some(ids[0].clone());
        session.shell_slots = Some(ShellSlotTree::Leaf {
            slot_id: slot.clone(),
            project_id: ids[0].clone(),
        });
        session.focused_shell_slot = Some(slot);
        session.groups = ["first", "second"]
            .iter()
            .zip(&groups)
            .zip(&ids)
            .map(|((name, group), member)| ProjectGroup {
                id: group.clone(),
                name: (*name).into(),
                color: None,
                members: vec![member.clone()],
                collapsed: false,
            })
            .collect();
    }
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    let services = application.services.clone();
    paint_until(
        application,
        &context,
        "rail",
        |_| {},
        |output| has_label(output, "gamma") && has_label(output, "second"),
    );
    let session = || services.state.session.read().clone();
    let entry = |label: &'static str| {
        move |output: &egui::FullOutput| {
            node_rect(output, label, rail_area())
                .unwrap_or_else(|| panic!("{label}"))
                .center()
        }
    };

    drag_rail_entry(application, &context, "gamma", entry("beta"));
    paint_until(
        application,
        &context,
        "project reorder",
        |_| {},
        |_| {
            session()
                .projects
                .iter()
                .map(|project| &project.id)
                .eq([&ids[0], &ids[2], &ids[1]])
        },
    );
    assert_eq!(
        session()
            .groups
            .iter()
            .map(|group| group.members.clone())
            .collect::<Vec<_>>(),
        vec![vec![ids[0].clone()], vec![ids[1].clone()]],
        "a reorder never touches membership"
    );

    drag_rail_entry(application, &context, "second", entry("first"));
    paint_until(
        application,
        &context,
        "group reorder",
        |_| {},
        |_| {
            session()
                .groups
                .iter()
                .map(|group| &group.id)
                .eq([&groups[1], &groups[0]])
        },
    );

    drag_rail_entry(application, &context, "gamma", |_| {
        let screen = context.content_rect();
        egui::pos2(screen.right() - SLOT_EDGE_INSET, screen.center().y)
    });
    paint_until(
        application,
        &context,
        "slot split",
        |_| {},
        |_| {
            matches!(
                &session().shell_slots,
                Some(ShellSlotTree::Split { children, .. })
                    if matches!(
                        children.as_slice(),
                        [
                            ShellSlotTree::Leaf { project_id: left, .. },
                            ShellSlotTree::Leaf { project_id: right, .. },
                        ] if left == &ids[0] && right == &ids[2]
                    )
            )
        },
    );
    assert!(!taide_native_ui::project_drag::is_dragging(&context));
}

fn side_by_side(tree: Option<&ShellSlotTree>) -> Option<(&ProjectId, &ProjectId)> {
    match tree? {
        ShellSlotTree::Split { children, .. } => match children.as_slice() {
            [
                ShellSlotTree::Leaf {
                    project_id: left, ..
                },
                ShellSlotTree::Leaf {
                    project_id: right, ..
                },
            ] => Some((left, right)),
            _ => None,
        },
        ShellSlotTree::Leaf { .. } => None,
    }
}

pub(super) fn alpha_beta_side_by_side(name: &str) -> (Fixture, egui::Context, [ProjectId; 2]) {
    let mut fixture = Fixture {
        directory: std::env::temp_dir().join(format!("taide-native-{name}-{}", ProjectId::new())),
        application: None,
    };
    let data = fixture.directory.join("data");
    let names = ["alpha", "beta"];
    let roots = names.map(|name| fixture.directory.join(name));
    std::fs::create_dir_all(&data).unwrap();
    for root in &roots {
        std::fs::create_dir_all(root).unwrap();
    }
    let ids = [ProjectId::new(), ProjectId::new()];
    let slots = [ShellSlotId::new(), ShellSlotId::new()];
    let state = isolated_state(data);
    for ((id, root), name) in ids.iter().zip(&roots).zip(names) {
        insert_project(&state, id, root, name, false);
    }
    {
        let mut session = state.session.write();
        session.projects = ids
            .iter()
            .zip(&roots)
            .zip(names)
            .map(|((id, root), name)| project_ref(id, root, name))
            .collect();
        session.active_project = Some(ids[0].clone());
        session.shell_slots = Some(ShellSlotTree::Split {
            dir: taide_model::layout::SplitDir::Horizontal,
            children: ids
                .iter()
                .zip(&slots)
                .map(|(id, slot)| ShellSlotTree::Leaf {
                    slot_id: slot.clone(),
                    project_id: id.clone(),
                })
                .collect(),
            sizes: vec![50.0, 50.0],
        });
        session.focused_shell_slot = Some(slots[0].clone());
    }
    let context = launch(&mut fixture, state);
    paint_until(
        fixture.application.as_mut().unwrap(),
        &context,
        "two slots",
        |_| {},
        |output| has_text(output, "alpha") && has_text(output, "beta"),
    );
    (fixture, context, ids)
}

fn right_edge_of(context: &egui::Context) -> impl Fn(&egui::FullOutput) -> egui::Pos2 + '_ {
    |_| {
        let screen = context.content_rect();
        egui::pos2(screen.right() - SLOT_EDGE_INSET, screen.center().y)
    }
}

#[test]
fn 실제_app_이미_놓인_프로젝트의_rail_끌기는_거절되고_슬롯_헤더를_다른_슬롯_반대편_가장자리에_놓으면_좌우가_바뀌어_세션에_저장된다()
 {
    let (mut fixture, context, ids) = alpha_beta_side_by_side("slot-header-drag");
    let application = fixture.application.as_mut().unwrap();
    let services = application.services.clone();
    let session = || services.state.session.read().clone();
    let right_edge = right_edge_of(&context);

    drag_rail_entry(application, &context, "alpha", &right_edge);
    let refused = presentation::message(
        &application.locale,
        "error.shellSlot.projectAlreadyInSlot",
        &[],
    );
    let deadline = Instant::now() + DEADLINE;
    while !application
        .toasts
        .is_showing(taide_native_ui::toast::Kind::Error, &refused)
    {
        assert!(Instant::now() < deadline, "rail drop refusal toast");
        step(application, &context, Vec::new());
        crate::idle_step::idle(&context);
    }
    assert_eq!(
        side_by_side(session().shell_slots.as_ref()),
        Some((&ids[0], &ids[1])),
        "a project already in a slot stays where it is when dropped from the rail"
    );

    drag_from(
        application,
        &context,
        (
            |output: &egui::FullOutput| slot_header_name(output, "alpha"),
            &right_edge,
        ),
        |_| {},
    );
    paint_until(
        application,
        &context,
        "header move",
        |_| {},
        |_| side_by_side(session().shell_slots.as_ref()) == Some((&ids[1], &ids[0])),
    );
    let persisted: taide_model::project::SessionState =
        serde_json::from_slice(&std::fs::read(services.state.paths.session_file()).unwrap())
            .unwrap();
    assert_eq!(
        side_by_side(persisted.shell_slots.as_ref()),
        Some((&ids[1], &ids[0])),
        "the swapped layout is saved"
    );
    assert_eq!(persisted.focused_shell_slot, session().focused_shell_slot);
    assert_eq!(session().active_project.as_ref(), Some(&ids[0]));
    assert_eq!(
        session().projects.len(),
        2,
        "moving a slot closes no project"
    );
    assert!(!taide_native_ui::project_drag::is_dragging(&context));
}

fn error_toasts(application: &NativeApplication) -> usize {
    application
        .toasts
        .inspection()
        .iter()
        .filter(|toast| toast.kind == taide_native_ui::toast::Kind::Error)
        .count()
}

#[test]
fn 실제_app_슬롯_헤더를_끄는_동안_web_preview를_숨기고_그_프로젝트를_보이지_않는_slot에서_온_이동_요청은_어느_slot도_닫지_않고_거절된다()
 {
    let (mut fixture, context, ids) = alpha_beta_side_by_side("slot-header-stale-move");
    let application = fixture.application.as_mut().unwrap();
    let services = application.services.clone();
    let session = || services.state.session.read().clone();
    let right_edge = right_edge_of(&context);
    assert!(
        application.is_web_view_unobstructed(&context),
        "nothing hides a web preview before the drag"
    );

    let mut was_web_view_hidden = false;
    drag_from(
        application,
        &context,
        (
            |output: &egui::FullOutput| slot_header_name(output, "alpha"),
            &right_edge,
        ),
        |application| {
            was_web_view_hidden = taide_native_ui::project_drag::is_dragging(&context)
                && !application.is_web_view_unobstructed(&context);
        },
    );
    assert!(
        was_web_view_hidden,
        "a running header drag hides web previews like a rail drag"
    );
    paint_until(
        application,
        &context,
        "header move",
        |_| {},
        |_| side_by_side(session().shell_slots.as_ref()) == Some((&ids[1], &ids[0])),
    );
    assert!(
        application.is_web_view_unobstructed(&context),
        "the drop shows web previews again"
    );

    let Some(ShellSlotTree::Split { children, .. }) = session().shell_slots else {
        panic!("two slots after the move")
    };
    let slots: Vec<ShellSlotId> = children
        .iter()
        .filter_map(|child| match child {
            ShellSlotTree::Leaf { slot_id, .. } => Some(slot_id.clone()),
            ShellSlotTree::Split { .. } => None,
        })
        .collect();
    let (errors, layout) = (error_toasts(application), session().shell_slots);
    assert!(application.submit(HostCommand::Shell(
        crate::domains::shell::Command::MoveProjectToSlot {
            project: ids[0].clone(),
            from: slots[0].clone(),
            slot: slots[1].clone(),
            edge: taide_model::project::ShellSlotEdge::Left,
        }
    )));
    let deadline = Instant::now() + DEADLINE;
    while error_toasts(application) == errors {
        assert!(Instant::now() < deadline, "stale move refusal toast");
        step(application, &context, Vec::new());
        crate::idle_step::idle(&context);
    }
    assert_eq!(
        session().shell_slots,
        layout,
        "a move from a slot that no longer shows the project closes no slot"
    );
}

#[test]
fn 실제_app_슬롯_헤더_이동에서_닫은_뒤_놓기가_실패하면_오류_toast를_띄우고_프로젝트는_열린_채_어느_slot에도_없으며_rail에서_다시_놓을_수_있다()
 {
    let (mut fixture, context, ids) = alpha_beta_side_by_side("slot-header-move-failure");
    let application = fixture.application.as_mut().unwrap();
    let services = application.services.clone();
    let session = || services.state.session.read().clone();
    let right_edge = right_edge_of(&context);
    let alpha_file = services.state.paths.project_file(&ids[0]);
    let blocker = alpha_file.join(PROJECT_FILE_BLOCKER);
    let _ = std::fs::remove_file(&alpha_file);
    std::fs::create_dir_all(&blocker).unwrap();
    let errors = error_toasts(application);

    drag_from(
        application,
        &context,
        (
            |output: &egui::FullOutput| slot_header_name(output, "alpha"),
            &right_edge,
        ),
        |_| {},
    );
    let deadline = Instant::now() + DEADLINE;
    while error_toasts(application) == errors {
        assert!(Instant::now() < deadline, "failed move toast");
        step(application, &context, Vec::new());
        crate::idle_step::idle(&context);
    }
    let placed = |tree: Option<&ShellSlotTree>| match tree {
        Some(ShellSlotTree::Leaf { project_id, .. }) => vec![project_id.clone()],
        Some(ShellSlotTree::Split { children, .. }) => children
            .iter()
            .filter_map(|child| match child {
                ShellSlotTree::Leaf { project_id, .. } => Some(project_id.clone()),
                ShellSlotTree::Split { .. } => None,
            })
            .collect(),
        None => Vec::new(),
    };
    assert_eq!(error_toasts(application), errors + 1, "one error toast");
    assert_eq!(
        placed(session().shell_slots.as_ref()),
        vec![ids[1].clone()],
        "the closed slot is gone and the drop placed nothing"
    );
    assert_eq!(
        session()
            .projects
            .iter()
            .map(|project| project.id.clone())
            .collect::<Vec<_>>(),
        ids.to_vec(),
        "the moved project stays open"
    );
    loop {
        let output = step(application, &context, Vec::new());
        if node_rect(&output, "alpha", rail_area()).is_some()
            && placed(application.controller.snapshot().shell.tree.as_ref()) == [ids[1].clone()]
        {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "beta alone on screen, alpha still on the rail"
        );
        crate::idle_step::idle(&context);
    }

    std::fs::remove_dir_all(&alpha_file).unwrap();
    drag_rail_entry(application, &context, "alpha", &right_edge);
    paint_until(
        application,
        &context,
        "rail drop again",
        |_| {},
        |_| side_by_side(session().shell_slots.as_ref()) == Some((&ids[1], &ids[0])),
    );
    assert_eq!(
        error_toasts(application),
        errors + 1,
        "the rail drop succeeds"
    );
}

fn step_until_state(
    application: &mut NativeApplication,
    context: &egui::Context,
    phase: &str,
    ready: impl Fn(&NativeApplication) -> bool,
) {
    let deadline = Instant::now() + DEADLINE;
    while !ready(application) {
        assert!(Instant::now() < deadline, "phase={phase}");
        step(application, context, Vec::new());
        crate::idle_step::idle(context);
    }
}

fn text_rect(output: &egui::FullOutput, text: &str) -> Option<egui::Rect> {
    output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(shape) if shape.galley.text() == text => {
                Some(shape.visual_bounding_rect())
            }
            _ => None,
        })
}

type PickerRequests = Arc<std::sync::Mutex<Vec<crate::file_dialogs::ProjectPathRequest>>>;

/// Replaces the OS folder/file dialog with `answers`, one per request, recording each request.
fn scripted_picker(application: &mut NativeApplication, answers: Vec<PathBuf>) -> PickerRequests {
    let requests = PickerRequests::default();
    let recorded = requests.clone();
    let answers = std::sync::Mutex::new(std::collections::VecDeque::from(answers));
    application.shell_state.project_path_picker = Arc::new(move |_, request| {
        recorded.lock().unwrap().push(request);
        answers.lock().unwrap().pop_front()
    });
    requests
}

fn is_open_at(application: &NativeApplication, root: &std::path::Path) -> bool {
    application
        .services
        .state
        .projects
        .read()
        .values()
        .any(|project| std::path::Path::new(&project.root) == root)
}

pub(super) fn write_recent(
    state: &AppState,
    id: &ProjectId,
    root: &std::path::Path,
    name: &str,
    at: f64,
) {
    let file = state.paths.project_file(id);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let project = Project {
        id: id.clone(),
        root: root.to_str().unwrap().into(),
        name: name.into(),
        capabilities: Vec::new(),
        root_missing: false,
        last_opened_at: at,
        display: Default::default(),
    };
    std::fs::write(file, serde_json::to_vec(&project).unwrap()).unwrap();
}

#[test]
fn 실제_app_rail_추가메뉴는_최근_프로젝트를_root로_열고_finder_폴더를_열며_설정_버튼은_설정_탭을_연다()
 {
    const OPENED_AT: [f64; 2] = [2.0, 1.0];
    let mut fixture = Fixture {
        directory: std::env::temp_dir()
            .join(format!("taide-native-rail-open-{}", ProjectId::new())),
        application: None,
    };
    let data = fixture.directory.join("data");
    std::fs::create_dir_all(&data).unwrap();
    let [alpha_root, gamma_root, delta_root] = ["alpha", "gamma", "delta"].map(|name| {
        let root = fixture.directory.join(name);
        std::fs::create_dir_all(&root).unwrap();
        root.canonicalize().unwrap()
    });
    let alpha = ProjectId::new();
    let gamma = ProjectId::new();
    let state = isolated_state(data);
    insert_project(&state, &alpha, &alpha_root, "alpha", false);
    write_recent(&state, &alpha, &alpha_root, "alpha", OPENED_AT[0]);
    write_recent(&state, &gamma, &gamma_root, "gamma", OPENED_AT[1]);
    {
        let slot = ShellSlotId::new();
        let mut session = state.session.write();
        session.projects = vec![project_ref(&alpha, &alpha_root, "alpha")];
        session.active_project = Some(alpha.clone());
        session.shell_slots = Some(ShellSlotTree::Leaf {
            slot_id: slot.clone(),
            project_id: alpha.clone(),
        });
        session.focused_shell_slot = Some(slot);
    }
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    let requests = scripted_picker(application, vec![delta_root.clone()]);
    let add = label(application, "sidebar.addProjectMenu");

    settle_snapshot(application, &context);
    click_label(application, &context, &add, |_| rail_area());
    let output = paint_until(
        application,
        &context,
        "recent rows",
        |_| {},
        |output| has_text(output, "gamma"),
    );
    let row = text_rect(&output, "gamma").unwrap();
    step(
        application,
        &context,
        pointer(row.center(), egui::PointerButton::Primary),
    );
    step_until_state(application, &context, "recent opened", |application| {
        is_open_at(application, &gamma_root)
    });
    assert!(requests.lock().unwrap().is_empty());

    settle_snapshot(application, &context);
    click_label(application, &context, &add, |_| rail_area());
    let finder = label(application, "sidebar.openViaFinder");
    let output = paint_until(
        application,
        &context,
        "add menu",
        |_| {},
        |output| menu_entry(output, &finder).is_some(),
    );
    let entry = menu_entry(&output, &finder).unwrap();
    step(
        application,
        &context,
        pointer(entry.center(), egui::PointerButton::Primary),
    );
    step_until_state(
        application,
        &context,
        "finder folder opened",
        |application| is_open_at(application, &delta_root),
    );
    assert_eq!(
        *requests.lock().unwrap(),
        vec![crate::file_dialogs::ProjectPathRequest::Folder]
    );

    settle_snapshot(application, &context);
    let settings = label(application, "sidebar.settingsAriaLabel");
    click_label(application, &context, &settings, |_| rail_area());
    step_until_state(application, &context, "settings tab", |application| {
        let snapshot = application.controller.snapshot();
        snapshot
            .focused_project()
            .and_then(|project| snapshot.layouts.get(project))
            .is_some_and(|layout| {
                crate::tabs::tabs_in(&layout.root)
                    .iter()
                    .any(|tab| matches!(tab.kind, TabKind::Settings))
            })
    });
}

#[test]
fn 실제_app_welcome_파일_열기는_root_밖_선택을_원본_오류_toast로_거절하고_root_안_파일은_그_pane에_연다()
 {
    const INSIDE_FILE: &str = "notes.txt";
    const OUTSIDE_FILE: &str = "outside.txt";
    let mut fixture = Fixture {
        directory: std::env::temp_dir()
            .join(format!("taide-native-welcome-open-{}", ProjectId::new())),
        application: None,
    };
    let data = fixture.directory.join("data");
    let root = fixture.directory.join("alpha");
    for directory in [&data, &root] {
        std::fs::create_dir_all(directory).unwrap();
    }
    let root = root.canonicalize().unwrap();
    let inside = root.join(INSIDE_FILE);
    let outside = root.parent().unwrap().join(OUTSIDE_FILE);
    for file in [&inside, &outside] {
        std::fs::write(file, "synthetic\n").unwrap();
    }
    let alpha = ProjectId::new();
    let state = isolated_state(data);
    insert_project(&state, &alpha, &root, "alpha", false);
    {
        let slot = ShellSlotId::new();
        let mut session = state.session.write();
        session.projects = vec![project_ref(&alpha, &root, "alpha")];
        session.active_project = Some(alpha.clone());
        session.shell_slots = Some(ShellSlotTree::Leaf {
            slot_id: slot.clone(),
            project_id: alpha.clone(),
        });
        session.focused_shell_slot = Some(slot);
    }
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    let requests = scripted_picker(application, vec![outside.clone(), inside.clone()]);
    let open_file = label(application, "app.openFile");
    let rejected = label(application, "app.openFileOutsideRoot");
    let file_tab = |application: &NativeApplication, path: &std::path::Path| {
        let layouts = application.services.state.layouts.read();
        crate::tabs::tabs_in(&layouts[&alpha].root)
            .into_iter()
            .find(|tab| {
                matches!(&tab.kind, TabKind::File { path: open } if std::path::Path::new(open) == path)
            })
            .cloned()
    };

    settle_snapshot(application, &context);
    click_label(application, &context, &open_file, |_| {
        egui::Rect::EVERYTHING
    });
    step_until_state(application, &context, "outside rejected", |application| {
        application
            .toasts
            .is_showing(taide_native_ui::toast::Kind::Error, &rejected)
    });
    assert!(file_tab(application, &outside).is_none());

    click_label(application, &context, &open_file, |_| {
        egui::Rect::EVERYTHING
    });
    step_until_state(application, &context, "inside opened", |application| {
        file_tab(application, &inside).is_some()
    });
    assert!(!file_tab(application, &inside).unwrap().preview);
    assert!(file_tab(application, &outside).is_none());
    let directory = root.to_str().unwrap().to_owned();
    assert_eq!(
        *requests.lock().unwrap(),
        vec![
            crate::file_dialogs::ProjectPathRequest::File {
                directory: directory.clone()
            },
            crate::file_dialogs::ProjectPathRequest::File { directory },
        ]
    );
}

const ORIGINAL_ICON_BUTTON_RADIUS: u8 = 4;
const ORIGINAL_ICON_BUTTON_PX: f32 = 16.0;
const ORIGINAL_TITLE_BAR_PX: f32 = 28.0;
const ORIGINAL_STATUS_BAR_PX: f32 = 24.0;
const PIXEL_SNAP_TOLERANCE: f32 = 0.5;

fn launch_alpha(name: &str) -> (Fixture, egui::Context) {
    let mut fixture = Fixture {
        directory: std::env::temp_dir().join(format!("taide-native-{name}-{}", ProjectId::new())),
        application: None,
    };
    let data = fixture.directory.join("data");
    let root = fixture.directory.join("alpha");
    for directory in [&data, &root] {
        std::fs::create_dir_all(directory).unwrap();
    }
    let alpha = ProjectId::new();
    let slot = ShellSlotId::new();
    let state = isolated_state(data);
    insert_project(&state, &alpha, &root, "alpha", false);
    {
        let mut session = state.session.write();
        session.projects = vec![project_ref(&alpha, &root, "alpha")];
        session.active_project = Some(alpha.clone());
        session.shell_slots = Some(ShellSlotTree::Leaf {
            slot_id: slot.clone(),
            project_id: alpha.clone(),
        });
        session.focused_shell_slot = Some(slot);
    }
    let context = launch(&mut fixture, state);
    (fixture, context)
}

fn painted_boxes_within(
    output: &egui::FullOutput,
    area: egui::Rect,
) -> Vec<(egui::Rect, egui::Color32, egui::CornerRadius)> {
    flat_shapes(output)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Rect(rect)
                if rect.brush.is_none()
                    && (rect.fill.a() > 0
                        || (rect.stroke.width > 0.0 && rect.stroke.color.a() > 0))
                    && area.expand(PIXEL_SNAP_TOLERANCE).contains_rect(rect.rect) =>
            {
                Some((rect.rect, rect.fill, rect.corner_radius))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn 실제_app_탭_닫기_버튼은_평소에_배경이_없고_hover에만_테마_list_hover_4px_둥근_배경을_그린다() {
    let (mut fixture, context) = launch_alpha("tab-close");
    let application = fixture.application.as_mut().unwrap();
    let hover = application.shell.colors.list_hover;
    assert_eq!(
        hover,
        taide_native_ui::ui_tokens::Tokens::resolve(&context).accent,
        "list.hoverBackground of the active theme"
    );
    let labels = ["Welcome", "Terminal"].map(|title| {
        presentation::message(
            &application.locale,
            "tab.closeAriaLabel",
            &[("title", title)],
        )
    });
    let output = paint_until(
        application,
        &context,
        "tab close buttons",
        |_| {},
        |output| labels.iter().all(|label| has_label(output, label)),
    );
    let buttons = labels.each_ref().map(|label| {
        node_rect(&output, label, egui::Rect::EVERYTHING).unwrap_or_else(|| panic!("{label}"))
    });
    let wrong_sizes = buttons
        .iter()
        .filter(|button| {
            (button.size() - egui::Vec2::splat(ORIGINAL_ICON_BUTTON_PX)).length()
                > egui::emath::GUI_ROUNDING
        })
        .collect::<Vec<_>>();
    assert!(
        wrong_sizes.is_empty(),
        "size-4 icon buttons: {wrong_sizes:?}"
    );
    let mismatches = |output: &egui::FullOutput, hovered: Option<usize>| {
        buttons
            .iter()
            .enumerate()
            .filter_map(|(index, button)| {
                let boxes = painted_boxes_within(output, *button);
                let is_expected = if hovered == Some(index) {
                    matches!(boxes.as_slice(), [(rect, color, radius)]
                        if (rect.min - button.min).length() <= PIXEL_SNAP_TOLERANCE
                            && (rect.max - button.max).length() <= PIXEL_SNAP_TOLERANCE
                            && *color == hover
                            && *radius == egui::CornerRadius::same(ORIGINAL_ICON_BUTTON_RADIUS))
                } else {
                    boxes.is_empty()
                };
                (!is_expected).then(|| format!("hovered={hovered:?} {button:?}: {boxes:?}"))
            })
            .collect::<Vec<_>>()
    };
    let mut failures = mismatches(&output, None);
    for (index, button) in buttons.iter().enumerate() {
        step(
            application,
            &context,
            vec![egui::Event::PointerMoved(button.center())],
        );
        let hovered = step(application, &context, Vec::new());
        failures.extend(mismatches(&hovered, Some(index)));
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

fn full_width_line_findings(
    output: &egui::FullOutput,
    (color, near, width): (egui::Color32, f32, f32),
    pixels_per_point: f32,
) -> Vec<String> {
    let shapes = output
        .shapes
        .iter()
        .flat_map(|clipped| match &clipped.shape {
            egui::Shape::Vec(shapes) => shapes
                .iter()
                .map(|shape| (clipped.clip_rect, shape))
                .collect::<Vec<_>>(),
            shape => vec![(clipped.clip_rect, shape)],
        })
        .collect::<Vec<_>>();
    let lines = shapes
        .iter()
        .enumerate()
        .filter_map(|(index, (clip, shape))| match shape {
            egui::Shape::LineSegment { points, stroke }
                if points[0].y == points[1].y
                    && (points[0].y - near).abs() <= CSS_BORDER_WIDTH
                    && points[0].x.min(points[1].x).abs() <= PIXEL_SNAP_TOLERANCE
                    && (points[0].x.max(points[1].x) - width).abs() <= PIXEL_SNAP_TOLERANCE =>
            {
                Some((index, *clip, points[0].y, *stroke))
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    let [(index, clip, y, stroke)] = lines.as_slice() else {
        return vec![format!("one full-width line near y={near}: {lines:?}")];
    };
    let mut findings = Vec::new();
    if stroke.color != color || stroke.width != CSS_BORDER_WIDTH {
        findings.push(format!("stroke {stroke:?}"));
    }
    let mut center = *y;
    stroke.round_center_to_pixel(pixels_per_point, &mut center);
    let rows = egui::Rangef::new(center - stroke.width / 2.0, center + stroke.width / 2.0)
        .intersection(clip.y_range());
    findings.push(format!("rows {rows:?}"));
    let covering = shapes[index + 1..]
        .iter()
        .filter_map(|(clip, shape)| match shape {
            egui::Shape::Rect(rect)
                if rect.fill.a() > 0
                    && rect
                        .rect
                        .intersect(*clip)
                        .y_range()
                        .intersection(rows)
                        .span()
                        > 0.0 =>
            {
                Some(rect.rect)
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    if !covering.is_empty() {
        findings.push(format!("covered by {covering:?}"));
    }
    findings
}

#[test]
fn 실제_app_제목줄_하단선은_테마_tab_border로_28px_아래_1px에_남고_상태바_상단선은_상태바_안_첫_1px에_남아_덮이지_않는다()
 {
    let (mut fixture, context) = launch_alpha("chrome-lines");
    let application = fixture.application.as_mut().unwrap();
    assert!(application.shell.has_title_bar);
    let colors = application.shell.colors;
    let rail = taide_native_ui::shell::PROJECT_RAIL_WIDTH;
    let output = paint_until(
        application,
        &context,
        "rail and explorer",
        |_| {},
        |output| {
            has_label(output, "alpha")
            && flat_shapes(output).iter().any(|shape| {
                matches!(shape, egui::Shape::Rect(rect) if rect.rect.left() == rail && rect.fill.a() > 0)
            })
        },
    );
    assert!(context.tessellation_options(|options| options.round_line_segments_to_pixels));
    let screen = context.content_rect();
    let status_top = screen.bottom() - ORIGINAL_STATUS_BAR_PX;
    let mut failures = Vec::new();
    for (name, color, top) in [
        ("title", colors.tab_border, ORIGINAL_TITLE_BAR_PX),
        ("status", colors.border, status_top),
    ] {
        let inside = egui::Rangef::new(top, top + CSS_BORDER_WIDTH);
        for pixels_per_point in [1.0, RETINA_PIXELS_PER_POINT] {
            let findings =
                full_width_line_findings(&output, (color, top, screen.width()), pixels_per_point);
            if findings != [format!("rows {inside:?}")] {
                failures.push(format!("{name} ppp={pixels_per_point}: {findings:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

const ORIGINAL_EXPLORER_HEADER_PX: f32 = 32.0;
const ORIGINAL_EXPLORER_HEADER_PADDING_X: f32 = 8.0;
const ORIGINAL_TRACKING_WIDE_EM: f32 = 0.025;

#[test]
fn 실제_app_탐색기_머리_제목은_원본_px_2_font_medium_tracking_wide처럼_탐색기_왼쪽_8px에서_시작하고_하단선은_테마_tab_border로_머리_안_마지막_1px에_남는다()
 {
    let (mut fixture, context) = launch_alpha("explorer-header");
    let application = fixture.application.as_mut().unwrap();
    let tab_border = application.shell.colors.tab_border;
    let foreground = application.shell.colors.foreground;
    let rail = taide_native_ui::shell::PROJECT_RAIL_WIDTH;
    let output = paint_until(
        application,
        &context,
        "explorer header",
        |_| {},
        |output| has_text(output, "ALPHA"),
    );
    let (text, format, color) = flat_shapes(&output)
        .into_iter()
        .find_map(|shape| match shape {
            egui::Shape::Text(shape) if shape.galley.text() == "ALPHA" => {
                let format = shape.galley.job.sections[0].format.clone();
                let color = shape.override_text_color.unwrap_or(
                    if format.color == egui::Color32::PLACEHOLDER {
                        shape.fallback_color
                    } else {
                        format.color
                    },
                );
                Some((
                    shape.galley.rect.translate(shape.pos.to_vec2()),
                    format,
                    color,
                ))
            }
            _ => None,
        })
        .unwrap();
    let new_file = presentation::message(&application.locale, "explorer.newFile", &[]);
    let toolbar = node_rect(&output, &new_file, egui::Rect::EVERYTHING).unwrap();
    let content_center = (ORIGINAL_EXPLORER_HEADER_PX - CSS_BORDER_WIDTH) / 2.0;
    let header_top = toolbar.center().y - content_center;
    let mut failures = Vec::new();
    if (text.left() - (rail + ORIGINAL_EXPLORER_HEADER_PADDING_X)).abs() > PIXEL_SNAP_TOLERANCE {
        failures.push(format!("caption {text:?} does not start at rail + px-2"));
    }
    if (text.center().y - (header_top + content_center)).abs() > PIXEL_SNAP_TOLERANCE {
        failures.push(format!(
            "caption {text:?} is not centered above the border of h-8"
        ));
    }
    let medium = egui::FontFamily::Name(taide_native_ui::font_families::MEDIUM_FAMILY.into());
    assert!(
        context.fonts(|fonts| fonts.definitions().families.contains_key(&medium)),
        "the app registers its medium face"
    );
    if format.font_id.family != medium {
        failures.push(format!("family {:?}", format.font_id.family));
    }
    if (format.extra_letter_spacing - format.font_id.size * ORIGINAL_TRACKING_WIDE_EM).abs()
        > f32::EPSILON
    {
        failures.push(format!("letter spacing {}", format.extra_letter_spacing));
    }
    if color != foreground {
        failures.push(format!(
            "color {color:?} instead of app.foreground {foreground:?}"
        ));
    }
    let lines = flat_shapes(&output)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::LineSegment { points, stroke }
                if points[0].y == points[1].y
                    && (points[0].x.min(points[1].x) - rail).abs() <= PIXEL_SNAP_TOLERANCE
                    && (points[0].y - (header_top + ORIGINAL_EXPLORER_HEADER_PX)).abs()
                        <= CSS_BORDER_WIDTH =>
            {
                Some((points[0].y, *stroke))
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    let [(y, stroke)] = lines.as_slice() else {
        panic!("one explorer header line: {lines:?}, {failures:#?}")
    };
    if stroke.color != tab_border {
        failures.push(format!(
            "header line {stroke:?} instead of tab_border {tab_border:?}"
        ));
    }
    let inside = egui::Rangef::new(
        header_top + ORIGINAL_EXPLORER_HEADER_PX - CSS_BORDER_WIDTH,
        header_top + ORIGINAL_EXPLORER_HEADER_PX,
    );
    for pixels_per_point in [1.0, RETINA_PIXELS_PER_POINT] {
        let mut center = *y;
        stroke.round_center_to_pixel(pixels_per_point, &mut center);
        let rows = egui::Rangef::new(center - stroke.width / 2.0, center + stroke.width / 2.0);
        if rows != inside {
            failures.push(format!("ppp={pixels_per_point}: header line rows {rows:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 실제_app_상태바_내용은_원본_h_6_border_t_items_center처럼_상단선_아래_23px의_가운데에_놓인다() {
    let (mut fixture, context) = launch_alpha("status-center");
    let application = fixture.application.as_mut().unwrap();
    let label = presentation::message(&application.locale, "problems.toggleAriaLabel", &[]);
    let output = paint_until(
        application,
        &context,
        "status bar",
        |_| {},
        |output| has_label(output, &label),
    );
    let screen = context.content_rect();
    let status_top = screen.bottom() - ORIGINAL_STATUS_BAR_PX;
    let center = status_top + CSS_BORDER_WIDTH + (ORIGINAL_STATUS_BAR_PX - CSS_BORDER_WIDTH) / 2.0;
    let button = node_rect(&output, &label, egui::Rect::EVERYTHING).unwrap();
    let texts = flat_shapes(&output)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Text(shape) => {
                let rect = shape.galley.rect.translate(shape.pos.to_vec2());
                (rect.top() >= status_top).then(|| (shape.galley.text().to_owned(), rect))
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    let mut failures = Vec::new();
    if (button.center().y - center).abs() > egui::emath::GUI_ROUNDING {
        failures.push(format!(
            "problems button {button:?}, expected center y {center}"
        ));
    }
    assert!(!texts.is_empty(), "status texts");
    for (text, rect) in &texts {
        if (rect.center().y - center).abs() > egui::emath::GUI_ROUNDING {
            failures.push(format!("{text:?} {rect:?}, expected center y {center}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
