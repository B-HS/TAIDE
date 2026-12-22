use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use super::*;
use crate::application::inlay_hints_tests::{key, paint};
use crate::application::project_rail_tests::{
    Fixture, insert_project, isolated_state, launch, project_ref, step,
};
use crate::application::selection_ranges_tests::run_palette;
use crate::symbol_sidebar::View;
use taide_model::error::AppError;
use taide_model::ids::{ShellSlotId, TabId};
use taide_model::layout::{PaneNode, SplitDir, Tab};
use taide_model::project::ShellSlotTree;
use taide_native_ui::command_palette::RowInspection;
use taide_native_ui::commands::ShellMutation;
use taide_native_ui::toast::Kind;
use taide_runtime::AppState;

const DEADLINE: Duration = Duration::from_secs(10);
const SETTLE_FRAMES: usize = 4;
const HALF: f32 = 50.0;
const AUXILIARY_SCREEN: [f32; 2] = [1000.0, 700.0];
const NEW_WINDOW_SLOT: u32 = 1;
const NEXT_WINDOW_SLOT: u32 = 2;
const NEW_WINDOW_LABEL: &str = "editor-1";
const WELCOME_TITLE: &str = "Welcome";
const REVEAL_THEME: &str = "vscode-light-modern";
const REVEAL_LANGUAGE: &str = "ko";
const REVEAL_PREVIEW_PRIMARY: &str = "#123456";
const IME_DEBUG_COMMAND: &str = "terminal.copyImeDebug";
const GIT_PROJECT: &str = "alpha";
const GIT_INITIAL_FILE: &str = "a.txt";
const GIT_INITIAL_TEXT: &str = "one\ntwo\n";
const GIT_SECOND_FILE: &str = "b.txt";
const GIT_SECOND_TEXT: &str = "second\n";
const GIT_SECOND_MESSAGE: &str = "test(fixture): second";
const GIT_HEAD: &str = "HEAD";

type RoutedEvents = Rc<RefCell<HashMap<egui::ViewportId, Vec<egui::Event>>>>;

fn fixture(name: &str) -> Fixture {
    let directory =
        std::env::temp_dir().join(format!("taide-native-commands-{name}-{}", ProjectId::new()));
    std::fs::create_dir_all(directory.join("data")).unwrap();
    Fixture {
        directory,
        application: None,
    }
}

fn file_tab(root: &std::path::Path, name: &str) -> Tab {
    let path = root.join(name);
    std::fs::write(&path, "synthetic\n").unwrap();
    Tab {
        id: TabId::new(),
        kind: TabKind::File {
            path: path.to_str().unwrap().into(),
        },
        title: name.into(),
        pinned: false,
        preview: false,
        dirty: false,
        view_state: None,
    }
}

fn focus_single_slot(state: &AppState, project: &ProjectId, root: &std::path::Path, name: &str) {
    let slot = ShellSlotId::new();
    let mut session = state.session.write();
    session.projects = vec![project_ref(project, root, name)];
    session.active_project = Some(project.clone());
    session.shell_slots = Some(ShellSlotTree::Leaf {
        slot_id: slot.clone(),
        project_id: project.clone(),
    });
    session.focused_shell_slot = Some(slot);
}

fn settle(application: &mut NativeApplication, context: &egui::Context) {
    for _ in 0..SETTLE_FRAMES {
        step(application, context, Vec::new());
    }
}

fn step_until(
    application: &mut NativeApplication,
    context: &egui::Context,
    phase: &str,
    ready: impl Fn(&NativeApplication) -> bool,
) {
    let deadline = Instant::now() + DEADLINE;
    loop {
        step(application, context, Vec::new());
        if ready(application) {
            return;
        }
        assert!(Instant::now() < deadline, "phase={phase}");
        crate::idle_step::idle(context);
    }
}

fn pane_tabs(state: &AppState, project: &ProjectId, pane: &PaneId) -> (Vec<Tab>, Option<TabId>) {
    let layouts = state.layouts.read();
    let Some(PaneNode::Leaf { tabs, active, .. }) =
        taide_layout::service::find_leaf(&layouts[project].root, pane)
    else {
        panic!("expected leaf")
    };
    (tabs.clone(), active.clone())
}

fn visible_toasts(application: &NativeApplication) -> Vec<(Kind, String)> {
    application
        .toasts
        .inspection()
        .into_iter()
        .filter(|toast| !toast.is_dismissed)
        .map(|toast| (toast.kind, toast.title))
        .collect()
}

fn assert_palette_view_targets_focused_slot(name: &str, command: &str, expected: View) {
    let mut fixture = fixture(name);
    let names = ["alpha", "beta"];
    let roots = names.map(|name| fixture.directory.join(name));
    let projects = [ProjectId::new(), ProjectId::new()];
    let slots = [ShellSlotId::new(), ShellSlotId::new()];
    let state = isolated_state(fixture.directory.join("data"));
    for ((project, root), name) in projects.iter().zip(&roots).zip(names) {
        std::fs::create_dir_all(root).unwrap();
        insert_project(&state, project, root, name, false);
        let tab = file_tab(root, "main.txt");
        let mut layouts = state.layouts.write();
        let layout = layouts.get_mut(project).unwrap();
        layout.root = PaneNode::Leaf {
            id: layout.focused_pane.clone(),
            active: Some(tab.id.clone()),
            tabs: vec![tab],
        };
        layout.shell_view.sidebar_collapsed = true;
    }
    {
        let mut session = state.session.write();
        session.projects = projects
            .iter()
            .zip(&roots)
            .zip(names)
            .map(|((project, root), name)| project_ref(project, root, name))
            .collect();
        session.active_project = Some(projects[1].clone());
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
            sizes: vec![HALF, HALF],
        });
        session.focused_shell_slot = Some(slots[1].clone());
    }
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    let services = application.services.clone();
    settle(application, &context);
    for (project, slot) in projects.iter().zip(&slots) {
        application
            .explorer_search_state
            .symbol_sidebars
            .entry(project, slot)
            .view = View::Outline;
    }
    let collapsed = |index: usize| {
        services.state.layouts.read()[&projects[index]]
            .shell_view
            .sidebar_collapsed
    };

    run_palette(application, &context, command);
    step_until(application, &context, command, |_| !collapsed(1));
    let mut view = |index: usize| {
        application
            .explorer_search_state
            .symbol_sidebars
            .entry(&projects[index], &slots[index])
            .view
    };
    assert_eq!(view(1), expected);
    assert_eq!(view(0), View::Outline);
    settle(application, &context);
    assert!(collapsed(0));
}

#[test]
fn 실제_app_팔레트_view_explorer는_포커스_슬롯만_접힘을_풀고_파일_보기로_바꾼다() {
    assert_palette_view_targets_focused_slot("explorer", "view.explorer", View::Files);
}

#[test]
fn 실제_app_팔레트_view_git은_포커스_슬롯만_접힘을_풀고_git_보기로_바꾼다() {
    assert_palette_view_targets_focused_slot("git-view", "view.git", View::Git);
}

#[test]
fn 실제_app_팔레트_view_welcome은_포커스_pane에_한번만_열고_재실행은_활성화한다() {
    let mut fixture = fixture("welcome");
    let root = fixture.directory.join("alpha");
    std::fs::create_dir_all(&root).unwrap();
    let project = ProjectId::new();
    let state = isolated_state(fixture.directory.join("data"));
    insert_project(&state, &project, &root, "alpha", false);
    let left_tab = file_tab(&root, "left.txt");
    let right_tab = file_tab(&root, "right.txt");
    let (left, right) = (PaneId::new(), PaneId::new());
    {
        let mut layouts = state.layouts.write();
        let layout = layouts.get_mut(&project).unwrap();
        layout.root = PaneNode::Split {
            id: PaneId::new(),
            dir: SplitDir::Horizontal,
            children: vec![
                PaneNode::Leaf {
                    id: left.clone(),
                    tabs: vec![left_tab.clone()],
                    active: Some(left_tab.id.clone()),
                },
                PaneNode::Leaf {
                    id: right.clone(),
                    tabs: vec![right_tab.clone()],
                    active: Some(right_tab.id.clone()),
                },
            ],
            sizes: vec![HALF, HALF],
        };
        layout.focused_pane = right.clone();
    }
    focus_single_slot(&state, &project, &root, "alpha");
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    let state = application.services.state.clone();
    settle(application, &context);

    run_palette(application, &context, "view.welcome");
    step_until(application, &context, "welcome tab", |_| {
        pane_tabs(&state, &project, &right).0.len() == 2
    });
    let (tabs, active) = pane_tabs(&state, &project, &right);
    let welcome = tabs
        .iter()
        .find(|tab| tab.kind == TabKind::Welcome)
        .unwrap()
        .clone();
    assert_eq!(welcome.title, WELCOME_TITLE);
    assert!(!welcome.preview);
    assert_eq!(active, Some(welcome.id.clone()));
    let (left_tabs, left_active) = pane_tabs(&state, &project, &left);
    assert_eq!(
        left_tabs.iter().map(|tab| &tab.id).collect::<Vec<_>>(),
        [&left_tab.id]
    );
    assert_eq!(left_active, Some(left_tab.id.clone()));
    assert_eq!(state.layouts.read()[&project].focused_pane, right);

    application
        .controller
        .submit(ShellMutation::ActivateTab(right_tab.id.clone()))
        .unwrap();
    step_until(application, &context, "right tab active", |_| {
        pane_tabs(&state, &project, &right).1 == Some(right_tab.id.clone())
    });
    run_palette(application, &context, "view.welcome");
    step_until(application, &context, "welcome reactivated", |_| {
        pane_tabs(&state, &project, &right).1 == Some(welcome.id.clone())
    });
    settle(application, &context);
    let (tabs, _) = pane_tabs(&state, &project, &right);
    assert_eq!(
        tabs.iter().map(|tab| &tab.id).collect::<Vec<_>>(),
        [&right_tab.id, &welcome.id]
    );
    assert_eq!(pane_tabs(&state, &project, &left).0.len(), 1);
}

#[test]
fn 실제_app_프로젝트가_없으면_팔레트_view_welcome은_프로젝트_먼저_열기_안내만_보인다() {
    let mut fixture = fixture("welcome-empty");
    let state = isolated_state(fixture.directory.join("data"));
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    settle(application, &context);
    let layouts = application.services.state.layouts.read().len();
    application.toasts = crate::toast_layers::ToastLayers::new().unwrap();
    let notice = presentation::message(&application.locale, "app.openProjectFirst", &[]);

    run_palette(application, &context, "view.welcome");
    step_until(
        application,
        &context,
        "open project notice",
        |application| !visible_toasts(application).is_empty(),
    );
    settle(application, &context);
    assert_eq!(visible_toasts(application), [(Kind::Info, notice)]);
    assert_eq!(application.services.state.layouts.read().len(), layouts);
}

fn command_shift() -> egui::Modifiers {
    let command = if cfg!(target_os = "macos") {
        egui::Modifiers::MAC_CMD | egui::Modifiers::COMMAND
    } else {
        egui::Modifiers::CTRL | egui::Modifiers::COMMAND
    };
    command | egui::Modifiers::SHIFT
}

fn route_viewports(context: &egui::Context) -> RoutedEvents {
    let events = RoutedEvents::default();
    let shared = events.clone();
    context.set_embed_viewports(false);
    egui::Context::set_immediate_viewport_renderer(move |context, mut viewport| {
        let id = viewport.ids.this;
        let events = shared.borrow_mut().remove(&id).unwrap_or_default();
        let mut output = context.run_ui(
            egui::RawInput {
                viewport_id: id,
                viewports: std::iter::once((id, egui::ViewportInfo::default())).collect(),
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(AUXILIARY_SCREEN[0], AUXILIARY_SCREEN[1]),
                )),
                events,
                ..Default::default()
            },
            |ui| (viewport.viewport_ui_cb)(ui),
        );
        output.textures_delta.clear();
    });
    events
}

fn unfocused_main_step(application: &mut NativeApplication, context: &egui::Context) {
    eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(AUXILIARY_SCREEN[0], AUXILIARY_SCREEN[1]),
            )),
            focused: false,
            ..Default::default()
        },
        |ui| eframe::App::ui(application, ui, &mut eframe::Frame::_new_kittest()),
    );
    output.textures_delta.clear();
}

fn auxiliary_until(
    application: &mut NativeApplication,
    context: &egui::Context,
    phase: &str,
    ready: impl Fn(&NativeApplication) -> bool,
) {
    let deadline = Instant::now() + DEADLINE;
    loop {
        unfocused_main_step(application, context);
        if ready(application) {
            return;
        }
        assert!(Instant::now() < deadline, "phase={phase}");
        crate::idle_step::idle(context);
    }
}

fn run_auxiliary_palette(
    application: &mut NativeApplication,
    context: &egui::Context,
    events: &RoutedEvents,
    viewport: egui::ViewportId,
    command: &str,
) {
    events
        .borrow_mut()
        .insert(viewport, key(egui::Key::P, command_shift()));
    auxiliary_until(application, context, "auxiliary palette", |application| {
        application.commands_state.palette.is_open()
            && application
                .commands_state
                .palette
                .inspection()
                .has_input_focus
    });
    assert_eq!(application.shell_state.overlay_viewport, viewport);
    let label = crate::command_registry::registry()
        .unwrap()
        .command(command)
        .unwrap()
        .label(&application.locale);
    events
        .borrow_mut()
        .insert(viewport, vec![egui::Event::Text(label)]);
    auxiliary_until(application, context, command, |application| {
        application
            .commands_state
            .palette
            .inspection()
            .rows
            .iter()
            .any(|row| row.key == command && row.is_enabled && row.is_selected)
    });
    events
        .borrow_mut()
        .insert(viewport, key(egui::Key::Enter, egui::Modifiers::NONE));
    unfocused_main_step(application, context);
}

#[test]
fn 실제_app_팔레트_탭_창이동은_새창과_메인으로_옮기고_빈_pane은_무시한다() {
    let mut fixture = fixture("tab-window");
    let root = fixture.directory.join("alpha");
    std::fs::create_dir_all(&root).unwrap();
    let project = ProjectId::new();
    let state = isolated_state(fixture.directory.join("data"));
    insert_project(&state, &project, &root, "alpha", false);
    let moved = file_tab(&root, "moved.txt");
    let main_pane = {
        let mut layouts = state.layouts.write();
        let layout = layouts.get_mut(&project).unwrap();
        layout.root = PaneNode::Leaf {
            id: layout.focused_pane.clone(),
            tabs: vec![moved.clone()],
            active: Some(moved.id.clone()),
        };
        layout.focused_pane.clone()
    };
    focus_single_slot(&state, &project, &root, "alpha");
    let context = launch(&mut fixture, state);
    let events = route_viewports(&context);
    let application = fixture.application.as_mut().unwrap();
    let services = application.services.clone();
    let window_tabs = |slot: u32| -> Option<Vec<TabId>> {
        services.state.layouts.read()[&project]
            .auxiliary_windows
            .iter()
            .find(|window| window.slot == slot)
            .map(|window| {
                crate::tabs::tabs_in(&window.root)
                    .into_iter()
                    .map(|tab| tab.id.clone())
                    .collect()
            })
    };
    let main_tabs = || {
        pane_tabs(&services.state, &project, &main_pane)
            .0
            .into_iter()
            .map(|tab| tab.id)
            .collect::<Vec<_>>()
    };
    let is_window_open = |application: &NativeApplication, slot: u32| {
        application
            .shell_state
            .auxiliary_windows
            .find(&project, slot)
            .is_some()
    };
    settle(application, &context);

    run_palette(application, &context, "tab.moveToNewWindow");
    step_until(
        application,
        &context,
        "moved to a new window",
        |application| {
            window_tabs(NEW_WINDOW_SLOT) == Some(vec![moved.id.clone()])
                && is_window_open(application, NEW_WINDOW_SLOT)
                && main_tabs().is_empty()
        },
    );
    assert_eq!(
        services
            .windows
            .label_for(&project, NEW_WINDOW_SLOT)
            .as_deref(),
        Some(NEW_WINDOW_LABEL)
    );
    let viewport = application
        .shell_state
        .auxiliary_windows
        .find(&project, NEW_WINDOW_SLOT)
        .unwrap()
        .viewport;

    let revision = services.state.layouts.read()[&project].revision;
    run_palette(application, &context, "tab.moveToNewWindow");
    settle(application, &context);
    assert_eq!(services.state.layouts.read()[&project].revision, revision);
    assert!(!is_window_open(application, NEXT_WINDOW_SLOT));
    assert_eq!(application.shell_state.auxiliary_windows.windows().len(), 1);

    run_auxiliary_palette(
        application,
        &context,
        &events,
        viewport,
        "tab.moveToMainWindow",
    );
    auxiliary_until(application, &context, "back to main", |application| {
        main_tabs() == vec![moved.id.clone()]
            && window_tabs(NEW_WINDOW_SLOT).is_none()
            && !is_window_open(application, NEW_WINDOW_SLOT)
    });
    assert!(
        services
            .windows
            .label_for(&project, NEW_WINDOW_SLOT)
            .is_none()
    );
    assert_eq!(
        pane_tabs(&services.state, &project, &main_pane).1,
        Some(moved.id.clone())
    );
}

#[test]
fn 실제_app_첫_프레임은_창을_보이기_전에_설정한_테마_배경과_언어로_그려진다() {
    let mut fixture = fixture("reveal");
    let state = isolated_state(fixture.directory.join("data"));
    {
        let mut settings = state.settings.write();
        settings.theme_id = REVEAL_THEME.into();
        settings.follow_system_theme = false;
        settings.language = REVEAL_LANGUAGE.into();
        std::fs::write(
            state.paths.settings_file(),
            serde_json::to_vec(&*settings).unwrap(),
        )
        .unwrap();
    }
    let theme = taide_runtime::theme_actions::theme_get(&state, REVEAL_THEME.into()).unwrap();
    let background = crate::presentation::color(&theme, "app.background").unwrap();
    let egui_default = egui::Visuals::default().panel_fill;
    assert_ne!(background, egui_default);

    let context = launch(&mut fixture, state);
    let body = egui::FontId::proportional(taide_native_ui::presentation::BODY_FONT_SIZE);
    let unpainted = context.global_style().visuals.clone();
    assert_eq!(unpainted.panel_fill, background);
    assert!(!unpainted.dark_mode);
    assert_eq!(
        context.global_style().text_styles[&egui::TextStyle::Body],
        body
    );
    let application = fixture.application.as_mut().unwrap();
    assert_eq!(application.locale.id, REVEAL_LANGUAGE);

    let first = step(application, &context, Vec::new());
    let rect_fills = first
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect) => Some(rect.fill),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert!(rect_fills.contains(&background));
    assert!(!rect_fills.contains(&egui_default));
    assert_eq!(context.global_style().visuals.panel_fill, background);
    assert_eq!(
        taide_native_ui::ui_tokens::Tokens::get(&context),
        Some(taide_native_ui::ui_tokens::Tokens::new(&theme).unwrap())
    );

    let mut previewed = application.settings_state.resolved_theme.clone();
    previewed.colors.insert(
        "button.primaryBackground".into(),
        REVEAL_PREVIEW_PRIMARY.into(),
    );
    let primary =
        crate::presentation::parse_color(REVEAL_PREVIEW_PRIMARY, "button.primaryBackground")
            .unwrap();
    application.settings_state.resolved_theme = previewed.clone();
    application.settings_state.preview_theme = Some(previewed.clone());
    step_until(application, &context, "preview tokens", |_| {
        taide_native_ui::ui_tokens::Tokens::get(&context).map(|tokens| tokens.primary)
            == Some(primary)
    });
    assert_eq!(
        taide_native_ui::ui_tokens::Tokens::get(&context),
        Some(taide_native_ui::ui_tokens::Tokens::new(&previewed).unwrap())
    );
    for theme in [egui::Theme::Dark, egui::Theme::Light] {
        assert_eq!(
            context.style_of(theme).text_styles[&egui::TextStyle::Body],
            body
        );
    }
}

const RELOAD_FILE: &str = "reload.txt";
const RELOAD_EDIT: &str = "edited before reload ";
const RELOAD_TOAST: &str = "synthetic failure before reload";
const DISCARDED_FRAME_PASSES: usize = 2;

fn has_alert(output: &egui::FullOutput) -> bool {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .is_some_and(|update| {
            update
                .nodes
                .iter()
                .any(|(_, node)| node.role() == egui::accesskit::Role::Alert)
        })
}

fn is_refreshing_files(application: &NativeApplication, project: &ProjectId) -> bool {
    application
        .commands_state
        .palette_files
        .view(Some(project), None)
        .is_refreshing
}

fn reopen_files_palette(application: &mut NativeApplication, context: &egui::Context) {
    application.commands_state.palette.open(
        context,
        taide_native_ui::command_registry::PaletteEntry::Files,
    );
    step(application, context, Vec::new());
}

fn dismiss_palette(application: &mut NativeApplication, context: &egui::Context) {
    application.commands_state.palette.dismiss(context);
    settle(application, context);
}

#[test]
fn 실제_app_window_reload는_일시_ui와_fallback과_toast를_비우고_문서는_유지하며_데이터를_다시_읽는다()
 {
    let mut fixture = fixture("window-reload");
    let root = fixture.directory.join("alpha");
    std::fs::create_dir_all(&root).unwrap();
    let project = ProjectId::new();
    let state = isolated_state(fixture.directory.join("data"));
    insert_project(&state, &project, &root, "alpha", false);
    let edited = file_tab(&root, RELOAD_FILE);
    let TabKind::File { path } = edited.kind.clone() else {
        panic!("expected file tab")
    };
    {
        let mut layouts = state.layouts.write();
        let layout = layouts.get_mut(&project).unwrap();
        layout.root = PaneNode::Leaf {
            id: layout.focused_pane.clone(),
            tabs: vec![edited.clone()],
            active: Some(edited.id.clone()),
        };
    }
    focus_single_slot(&state, &project, &root, "alpha");
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    step_until(application, &context, "document", |application| {
        application.files.contains_key(&path)
    });
    let document = application.files[&path].id;
    let view = application
        .store
        .views()
        .for_document(document)
        .next()
        .unwrap()
        .id;
    taide_native_editor::editing::replace_selections(
        &mut application.store,
        view,
        RELOAD_EDIT,
        None,
    )
    .unwrap();
    let before = application.store.documents().snapshot(document).unwrap();

    let body = crate::editor_context_menu::body(&context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    step(application, &context, Vec::new());
    step(
        application,
        &context,
        key(egui::Key::F10, egui::Modifiers::SHIFT),
    );
    step_until(application, &context, "editor context menu", |_| {
        egui::Popup::is_any_open(&context)
    });
    taide_native_ui::error_boundary::inject_panic(
        &context,
        taide_native_ui::error_boundary::Region::StatusBar,
    );
    let discarded = step(application, &context, Vec::new());
    assert_eq!(
        discarded.platform_output.num_completed_passes,
        DISCARDED_FRAME_PASSES
    );
    settle(application, &context);
    assert!(egui::Popup::is_any_open(&context));
    application
        .commands_state
        .palette_commands
        .push("window.reload".into());
    step(application, &context, Vec::new());
    assert!(!egui::Popup::is_any_open(&context));

    reopen_files_palette(application, &context);
    step_until(application, &context, "file index", |application| {
        application
            .commands_state
            .palette_files
            .view(Some(&project), None)
            .paths
            .is_some()
            && !is_refreshing_files(application, &project)
    });
    dismiss_palette(application, &context);
    reopen_files_palette(application, &context);
    assert!(!is_refreshing_files(application, &project));
    dismiss_palette(application, &context);

    taide_native_ui::error_boundary::inject_panic(
        &context,
        taide_native_ui::error_boundary::Region::StatusBar,
    );
    step(application, &context, Vec::new());
    assert!(has_alert(&step(application, &context, Vec::new())));
    application
        .toasts
        .error(RELOAD_TOAST.into(), Instant::now());
    step(application, &context, Vec::new());
    assert_eq!(
        visible_toasts(application),
        [(Kind::Error, RELOAD_TOAST.to_owned())]
    );

    run_palette(application, &context, "window.reload");
    step(application, &context, Vec::new());
    let reloaded = step(application, &context, Vec::new());
    assert!(!application.commands_state.palette.is_open());
    assert!(!has_alert(&reloaded));
    assert!(application.toasts.inspection().is_empty());
    let after = application.store.documents().snapshot(document).unwrap();
    assert_eq!(after.revision, before.revision);
    assert_eq!(after.rope.to_string(), before.rope.to_string());
    assert!(after.rope.to_string().starts_with(RELOAD_EDIT));
    assert!(application.files.contains_key(&path));

    reopen_files_palette(application, &context);
    assert!(is_refreshing_files(application, &project));

    dismiss_palette(application, &context);
    application.shell_state.open_path_dialog.open();
    step(application, &context, Vec::new());
    application
        .commands_state
        .palette_commands
        .push("window.reload".into());
    settle(application, &context);
    assert!(!application.shell_state.open_path_dialog.is_open());
}

const RELOAD_AUXILIARY_TOAST: &str = "synthetic auxiliary failure before reload";

fn toast_titles(toasts: &crate::toast::Toasts) -> Vec<String> {
    toasts
        .inspection()
        .into_iter()
        .filter(|toast| !toast.is_dismissed)
        .map(|toast| toast.title)
        .collect()
}

#[test]
fn 실제_app_보조_창_window_reload는_그_창_toaster와_팔레트만_비우고_메인_창_fallback과_toast는_남긴다()
 {
    let mut fixture = fixture("window-reload-auxiliary");
    let root = fixture.directory.join("alpha");
    std::fs::create_dir_all(&root).unwrap();
    let project = ProjectId::new();
    let state = isolated_state(fixture.directory.join("data"));
    insert_project(&state, &project, &root, "alpha", false);
    let moved = file_tab(&root, RELOAD_FILE);
    {
        let mut layouts = state.layouts.write();
        let layout = layouts.get_mut(&project).unwrap();
        layout.root = PaneNode::Leaf {
            id: layout.focused_pane.clone(),
            tabs: vec![moved.clone()],
            active: Some(moved.id.clone()),
        };
    }
    focus_single_slot(&state, &project, &root, "alpha");
    let context = launch(&mut fixture, state);
    let events = route_viewports(&context);
    let application = fixture.application.as_mut().unwrap();
    settle(application, &context);
    run_palette(application, &context, "tab.moveToNewWindow");
    step_until(application, &context, "auxiliary window", |application| {
        application
            .shell_state
            .auxiliary_windows
            .find(&project, NEW_WINDOW_SLOT)
            .is_some()
    });
    let viewport = application
        .shell_state
        .auxiliary_windows
        .find(&project, NEW_WINDOW_SLOT)
        .unwrap()
        .viewport;
    settle(application, &context);
    reopen_files_palette(application, &context);
    step_until(application, &context, "file index", |application| {
        application
            .commands_state
            .palette_files
            .view(Some(&project), None)
            .paths
            .is_some()
            && !is_refreshing_files(application, &project)
    });
    dismiss_palette(application, &context);

    taide_native_ui::error_boundary::inject_panic(
        &context,
        taide_native_ui::error_boundary::Region::StatusBar,
    );
    step(application, &context, Vec::new());
    assert!(has_alert(&step(application, &context, Vec::new())));
    application
        .toasts
        .main()
        .error(RELOAD_TOAST.into(), Instant::now());
    application
        .toasts
        .auxiliary(viewport)
        .expect("the auxiliary window toaster")
        .error(RELOAD_AUXILIARY_TOAST.into(), Instant::now());
    events
        .borrow_mut()
        .insert(viewport, key(egui::Key::T, egui::Modifiers::ALT));
    step(
        application,
        &context,
        key(egui::Key::T, egui::Modifiers::ALT),
    );
    settle(application, &context);
    assert_eq!(
        toast_titles(application.toasts.auxiliary(viewport).unwrap()),
        [RELOAD_AUXILIARY_TOAST]
    );

    run_auxiliary_palette(application, &context, &events, viewport, "window.reload");
    auxiliary_until(application, &context, "auxiliary reload", |application| {
        !application.commands_state.palette.is_open()
    });
    unfocused_main_step(application, &context);
    assert!(
        toast_titles(application.toasts.auxiliary(viewport).unwrap()).is_empty(),
        "the reloaded window's toaster is emptied"
    );
    assert_eq!(
        toast_titles(application.toasts.main()),
        [RELOAD_TOAST],
        "the main window toaster is another window's"
    );
    assert!(
        has_alert(&step(application, &context, Vec::new())),
        "the main window fallback is another window's"
    );
    reopen_files_palette(application, &context);
    assert!(
        is_refreshing_files(application, &project),
        "the auxiliary window's project file index is read again"
    );
}

const RELOAD_OTHER_PROJECT: &str = "beta";
const RELOAD_KEYMAP: &str = r#"[{"actionId":"window.reload","key":"y","mods":["mod"]}]"#;

fn command_modifiers() -> egui::Modifiers {
    if cfg!(target_os = "macos") {
        egui::Modifiers::MAC_CMD | egui::Modifiers::COMMAND
    } else {
        egui::Modifiers::CTRL | egui::Modifiers::COMMAND
    }
}

fn settings_tab() -> Tab {
    Tab {
        id: TabId::new(),
        kind: TabKind::Settings,
        title: "Settings".into(),
        pinned: false,
        preview: false,
        dirty: false,
        view_state: None,
    }
}

fn launch_with_auxiliary_window(
    name: &str,
    moved: impl FnOnce(&std::path::Path) -> Tab,
) -> (
    Fixture,
    egui::Context,
    RoutedEvents,
    [ProjectId; 2],
    egui::ViewportId,
) {
    let mut fixture = fixture(name);
    let state = isolated_state(fixture.directory.join("data"));
    let projects = [ProjectId::new(), ProjectId::new()];
    let names = [GIT_PROJECT, RELOAD_OTHER_PROJECT];
    let roots = names.map(|name| fixture.directory.join(name));
    for ((project, root), name) in projects.iter().zip(&roots).zip(names) {
        std::fs::create_dir_all(root).unwrap();
        insert_project(&state, project, root, name, false);
    }
    let moved = moved(&roots[0]);
    {
        let mut layouts = state.layouts.write();
        let layout = layouts.get_mut(&projects[0]).unwrap();
        layout.root = PaneNode::Leaf {
            id: layout.focused_pane.clone(),
            tabs: vec![moved.clone()],
            active: Some(moved.id.clone()),
        };
    }
    {
        let slot = ShellSlotId::new();
        let mut session = state.session.write();
        session.projects = projects
            .iter()
            .zip(&roots)
            .zip(names)
            .map(|((project, root), name)| project_ref(project, root, name))
            .collect();
        session.active_project = Some(projects[0].clone());
        session.shell_slots = Some(ShellSlotTree::Leaf {
            slot_id: slot.clone(),
            project_id: projects[0].clone(),
        });
        session.focused_shell_slot = Some(slot);
    }
    let context = launch(&mut fixture, state);
    let events = route_viewports(&context);
    let application = fixture.application.as_mut().unwrap();
    settle(application, &context);
    run_palette(application, &context, "tab.moveToNewWindow");
    step_until(application, &context, "auxiliary window", |application| {
        application
            .shell_state
            .auxiliary_windows
            .find(&projects[0], NEW_WINDOW_SLOT)
            .is_some()
    });
    let viewport = application
        .shell_state
        .auxiliary_windows
        .find(&projects[0], NEW_WINDOW_SLOT)
        .unwrap()
        .viewport;
    settle(application, &context);
    (fixture, context, events, projects, viewport)
}

#[test]
fn 실제_app_overlay가_아닌_보조_창의_window_reload는_그_창_프로젝트만_다시_읽고_메인_창_대화상자를_남긴다()
 {
    let (mut fixture, context, events, [alpha, beta], viewport) =
        launch_with_auxiliary_window("window-reload-projects", |root| file_tab(root, RELOAD_FILE));
    let application = fixture.application.as_mut().unwrap();
    assert_eq!(
        application.shell_state.overlay_viewport,
        egui::ViewportId::ROOT
    );
    let now = Instant::now();
    for project in [&alpha, &beta] {
        let files = &mut application.commands_state.palette_files;
        files.observe(Some(project), true, now);
        files.accept(project, Ok(Vec::new()), now);
    }
    application.shell_state.open_path_dialog.open();
    application.services.state.settings.write().keymap_overrides = Some(RELOAD_KEYMAP.into());
    application
        .toasts
        .auxiliary(viewport)
        .expect("the auxiliary window toaster")
        .error(RELOAD_AUXILIARY_TOAST.into(), Instant::now());
    settle(application, &context);
    assert!(application.shell_state.open_path_dialog.is_open());

    events
        .borrow_mut()
        .insert(viewport, key(egui::Key::Y, command_modifiers()));
    let deadline = Instant::now() + DEADLINE;
    while !toast_titles(application.toasts.auxiliary(viewport).unwrap()).is_empty() {
        assert!(Instant::now() < deadline, "auxiliary key reload");
        unfocused_main_step(application, &context);
        crate::idle_step::idle(&context);
    }
    assert_eq!(
        application.shell_state.overlay_viewport,
        egui::ViewportId::ROOT
    );
    assert!(
        application.shell_state.open_path_dialog.is_open(),
        "a dialog of the overlay window is another window's"
    );
    let now = Instant::now();
    let files = &mut application.commands_state.palette_files;
    assert_eq!(
        files.observe(Some(&alpha), true, now),
        Some(alpha.clone()),
        "the reloaded window's project is read again"
    );
    assert_eq!(
        files.observe(Some(&beta), true, now),
        None,
        "a project the reloaded window does not show keeps its index"
    );
}

#[test]
fn 실제_app_메인_창의_window_reload는_보조_창의_settings_view와_파일_이력을_남긴다() {
    let (mut fixture, context, _events, [alpha, _], viewport) =
        launch_with_auxiliary_window("window-reload-main", |_| settings_tab());
    let application = fixture.application.as_mut().unwrap();
    step_until(
        application,
        &context,
        "auxiliary settings view",
        |application| {
            application
                .settings_state
                .settings_views
                .inspection()
                .values()
                .any(|view| view.viewport == viewport)
        },
    );
    let (owner, view) = application
        .settings_state
        .settings_views
        .inspection_mut()
        .iter_mut()
        .find(|(_, view)| view.viewport == viewport)
        .unwrap();
    view.snippets = Some(taide_native_ui::snippet_editor::Editor::new(owner.clone()));
    for window in [egui::ViewportId::ROOT, viewport] {
        application
            .git_state
            .histories
            .open(window, alpha.clone(), RELOAD_FILE.into());
    }
    settle(application, &context);

    application
        .commands_state
        .palette_commands
        .push("window.reload".into());
    settle(application, &context);
    assert!(
        application
            .git_state
            .histories
            .get(egui::ViewportId::ROOT)
            .is_none(),
        "the reloaded window's file history closes"
    );
    assert!(
        application.git_state.histories.get(viewport).is_some(),
        "the auxiliary window's file history is another window's"
    );
    assert!(
        application
            .settings_state
            .settings_views
            .inspection()
            .values()
            .any(|view| view.viewport == viewport && view.snippets.is_some()),
        "the auxiliary window's settings view keeps its snippet editor"
    );
}

const RELOAD_THEME_ID: &str = "synthetic-reload-theme";
const RELOAD_THEME_JSON: &str = r#"{"version":1,"id":"synthetic-reload-theme","name":"Synthetic","type":"dark","extends":"vscode-dark-modern"}"#;
const RELOAD_BROKEN_JSON: &str = "{";

#[test]
fn 실제_app_window_reload는_고친_테마_파일을_다시_읽어_재시도_없이_테마_배너를_닫는다() {
    let mut fixture = fixture("window-reload-banner");
    let state = isolated_state(fixture.directory.join("data"));
    let theme_file = state
        .paths
        .themes_dir()
        .join(format!("{RELOAD_THEME_ID}.json"));
    std::fs::create_dir_all(theme_file.parent().unwrap()).unwrap();
    std::fs::write(&theme_file, RELOAD_BROKEN_JSON).unwrap();
    {
        let mut settings = state.settings.write();
        settings.follow_system_theme = false;
        settings.theme_id = RELOAD_THEME_ID.into();
        std::fs::write(
            state.paths.settings_file(),
            serde_json::to_vec(&*settings).unwrap(),
        )
        .unwrap();
    }
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    let banner = presentation::message(&application.locale, "theme.loadFailed", &[]);
    step_until_output(application, &context, "theme banner", |_, output| {
        text_count(output, &banner) == 1
    });
    assert_ne!(
        application.settings_state.resolved_theme.id,
        RELOAD_THEME_ID
    );

    std::fs::write(&theme_file, RELOAD_THEME_JSON).unwrap();
    settle(application, &context);
    assert_eq!(
        text_count(&step(application, &context, Vec::new()), &banner),
        1,
        "a fixed file is not read again before a reload or a retry"
    );
    run_palette(application, &context, "window.reload");
    step_until_output(application, &context, "theme reloaded", |_, output| {
        text_count(output, &banner) == 0
    });
    assert_eq!(
        application.settings_state.resolved_theme.id,
        RELOAD_THEME_ID
    );
}

#[test]
fn 실제_app_팔레트_ime_디버그_복사는_비활성_행이라_클릭해도_실행되지_않는다() {
    let mut fixture = fixture("ime-debug");
    let state = isolated_state(fixture.directory.join("data"));
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    settle(application, &context);
    application.toasts = crate::toast_layers::ToastLayers::new().unwrap();
    application.commands_state.palette.open(
        &context,
        taide_native_ui::command_registry::PaletteEntry::Commands,
    );
    settle(application, &context);
    let label = crate::command_registry::registry()
        .unwrap()
        .command(IME_DEBUG_COMMAND)
        .unwrap()
        .label(&application.locale);
    step(application, &context, vec![egui::Event::Text(label)]);
    settle(application, &context);
    let row = application
        .commands_state
        .palette
        .inspection()
        .rows
        .iter()
        .find(|row| row.key == IME_DEBUG_COMMAND)
        .cloned()
        .unwrap();
    assert!(!row.is_enabled && !row.is_selected, "{row:?}");

    let center = row.rect.center();
    step(
        application,
        &context,
        vec![egui::Event::PointerMoved(center)],
    );
    for pressed in [true, false] {
        step(
            application,
            &context,
            vec![egui::Event::PointerButton {
                pos: center,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            }],
        );
    }
    settle(application, &context);
    assert!(application.commands_state.palette.is_open());
    assert!(application.commands_state.palette_commands.is_empty());
    assert!(visible_toasts(application).is_empty());
}

fn git_project(
    name: &str,
) -> (
    Fixture,
    std::path::PathBuf,
    std::path::PathBuf,
    ProjectId,
    AppState,
) {
    let fixture = fixture(name);
    let root = fixture.directory.join(GIT_PROJECT);
    let empty = fixture.directory.join("empty");
    crate::domains::git::fixture::repository(
        &root,
        &empty,
        &[(GIT_INITIAL_FILE, GIT_INITIAL_TEXT)],
    );
    let project = ProjectId::new();
    let state = isolated_state(fixture.directory.join("data"));
    insert_project(&state, &project, &root, GIT_PROJECT, false);
    focus_single_slot(&state, &project, &root, GIT_PROJECT);
    (fixture, root, empty, project, state)
}

fn text_count(output: &egui::FullOutput, text: &str) -> usize {
    output
        .shapes
        .iter()
        .filter(|clipped| {
            matches!(&clipped.shape, egui::Shape::Text(shape) if shape.galley.text() == text)
        })
        .count()
}

fn step_until_output(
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

fn palette_command_row(
    application: &mut NativeApplication,
    context: &egui::Context,
    command: &str,
) -> RowInspection {
    application.commands_state.palette.open(
        context,
        taide_native_ui::command_registry::PaletteEntry::Commands,
    );
    paint(application, context, Vec::new());
    paint(application, context, Vec::new());
    assert!(
        application
            .commands_state
            .palette
            .inspection()
            .has_input_focus
    );
    let label = crate::command_registry::registry()
        .unwrap()
        .command(command)
        .unwrap()
        .label(&application.locale);
    paint(application, context, vec![egui::Event::Text(label)]);
    let inspection = application.commands_state.palette.inspection();
    inspection
        .rows
        .iter()
        .find(|row| row.key == command)
        .cloned()
        .unwrap_or_else(|| panic!("{command}: {inspection:?}"))
}

fn run_palette_row(application: &mut NativeApplication, context: &egui::Context, command: &str) {
    let row = palette_command_row(application, context, command);
    assert!(row.is_enabled, "{row:?}");
    let is_selected = |application: &NativeApplication| {
        application
            .commands_state
            .palette
            .inspection()
            .rows
            .iter()
            .any(|row| row.key == command && row.is_selected)
    };
    for _ in 0..application.commands_state.palette.inspection().rows.len() {
        if is_selected(application) {
            break;
        }
        paint(
            application,
            context,
            key(egui::Key::ArrowDown, egui::Modifiers::NONE),
        );
        paint(application, context, Vec::new());
    }
    assert!(
        is_selected(application),
        "{:?}",
        application.commands_state.palette.inspection()
    );
    paint(
        application,
        context,
        key(egui::Key::Enter, egui::Modifiers::NONE),
    );
}

#[test]
fn 실제_app_프로젝트가_없으면_팔레트_git_revert와_태그는_비활성이고_보기_blame_이력은_무동작이다() {
    let mut fixture = fixture("git-empty");
    let state = isolated_state(fixture.directory.join("data"));
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    settle(application, &context);
    let layouts = application.services.state.layouts.read().len();
    application.toasts = crate::toast_layers::ToastLayers::new().unwrap();

    for command in ["git.revertHead", "git.createTagOnHead"] {
        let row = palette_command_row(application, &context, command);
        assert!(!row.is_enabled && !row.is_selected, "{row:?}");
        application.commands_state.palette.dismiss(&context);
        settle(application, &context);
    }
    for command in ["view.git", "git.toggleBlame", "git.openFileHistory"] {
        run_palette(application, &context, command);
        settle(application, &context);
        assert!(!application.commands_state.palette.is_open(), "{command}");
    }
    assert!(application.commands_state.palette_commands.is_empty());
    assert!(visible_toasts(application).is_empty());
    assert_eq!(application.services.state.layouts.read().len(), layouts);
    assert!(application.git_state.editors.is_empty());
    assert!(
        application
            .git_state
            .histories
            .get(egui::ViewportId::ROOT)
            .is_none()
    );
}

#[test]
fn 실제_app_팔레트_git_revert_head는_head를_되돌리고_태그_명령은_포커스_slot_git_보기에_head_태그_대화상자를_하나만_연다()
 {
    let (mut fixture, root, empty, project, state) = git_project("git-head");
    std::fs::write(root.join(GIT_SECOND_FILE), GIT_SECOND_TEXT).unwrap();
    crate::domains::git::fixture::git(&root, &empty, &["add", "--", GIT_SECOND_FILE]);
    crate::domains::git::fixture::git(&root, &empty, &["commit", "-m", GIT_SECOND_MESSAGE]);
    let slot = state.session.read().focused_shell_slot.clone().unwrap();
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    settle(application, &context);
    application.toasts = crate::toast_layers::ToastLayers::new().unwrap();
    let reverted = (
        Kind::Success,
        presentation::message(&application.locale, "git.revertSuccess", &[]),
    );

    run_palette(application, &context, "git.revertHead");
    step_until(application, &context, "head reverted", |application| {
        visible_toasts(application).contains(&reverted)
    });
    assert_eq!(
        crate::domains::git::fixture::git(&root, &empty, &["log", "-1", "--format=%s"]),
        format!("Revert \"{GIT_SECOND_MESSAGE}\"")
    );
    assert!(!root.join(GIT_SECOND_FILE).exists());

    application
        .explorer_search_state
        .symbol_sidebars
        .entry(&project, &slot)
        .view = View::Files;
    settle(application, &context);
    let heading = presentation::message(&application.locale, "git.createTag", &[]);
    let tag = |application: &NativeApplication| {
        application
            .git_state
            .panels
            .panel(&project, &slot)
            .and_then(|panel| panel.tag())
            .map(|tag| (tag.target.clone(), tag.opened))
    };

    run_palette(application, &context, "git.createTagOnHead");
    let output = step_until_output(
        application,
        &context,
        "head tag dialog",
        |application, output| {
            tag(application).is_some()
                && text_count(output, &heading) > 0
                && text_count(output, GIT_HEAD) > 0
        },
    );
    let dialog_titles = text_count(&output, &heading);
    let (target, opened) = tag(application).unwrap();
    assert_eq!(target, GIT_HEAD);
    assert_eq!(
        application
            .explorer_search_state
            .symbol_sidebars
            .entry(&project, &slot)
            .view,
        View::Git
    );

    run_palette(application, &context, "git.createTagOnHead");
    settle(application, &context);
    let output = step(application, &context, Vec::new());
    assert!(!application.commands_state.palette.is_open());
    assert_eq!(text_count(&output, &heading), dialog_titles);
    assert_eq!(tag(application), Some((GIT_HEAD.to_owned(), opened)));
}

#[test]
fn 실제_app_window_reload는_열린_git_태그_대화상자를_닫고_git_패널을_새로_mount한다() {
    let (mut fixture, _root, _empty, project, state) = git_project("window-reload-git");
    let slot = state.session.read().focused_shell_slot.clone().unwrap();
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    settle(application, &context);
    let heading = presentation::message(&application.locale, "git.createTag", &[]);
    let tag = |application: &NativeApplication| {
        application
            .git_state
            .panels
            .panel(&project, &slot)
            .and_then(|panel| panel.tag())
            .is_some()
    };
    run_palette(application, &context, "git.createTagOnHead");
    step_until_output(
        application,
        &context,
        "head tag dialog",
        |application, output| tag(application) && text_count(output, &heading) > 0,
    );

    run_palette(application, &context, "window.reload");
    step_until_output(
        application,
        &context,
        "the reloaded window drops the tag dialog",
        |application, output| !tag(application) && text_count(output, &heading) == 0,
    );
    assert!(
        application
            .git_state
            .panels
            .panel(&project, &slot)
            .is_some(),
        "the shown Git view mounts its panel again"
    );
}

#[test]
fn 실제_app_팔레트_git_blame과_파일_이력은_빈_pane에서_무동작이고_파일_편집기에서_blame_overlay와_이력을_연다()
 {
    let (mut fixture, root, _, project, state) = git_project("git-editor");
    let file = root
        .canonicalize()
        .unwrap()
        .join(GIT_INITIAL_FILE)
        .to_str()
        .unwrap()
        .to_owned();
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    settle(application, &context);
    application.toasts = crate::toast_layers::ToastLayers::new().unwrap();

    for command in ["git.toggleBlame", "git.openFileHistory"] {
        run_palette(application, &context, command);
        settle(application, &context);
    }
    assert!(visible_toasts(application).is_empty());
    assert!(application.git_state.editors.is_empty());
    assert!(
        application
            .git_state
            .histories
            .get(egui::ViewportId::ROOT)
            .is_none()
    );

    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::OpenFileTab {
            project: project.clone(),
            pane: None,
            path: file.clone(),
            preview: false,
        }
    )));
    let active = |application: &NativeApplication| {
        let layouts = application.services.state.layouts.read();
        let layout = &layouts[&project];
        taide_native_ui::snapshot::active_tab(&layout.root, &layout.focused_pane)
            .map(|tab| (layout.focused_pane.clone(), tab.id.clone()))
    };
    step_until(application, &context, "file editor", |application| {
        active(application).is_some_and(|(pane, tab)| {
            application
                .git_state
                .editors
                .get(&pane)
                .is_some_and(|editor| editor.tab == tab)
        })
    });
    let (pane, _) = active(application).unwrap();

    run_palette_row(application, &context, "git.toggleBlame");
    step_until(application, &context, "blame overlay", |application| {
        application
            .git_state
            .editors
            .get(&pane)
            .is_some_and(|editor| editor.blame.overlay().is_some())
    });

    run_palette_row(application, &context, "git.openFileHistory");
    step_until(application, &context, "file history", |application| {
        application
            .git_state
            .histories
            .get(egui::ViewportId::ROOT)
            .is_some_and(|panel| panel.path == file)
    });
}

const SYNC_GIST: &str = "fixture-gist";
const SYNC_PAT: &str = "ghp_fixture";
const SYNC_LAST_SYNCED: &str = "2026-10-01T00:00:00Z";
const SYNC_REMOTE_NEWER: &str = "2026-10-04T00:00:00Z";
const SYNC_REMOTE_FONT: u32 = 21;
const SYNC_OVERRIDE: &str = r#"[{"actionId":"sync.uploadNow","key":"F9","mods":[]}]"#;

#[derive(Default)]
struct MemorySecrets(std::sync::Mutex<HashMap<&'static str, String>>);

impl taide_infra::secret::SecretStore for MemorySecrets {
    fn set(&self, account: taide_infra::secret::SecretAccount, value: &str) -> AppResult<()> {
        self.0
            .lock()
            .unwrap()
            .insert(account.as_str(), value.into());
        Ok(())
    }

    fn get(&self, account: taide_infra::secret::SecretAccount) -> AppResult<Option<String>> {
        Ok(self.0.lock().unwrap().get(account.as_str()).cloned())
    }

    fn delete(&self, account: taide_infra::secret::SecretAccount) -> AppResult<()> {
        self.0.lock().unwrap().remove(account.as_str());
        Ok(())
    }
}

struct SyncGist {
    updated_at: std::sync::Mutex<Result<String, String>>,
    fetched: std::sync::Mutex<Result<(String, String), String>>,
    uploads: std::sync::atomic::AtomicUsize,
    fetches: std::sync::atomic::AtomicUsize,
}

impl SyncGist {
    fn new(fetched_at: &str) -> Self {
        let payload = serde_json::json!({
            "schemaVersion": taide_model::settings::SETTINGS_SCHEMA_VERSION,
            "updatedAt": SYNC_REMOTE_NEWER,
            "settings": {"editorFontSize": SYNC_REMOTE_FONT},
            "themes": [],
            "locales": [],
        })
        .to_string();
        Self {
            updated_at: std::sync::Mutex::new(Ok(SYNC_REMOTE_NEWER.into())),
            fetched: std::sync::Mutex::new(Ok((fetched_at.into(), payload))),
            uploads: Default::default(),
            fetches: Default::default(),
        }
    }

    fn count(counter: &std::sync::atomic::AtomicUsize) -> usize {
        counter.load(std::sync::atomic::Ordering::SeqCst)
    }
}

fn sync_answer<T: Clone + Send + 'static>(
    value: &std::sync::Mutex<Result<T, String>>,
) -> crate::settings_ports::GistFuture<'static, T> {
    let value = value.lock().unwrap().clone().map_err(AppError::Internal);
    Box::pin(async move { value })
}

impl crate::settings_ports::GistClient for SyncGist {
    fn discover<'a>(
        &'a self,
        _: &'a str,
        _: Option<&'a str>,
    ) -> crate::settings_ports::GistFuture<'a, Option<(String, String)>> {
        Box::pin(async { Ok(None) })
    }

    fn create<'a>(
        &'a self,
        _: &'a str,
        _: &'a str,
    ) -> crate::settings_ports::GistFuture<'a, (String, String)> {
        Box::pin(async { Err(AppError::Internal("fixture gist is never created".into())) })
    }

    fn update<'a>(
        &'a self,
        token: &'a str,
        gist_id: &'a str,
        _: &'a str,
    ) -> crate::settings_ports::GistFuture<'a, String> {
        assert_eq!((token, gist_id), (SYNC_PAT, SYNC_GIST));
        self.uploads
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        sync_answer(&self.updated_at)
    }

    fn fetch<'a>(
        &'a self,
        token: &'a str,
        gist_id: &'a str,
    ) -> crate::settings_ports::GistFuture<'a, (String, String)> {
        assert_eq!((token, gist_id), (SYNC_PAT, SYNC_GIST));
        self.fetches
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        sync_answer(&self.fetched)
    }
}

fn launch_sync(
    fixture: &mut Fixture,
    secrets: &Arc<MemorySecrets>,
    gist: &Arc<SyncGist>,
) -> egui::Context {
    let state = isolated_state(fixture.directory.join("data"));
    {
        let mut settings = state.settings.write();
        settings.sync_gist_id = Some(SYNC_GIST.into());
        settings.sync_last_synced_at = Some(SYNC_LAST_SYNCED.into());
    }
    secrets.0.lock().unwrap().insert(
        taide_infra::secret::SecretAccount::GithubSync.as_str(),
        SYNC_PAT.into(),
    );
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();
    let tasks = taide_runtime::TaskSupervisor::new(runtime.handle().clone());
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut application = NativeApplication::new_with_overrides(
        &eframe::CreationContext::_new_kittest(context.clone()),
        runtime,
        state,
        tasks,
        fixture.directory.join("bin/taide"),
        Vec::new(),
        crate::application::Overrides {
            secret_store: Some(taide_infra::secret::SecretStoreState::with_store(
                secrets.clone(),
            )),
            ..Default::default()
        },
    )
    .unwrap();
    application.settings_state.sections_ports = Arc::new(crate::settings_ports::Ports {
        gist: crate::settings_ports::Gist(gist.clone()),
        ..Default::default()
    });
    fixture.application = Some(application);
    let application = fixture.application.as_mut().unwrap();
    settle(application, &context);
    application.toasts = crate::toast_layers::ToastLayers::new().unwrap();
    context
}

fn latest_toast(application: &NativeApplication) -> taide_native_ui::toast::Inspection {
    application
        .toasts
        .inspection()
        .into_iter()
        .find(|toast| !toast.is_dismissed)
        .expect("a live toast")
}

fn editor_font_size(application: &NativeApplication) -> u32 {
    application.services.state.settings.read().editor_font_size
}

#[test]
fn 실제_app_팔레트_sync_업로드는_settings_탭_없이_성공과_실패를_원본_toast로_알린다() {
    let mut fixture = fixture("sync-upload");
    let secrets = Arc::new(MemorySecrets::default());
    let gist = Arc::new(SyncGist::new(SYNC_LAST_SYNCED));
    let context = launch_sync(&mut fixture, &secrets, &gist);
    let application = fixture.application.as_mut().unwrap();
    assert!(application.services.state.layouts.read().is_empty());
    let uploaded = presentation::message(&application.locale, "settings.syncUploadSuccess", &[]);
    let failed = presentation::message(&application.locale, "settings.syncUploadFailed", &[]);

    run_palette(application, &context, "sync.uploadNow");
    step_until(application, &context, "upload success", |application| {
        !visible_toasts(application).is_empty()
    });
    assert_eq!(visible_toasts(application), [(Kind::Success, uploaded)]);
    assert_eq!(SyncGist::count(&gist.uploads), 1);

    *gist.updated_at.lock().unwrap() = Err("fixture upload rejected".into());
    application.toasts = crate::toast_layers::ToastLayers::new().unwrap();
    run_palette(application, &context, "sync.uploadNow");
    step_until(application, &context, "upload failure", |application| {
        !visible_toasts(application).is_empty()
    });
    assert_eq!(visible_toasts(application), [(Kind::Error, failed)]);
    let toast = latest_toast(application);
    assert!(toast.description.is_none() && toast.action_label.is_none());
    assert_eq!(SyncGist::count(&gist.uploads), 2);
}

#[test]
fn 실제_app_팔레트_sync_다운로드_충돌은_경고_toast의_원격_당김으로_한번_강제_다운로드한다() {
    let mut fixture = fixture("sync-conflict");
    let secrets = Arc::new(MemorySecrets::default());
    let gist = Arc::new(SyncGist::new(SYNC_REMOTE_NEWER));
    let context = launch_sync(&mut fixture, &secrets, &gist);
    let application = fixture.application.as_mut().unwrap();
    let local_font = editor_font_size(application);
    let message = |key| presentation::message(&application.locale, key, &[]);
    let title = message("settings.syncConflictTitle");
    let description = message("settings.syncConflictDescription");
    let pull = message("settings.syncConflictPullRemote");
    let downloaded = message("settings.syncDownloadSuccess");

    run_palette(application, &context, "sync.downloadNow");
    step_until(application, &context, "conflict toast", |application| {
        application
            .toasts
            .inspection()
            .iter()
            .any(|toast| toast.action.is_some())
    });
    let toast = latest_toast(application);
    assert_eq!(
        (toast.kind, toast.title.as_str()),
        (Kind::Warning, title.as_str())
    );
    assert_eq!(toast.description.as_deref(), Some(description.as_str()));
    assert_eq!(toast.action_label.as_deref(), Some(pull.as_str()));
    assert_eq!(editor_font_size(application), local_font);
    assert_eq!(SyncGist::count(&gist.fetches), 1);

    let stable = std::cell::Cell::new(None);
    step_until(application, &context, "action settled", |application| {
        let action = latest_toast(application).action;
        action.is_some() && stable.replace(action) == action
    });
    let button = latest_toast(application).action.unwrap().center();
    step(
        application,
        &context,
        vec![
            egui::Event::PointerMoved(button),
            egui::Event::PointerButton {
                pos: button,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    step(
        application,
        &context,
        vec![egui::Event::PointerButton {
            pos: button,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    step_until(application, &context, "forced download", |application| {
        visible_toasts(application).contains(&(Kind::Success, downloaded.clone()))
    });
    assert_eq!(editor_font_size(application), SYNC_REMOTE_FONT);
    assert_eq!(SyncGist::count(&gist.fetches), 2);
    assert_eq!(SyncGist::count(&gist.uploads), 0);
}

#[test]
fn 실제_app_팔레트_sync_다운로드는_충돌이_없으면_바로_성공하고_미연결이면_실패를_알린다() {
    let mut fixture = fixture("sync-download");
    let secrets = Arc::new(MemorySecrets::default());
    let gist = Arc::new(SyncGist::new(SYNC_LAST_SYNCED));
    let context = launch_sync(&mut fixture, &secrets, &gist);
    let application = fixture.application.as_mut().unwrap();
    let downloaded =
        presentation::message(&application.locale, "settings.syncDownloadSuccess", &[]);
    let failed = presentation::message(&application.locale, "settings.syncDownloadFailed", &[]);

    run_palette(application, &context, "sync.downloadNow");
    step_until(application, &context, "download success", |application| {
        !visible_toasts(application).is_empty()
    });
    assert_eq!(visible_toasts(application), [(Kind::Success, downloaded)]);
    assert_eq!(editor_font_size(application), SYNC_REMOTE_FONT);

    secrets.0.lock().unwrap().clear();
    application.toasts = crate::toast_layers::ToastLayers::new().unwrap();
    run_palette(application, &context, "sync.downloadNow");
    step_until(application, &context, "download failure", |application| {
        !visible_toasts(application).is_empty()
    });
    assert_eq!(visible_toasts(application), [(Kind::Error, failed)]);
    assert_eq!(SyncGist::count(&gist.fetches), 1);
}

#[test]
fn 실제_app_sync_업로드_키_override는_팔레트와_같은_성공_toast를_보인다() {
    let mut fixture = fixture("sync-key");
    let secrets = Arc::new(MemorySecrets::default());
    let gist = Arc::new(SyncGist::new(SYNC_LAST_SYNCED));
    let context = launch_sync(&mut fixture, &secrets, &gist);
    let application = fixture.application.as_mut().unwrap();
    let uploaded = presentation::message(&application.locale, "settings.syncUploadSuccess", &[]);
    application.services.state.settings.write().keymap_overrides = Some(SYNC_OVERRIDE.into());

    paint(
        application,
        &context,
        key(egui::Key::F9, egui::Modifiers::NONE),
    );
    step_until(application, &context, "key upload", |application| {
        !visible_toasts(application).is_empty()
    });
    assert_eq!(visible_toasts(application), [(Kind::Success, uploaded)]);
    assert_eq!(SyncGist::count(&gist.uploads), 1);
}

fn flattened_rects(output: &egui::FullOutput) -> Vec<egui::epaint::RectShape> {
    fn collect(shape: &egui::Shape, rects: &mut Vec<egui::epaint::RectShape>) {
        match shape {
            egui::Shape::Rect(rect) => rects.push(rect.clone()),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, rects)),
            _ => {}
        }
    }
    let mut rects = Vec::new();
    output
        .shapes
        .iter()
        .for_each(|clipped| collect(&clipped.shape, &mut rects));
    rects
}

#[test]
fn 실제_app_settings_탭은_공용_switch_역할과_card_토큰으로_그린다() {
    let (mut fixture, _, _, _, state) = git_project("settings-controls");
    let theme =
        taide_runtime::theme_actions::theme_get(&state, state.settings.read().theme_id.clone())
            .unwrap();
    let tokens = taide_native_ui::ui_tokens::Tokens::new(&theme).unwrap();
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    settle(application, &context);
    let label = presentation::message(&application.locale, "settings.showSystemUsage", &[]);
    let expected = if application.services.state.settings.read().show_system_usage {
        egui::accesskit::Toggled::True
    } else {
        egui::accesskit::Toggled::False
    };

    run_palette(application, &context, "settings.open");
    let output = step_until_output(application, &context, "settings switch", |_, output| {
        output
            .platform_output
            .accesskit_update
            .as_ref()
            .is_some_and(|update| {
                update.nodes.iter().any(|(_, node)| {
                    node.label() == Some(label.as_str())
                        && node.role() == egui::accesskit::Role::Switch
                })
            })
    });
    let switch = output
        .platform_output
        .accesskit_update
        .as_ref()
        .unwrap()
        .nodes
        .iter()
        .find(|(_, node)| node.label() == Some(label.as_str()))
        .map(|(_, node)| node.clone())
        .unwrap();
    assert_eq!(switch.toggled(), Some(expected));
    assert!(flattened_rects(&output).iter().any(|rect| {
        rect.fill == tokens.card
            && rect.stroke.color == tokens.border
            && rect.corner_radius
                == egui::CornerRadius::same(taide_native_ui::ui_tokens::RADIUS_LG as u8)
    }));
}

#[test]
fn 실제_app_dirty_탭_닫기는_공용_알림으로_그려_바깥_클릭에_열린_채이고_escape는_탭을_지킨다() {
    const OUTSIDE: egui::Pos2 = egui::pos2(4.0, 4.0);
    const BUTTON_TOLERANCE: f32 = 0.01;
    let (mut fixture, root, _, project, state) = git_project("close-dirty-alert");
    let file = root
        .canonicalize()
        .unwrap()
        .join(GIT_INITIAL_FILE)
        .to_str()
        .unwrap()
        .to_owned();
    let theme =
        taide_runtime::theme_actions::theme_get(&state, state.settings.read().theme_id.clone())
            .unwrap();
    let tokens = taide_native_ui::ui_tokens::Tokens::new(&theme).unwrap();
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    settle(application, &context);
    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::OpenFileTab {
            project: project.clone(),
            pane: None,
            path: file.clone(),
            preview: false,
        }
    )));
    step_until(application, &context, "file document", |application| {
        application.files.contains_key(&file)
    });
    let document = application.files[&file].id;
    let view = application
        .store
        .views()
        .for_document(document)
        .next()
        .unwrap()
        .id;
    taide_native_editor::editing::replace_selections(&mut application.store, view, "dirty", None)
        .unwrap();
    let tab = {
        let layouts = application.services.state.layouts.read();
        let layout = &layouts[&project];
        taide_native_ui::snapshot::active_tab(&layout.root, &layout.focused_pane)
            .unwrap()
            .id
            .clone()
    };
    let has_tab = |application: &NativeApplication| {
        let layouts = application.services.state.layouts.read();
        crate::tabs::tabs_in(&layouts[&project].root)
            .iter()
            .any(|candidate| candidate.id == tab)
    };
    application.request_tab_close(tab.clone());
    let discard = presentation::message(&application.locale, "tab.confirmCloseDirtyDiscard", &[]);
    let is_settled_alert = |output: &egui::FullOutput| {
        flattened_rects(output).iter().any(|rect| {
            rect.fill == tokens.modal_background && rect.stroke.color == tokens.modal_border
        })
    };
    let output = step_until_output(application, &context, "close alert", |_, output| {
        text_count(output, &discard) == 1 && is_settled_alert(output)
    });
    let rects = flattened_rects(&output);
    assert!(
        rects.iter().any(|rect| {
            rect.fill == tokens.destructive
                && (rect.rect.height() - taide_native_ui::ui_dialog::BUTTON_HEIGHT).abs()
                    < BUTTON_TOLERANCE
        }),
        "the discard action is a destructive button"
    );
    let is_button = |rect: &&egui::epaint::RectShape| {
        (rect.rect.height() - taide_native_ui::ui_dialog::BUTTON_HEIGHT).abs() < BUTTON_TOLERANCE
    };
    assert!(
        rects
            .iter()
            .filter(is_button)
            .any(|rect| rect.fill == tokens.primary),
        "the save action is a default button"
    );
    assert!(
        rects
            .iter()
            .filter(is_button)
            .any(|rect| rect.fill == tokens.background),
        "the cancel action is an outline button on the background token"
    );

    for pressed in [true, false] {
        step(
            application,
            &context,
            vec![
                egui::Event::PointerMoved(OUTSIDE),
                egui::Event::PointerButton {
                    pos: OUTSIDE,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
    }
    settle(application, &context);
    assert!(
        application.editor_state.pending_tab_close.is_some(),
        "a click outside an alert dialog keeps it open"
    );

    paint(
        application,
        &context,
        key(egui::Key::Escape, egui::Modifiers::NONE),
    );
    step_until(application, &context, "close cancelled", |application| {
        application.editor_state.pending_tab_close.is_none()
    });
    settle(application, &context);
    assert!(has_tab(application));
    assert!(
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .dirty
    );
}

fn focused_label(output: &egui::FullOutput) -> Option<String> {
    let update = output.platform_output.accesskit_update.as_ref()?;
    update
        .nodes
        .iter()
        .find(|(id, _)| *id == update.focus)
        .and_then(|(_, node)| node.label())
        .map(str::to_owned)
}

#[test]
fn 실제_app_탐색기_삭제_확인은_알림으로_cancel_focus_바깥_클릭_무시_escape는_파일을_지킨다() {
    const OUTSIDE: egui::Pos2 = egui::pos2(4.0, 4.0);
    let (mut fixture, root, _, project, state) = git_project("explorer-delete-alert");
    let path = root.join(GIT_INITIAL_FILE);
    let theme =
        taide_runtime::theme_actions::theme_get(&state, state.settings.read().theme_id.clone())
            .unwrap();
    let tokens = taide_native_ui::ui_tokens::Tokens::new(&theme).unwrap();
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    settle(application, &context);
    application.explorer_search_state.pending_entry_delete = Some(
        crate::delete_dialog::Confirmation::new(crate::explorer_delete::Request {
            project,
            path: path.to_str().unwrap().to_owned(),
            name: GIT_INITIAL_FILE.into(),
        }),
    );
    let title = presentation::message(
        &application.locale,
        "explorer.deleteConfirmTitle",
        &[("name", GIT_INITIAL_FILE)],
    );
    let cancel = presentation::message(&application.locale, "common.cancel", &[]);
    let output = step_until_output(application, &context, "delete alert", |_, output| {
        text_count(output, &title) == 1
            && context
                .memory(|memory| memory.top_modal_layer())
                .is_some_and(|layer| context.layer_transform_to_global(layer).is_none())
    });
    let rects = flattened_rects(&output);
    assert!(rects.iter().any(|rect| {
        rect.fill == tokens.modal_background && rect.stroke.color == tokens.modal_border
    }));
    assert!(
        rects.iter().any(|rect| rect.fill == tokens.destructive),
        "the delete action is a destructive button"
    );
    step_until_output(application, &context, "cancel focus", |_, output| {
        focused_label(output).as_deref() == Some(cancel.as_str())
    });

    for pressed in [true, false] {
        step(
            application,
            &context,
            vec![
                egui::Event::PointerMoved(OUTSIDE),
                egui::Event::PointerButton {
                    pos: OUTSIDE,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
    }
    settle(application, &context);
    assert!(
        application
            .explorer_search_state
            .pending_entry_delete
            .is_some(),
        "a click outside an alert dialog keeps it open"
    );

    paint(
        application,
        &context,
        key(egui::Key::Escape, egui::Modifiers::NONE),
    );
    step_until(application, &context, "delete cancelled", |application| {
        application
            .explorer_search_state
            .pending_entry_delete
            .is_none()
    });
    assert!(path.exists());
    assert!(!application.explorer_search_state.deleting_entry);
}
