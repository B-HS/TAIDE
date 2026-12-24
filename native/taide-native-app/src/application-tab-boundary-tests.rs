use super::*;
use crate::application::project_rail_tests::{
    Fixture, insert_project, isolated_state, launch, node_rect, pointer, project_ref,
};
use taide_model::app::AppFileTarget;
use taide_model::layout::{PaneNode, SplitDir};
use taide_model::project::ShellSlotTree;
use taide_native_editor::document::DocumentKey;
use taide_native_ui::error_boundary::{Region, inject_paint_panic};
use taide_native_ui::shell::{
    EXPLORER_DEFAULT_WIDTH, PROJECT_RAIL_WIDTH, TAB_HEIGHT, TITLE_HEIGHT,
};

const DEADLINE: Duration = Duration::from_secs(10);
const SETTLE_FRAMES: usize = 4;
const FIND_SLIDE_FRAMES: usize = 20;
const SCREEN: egui::Vec2 = egui::vec2(1400.0, 3600.0);
const RIGHT_FILE: &str = "right.txt";
const RIGHT_TEXT: &str = "right body\n";
const LEFT_TITLE: &str = "left-tab";
const TERMINAL_SHELL: &str = "/bin/cat";
const TERMINAL_BODY_OFFSET: f32 = 120.0;
const TYPED_BEFORE: &str = "ab";
const TYPED_IN_PANIC: &str = "cd";
const TYPED_AFTER_RETRY: &str = "ef";
const APP_FILE_TEXT: &str = "{\n  \"editorFontSize\": 14\n}\n";
const PANIC_FRAME_TEXT: &str = "x";
const RETRIED_TEXT: &str = "z";
const DECK_FILE: &str = "deck.pptx";
const SLIDE_TEXTS: [&str; 2] = ["first slide", "second slide"];
const SEARCH_TEXT: &str = "needle";
const MISSING_FILE: &str = "missing.txt";
const SCSS_FILE: &str = "left.scss";
const SCSS_SOURCE: &str = "$gap: 1; .a { margin: $gap; }\n";
const SCSS_RENAMED: &str = "$gap";

struct Panes {
    fixture: Fixture,
    context: egui::Context,
    ids: Ids,
}

struct Ids {
    project: ProjectId,
    panes: [PaneId; 2],
    left: TabId,
    right: TabId,
    right_path: String,
}

fn panes(name: &str, left: TabKind, configure: impl FnOnce(&taide_runtime::AppState)) -> Panes {
    panes_at(name, |_| left, configure)
}

/// Like [`panes`] with the left tab made from the project root, for a tab over a file it writes.
fn panes_at(
    name: &str,
    left: impl FnOnce(&std::path::Path) -> TabKind,
    configure: impl FnOnce(&taide_runtime::AppState),
) -> Panes {
    let mut fixture = Fixture {
        directory: std::env::temp_dir().join(format!(
            "taide-native-tab-boundary-{name}-{}",
            ProjectId::new()
        )),
        application: None,
    };
    let root = fixture.directory.join("alpha");
    std::fs::create_dir_all(fixture.directory.join("data")).unwrap();
    std::fs::create_dir_all(&root).unwrap();
    let root = root.canonicalize().unwrap();
    let right_path = root.join(RIGHT_FILE);
    std::fs::write(&right_path, RIGHT_TEXT).unwrap();
    let right_path = right_path.to_str().unwrap().to_owned();
    let left = left(&root);
    let tabs = [
        Tab {
            id: TabId::new(),
            kind: left,
            title: LEFT_TITLE.into(),
            pinned: false,
            preview: false,
            dirty: false,
            view_state: None,
        },
        Tab {
            id: TabId::new(),
            kind: TabKind::File {
                path: right_path.clone(),
            },
            title: RIGHT_FILE.into(),
            pinned: false,
            preview: false,
            dirty: false,
            view_state: None,
        },
    ];
    let panes = [PaneId::new(), PaneId::new()];
    let state = isolated_state(fixture.directory.join("data"));
    configure(&state);
    let project = ProjectId::new();
    insert_project(&state, &project, &root, "alpha", false);
    if let Some(layout) = state.layouts.write().get_mut(&project) {
        layout.focused_pane = panes[0].clone();
        layout.root = PaneNode::Split {
            id: PaneId::new(),
            dir: SplitDir::Horizontal,
            sizes: vec![0.5, 0.5],
            children: panes
                .iter()
                .zip(&tabs)
                .map(|(pane, tab)| PaneNode::Leaf {
                    id: pane.clone(),
                    active: Some(tab.id.clone()),
                    tabs: vec![tab.clone()],
                })
                .collect(),
        };
    }
    {
        let slot = ShellSlotId::new();
        let mut session = state.session.write();
        session.projects = vec![project_ref(&project, &root, "alpha")];
        session.active_project = Some(project.clone());
        session.focused_shell_slot = Some(slot.clone());
        session.shell_slots = Some(ShellSlotTree::Leaf {
            slot_id: slot,
            project_id: project.clone(),
        });
    }
    let context = launch(&mut fixture, state);
    let [left, right] = tabs.map(|tab| tab.id);
    Panes {
        fixture,
        context,
        ids: Ids {
            project,
            panes,
            left,
            right,
            right_path,
        },
    }
}

/// A frame of a window tall enough that the Settings switch under the theme list is on screen.
fn step(
    application: &mut NativeApplication,
    context: &egui::Context,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    step_sized(application, context, SCREEN, events)
}

fn step_sized(
    application: &mut NativeApplication,
    context: &egui::Context,
    screen: egui::Vec2,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, screen)),
            events,
            ..Default::default()
        },
        |ui| eframe::App::ui(application, ui, &mut eframe::Frame::_new_kittest()),
    );
    output.textures_delta.clear();
    output
}

fn step_until(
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

fn label(application: &NativeApplication, key: &str) -> String {
    presentation::message(&application.locale, key, &[])
}

fn alert(output: &egui::FullOutput) -> Option<egui::Rect> {
    let update = output.platform_output.accesskit_update.as_ref()?;
    update.nodes.iter().find_map(|(_, node)| {
        (node.role() == egui::accesskit::Role::Alert)
            .then(|| node.bounds())
            .flatten()
            .map(|bounds| {
                egui::Rect::from_min_max(
                    egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                    egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
                )
            })
    })
}

fn has_text(output: &egui::FullOutput, text: &str) -> bool {
    output.shapes.iter().any(
        |clipped| matches!(&clipped.shape, egui::Shape::Text(shape) if shape.galley.text() == text),
    )
}

fn explorer_panel() -> egui::Rect {
    egui::Rect::from_min_max(
        egui::pos2(PROJECT_RAIL_WIDTH, 0.0),
        egui::pos2(PROJECT_RAIL_WIDTH + EXPLORER_DEFAULT_WIDTH, f32::INFINITY),
    )
}

fn file_view(application: &NativeApplication, path: &str, tab: &TabId) -> Option<ViewId> {
    let document = application.files.get(path)?.id;
    application
        .store
        .views()
        .for_document(document)
        .find(|view| &view.key.tab == tab)
        .map(|view| view.id)
}

fn body_rect(context: &egui::Context, view: ViewId) -> Option<egui::Rect> {
    let body = crate::editor_context_menu::body(context, view)?;
    context.read_response(body).map(|response| response.rect)
}

/// The left pane's fallback replaced its contents, and the right editor, the explorer and the
/// status bar are still drawn.
fn assert_left_fallback(
    application: &NativeApplication,
    context: &egui::Context,
    output: &egui::FullOutput,
    panes: &Ids,
    inside: egui::Pos2,
) {
    for key in [
        Region::EditorArea.label_key(),
        "errorBoundary.description",
        "common.retry",
    ] {
        assert!(has_text(output, &label(application, key)), "{key}");
    }
    let fallback = alert(output).expect("editor area fallback is an alert");
    assert!(fallback.contains(inside), "{fallback:?} {inside:?}");
    let right = file_view(application, &panes.right_path, &panes.right).expect("right view");
    let right_body = body_rect(context, right).expect("right editor stays mounted");
    assert!(
        !fallback.intersects(right_body),
        "{fallback:?} {right_body:?}"
    );
    let slot = focused_slot(application);
    let separator = context
        .read_response(egui::Id::new(("explorer-separator", &slot)))
        .expect("the explorer keeps its separator")
        .rect;
    let explorer = explorer_panel().with_max_x(separator.right());
    assert!(node_rect(output, RIGHT_FILE, explorer).is_some());
    assert!(
        node_rect(
            output,
            &label(application, "problems.toggleAriaLabel"),
            egui::Rect::EVERYTHING
        )
        .is_some()
    );
}

fn retry(application: &mut NativeApplication, context: &egui::Context) {
    let output = step(application, context, Vec::new());
    let button = node_rect(
        &output,
        &label(application, "common.retry"),
        egui::Rect::EVERYTHING,
    )
    .expect("fallback retry button");
    step(
        application,
        context,
        pointer(button.center(), egui::PointerButton::Primary),
    );
}

fn terminal_session(
    application: &NativeApplication,
    project: &ProjectId,
    tab: &TabId,
) -> Option<Arc<crate::terminal_host::Session>> {
    let layouts = application.services.state.layouts.read();
    crate::tabs::tabs_in(&layouts.get(project)?.root)
        .into_iter()
        .find(|candidate| &candidate.id == tab)
        .and_then(|tab| match &tab.kind {
            TabKind::Terminal { session_id, .. } => application
                .terminal_agent_state
                .terminals
                .hub()
                .get(session_id),
            _ => None,
        })
}

fn screen_text(session: &crate::terminal_host::Session) -> String {
    session
        .snapshot(|snapshot| {
            snapshot
                .core
                .content()
                .unwrap()
                .display_iter
                .map(|cell| cell.c)
                .collect()
        })
        .unwrap()
}

fn left_tab_count(application: &NativeApplication, panes: &Ids) -> usize {
    let layouts = application.services.state.layouts.read();
    let PaneNode::Split { children, .. } = &layouts[&panes.project].root else {
        panic!("two panes");
    };
    children
        .iter()
        .find_map(|child| match child {
            PaneNode::Leaf { id, tabs, .. } if id == &panes.panes[0] => Some(tabs.len()),
            _ => None,
        })
        .expect("left pane")
}

#[test]
fn 실제_app은_터미널_그리기_panic을_그_pane만_fallback으로_바꾸고_메뉴_동작을_버리며_세션과_그_frame_입력을_유지하고_재시도로_새로_mount한다()
 {
    let Panes {
        mut fixture,
        context,
        ids: panes,
    } = panes(
        "terminal",
        TabKind::Terminal {
            session_id: String::new(),
            cwd: None,
        },
        |state| state.settings.write().shell_override = Some(TERMINAL_SHELL.into()),
    );
    let application = fixture.application.as_mut().unwrap();
    let left_pane = egui::Id::new(&panes.panes[0]);
    let output = step_until(
        application,
        &context,
        "terminal, editor and explorer",
        |application, output| {
            terminal_session(application, &panes.project, &panes.left).is_some()
                && file_view(application, &panes.right_path, &panes.right)
                    .is_some_and(|view| body_rect(&context, view).is_some())
                && node_rect(output, RIGHT_FILE, explorer_panel()).is_some()
                && node_rect(output, LEFT_TITLE, egui::Rect::EVERYTHING).is_some()
        },
    );
    let session = terminal_session(application, &panes.project, &panes.left).unwrap();
    let title = node_rect(&output, LEFT_TITLE, egui::Rect::EVERYTHING).unwrap();
    let inside = egui::pos2(title.center().x, title.bottom() + TERMINAL_BODY_OFFSET);
    step(
        application,
        &context,
        pointer(inside, egui::PointerButton::Primary),
    );
    step(
        application,
        &context,
        vec![egui::Event::Text(TYPED_BEFORE.into())],
    );
    step_until(application, &context, "typed before", |_, _| {
        screen_text(&session).contains(TYPED_BEFORE)
    });

    let copy = label(application, "terminal.copy");
    step(
        application,
        &context,
        pointer(inside, egui::PointerButton::Secondary),
    );
    step_until(application, &context, "terminal menu", |_, output| {
        has_text(output, &copy)
    });
    let tabs_before = left_tab_count(application, &panes);
    inject_paint_panic(&context, Region::EditorArea, left_pane);
    let mut events = vec![egui::Event::Text(label(application, "tab.newTerminal"))];
    events.extend([true, false].map(|pressed| egui::Event::Key {
        key: egui::Key::Enter,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }));
    let output = step(application, &context, events);
    assert_left_fallback(application, &context, &output, &panes, inside);
    for _ in 0..SETTLE_FRAMES {
        let output = step(application, &context, Vec::new());
        assert!(alert(&output).is_some());
        assert!(!has_text(&output, &copy));
    }
    assert_eq!(left_tab_count(application, &panes), tabs_before);

    retry(application, &context);
    let output = step_until(application, &context, "remount", |_, output| {
        alert(output).is_none()
    });
    assert!(!has_text(&output, &copy));
    let remounted = terminal_session(application, &panes.project, &panes.left).unwrap();
    assert!(Arc::ptr_eq(&session, &remounted));
    step(
        application,
        &context,
        pointer(inside, egui::PointerButton::Primary),
    );
    inject_paint_panic(&context, Region::EditorArea, left_pane);
    let output = step(
        application,
        &context,
        vec![egui::Event::Text(TYPED_IN_PANIC.into())],
    );
    assert_left_fallback(application, &context, &output, &panes, inside);
    step_until(
        application,
        &context,
        "panic frame input reached the shell",
        |_, output| alert(output).is_some() && screen_text(&session).contains(TYPED_IN_PANIC),
    );
    let alive = terminal_session(application, &panes.project, &panes.left).unwrap();
    assert!(Arc::ptr_eq(&session, &alive));

    retry(application, &context);
    step_until(application, &context, "second remount", |_, output| {
        alert(output).is_none()
    });
    step(
        application,
        &context,
        pointer(inside, egui::PointerButton::Primary),
    );
    step(
        application,
        &context,
        vec![egui::Event::Text(TYPED_AFTER_RETRY.into())],
    );
    step_until(application, &context, "typed after retry", |_, _| {
        screen_text(&session).contains(TYPED_AFTER_RETRY)
    });
}

#[test]
fn 실제_app은_설정_그리기_panic을_그_pane만_fallback으로_바꾸고_그_frame_변경을_버리며_설정값을_유지하고_재시도로_새로_mount한다()
 {
    let Panes {
        mut fixture,
        context,
        ids: panes,
    } = panes("settings", TabKind::Settings, |_| {});
    let application = fixture.application.as_mut().unwrap();
    let left_pane = egui::Id::new(&panes.panes[0]);
    let follow = label(application, "settings.followSystemTheme");
    let owner = crate::settings_view::Owner {
        project: panes.project.clone(),
        pane: panes.panes[0].clone(),
        tab: panes.left.clone(),
    };
    let output = step_until(
        application,
        &context,
        "settings, editor and explorer",
        |application, output| {
            node_rect(output, &follow, egui::Rect::EVERYTHING).is_some()
                && file_view(application, &panes.right_path, &panes.right)
                    .is_some_and(|view| body_rect(&context, view).is_some())
                && node_rect(output, RIGHT_FILE, explorer_panel()).is_some()
        },
    );
    let switch = node_rect(&output, &follow, egui::Rect::EVERYTHING).unwrap();
    let before = application
        .services
        .state
        .settings
        .read()
        .follow_system_theme;
    let mount = application
        .settings_state
        .settings_views
        .inspection()
        .get(&owner)
        .expect("mounted settings view")
        .mount;
    inject_paint_panic(&context, Region::EditorArea, left_pane);
    let output = step(
        application,
        &context,
        pointer(switch.center(), egui::PointerButton::Primary),
    );
    assert_left_fallback(application, &context, &output, &panes, switch.center());
    assert!(
        application
            .settings_state
            .settings_views
            .inspection()
            .get(&owner)
            .is_none()
    );
    for _ in 0..SETTLE_FRAMES {
        let output = step(application, &context, Vec::new());
        assert!(alert(&output).is_some());
    }
    assert_eq!(
        application
            .services
            .state
            .settings
            .read()
            .follow_system_theme,
        before
    );

    retry(application, &context);
    let output = step_until(application, &context, "remount", |_, output| {
        alert(output).is_none() && node_rect(output, &follow, egui::Rect::EVERYTHING).is_some()
    });
    let remounted = application
        .settings_state
        .settings_views
        .inspection()
        .get(&owner)
        .expect("remounted settings view")
        .mount;
    assert!(remounted > mount, "{remounted} {mount}");
    assert_eq!(
        application
            .services
            .state
            .settings
            .read()
            .follow_system_theme,
        before
    );
    let switch = node_rect(&output, &follow, egui::Rect::EVERYTHING).unwrap();
    step(
        application,
        &context,
        pointer(switch.center(), egui::PointerButton::Primary),
    );
    step_until(
        application,
        &context,
        "switch after retry",
        |application, _| {
            application
                .services
                .state
                .settings
                .read()
                .follow_system_theme
                != before
        },
    );
}

#[test]
fn 실제_app은_앱파일_편집기_그리기_중간_panic을_그_pane만_fallback으로_바꾸고_입력_편집을_유지하며_재시도로_새로_mount한다()
 {
    let Panes {
        mut fixture,
        context,
        ids: panes,
    } = panes(
        "app-file",
        TabKind::AppFile {
            target: AppFileTarget::Settings,
        },
        |state| std::fs::write(state.paths.settings_file(), APP_FILE_TEXT).unwrap(),
    );
    let application = fixture.application.as_mut().unwrap();
    let left_pane = egui::Id::new(&panes.panes[0]);
    let app_file_view = |application: &NativeApplication| {
        let document = application
            .store
            .documents()
            .find(&DocumentKey::AppFile(AppFileTarget::Settings))?;
        application
            .store
            .views()
            .for_document(document)
            .find(|view| view.key.tab == panes.left)
            .map(|view| view.id)
    };
    let app_file_text = |application: &NativeApplication| {
        let document = application
            .store
            .documents()
            .find(&DocumentKey::AppFile(AppFileTarget::Settings))
            .unwrap();
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string()
    };
    step_until(
        application,
        &context,
        "app file and editor",
        |application, output| {
            app_file_view(application).is_some_and(|view| body_rect(&context, view).is_some())
                && file_view(application, &panes.right_path, &panes.right)
                    .is_some_and(|view| body_rect(&context, view).is_some())
                && node_rect(output, RIGHT_FILE, explorer_panel()).is_some()
        },
    );
    let left = app_file_view(application).unwrap();
    let left_body = body_rect(&context, left).unwrap();
    let body = crate::editor_context_menu::body(&context, left).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    step(application, &context, Vec::new());
    inject_paint_panic(&context, Region::EditorArea, left_pane);
    let output = step(
        application,
        &context,
        vec![egui::Event::Text(PANIC_FRAME_TEXT.into())],
    );
    assert_left_fallback(application, &context, &output, &panes, left_body.center());
    let edited = format!("{PANIC_FRAME_TEXT}{APP_FILE_TEXT}");
    assert_eq!(app_file_text(application), edited);
    let output = step(application, &context, Vec::new());
    assert!(alert(&output).is_some());
    assert!(body_rect(&context, left).is_none());

    retry(application, &context);
    step_until(application, &context, "remount", |_, output| {
        alert(output).is_none() && body_rect(&context, left).is_some()
    });
    assert_eq!(app_file_text(application), edited);
    let body = crate::editor_context_menu::body(&context, left).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    step(application, &context, Vec::new());
    step(
        application,
        &context,
        vec![egui::Event::Text(RETRIED_TEXT.into())],
    );
    assert_eq!(
        app_file_text(application),
        format!("{PANIC_FRAME_TEXT}{RETRIED_TEXT}{APP_FILE_TEXT}")
    );
}

/// A point in the left pane's contents: between the explorer and the right editor's body.
fn left_inside(
    context: &egui::Context,
    application: &NativeApplication,
    panes: &Ids,
) -> egui::Pos2 {
    let right = file_view(application, &panes.right_path, &panes.right).expect("right view");
    let right_body = body_rect(context, right).expect("right editor body");
    egui::pos2(
        (explorer_panel().right() + right_body.left()) / 2.0,
        right_body.center().y,
    )
}

fn right_ready(context: &egui::Context, application: &NativeApplication, panes: &Ids) -> bool {
    file_view(application, &panes.right_path, &panes.right)
        .is_some_and(|view| body_rect(context, view).is_some())
}

fn deck() -> Vec<u8> {
    let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (index, text) in SLIDE_TEXTS.iter().enumerate() {
        writer
            .start_file(
                format!("ppt/slides/slide{}.xml", index + 1),
                zip::write::SimpleFileOptions::default(),
            )
            .unwrap();
        std::io::Write::write_all(
            &mut writer,
            format!("<p:sld><a:p><a:t>{text}</a:t></a:p></p:sld>").as_bytes(),
        )
        .unwrap();
    }
    writer.finish().unwrap().into_inner()
}

#[test]
fn 실제_app은_발표_미리보기_그리기_panic을_그_pane만_fallback으로_바꾸고_원본을_유지하며_재시도로_첫_슬라이드부터_새로_mount한다()
 {
    let Panes {
        mut fixture,
        context,
        ids: panes,
    } = panes_at(
        "presentation",
        |root| {
            let path = root.join(DECK_FILE);
            std::fs::write(&path, deck()).unwrap();
            TabKind::File {
                path: path.to_str().unwrap().to_owned(),
            }
        },
        |_| {},
    );
    let application = fixture.application.as_mut().unwrap();
    let left_pane = egui::Id::new(&panes.panes[0]);
    let slide = |application: &NativeApplication, index: usize| {
        presentation::message(
            &application.locale,
            "preview.presentation.slideLabel",
            &[("index", &index.to_string())],
        )
    };
    let output = step_until(
        application,
        &context,
        "deck outline",
        |application, output| {
            node_rect(output, &slide(application, 2), egui::Rect::EVERYTHING).is_some()
                && right_ready(&context, application, &panes)
        },
    );
    let second = node_rect(&output, &slide(application, 2), egui::Rect::EVERYTHING).unwrap();
    step(
        application,
        &context,
        pointer(second.center(), egui::PointerButton::Primary),
    );
    let previews = &application.preview_state.presentation_previews;
    assert_eq!(previews.selected(&panes.left), Some(1));
    let outline = previews.outline(&panes.left).unwrap().clone();

    inject_paint_panic(&context, Region::EditorArea, left_pane);
    let output = step(application, &context, Vec::new());
    assert_left_fallback(application, &context, &output, &panes, second.center());
    let previews = &application.preview_state.presentation_previews;
    assert_eq!(previews.selected(&panes.left), Some(0));
    assert!(Arc::ptr_eq(
        previews.outline(&panes.left).unwrap(),
        &outline
    ));
    for _ in 0..SETTLE_FRAMES {
        let output = step(application, &context, Vec::new());
        assert!(alert(&output).is_some());
        assert!(node_rect(&output, &slide(application, 2), egui::Rect::EVERYTHING).is_none());
    }

    retry(application, &context);
    step_until(application, &context, "remount", |application, output| {
        alert(output).is_none()
            && node_rect(output, &slide(application, 2), egui::Rect::EVERYTHING).is_some()
    });
    let previews = &application.preview_state.presentation_previews;
    assert_eq!(previews.selected(&panes.left), Some(0));
    assert!(Arc::ptr_eq(
        previews.outline(&panes.left).unwrap(),
        &outline
    ));
}

#[test]
fn 실제_app은_검색_편집기_그리기_panic에서_그_pass가_만든_본문은_잊어_재시도로_다시_실행하고_기억한_본문은_입력과_결과를_유지한다()
 {
    let Panes {
        mut fixture,
        context,
        ids: panes,
    } = panes(
        "search-editor",
        TabKind::SearchEditor {
            query: serde_json::from_value(serde_json::json!({ "text": SEARCH_TEXT })).unwrap(),
        },
        |_| {},
    );
    let application = fixture.application.as_mut().unwrap();
    let left_pane = egui::Id::new(&panes.panes[0]);
    let editor = |application: &NativeApplication| {
        application
            .explorer_search_state
            .search_editors
            .get(&panes.left)
            .map(|panel| panel.generation())
    };

    inject_paint_panic(&context, Region::EditorArea, left_pane);
    let output = step_until(
        application,
        &context,
        "first mount panic",
        |application, output| alert(output).is_some() && right_ready(&context, application, &panes),
    );
    assert_eq!(editor(application), None);
    let inside = left_inside(&context, application, &panes);
    assert_left_fallback(application, &context, &output, &panes, inside);
    for _ in 0..SETTLE_FRAMES {
        step(application, &context, Vec::new());
        assert_eq!(editor(application), None);
    }

    retry(application, &context);
    step_until(
        application,
        &context,
        "created again",
        |application, output| {
            alert(output).is_none() && editor(application).is_some_and(|generation| generation > 0)
        },
    );
    let generation = editor(application).unwrap();

    inject_paint_panic(&context, Region::EditorArea, left_pane);
    let output = step(application, &context, Vec::new());
    assert_left_fallback(application, &context, &output, &panes, inside);
    assert_eq!(editor(application), Some(generation));
    retry(application, &context);
    step_until(application, &context, "remembered", |_, output| {
        alert(output).is_none()
    });
    for _ in 0..SETTLE_FRAMES {
        step(application, &context, Vec::new());
    }
    assert_eq!(editor(application), Some(generation));
}

#[test]
fn 실제_app은_파일_적재_실패_화면_그리기_panic을_그_pane만_fallback으로_바꾸고_재시도로_같은_실패를_다시_그린다()
 {
    let Panes {
        mut fixture,
        context,
        ids: panes,
    } = panes_at(
        "failed-file",
        |root| TabKind::File {
            path: root.join(MISSING_FILE).to_str().unwrap().to_owned(),
        },
        |_| {},
    );
    let application = fixture.application.as_mut().unwrap();
    let left_pane = egui::Id::new(&panes.panes[0]);
    let failure = |application: &NativeApplication| {
        application
            .editor_state
            .failed
            .iter()
            .find(|(path, _)| path.ends_with(MISSING_FILE))
            .map(|(_, error)| crate::toast::describe_error(&application.locale, error))
    };
    step_until(
        application,
        &context,
        "load failure",
        |application, output| {
            failure(application).is_some_and(|text| has_text(output, &text))
                && right_ready(&context, application, &panes)
        },
    );
    let text = failure(application).unwrap();
    let inside = left_inside(&context, application, &panes);

    inject_paint_panic(&context, Region::EditorArea, left_pane);
    let output = step(application, &context, Vec::new());
    assert_left_fallback(application, &context, &output, &panes, inside);
    assert!(!has_text(&output, &text));
    for _ in 0..SETTLE_FRAMES {
        let output = step(application, &context, Vec::new());
        assert!(alert(&output).is_some());
        assert!(!has_text(&output, &text));
    }

    retry(application, &context);
    step_until(application, &context, "remount", |_, output| {
        alert(output).is_none() && has_text(output, &text)
    });
    assert_eq!(failure(application), Some(text));
}

#[test]
fn 실제_app은_이름_바꾸기_입력을_연_편집기_그리기_panic에서_그_세션을_닫아_재시도_뒤에_입력을_다시_보이지_않는다()
 {
    let Panes {
        mut fixture,
        context,
        ids: panes,
    } = panes_at(
        "rename",
        |root| {
            let path = root.join(SCSS_FILE);
            std::fs::write(&path, SCSS_SOURCE).unwrap();
            TabKind::File {
                path: path.to_str().unwrap().to_owned(),
            }
        },
        |_| {},
    );
    let application = fixture.application.as_mut().unwrap();
    let left_pane = egui::Id::new(&panes.panes[0]);
    let left_view = |application: &NativeApplication| {
        application
            .store
            .views()
            .for_document(
                application
                    .files
                    .iter()
                    .find(|(path, _)| path.ends_with(SCSS_FILE))?
                    .1
                    .id,
            )
            .find(|view| view.key.tab == panes.left)
            .map(|view| view.id)
    };
    step_until(application, &context, "editors", |application, _| {
        left_view(application).is_some_and(|view| body_rect(&context, view).is_some())
            && right_ready(&context, application, &panes)
    });
    let view = left_view(application).unwrap();
    let left_body = body_rect(&context, view).unwrap();
    let usage = SCSS_SOURCE.rfind(SCSS_RENAMED).unwrap() + 1;
    let state = application.store.views().get(view).unwrap().clone();
    application
        .store
        .set_view_state(
            view,
            taide_native_editor::view::SelectionSet {
                primary: 0,
                selections: vec![taide_native_editor::view::Selection {
                    anchor: usage,
                    head: usage,
                }],
            },
            state.scroll,
            state.folds,
        )
        .unwrap();
    let body = crate::editor_context_menu::body(&context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    step(application, &context, Vec::new());
    step(
        application,
        &context,
        crate::application::inlay_hints_tests::key(egui::Key::F2, egui::Modifiers::NONE),
    );
    step_until(
        application,
        &context,
        "rename prepared",
        |application, _| {
            application
                .editor_state
                .editor_rename
                .state
                .prepared()
                .is_some_and(|(_, prepared)| prepared.name == SCSS_RENAMED)
        },
    );
    step(application, &context, Vec::new());

    inject_paint_panic(&context, Region::EditorArea, left_pane);
    let output = step(application, &context, Vec::new());
    assert_left_fallback(application, &context, &output, &panes, left_body.center());
    assert!(
        application
            .editor_state
            .editor_rename
            .state
            .prepared()
            .is_none()
    );

    retry(application, &context);
    step_until(application, &context, "remount", |_, output| {
        alert(output).is_none() && body_rect(&context, view).is_some()
    });
    for _ in 0..SETTLE_FRAMES {
        step(application, &context, Vec::new());
        assert!(
            application
                .editor_state
                .editor_rename
                .state
                .prepared()
                .is_none()
        );
    }
}

fn focused_slot(application: &NativeApplication) -> ShellSlotId {
    application
        .services
        .state
        .session
        .read()
        .focused_shell_slot
        .clone()
        .expect("focused shell slot")
}

fn focused_pane(application: &NativeApplication, project: &ProjectId) -> PaneId {
    application.services.state.layouts.read()[project]
        .focused_pane
        .clone()
}

/// The tab bar row right of the explorer.
fn tab_row() -> egui::Rect {
    egui::Rect::from_min_max(
        egui::pos2(explorer_panel().right(), 0.0),
        egui::pos2(f32::INFINITY, TITLE_HEIGHT + TAB_HEIGHT),
    )
}

/// The explorer row and the status bar's problems toggle are drawn outside `fallback`.
fn assert_panels_kept(
    application: &NativeApplication,
    output: &egui::FullOutput,
    fallback: egui::Rect,
) {
    let row = node_rect(output, RIGHT_FILE, explorer_panel()).expect("explorer row");
    assert!(!fallback.contains(row.center()), "{fallback:?} {row:?}");
    let toggle = node_rect(
        output,
        &label(application, "problems.toggleAriaLabel"),
        egui::Rect::EVERYTHING,
    )
    .expect("status bar problems toggle");
    assert!(
        !fallback.contains(toggle.center()),
        "{fallback:?} {toggle:?}"
    );
}

#[test]
fn 실제_app은_탭바와_문제패널_그리기_panic을_프로젝트_편집기_영역만_fallback으로_바꾸고_그_pass_요청을_버리며_재시도로_문제패널을_새로_mount한다()
 {
    let Panes {
        mut fixture,
        context,
        ids: panes,
    } = panes("area", TabKind::Welcome, |_| {});
    let application = fixture.application.as_mut().unwrap();
    step_until(application, &context, "right editor", |application, _| {
        right_ready(&context, application, &panes)
    });
    let slot = focused_slot(application);
    let area = egui::Id::new(&slot);
    let editor_area = label(application, Region::EditorArea.label_key());
    let output = step(application, &context, Vec::new());
    let right_tab = node_rect(&output, RIGHT_FILE, tab_row()).expect("right tab");

    inject_paint_panic(&context, Region::EditorArea, area);
    let output = step(
        application,
        &context,
        pointer(right_tab.center(), egui::PointerButton::Primary),
    );
    assert!(has_text(&output, &editor_area));
    let fallback = alert(&output).expect("editor area fallback is an alert");
    assert!(fallback.contains(right_tab.center()), "{fallback:?}");
    assert!(node_rect(&output, RIGHT_FILE, tab_row()).is_none());
    assert_panels_kept(application, &output, fallback);
    for _ in 0..SETTLE_FRAMES {
        let output = step(application, &context, Vec::new());
        assert!(alert(&output).is_some());
        assert!(node_rect(&output, RIGHT_FILE, tab_row()).is_none());
    }
    assert_eq!(focused_pane(application, &panes.project), panes.panes[0]);

    retry(application, &context);
    let output = step_until(application, &context, "remount", |application, output| {
        alert(output).is_none() && right_ready(&context, application, &panes)
    });
    let right_tab = node_rect(&output, RIGHT_FILE, tab_row()).expect("right tab after retry");
    step(
        application,
        &context,
        pointer(right_tab.center(), egui::PointerButton::Primary),
    );
    step_until(
        application,
        &context,
        "right pane focus",
        |application, _| focused_pane(application, &panes.project) == panes.panes[1],
    );

    application.editor_state.problems.toggle(&slot);
    let title = label(application, "problems.title");
    let output = step_until(application, &context, "problems panel", |_, output| {
        has_text(output, &title)
    });
    let filter = node_rect(
        &output,
        &label(application, "problems.severity.error"),
        egui::Rect::EVERYTHING,
    )
    .expect("error filter");
    step(
        application,
        &context,
        pointer(filter.center(), egui::PointerButton::Primary),
    );
    assert_eq!(
        application.editor_state.problems.active_severities(&slot),
        Some([false, true, true, true])
    );
    let header = egui::Rect::from_min_max(
        egui::pos2(explorer_panel().right(), filter.top() - 1.0),
        egui::pos2(f32::INFINITY, filter.bottom() + 1.0),
    );
    let close_label = label(application, "common.close");
    let output = step(application, &context, Vec::new());
    let close = node_rect(&output, &close_label, header).expect("problems close");

    inject_paint_panic(&context, Region::EditorArea, area);
    let output = step(
        application,
        &context,
        pointer(close.center(), egui::PointerButton::Primary),
    );
    let fallback = alert(&output).expect("editor area fallback is an alert");
    assert!(fallback.contains(close.center()), "{fallback:?}");
    assert!(fallback.contains(right_tab.center()), "{fallback:?}");
    assert!(!has_text(&output, &title));
    assert_panels_kept(application, &output, fallback);
    assert!(application.editor_state.problems.is_open(&slot));
    assert_eq!(
        application.editor_state.problems.active_severities(&slot),
        Some([true; 4])
    );
    for _ in 0..SETTLE_FRAMES {
        let output = step(application, &context, Vec::new());
        assert!(alert(&output).is_some());
        assert!(application.editor_state.problems.is_open(&slot));
    }

    retry(application, &context);
    let output = step_until(application, &context, "problems remount", |_, output| {
        alert(output).is_none() && has_text(output, &title)
    });
    assert_eq!(
        application.editor_state.problems.active_severities(&slot),
        Some([true; 4])
    );
    let close = node_rect(&output, &close_label, header).expect("problems close after retry");
    step(
        application,
        &context,
        pointer(close.center(), egui::PointerButton::Primary),
    );
    assert!(!application.editor_state.problems.is_open(&slot));
}

#[test]
fn 실제_app은_상태_표시줄_그리기_panic을_그_줄만_fallback으로_바꾸고_그_pass_문제_토글을_버리며_재시도로_새로_그린다()
 {
    let Panes {
        mut fixture,
        context,
        ids: panes,
    } = panes("status", TabKind::Welcome, |_| {});
    let application = fixture.application.as_mut().unwrap();
    step_until(application, &context, "right editor", |application, _| {
        right_ready(&context, application, &panes)
    });
    let slot = focused_slot(application);
    let toggle_label = label(application, "problems.toggleAriaLabel");
    let output = step(application, &context, Vec::new());
    let toggle = node_rect(&output, &toggle_label, egui::Rect::EVERYTHING).expect("toggle");

    inject_paint_panic(&context, Region::StatusBar, egui::Id::NULL);
    let output = step(
        application,
        &context,
        pointer(toggle.center(), egui::PointerButton::Primary),
    );
    assert!(has_text(
        &output,
        &label(application, Region::StatusBar.label_key())
    ));
    let fallback = alert(&output).expect("status bar fallback is an alert");
    assert!(fallback.contains(toggle.center()), "{fallback:?}");
    assert!(node_rect(&output, &toggle_label, egui::Rect::EVERYTHING).is_none());
    assert!(node_rect(&output, RIGHT_FILE, explorer_panel()).is_some());
    assert!(node_rect(&output, RIGHT_FILE, tab_row()).is_some());
    let right = file_view(application, &panes.right_path, &panes.right).expect("right view");
    let right_body = body_rect(&context, right).expect("right editor stays mounted");
    assert!(!fallback.intersects(right_body), "{fallback:?}");
    for _ in 0..SETTLE_FRAMES {
        let output = step(application, &context, Vec::new());
        assert!(alert(&output).is_some());
        assert!(!application.editor_state.problems.is_open(&slot));
    }

    retry(application, &context);
    let output = step_until(application, &context, "status remount", |_, output| {
        alert(output).is_none()
            && node_rect(output, &toggle_label, egui::Rect::EVERYTHING).is_some()
    });
    let toggle = node_rect(&output, &toggle_label, egui::Rect::EVERYTHING).unwrap();
    step(
        application,
        &context,
        pointer(toggle.center(), egui::PointerButton::Primary),
    );
    assert!(application.editor_state.problems.is_open(&slot));
}

#[test]
fn 실제_app은_탐색기_그리기_중간_panic을_사이드바_패널만_fallback으로_바꾸고_편집기와_상태_표시줄을_유지하며_재시도로_새로_그린다()
 {
    let Panes {
        mut fixture,
        context,
        ids: panes,
    } = panes("explorer", TabKind::Welcome, |_| {});
    let application = fixture.application.as_mut().unwrap();
    let output = step_until(
        application,
        &context,
        "explorer and editor",
        |application, output| {
            right_ready(&context, application, &panes)
                && node_rect(output, RIGHT_FILE, explorer_panel()).is_some()
        },
    );
    let row = node_rect(&output, RIGHT_FILE, explorer_panel()).unwrap();
    let slot = focused_slot(application);

    inject_paint_panic(&context, Region::SidebarPanel, egui::Id::new(&slot));
    let output = step(application, &context, Vec::new());
    assert!(has_text(
        &output,
        &label(application, Region::SidebarPanel.label_key())
    ));
    let fallback = alert(&output).expect("sidebar panel fallback is an alert");
    assert!(fallback.contains(row.center()), "{fallback:?}");
    assert!(node_rect(&output, RIGHT_FILE, explorer_panel()).is_none());
    assert!(node_rect(&output, RIGHT_FILE, tab_row()).is_some());
    let right = file_view(application, &panes.right_path, &panes.right).expect("right view");
    let right_body = body_rect(&context, right).expect("right editor stays mounted");
    assert!(!fallback.intersects(right_body), "{fallback:?}");
    assert!(
        node_rect(
            &output,
            &label(application, "problems.toggleAriaLabel"),
            egui::Rect::EVERYTHING
        )
        .is_some()
    );
    for _ in 0..SETTLE_FRAMES {
        let output = step(application, &context, Vec::new());
        assert!(alert(&output).is_some());
        assert!(node_rect(&output, RIGHT_FILE, explorer_panel()).is_none());
    }

    retry(application, &context);
    step_until(application, &context, "explorer remount", |_, output| {
        alert(output).is_none() && node_rect(output, RIGHT_FILE, explorer_panel()).is_some()
    });
}

const SCSS_NEW_NAME: &str = "$space";
const SCSS_SPACED: &str = "$space: 1; .a { margin: $space; }\n";
const SCSS_REFERENCES: usize = 2;

fn scss_view(application: &NativeApplication, panes: &Ids) -> Option<ViewId> {
    let document = application
        .files
        .iter()
        .find(|(path, _)| path.ends_with(SCSS_FILE))?
        .1
        .id;
    application
        .store
        .views()
        .for_document(document)
        .find(|view| view.key.tab == panes.left)
        .map(|view| view.id)
}

fn scss_text(application: &NativeApplication, view: ViewId) -> String {
    let document = application.store.views().get(view).unwrap().document;
    application
        .store
        .documents()
        .snapshot(document)
        .unwrap()
        .rope
        .to_string()
}

fn scss_editor_ready(name: &str) -> (Panes, ViewId, egui::Rect) {
    let mut panes = panes_at(
        name,
        |root| {
            let path = root.join(SCSS_FILE);
            std::fs::write(&path, SCSS_SOURCE).unwrap();
            TabKind::File {
                path: path.to_str().unwrap().to_owned(),
            }
        },
        |_| {},
    );
    let context = panes.context.clone();
    let application = panes.fixture.application.as_mut().unwrap();
    step_until(application, &context, "editors", |application, _| {
        scss_view(application, &panes.ids).is_some_and(|view| body_rect(&context, view).is_some())
            && right_ready(&context, application, &panes.ids)
    });
    let view = scss_view(application, &panes.ids).unwrap();
    let body = body_rect(&context, view).unwrap();
    let usage = SCSS_SOURCE.rfind(SCSS_RENAMED).unwrap() + 1;
    focus_scss_usage(application, &context, view, usage);
    (panes, view, body)
}

fn focus_scss_usage(
    application: &mut NativeApplication,
    context: &egui::Context,
    view: ViewId,
    usage: usize,
) {
    let state = application.store.views().get(view).unwrap().clone();
    application
        .store
        .set_view_state(
            view,
            taide_native_editor::view::SelectionSet {
                primary: 0,
                selections: vec![taide_native_editor::view::Selection {
                    anchor: usage,
                    head: usage,
                }],
            },
            state.scroll,
            state.folds,
        )
        .unwrap();
    let body = crate::editor_context_menu::body(context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    step(application, context, Vec::new());
}

fn open_scss_rename(application: &mut NativeApplication, context: &egui::Context) {
    step(
        application,
        context,
        crate::application::inlay_hints_tests::key(egui::Key::F2, egui::Modifiers::NONE),
    );
    step_until(application, context, "rename prepared", |application, _| {
        application
            .editor_state
            .editor_rename
            .state
            .prepared()
            .is_some_and(|(_, prepared)| prepared.name == SCSS_RENAMED)
    });
    step(application, context, Vec::new());
}

fn scss_rename_accept() -> Vec<egui::Event> {
    std::iter::once(egui::Event::Text(SCSS_NEW_NAME.into()))
        .chain(crate::application::inlay_hints_tests::key(
            egui::Key::Enter,
            egui::Modifiers::NONE,
        ))
        .collect()
}

#[test]
fn 실제_app은_이름_바꾸기_입력_그리기_panic에서_그_pass의_수락을_버리고_그_pane만_fallback으로_바꾸며_재시도_뒤_다시_연_입력의_수락은_적용한다()
 {
    let (mut panes, view, left_body) = scss_editor_ready("rename-effect");
    let context = panes.context.clone();
    let application = panes.fixture.application.as_mut().unwrap();
    let left_pane = egui::Id::new(&panes.ids.panes[0]);
    open_scss_rename(application, &context);

    taide_native_ui::error_boundary::inject_paint_panic_at(
        &context,
        Region::EditorArea,
        left_pane,
        taide_native_ui::editor_rename::PAINT_POINT,
    );
    let output = step(application, &context, scss_rename_accept());
    assert_left_fallback(
        application,
        &context,
        &output,
        &panes.ids,
        left_body.center(),
    );
    assert!(
        application
            .editor_state
            .editor_rename
            .state
            .prepared()
            .is_none()
    );
    for _ in 0..SETTLE_FRAMES {
        step(application, &context, Vec::new());
        assert_eq!(scss_text(application, view), SCSS_SOURCE);
    }

    retry(application, &context);
    step_until(application, &context, "remount", |_, output| {
        alert(output).is_none() && body_rect(&context, view).is_some()
    });
    for _ in 0..SETTLE_FRAMES {
        step(application, &context, Vec::new());
        assert!(
            application
                .editor_state
                .editor_rename
                .state
                .prepared()
                .is_none()
        );
    }
    assert_eq!(scss_text(application, view), SCSS_SOURCE);

    let usage = SCSS_SOURCE.rfind(SCSS_RENAMED).unwrap() + 1;
    focus_scss_usage(application, &context, view, usage);
    open_scss_rename(application, &context);
    step(application, &context, scss_rename_accept());
    step_until(application, &context, "rename applied", |application, _| {
        scss_text(application, view) == SCSS_SPACED
    });
}

#[test]
fn 실제_app은_peek_내장_편집기_그리기_panic을_그_pane만_fallback으로_바꾸고_peek를_닫으며_재시도로_본문을_새로_mount한다()
 {
    use taide_native_editor::symbol_locations::{Command, Kind, Mode};
    let (mut panes, view, left_body) = scss_editor_ready("peek");
    let context = panes.context.clone();
    let application = panes.fixture.application.as_mut().unwrap();
    let left_pane = egui::Id::new(&panes.ids.panes[0]);
    application.editor_state.document_edits.push((
        panes.ids.left.clone(),
        DocumentEdit::Location(Command::Request {
            kind: Kind::References,
            mode: Mode::Peek,
        }),
    ));
    let preview_of = |application: &NativeApplication| {
        application
            .editor_state
            .editor_locations
            .current(view)
            .filter(|session| {
                session
                    .model
                    .as_ref()
                    .is_some_and(|model| model.targets().len() == SCSS_REFERENCES)
            })
            .and_then(|session| session.preview)
    };
    step_until(application, &context, "peek preview", |application, _| {
        preview_of(application).is_some_and(|preview| body_rect(&context, preview).is_some())
    });
    let preview = preview_of(application).unwrap();
    let preview_body = body_rect(&context, preview).unwrap();
    assert!(left_body.contains(preview_body.center()));

    taide_native_ui::error_boundary::inject_paint_panic_at(
        &context,
        Region::EditorArea,
        left_pane,
        taide_native_ui::editor_surface::NESTED_PAINT_POINT,
    );
    let output = step(application, &context, Vec::new());
    assert_left_fallback(
        application,
        &context,
        &output,
        &panes.ids,
        preview_body.center(),
    );
    assert!(
        application
            .editor_state
            .editor_locations
            .current(view)
            .is_none()
    );
    assert_eq!(scss_text(application, view), SCSS_SOURCE);

    retry(application, &context);
    step_until(application, &context, "remount", |_, output| {
        alert(output).is_none() && body_rect(&context, view).is_some()
    });
    for _ in 0..SETTLE_FRAMES {
        step(application, &context, Vec::new());
        assert!(
            application
                .editor_state
                .editor_locations
                .current(view)
                .is_none()
        );
    }
    assert_eq!(scss_text(application, view), SCSS_SOURCE);
}

const SCSS_PROPERTY: &str = "margin";
const SCSS_PROPERTY_PREFIX: &str = "mar";

fn scss_completion_open(application: &NativeApplication, view: ViewId) -> bool {
    application
        .editor_state
        .editor_completion
        .request(&application.store, view)
        .is_some()
}

fn scss_hover_open(application: &NativeApplication, view: ViewId) -> bool {
    application
        .editor_state
        .editor_documentation
        .request(
            &application.store,
            view,
            crate::editor_documentation::Kind::Hover,
        )
        .is_some()
}

fn assert_scss_widget_panic(
    application: &mut NativeApplication,
    context: &egui::Context,
    panes: &Ids,
    view: ViewId,
    inside: egui::Pos2,
    point: &'static str,
    is_open: fn(&NativeApplication, ViewId) -> bool,
) {
    taide_native_ui::error_boundary::inject_paint_panic_at(
        context,
        Region::EditorArea,
        egui::Id::new(&panes.panes[0]),
        point,
    );
    let output = step(application, context, Vec::new());
    assert_left_fallback(application, context, &output, panes, inside);
    assert!(!is_open(application, view));
    assert_eq!(scss_text(application, view), SCSS_SOURCE);

    retry(application, context);
    step_until(application, context, "remount", |_, output| {
        alert(output).is_none() && body_rect(context, view).is_some()
    });
    for _ in 0..SETTLE_FRAMES {
        step(application, context, Vec::new());
        assert!(!is_open(application, view));
    }
    assert_eq!(scss_text(application, view), SCSS_SOURCE);
}

#[test]
fn 실제_app은_완성_목록_그리기_panic을_그_pane만_fallback으로_바꾸고_문서를_유지하며_재시도_뒤_목록을_다시_열지_않는다()
 {
    let (mut panes, view, left_body) = scss_editor_ready("completion-list");
    let context = panes.context.clone();
    let application = panes.fixture.application.as_mut().unwrap();
    let property = SCSS_SOURCE.find(SCSS_PROPERTY).unwrap() + SCSS_PROPERTY_PREFIX.len();
    focus_scss_usage(application, &context, view, property);
    application.editor_state.document_edits.push((
        panes.ids.left.clone(),
        DocumentEdit::Completion(taide_native_editor::completion::Command::Trigger),
    ));
    step_until(
        application,
        &context,
        "completion list",
        |application, _| {
            scss_completion_open(application, view)
                && !application
                    .editor_state
                    .editor_completion
                    .pending(&application.store, view)
        },
    );
    step(application, &context, Vec::new());
    assert!(scss_completion_open(application, view));

    assert_scss_widget_panic(
        application,
        &context,
        &panes.ids,
        view,
        left_body.center(),
        taide_native_ui::editor_completion::PAINT_POINT,
        scss_completion_open,
    );
}

#[test]
fn 실제_app은_hover_그리기_panic을_그_pane만_fallback으로_바꾸고_문서를_유지하며_재시도_뒤_hover를_다시_열지_않는다()
 {
    let (mut panes, view, left_body) = scss_editor_ready("hover");
    let context = panes.context.clone();
    let application = panes.fixture.application.as_mut().unwrap();
    let property = SCSS_SOURCE.find(SCSS_PROPERTY).unwrap() + 1;
    focus_scss_usage(application, &context, view, property);
    application.editor_state.document_edits.push((
        panes.ids.left.clone(),
        DocumentEdit::Documentation(taide_native_editor::documentation::Command::ShowHover),
    ));
    step_until(application, &context, "hover contents", |application, _| {
        application
            .editor_state
            .editor_documentation
            .payload(
                &application.store,
                view,
                crate::editor_documentation::Kind::Hover,
            )
            .is_some()
    });
    step(application, &context, Vec::new());
    assert!(scss_hover_open(application, view));

    assert_scss_widget_panic(
        application,
        &context,
        &panes.ids,
        view,
        left_body.center(),
        taide_native_ui::editor_documentation::PAINT_POINT,
        scss_hover_open,
    );
}

type DiffChangeKind = taide_model::git::GitChangeKind;
type DiffSide = taide_native_editor::document::VirtualSide;

const DIFF_FILE: &str = "a.txt";
const DIFF_COMMITTED: &str = "alpha\nbeta\ngamma\n";
const DIFF_EDITED: &str = "alpha\nBETA\ngamma\n";
const DIFF_CHANGED: &str = "BETA";
const DIFF_REMOVED: &str = "beta";
const DIFF_LANE_INSET: f32 = 2.0;
const DIFF_SAME_ROW: f32 = 4.0;
const DIFF_CARET_INSET: f32 = 1.0;
const STAGE_WAIT: Duration = Duration::from_secs(1);
const CLAUDE_FILE: &str = "claude.txt";
const CLAUDE_REQUEST: &str = "boundary-claude-request";
const CLAUDE_DISK: &str = "first\nsecond\nthird\n";
const CLAUDE_PROPOSED: &str = "first\nsecond\nTHIRD\n";
const CLAUDE_CHANGED: &str = "THIRD";
const CLAUDE_REMOVED: &str = "third";
const CLAUDE_TYPED: &str = "Q";
const CLAUDE_EDITED: &str = "first\nsecond\nQTHIRD\n";
const CLAUDE_UNCHANGED: &str = "first";

/// A repository at `root` whose `a.txt` was committed with each text of `commits` in turn and
/// left as `working`; answers the file's path.
fn diff_repository(root: &std::path::Path, commits: &[&str], working: &str) -> String {
    let empty = diff_hooks_directory(root);
    let path = root.join(DIFF_FILE);
    crate::application::domains::git::fixture::repository(root, &empty, &[(DIFF_FILE, commits[0])]);
    for (index, text) in commits.iter().enumerate().skip(1) {
        std::fs::write(&path, text).unwrap();
        crate::application::domains::git::fixture::git(
            root,
            &empty,
            &["commit", "-q", "-am", &diff_commit_message(index)],
        );
    }
    std::fs::write(&path, working).unwrap();
    path.to_str().unwrap().to_owned()
}

/// The message [`diff_repository`] commits the text of `commits[index]` with.
fn diff_commit_message(index: usize) -> String {
    format!("test(fixture): commit {index}")
}

/// The empty hooks and template directory the repository fixture runs git with.
fn diff_hooks_directory(root: &std::path::Path) -> std::path::PathBuf {
    root.parent().unwrap().join("empty")
}

fn diff_project_root(panes: &Ids) -> std::path::PathBuf {
    std::path::Path::new(&panes.right_path)
        .parent()
        .unwrap()
        .to_path_buf()
}

fn diff_staged_names(panes: &Ids) -> String {
    let root = diff_project_root(panes);
    crate::application::domains::git::fixture::git(
        &root,
        &diff_hooks_directory(&root),
        &["diff", "--cached", "--name-only"],
    )
}

/// Arms a panic at the named paint point `point` of a diff's part inside `boundary`.
fn inject_diff_panic(
    context: &egui::Context,
    (region, instance): (Region, egui::Id),
    point: &'static str,
) {
    taide_native_ui::error_boundary::inject_paint_panic_at(context, region, instance, point);
}

fn diff_status(
    application: &NativeApplication,
    project: &ProjectId,
) -> Option<(Option<DiffChangeKind>, Option<DiffChangeKind>)> {
    let status = application.git_state.cache.status_result(project)?.ok()?;
    status
        .rows
        .iter()
        .find(|row| row.path == DIFF_FILE)
        .map(|row| (row.staged, row.unstaged))
}

fn diff_text(application: &NativeApplication, owner: &TabId, side: DiffSide) -> Option<String> {
    let documents = application.store.documents();
    let document = documents.find(&DocumentKey::Virtual(
        taide_native_editor::document::VirtualKey {
            owner: owner.clone(),
            side,
        },
    ))?;
    Some(documents.snapshot(document).ok()?.rope.to_string())
}

fn diff_text_positions(output: &egui::FullOutput, text: &str) -> Vec<(egui::Pos2, egui::Vec2)> {
    output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(shape) if shape.galley.text() == text => {
                Some((shape.pos, shape.galley.size()))
            }
            _ => None,
        })
        .collect()
}

/// The gutter lane of the right-most editor at the row drawing `word`, right of the line number
/// `line` drawn right-aligned against the lane column.
fn diff_lane(output: &egui::FullOutput, word: &str, line: usize) -> egui::Pos2 {
    let (row, size) = diff_text_positions(output, word)
        .into_iter()
        .max_by(|left, right| left.0.x.total_cmp(&right.0.x))
        .unwrap_or_else(|| panic!("{word}"));
    let (number, number_size) = diff_text_positions(output, &line.to_string())
        .into_iter()
        .filter(|(position, _)| (position.y - row.y).abs() < DIFF_SAME_ROW && position.x < row.x)
        .max_by(|left, right| left.0.x.total_cmp(&right.0.x))
        .expect("modified line number");
    egui::pos2(
        number.x + number_size.x + DIFF_LANE_INSET,
        row.y + size.y / 2.0,
    )
}

fn diff_text_start(output: &egui::FullOutput, text: &str) -> egui::Pos2 {
    let (position, size) = diff_text_positions(output, text)
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("{text}"));
    egui::pos2(position.x + DIFF_CARET_INSET, position.y + size.y / 2.0)
}

fn diff_stage_bars(application: &NativeApplication, output: &egui::FullOutput) -> usize {
    let stage = application
        .git_state
        .diff_appearance
        .expect("diff appearance")
        .colors
        .stage;
    output
        .shapes
        .iter()
        .filter(|clipped| matches!(&clipped.shape, egui::Shape::Rect(rect) if rect.fill == stage))
        .count()
}

#[test]
fn 실제_app은_diff_탭_그리기_panic을_그_pane만_fallback으로_바꾸고_그_pass_stage를_버리며_재시도로_같은_diff를_새로_mount한다()
 {
    let Panes {
        mut fixture,
        context,
        ids: panes,
    } = panes_at(
        "diff-tab",
        |root| TabKind::Diff {
            path: diff_repository(root, &[DIFF_COMMITTED], DIFF_EDITED),
            staged: false,
            compare_with: None,
            rev: None,
            parent_rev: None,
            before_path: None,
        },
        |_| {},
    );
    let application = fixture.application.as_mut().unwrap();
    let left_pane = egui::Id::new(&panes.panes[0]);
    let unstaged = Some((None, Some(DiffChangeKind::Modified)));
    let output = step_until(application, &context, "diff", |application, output| {
        has_text(output, DIFF_CHANGED)
            && has_text(output, DIFF_REMOVED)
            && diff_stage_bars(application, output) > 0
            && diff_status(application, &panes.project) == unstaged
            && right_ready(&context, application, &panes)
    });
    let texts = VIRTUAL_SIDES_FOR_TEST.map(|side| diff_text(application, &panes.left, side));
    assert_eq!(texts[1].as_deref(), Some(DIFF_EDITED));
    let lane = diff_lane(&output, DIFF_CHANGED, 2);
    let inside = left_inside(&context, application, &panes);

    inject_diff_panic(
        &context,
        (Region::EditorArea, left_pane),
        taide_native_ui::diff_view::CHROME_PAINT_POINT,
    );
    let output = step(
        application,
        &context,
        pointer(lane, egui::PointerButton::Primary),
    );
    assert_left_fallback(application, &context, &output, &panes, inside);
    assert!(!has_text(&output, DIFF_CHANGED));
    assert_eq!(
        VIRTUAL_SIDES_FOR_TEST.map(|side| diff_text(application, &panes.left, side)),
        texts,
        "panic pass는 가상 문서를 바꾸지 않습니다"
    );
    let deadline = Instant::now() + STAGE_WAIT;
    while Instant::now() < deadline {
        let output = step(application, &context, Vec::new());
        assert!(alert(&output).is_some());
        assert!(!has_text(&output, DIFF_CHANGED));
        crate::idle_step::idle(&context);
    }
    assert_eq!(
        diff_staged_names(&panes),
        "",
        "그 pass의 lane 누름은 stage하지 않습니다"
    );
    assert_eq!(diff_status(application, &panes.project), unstaged);

    retry(application, &context);
    let output = step_until(application, &context, "remount", |application, output| {
        alert(output).is_none()
            && has_text(output, DIFF_CHANGED)
            && diff_stage_bars(application, output) > 0
    });
    assert_eq!(
        VIRTUAL_SIDES_FOR_TEST.map(|side| diff_text(application, &panes.left, side)),
        texts
    );
    step(
        application,
        &context,
        pointer(
            diff_lane(&output, DIFF_CHANGED, 2),
            egui::PointerButton::Primary,
        ),
    );
    step_until(
        application,
        &context,
        "staged after retry",
        |application, _| {
            diff_status(application, &panes.project) == Some((Some(DiffChangeKind::Modified), None))
        },
    );
    assert_eq!(diff_staged_names(&panes), DIFF_FILE);

    inject_diff_panic(
        &context,
        (Region::EditorArea, left_pane),
        crate::application::domains::git::DIFF_TAB_PAINT_POINT,
    );
    let output = step(application, &context, Vec::new());
    assert_left_fallback(application, &context, &output, &panes, inside);
    retry(application, &context);
    step_until(
        application,
        &context,
        "remount after tab part",
        |_, output| alert(output).is_none() && has_text(output, DIFF_CHANGED),
    );
}

const VIRTUAL_SIDES_FOR_TEST: [DiffSide; 2] = [DiffSide::Original, DiffSide::Modified];

#[test]
fn 실제_app은_claude_diff_그리기_panic에서_그_pane만_fallback으로_바꾸고_입력한_수정_쪽_편집을_남기며_그_pass_수락을_버린다()
 {
    let Panes {
        mut fixture,
        context,
        ids: panes,
    } = panes_at(
        "claude-diff",
        |root| {
            let path = root.join(CLAUDE_FILE);
            std::fs::write(&path, CLAUDE_DISK).unwrap();
            TabKind::ClaudeDiff {
                request_id: CLAUDE_REQUEST.into(),
                path: path.to_str().unwrap().to_owned(),
            }
        },
        |_| {},
    );
    let application = fixture.application.as_mut().unwrap();
    application
        .git_state
        .claude
        .insert(CLAUDE_REQUEST.into(), CLAUDE_PROPOSED.into());
    let left_pane = egui::Id::new(&panes.panes[0]);
    let disk = diff_project_root(&panes).join(CLAUDE_FILE);
    let output = step_until(
        application,
        &context,
        "claude diff",
        |application, output| {
            has_text(output, CLAUDE_CHANGED)
                && has_text(output, CLAUDE_REMOVED)
                && right_ready(&context, application, &panes)
        },
    );
    let inside = left_inside(&context, application, &panes);

    step(
        application,
        &context,
        pointer(
            diff_text_start(&output, CLAUDE_CHANGED),
            egui::PointerButton::Primary,
        ),
    );
    inject_diff_panic(
        &context,
        (Region::EditorArea, left_pane),
        taide_native_ui::diff_view::CHROME_PAINT_POINT,
    );
    let output = step(
        application,
        &context,
        vec![egui::Event::Text(CLAUDE_TYPED.into())],
    );
    assert_left_fallback(application, &context, &output, &panes, inside);
    assert_eq!(
        diff_text(application, &panes.left, DiffSide::Modified).as_deref(),
        Some(CLAUDE_EDITED),
        "panic 전에 입력 단계가 적용한 수정 쪽 편집은 남습니다"
    );
    for _ in 0..SETTLE_FRAMES {
        let output = step(application, &context, Vec::new());
        assert!(alert(&output).is_some());
        assert!(!has_text(&output, CLAUDE_UNCHANGED));
    }

    retry(application, &context);
    let output = step_until(application, &context, "remount", |_, output| {
        alert(output).is_none() && has_text(output, CLAUDE_UNCHANGED)
    });
    assert_eq!(
        diff_text(application, &panes.left, DiffSide::Modified).as_deref(),
        Some(CLAUDE_EDITED),
        "재시도 뒤에도 같은 문서입니다"
    );
    assert_eq!(
        diff_text(application, &panes.left, DiffSide::Original).as_deref(),
        Some(CLAUDE_DISK)
    );
    let accept = node_rect(
        &output,
        &label(application, "ide.acceptChanges"),
        egui::Rect::EVERYTHING,
    )
    .expect("accept button");

    inject_diff_panic(
        &context,
        (Region::EditorArea, left_pane),
        taide_native_ui::diff_view::MODIFIED_PAINT_POINT,
    );
    let output = step(
        application,
        &context,
        pointer(accept.center(), egui::PointerButton::Primary),
    );
    assert_left_fallback(application, &context, &output, &panes, inside);
    assert!(
        !application.git_state.claude.is_resolving(CLAUDE_REQUEST),
        "그 pass의 수락은 적용하지 않습니다"
    );
    assert_eq!(std::fs::read_to_string(&disk).unwrap(), CLAUDE_DISK);

    retry(application, &context);
    let output = step_until(application, &context, "remount again", |_, output| {
        alert(output).is_none() && has_text(output, CLAUDE_UNCHANGED)
    });
    let accept = node_rect(
        &output,
        &label(application, "ide.acceptChanges"),
        egui::Rect::EVERYTHING,
    )
    .expect("accept button");
    step(
        application,
        &context,
        pointer(accept.center(), egui::PointerButton::Primary),
    );
    assert!(application.git_state.claude.is_resolving(CLAUDE_REQUEST));
}

#[test]
fn 실제_app은_파일_이력_diff_본문_그리기_panic을_창_전체_루트_fallback으로_바꾸고_종료하지_않으며_재시도로_돌아온다()
 {
    let Panes {
        mut fixture,
        context,
        ids: panes,
    } = panes_at(
        "file-history",
        |root| TabKind::File {
            path: diff_repository(root, &[DIFF_COMMITTED, DIFF_EDITED], DIFF_EDITED),
        },
        |_| {},
    );
    let application = fixture.application.as_mut().unwrap();
    let window = egui::ViewportId::ROOT;
    let path = diff_project_root(&panes)
        .join(DIFF_FILE)
        .to_str()
        .unwrap()
        .to_owned();
    application
        .git_state
        .histories
        .open(window, panes.project.clone(), path.clone());
    let message = diff_commit_message(1);
    let output = step_until(
        application,
        &context,
        "history list",
        |application, output| {
            has_text(output, &message) && right_ready(&context, application, &panes)
        },
    );
    step(
        application,
        &context,
        pointer(
            diff_text_start(&output, &message),
            egui::PointerButton::Primary,
        ),
    );
    let owner = application
        .git_state
        .histories
        .get(window)
        .unwrap()
        .owner
        .clone();
    step_until(
        application,
        &context,
        "history diff",
        |application, output| {
            diff_text(application, &owner, DiffSide::Modified).as_deref() == Some(DIFF_EDITED)
                && has_text(output, DIFF_CHANGED)
        },
    );
    let root = application.shell.root_boundary();

    inject_diff_panic(
        &context,
        root,
        taide_native_ui::diff_view::MODIFIED_PAINT_POINT,
    );
    let output = step(application, &context, Vec::new());
    assert!(has_text(
        &output,
        &label(application, Region::App.label_key())
    ));
    assert!(alert(&output).is_some());
    assert!(taide_native_ui::error_boundary::is_fallback_shown(
        &context, root
    ));
    assert!(!has_text(&output, DIFF_CHANGED));
    assert!(!has_text(&output, RIGHT_FILE));
    assert_eq!(
        diff_text(application, &owner, DiffSide::Modified).as_deref(),
        Some(DIFF_EDITED),
        "panic pass는 가상 문서를 바꾸지 않습니다"
    );
    for _ in 0..SETTLE_FRAMES {
        let output = step(application, &context, Vec::new());
        assert!(alert(&output).is_some());
        assert!(!has_text(&output, &message));
    }

    retry(application, &context);
    step_until(
        application,
        &context,
        "window reload",
        |application, output| {
            alert(output).is_none()
                && application.git_state.histories.get(window).is_none()
                && right_ready(&context, application, &panes)
        },
    );
    assert!(
        application.files.contains_key(&path),
        "편집기 문서는 그대로입니다"
    );
}

/// The views of the diff surface `owner` shows, original then modified.
fn diff_views(application: &NativeApplication, owner: &TabId) -> [Option<ViewId>; 2] {
    VIRTUAL_SIDES_FOR_TEST.map(|side| {
        let document = application.store.documents().find(&DocumentKey::Virtual(
            taide_native_editor::document::VirtualKey {
                owner: owner.clone(),
                side,
            },
        ))?;
        application
            .store
            .views()
            .for_document(document)
            .map(|view| view.id)
            .next()
    })
}

#[test]
fn 실제_app은_편집기_영역_재시도에서_diff_탭의_가상_view를_새로_붙여_diff_기억과_보기_방식을_처음으로_되돌린다()
 {
    let Panes {
        mut fixture,
        context,
        ids: panes,
    } = panes_at(
        "diff-area",
        |root| TabKind::Diff {
            path: diff_repository(root, &[DIFF_COMMITTED], DIFF_EDITED),
            staged: false,
            compare_with: None,
            rev: None,
            parent_rev: None,
            before_path: None,
        },
        |_| {},
    );
    let application = fixture.application.as_mut().unwrap();
    step_until(application, &context, "diff", |application, output| {
        has_text(output, DIFF_CHANGED) && right_ready(&context, application, &panes)
    });
    let texts = VIRTUAL_SIDES_FOR_TEST.map(|side| diff_text(application, &panes.left, side));
    let views = diff_views(application, &panes.left);
    assert!(views.iter().all(Option::is_some), "{views:?}");
    application.git_state.diffs.toggle(&panes.left);
    step(application, &context, Vec::new());
    assert!(!application.git_state.diffs.is_side_by_side(&panes.left));
    let slot = focused_slot(application);

    inject_paint_panic(&context, Region::EditorArea, egui::Id::new(&slot));
    let output = step(application, &context, Vec::new());
    let fallback = alert(&output).expect("editor area fallback is an alert");
    assert!(!has_text(&output, DIFF_CHANGED));
    assert_panels_kept(application, &output, fallback);
    for _ in 0..SETTLE_FRAMES {
        let output = step(application, &context, Vec::new());
        assert!(alert(&output).is_some());
    }
    assert_eq!(
        diff_views(application, &panes.left),
        [None, None],
        "그리지 않은 diff 탭의 view는 떼어집니다"
    );

    retry(application, &context);
    step_until(application, &context, "remount", |_, output| {
        alert(output).is_none() && has_text(output, DIFF_CHANGED)
    });
    let remounted = diff_views(application, &panes.left);
    for (before, after) in views.iter().zip(&remounted) {
        assert!(
            after.is_some() && after != before,
            "{views:?} {remounted:?}"
        );
    }
    assert!(application.git_state.diffs.is_side_by_side(&panes.left));
    assert_eq!(
        VIRTUAL_SIDES_FOR_TEST.map(|side| diff_text(application, &panes.left, side)),
        texts
    );
}

const NESTED_DIRECTORY: &str = "sub";
const NESTED_FILE: &str = "left.txt";
const NESTED_TEXT: &str = "left body\n";
const MARKDOWN_FILE: &str = "left.md";
const MARKDOWN_TEXT: &str = "# Markdown heading\n\n[open site](https://example.com/)\n";
const MARKDOWN_HEADING: &str = "Markdown heading";
const MARKDOWN_LINK: &str = "open site";

/// A left tab over `sub/left.txt`, so its breadcrumbs show a directory segment.
fn nested_file(root: &std::path::Path) -> TabKind {
    let directory = root.join(NESTED_DIRECTORY);
    std::fs::create_dir_all(&directory).unwrap();
    let path = directory.join(NESTED_FILE);
    std::fs::write(&path, NESTED_TEXT).unwrap();
    TabKind::File {
        path: path.to_str().unwrap().to_owned(),
    }
}

/// The left tab's editor view over the open file named `name`.
fn named_view(application: &NativeApplication, name: &str, tab: &TabId) -> Option<ViewId> {
    let suffix = format!("/{name}");
    let (_, document) = application
        .files
        .iter()
        .find(|(path, _)| path.ends_with(&suffix))?;
    application
        .store
        .views()
        .for_document(document.id)
        .find(|view| &view.key.tab == tab)
        .map(|view| view.id)
}

/// The left pane's tab content: right of the explorer, below the tab bar and left of the right
/// editor's body.
fn left_pane_area(
    context: &egui::Context,
    application: &NativeApplication,
    panes: &Ids,
) -> egui::Rect {
    let right = file_view(application, &panes.right_path, &panes.right).expect("right view");
    let right_body = body_rect(context, right).expect("right editor body");
    egui::Rect::from_min_max(
        egui::pos2(explorer_panel().right(), TITLE_HEIGHT + TAB_HEIGHT),
        egui::pos2(right_body.left(), f32::INFINITY),
    )
}

/// The Markdown preview drew its heading inside `preview`, apart from the editor's own line.
fn preview_has_heading(output: &egui::FullOutput, preview: egui::Rect) -> bool {
    output.shapes.iter().any(|clipped| {
        matches!(&clipped.shape, egui::Shape::Text(text) if text.pos.x >= preview.left()
            && clipped.clip_rect.intersects(preview)
            && text.galley.text() == MARKDOWN_HEADING)
    })
}

/// The accessible text label whose value is `value` inside `within`: egui gives a `Label` its text
/// as the node value, not its label.
fn text_rect(output: &egui::FullOutput, value: &str, within: egui::Rect) -> Option<egui::Rect> {
    output
        .platform_output
        .accesskit_update
        .as_ref()?
        .nodes
        .iter()
        .filter(|(_, node)| node.value() == Some(value))
        .filter_map(|(_, node)| node.bounds())
        .map(|bounds| {
            egui::Rect::from_min_max(
                egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
            )
        })
        .find(|rect| within.contains_rect(*rect))
}

fn opens_url(output: &egui::FullOutput) -> bool {
    output
        .platform_output
        .commands
        .iter()
        .any(|command| matches!(command, egui::OutputCommand::OpenUrl(_)))
}

fn document_text(application: &NativeApplication, view: ViewId) -> String {
    let document = application.store.views().get(view).unwrap().document;
    application
        .store
        .documents()
        .snapshot(document)
        .unwrap()
        .rope
        .to_string()
}

#[test]
fn 실제_app은_브레드크럼_그리기_panic을_그_pane_탭_내용_전체_fallback으로_바꾸고_그_pass_경로_클릭을_버리며_재시도로_새로_mount한다()
 {
    let Panes {
        mut fixture,
        context,
        ids: panes,
    } = panes_at("breadcrumbs", nested_file, |state| {
        state.settings.write().explorer_auto_reveal = false
    });
    let application = fixture.application.as_mut().unwrap();
    let left_pane = egui::Id::new(&panes.panes[0]);
    let title = label(application, "breadcrumbs.title");
    let directory = format!(
        "{}: {NESTED_DIRECTORY}",
        label(application, "breadcrumbs.dropdownAriaLabel")
    );
    let output = step_until(
        application,
        &context,
        "breadcrumbs",
        |application, output| {
            named_view(application, NESTED_FILE, &panes.left)
                .is_some_and(|view| body_rect(&context, view).is_some())
                && right_ready(&context, application, &panes)
                && node_rect(
                    output,
                    &title,
                    left_pane_area(&context, application, &panes),
                )
                .is_some()
                && node_rect(output, NESTED_DIRECTORY, explorer_panel()).is_some()
        },
    );
    let area = left_pane_area(&context, application, &panes);
    let bar = node_rect(&output, &title, area).unwrap();
    let segment = node_rect(&output, &directory, area).expect("directory segment");
    let view = named_view(application, NESTED_FILE, &panes.left).unwrap();
    let left_body = body_rect(&context, view).unwrap();
    assert!(node_rect(&output, NESTED_FILE, explorer_panel()).is_none());

    taide_native_ui::error_boundary::inject_paint_panic_at(
        &context,
        Region::EditorArea,
        left_pane,
        BREADCRUMBS_PAINT_POINT,
    );
    let output = step(
        application,
        &context,
        pointer(segment.center(), egui::PointerButton::Primary),
    );
    assert_left_fallback(application, &context, &output, &panes, left_body.center());
    let fallback = alert(&output).unwrap();
    assert!(fallback.contains(bar.center()), "{fallback:?} {bar:?}");
    assert!(node_rect(&output, &title, area).is_none());
    assert!(body_rect(&context, view).is_none());
    assert!(node_rect(&output, LEFT_TITLE, tab_row()).is_some());
    for _ in 0..SETTLE_FRAMES {
        let output = step(application, &context, Vec::new());
        assert!(alert(&output).is_some());
        assert!(node_rect(&output, NESTED_FILE, explorer_panel()).is_none());
        assert!(!egui::Popup::is_any_open(&context));
    }
    assert_eq!(document_text(application, view), NESTED_TEXT);

    retry(application, &context);
    let output = step_until(application, &context, "remount", |application, output| {
        alert(output).is_none()
            && body_rect(&context, view).is_some()
            && node_rect(
                output,
                &title,
                left_pane_area(&context, application, &panes),
            )
            .is_some()
    });
    assert!(!egui::Popup::is_any_open(&context));
    assert_eq!(document_text(application, view), NESTED_TEXT);
    let segment = node_rect(
        &output,
        &directory,
        left_pane_area(&context, application, &panes),
    )
    .expect("directory segment after retry");
    step(
        application,
        &context,
        pointer(segment.center(), egui::PointerButton::Primary),
    );
    step_until(application, &context, "breadcrumb reveal", |_, output| {
        node_rect(output, NESTED_FILE, explorer_panel()).is_some()
    });
}

#[test]
fn 실제_app은_배너_그리기_panic을_그_pane_탭_내용_전체_fallback으로_바꾸고_그_pass_닫기를_버리며_재시도로_배너와_본문을_새로_mount한다()
 {
    let Panes {
        mut fixture,
        context,
        ids: panes,
    } = panes_at("banners", nested_file, |_| {});
    let application = fixture.application.as_mut().unwrap();
    let left_pane = egui::Id::new(&panes.panes[0]);
    application
        .editor_state
        .restore_notices
        .insert(panes.left.clone(), BannerVariant::MirrorRestored);
    let notice = label(application, "editor.mirrorRestored");
    let close = label(application, "common.close");
    let output = step_until(application, &context, "banner", |application, output| {
        named_view(application, NESTED_FILE, &panes.left)
            .is_some_and(|view| body_rect(&context, view).is_some())
            && right_ready(&context, application, &panes)
            && has_text(output, &notice)
            && node_rect(
                output,
                &close,
                left_pane_area(&context, application, &panes),
            )
            .is_some()
    });
    let button = node_rect(
        &output,
        &close,
        left_pane_area(&context, application, &panes),
    )
    .unwrap();
    let view = named_view(application, NESTED_FILE, &panes.left).unwrap();
    let left_body = body_rect(&context, view).unwrap();

    taide_native_ui::error_boundary::inject_paint_panic_at(
        &context,
        Region::EditorArea,
        left_pane,
        BANNERS_PAINT_POINT,
    );
    let output = step(
        application,
        &context,
        pointer(button.center(), egui::PointerButton::Primary),
    );
    assert_left_fallback(application, &context, &output, &panes, left_body.center());
    let fallback = alert(&output).unwrap();
    assert!(
        fallback.contains(button.center()),
        "{fallback:?} {button:?}"
    );
    assert!(!has_text(&output, &notice));
    assert!(body_rect(&context, view).is_none());
    for _ in 0..SETTLE_FRAMES {
        let output = step(application, &context, Vec::new());
        assert!(alert(&output).is_some());
        assert!(!has_text(&output, &notice));
    }
    assert!(
        application
            .editor_state
            .restore_notices
            .contains_key(&panes.left)
    );
    assert_eq!(document_text(application, view), NESTED_TEXT);

    retry(application, &context);
    let output = step_until(application, &context, "remount", |application, output| {
        alert(output).is_none()
            && body_rect(&context, view).is_some()
            && has_text(output, &notice)
            && node_rect(
                output,
                &close,
                left_pane_area(&context, application, &panes),
            )
            .is_some()
    });
    let button = node_rect(
        &output,
        &close,
        left_pane_area(&context, application, &panes),
    )
    .unwrap();
    step(
        application,
        &context,
        pointer(button.center(), egui::PointerButton::Primary),
    );
    step_until(application, &context, "dismissed", |application, output| {
        !application
            .editor_state
            .restore_notices
            .contains_key(&panes.left)
            && !has_text(output, &notice)
    });
}

#[test]
fn 실제_app은_markdown_미리보기_그리기_panic을_분할_전체_fallback으로_바꾸고_입력_편집과_undo를_유지하며_재시도로_분할과_본문을_새로_mount한다()
 {
    let Panes {
        mut fixture,
        context,
        ids: panes,
    } = panes_at(
        "markdown",
        |root| {
            let path = root.join(MARKDOWN_FILE);
            std::fs::write(&path, MARKDOWN_TEXT).unwrap();
            TabKind::File {
                path: path.to_str().unwrap().to_owned(),
            }
        },
        |_| {},
    );
    let application = fixture.application.as_mut().unwrap();
    let left_pane = egui::Id::new(&panes.panes[0]);
    let viewport = context.viewport_id();
    step_until(
        application,
        &context,
        "markdown editor",
        |application, _| {
            named_view(application, MARKDOWN_FILE, &panes.left)
                .is_some_and(|view| body_rect(&context, view).is_some())
                && right_ready(&context, application, &panes)
        },
    );
    let toggle = application
        .editor_state
        .editor_markdown
        .geometry(viewport, &panes.panes[0])
        .0;
    step(
        application,
        &context,
        pointer(toggle.center(), egui::PointerButton::Primary),
    );
    let output = step_until(
        application,
        &context,
        "markdown preview",
        |application, output| {
            application
                .editor_state
                .editor_markdown
                .is_enabled(viewport, &panes.panes[0])
                && application
                    .editor_state
                    .editor_markdown
                    .geometry(viewport, &panes.panes[0])
                    .2
                    .is_some_and(|preview| preview_has_heading(output, preview))
        },
    );
    let preview = application
        .editor_state
        .editor_markdown
        .geometry(viewport, &panes.panes[0])
        .2
        .expect("preview rect");
    assert!(preview_has_heading(&output, preview));
    let link = text_rect(&output, MARKDOWN_LINK, preview).expect("preview link");
    let view = named_view(application, MARKDOWN_FILE, &panes.left).unwrap();
    let left_body = body_rect(&context, view).unwrap();
    let body = crate::editor_context_menu::body(&context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    step(application, &context, Vec::new());

    taide_native_ui::error_boundary::inject_paint_panic_at(
        &context,
        Region::EditorArea,
        left_pane,
        MARKDOWN_PREVIEW_PAINT_POINT,
    );
    let output = step(
        application,
        &context,
        [egui::Event::Text(PANIC_FRAME_TEXT.into())]
            .into_iter()
            .chain(pointer(link.center(), egui::PointerButton::Primary))
            .collect(),
    );
    assert_left_fallback(application, &context, &output, &panes, left_body.center());
    assert!(!opens_url(&output));
    let fallback = alert(&output).unwrap();
    assert!(
        fallback.contains(preview.center()),
        "{fallback:?} {preview:?}"
    );
    assert!(!has_text(&output, MARKDOWN_HEADING));
    let edited = format!("{PANIC_FRAME_TEXT}{MARKDOWN_TEXT}");
    assert_eq!(document_text(application, view), edited);
    assert!(
        !application
            .editor_state
            .editor_markdown
            .is_enabled(viewport, &panes.panes[0])
    );
    for _ in 0..SETTLE_FRAMES {
        let output = step(application, &context, Vec::new());
        assert!(alert(&output).is_some());
        assert!(!has_text(&output, MARKDOWN_HEADING));
        assert!(body_rect(&context, view).is_none());
    }

    retry(application, &context);
    let output = step_until(application, &context, "remount", |_, output| {
        alert(output).is_none() && body_rect(&context, view).is_some()
    });
    assert!(!preview_has_heading(&output, preview));
    assert!(
        !application
            .editor_state
            .editor_markdown
            .is_enabled(viewport, &panes.panes[0])
    );
    assert_eq!(document_text(application, view), edited);
    let body = crate::editor_context_menu::body(&context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    step(application, &context, Vec::new());
    step(
        application,
        &context,
        crate::application::inlay_hints_tests::key(
            egui::Key::Z,
            egui::Modifiers::MAC_CMD | egui::Modifiers::COMMAND,
        ),
    );
    assert_eq!(document_text(application, view), MARKDOWN_TEXT);

    let toggle = application
        .editor_state
        .editor_markdown
        .geometry(viewport, &panes.panes[0])
        .0;
    step(
        application,
        &context,
        pointer(toggle.center(), egui::PointerButton::Primary),
    );
    let output = step_until(
        application,
        &context,
        "markdown preview after retry",
        |application, output| {
            application
                .editor_state
                .editor_markdown
                .geometry(viewport, &panes.panes[0])
                .2
                .is_some_and(|preview| text_rect(output, MARKDOWN_LINK, preview).is_some())
        },
    );
    let preview = application
        .editor_state
        .editor_markdown
        .geometry(viewport, &panes.panes[0])
        .2
        .unwrap();
    let link = text_rect(&output, MARKDOWN_LINK, preview).unwrap();
    let output = step(
        application,
        &context,
        pointer(link.center(), egui::PointerButton::Primary),
    );
    assert!(opens_url(&output));
}

#[test]
fn 실제_app은_텍스트_편집기_본문_그리기_panic에서도_브레드크럼과_배너까지_탭_내용_전체를_fallback으로_덮고_재시도로_함께_새로_그린다()
 {
    let Panes {
        mut fixture,
        context,
        ids: panes,
    } = panes_at("body-chrome", nested_file, |_| {});
    let application = fixture.application.as_mut().unwrap();
    let left_pane = egui::Id::new(&panes.panes[0]);
    application
        .editor_state
        .restore_notices
        .insert(panes.left.clone(), BannerVariant::MirrorRestored);
    let title = label(application, "breadcrumbs.title");
    let notice = label(application, "editor.mirrorRestored");
    let close = label(application, "common.close");
    let output = step_until(application, &context, "chrome", |application, output| {
        named_view(application, NESTED_FILE, &panes.left)
            .is_some_and(|view| body_rect(&context, view).is_some())
            && right_ready(&context, application, &panes)
            && node_rect(
                output,
                &title,
                left_pane_area(&context, application, &panes),
            )
            .is_some()
            && node_rect(
                output,
                &close,
                left_pane_area(&context, application, &panes),
            )
            .is_some()
    });
    let area = left_pane_area(&context, application, &panes);
    let bar = node_rect(&output, &title, area).unwrap();
    let button = node_rect(&output, &close, area).unwrap();
    let view = named_view(application, NESTED_FILE, &panes.left).unwrap();
    let left_body = body_rect(&context, view).unwrap();

    inject_paint_panic(&context, Region::EditorArea, left_pane);
    let output = step(application, &context, Vec::new());
    assert_left_fallback(application, &context, &output, &panes, left_body.center());
    let fallback = alert(&output).unwrap();
    for chrome in [bar, button] {
        assert!(
            fallback.contains(chrome.center()),
            "{fallback:?} {chrome:?}"
        );
    }
    assert!(node_rect(&output, &title, area).is_none());
    assert!(!has_text(&output, &notice));
    for _ in 0..SETTLE_FRAMES {
        let output = step(application, &context, Vec::new());
        assert!(alert(&output).is_some());
        assert!(node_rect(&output, &title, area).is_none());
    }

    retry(application, &context);
    step_until(application, &context, "remount", |application, output| {
        alert(output).is_none()
            && body_rect(&context, view).is_some()
            && has_text(output, &notice)
            && node_rect(
                output,
                &title,
                left_pane_area(&context, application, &panes),
            )
            .is_some()
    });
}

const OCCURRENCES_FILE: &str = "left-occurrences.txt";
const OCCURRENCES_TEXT: &str = "alpha beta alpha\n";
const OCCURRENCE: &str = "alpha";
const REPLACEMENT: &str = "omega";
const REPLACED_TEXT: &str = "omega beta omega\n";
const REPLACE_ALL_LABEL: &str = "Replace All";
const CHANGE_ALL_LABEL: &str = "Change All Occurrences";

/// A left tab over `left-occurrences.txt`, whose word at the start occurs twice.
fn occurrences_file(root: &std::path::Path) -> TabKind {
    let path = root.join(OCCURRENCES_FILE);
    std::fs::write(&path, OCCURRENCES_TEXT).unwrap();
    TabKind::File {
        path: path.to_str().unwrap().to_owned(),
    }
}

/// Where a menu drew `text`: its accessible label also carries the item's shortcut.
fn text_shape_rect(output: &egui::FullOutput, text: &str) -> Option<egui::Rect> {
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

fn selected_ranges(application: &NativeApplication, view: ViewId) -> Vec<std::ops::Range<usize>> {
    application
        .store
        .views()
        .get(view)
        .unwrap()
        .selection
        .selections
        .iter()
        .map(|selection| selection.anchor.min(selection.head)..selection.anchor.max(selection.head))
        .collect()
}

/// Opens the left editor's find widget with its replace input showing [`REPLACEMENT`] and waits
/// until its Replace All button is drawn while its find input has the keyboard focus.
fn open_find_replace(
    application: &mut NativeApplication,
    context: &egui::Context,
    panes: &Ids,
    view: ViewId,
) -> egui::Rect {
    application.editor_state.document_edits.push((
        panes.left.clone(),
        DocumentEdit::Find(taide_native_ui::editor_find::FindCommand::Open),
    ));
    step_until(application, context, "find open", |application, _| {
        application
            .editor_state
            .editor_find
            .get(&view)
            .is_some_and(|find| find.visible && find.search == OCCURRENCE)
    });
    let find = application.editor_state.editor_find.get_mut(&view).unwrap();
    find.replace_visible = true;
    find.replacement = REPLACEMENT.into();
    let mut output = step_until(
        application,
        context,
        "find replace",
        |application, output| {
            let body = crate::editor_context_menu::body(context, view);
            node_rect(
                output,
                REPLACE_ALL_LABEL,
                left_pane_area(context, application, panes),
            )
            .is_some()
                && context
                    .memory(|memory| memory.focused())
                    .is_some_and(|focused| Some(focused) != body)
        },
    );
    for _ in 0..FIND_SLIDE_FRAMES {
        output = step(application, context, Vec::new());
    }
    node_rect(
        &output,
        REPLACE_ALL_LABEL,
        left_pane_area(context, application, panes),
    )
    .unwrap()
}

fn occurrences_ready(
    application: &mut NativeApplication,
    context: &egui::Context,
    panes: &Ids,
) -> ViewId {
    step_until(application, context, "editor", |application, _| {
        named_view(application, OCCURRENCES_FILE, &panes.left)
            .is_some_and(|view| body_rect(context, view).is_some())
            && right_ready(context, application, panes)
    });
    named_view(application, OCCURRENCES_FILE, &panes.left).unwrap()
}

#[test]
fn 실제_app은_찾기_위젯_그리기_panic에서_그_frame_키는_입력_단계로_적용하고_버튼_클릭은_버리며_찾기_세션을_닫고_문서를_유지한다()
 {
    let Panes {
        mut fixture,
        context,
        ids: panes,
    } = panes_at("find-widget", occurrences_file, |_| {});
    let application = fixture.application.as_mut().unwrap();
    let left_pane = egui::Id::new(&panes.panes[0]);
    let view = occurrences_ready(application, &context, &panes);
    let left_body = body_rect(&context, view).unwrap();
    let replace_all = open_find_replace(application, &context, &panes, view);
    assert_eq!(selected_ranges(application, view), vec![0..0]);

    taide_native_ui::error_boundary::inject_paint_panic_at(
        &context,
        Region::EditorArea,
        left_pane,
        FIND_WIDGET_PAINT_POINT,
    );
    let mut events =
        crate::application::inlay_hints_tests::key(egui::Key::Enter, egui::Modifiers::NONE);
    events.extend(pointer(replace_all.center(), egui::PointerButton::Primary));
    let output = step(application, &context, events);
    assert_left_fallback(application, &context, &output, &panes, left_body.center());
    let fallback = alert(&output).unwrap();
    assert!(
        fallback.contains(replace_all.center()),
        "{fallback:?} {replace_all:?}"
    );
    assert!(!application.editor_state.editor_find.contains_key(&view));
    assert_eq!(
        selected_ranges(application, view),
        vec![0..OCCURRENCE.len()]
    );
    assert_eq!(document_text(application, view), OCCURRENCES_TEXT);
    for _ in 0..SETTLE_FRAMES {
        let output = step(application, &context, Vec::new());
        assert!(alert(&output).is_some());
        assert!(!application.editor_state.editor_find.contains_key(&view));
    }
    assert_eq!(document_text(application, view), OCCURRENCES_TEXT);
    assert_eq!(
        selected_ranges(application, view),
        vec![0..OCCURRENCE.len()]
    );

    retry(application, &context);
    let output = step_until(application, &context, "remount", |_, output| {
        alert(output).is_none() && body_rect(&context, view).is_some()
    });
    assert!(
        node_rect(
            &output,
            REPLACE_ALL_LABEL,
            left_pane_area(&context, application, &panes)
        )
        .is_none()
    );
    assert!(
        !application
            .editor_state
            .editor_find
            .get(&view)
            .is_some_and(|find| find.visible)
    );
    assert_eq!(document_text(application, view), OCCURRENCES_TEXT);

    let replace_all = open_find_replace(application, &context, &panes, view);
    step(
        application,
        &context,
        pointer(replace_all.center(), egui::PointerButton::Primary),
    );
    step_until(application, &context, "replace all", |application, _| {
        document_text(application, view) == REPLACED_TEXT
    });
}

#[test]
fn 실제_app은_context_menu_그리기_panic에서_그_pass_메뉴_항목을_버리고_메뉴를_닫으며_재시도_뒤_같은_항목은_적용한다()
 {
    let Panes {
        mut fixture,
        context,
        ids: panes,
    } = panes_at("context-menu", occurrences_file, |_| {});
    let application = fixture.application.as_mut().unwrap();
    let left_pane = egui::Id::new(&panes.panes[0]);
    let view = occurrences_ready(application, &context, &panes);
    let left_body = body_rect(&context, view).unwrap();
    let open_menu = |application: &mut NativeApplication| {
        let body = crate::editor_context_menu::body(&context, view).unwrap();
        context.memory_mut(|memory| memory.request_focus(body));
        step(application, &context, Vec::new());
        step(
            application,
            &context,
            crate::application::inlay_hints_tests::key(egui::Key::F10, egui::Modifiers::SHIFT),
        );
        let output = step_until(application, &context, "menu", |_, output| {
            text_shape_rect(output, CHANGE_ALL_LABEL).is_some()
        });
        text_shape_rect(&output, CHANGE_ALL_LABEL).unwrap()
    };
    let item = open_menu(application);
    assert_eq!(selected_ranges(application, view), vec![0..0]);

    taide_native_ui::error_boundary::inject_paint_panic_at(
        &context,
        Region::EditorArea,
        left_pane,
        CONTEXT_MENU_PAINT_POINT,
    );
    let output = step(
        application,
        &context,
        pointer(item.center(), egui::PointerButton::Primary),
    );
    assert_left_fallback(application, &context, &output, &panes, left_body.center());
    assert!(!has_text(&output, CHANGE_ALL_LABEL));
    for _ in 0..SETTLE_FRAMES {
        let output = step(application, &context, Vec::new());
        assert!(alert(&output).is_some());
        assert!(!egui::Popup::is_any_open(&context));
        assert_eq!(selected_ranges(application, view), vec![0..0]);
    }
    assert_eq!(document_text(application, view), OCCURRENCES_TEXT);

    retry(application, &context);
    step_until(application, &context, "remount", |_, output| {
        alert(output).is_none() && body_rect(&context, view).is_some()
    });
    assert!(!egui::Popup::is_any_open(&context));
    assert_eq!(selected_ranges(application, view), vec![0..0]);
    let item = open_menu(application);
    step(
        application,
        &context,
        pointer(item.center(), egui::PointerButton::Primary),
    );
    step_until(application, &context, "change all", |application, _| {
        selected_ranges(application, view).len() == 2
    });
}

#[test]
fn 실제_app은_안내_말풍선_그리기_panic을_탭_내용_전체_fallback으로_바꾸고_말풍선을_닫으며_재시도_뒤에도_다시_보이지_않는다()
 {
    let Panes {
        mut fixture,
        context,
        ids: panes,
    } = panes_at("editor-message", occurrences_file, |_| {});
    let application = fixture.application.as_mut().unwrap();
    let left_pane = egui::Id::new(&panes.panes[0]);
    let view = occurrences_ready(application, &context, &panes);
    let left_body = body_rect(&context, view).unwrap();
    let message = taide_native_ui::editor_message::READ_ONLY_EDITOR;
    application
        .editor_state
        .surface
        .message
        .open(&mut application.store, view, message.to_owned())
        .unwrap();
    step_until(application, &context, "message", |application, output| {
        application
            .editor_state
            .surface
            .message
            .painted(view)
            .is_some()
            && has_text(output, message)
    });

    taide_native_ui::error_boundary::inject_paint_panic_at(
        &context,
        Region::EditorArea,
        left_pane,
        EDITOR_MESSAGE_PAINT_POINT,
    );
    let output = step(application, &context, Vec::new());
    assert_left_fallback(application, &context, &output, &panes, left_body.center());
    assert!(!has_text(&output, message));
    assert_eq!(
        application.editor_state.surface.message.visible_text(view),
        None
    );
    for _ in 0..SETTLE_FRAMES {
        let output = step(application, &context, Vec::new());
        assert!(alert(&output).is_some());
        assert!(!has_text(&output, message));
    }
    assert_eq!(document_text(application, view), OCCURRENCES_TEXT);

    retry(application, &context);
    let output = step_until(application, &context, "remount", |_, output| {
        alert(output).is_none() && body_rect(&context, view).is_some()
    });
    assert!(!has_text(&output, message));
    assert_eq!(application.editor_state.surface.message.painted(view), None);
    assert_eq!(document_text(application, view), OCCURRENCES_TEXT);
}

const CONFLICT_FILE: &str = "m.txt";
const CONFLICT_BASE: &str = "head\nshared\ntail\n";
const CONFLICT_OURS: &str = "head\nours\ntail\n";
const CONFLICT_THEIRS: &str = "head\ntheirs\ntail\n";
const CONFLICT_MERGED: &str = "head\n<<<<<<< HEAD\nours\n=======\ntheirs\n>>>>>>> feature\ntail\n";
const CONFLICT_MARKER: &str = "<<<<<<< HEAD";
const CONFLICT_MARKER_LINE: usize = 2;
const CONFLICT_BRANCH: &str = "feature";
const DIALOG_SETTLE: Duration = Duration::from_millis(500);

fn peek_focused_preview(
    application: &mut NativeApplication,
    context: &egui::Context,
    panes: &Ids,
    view: ViewId,
) -> ViewId {
    use taide_native_editor::symbol_locations::{Command, Kind, Mode};
    application.editor_state.document_edits.push((
        panes.left.clone(),
        DocumentEdit::Location(Command::Request {
            kind: Kind::References,
            mode: Mode::Peek,
        }),
    ));
    let preview_of = |application: &NativeApplication| {
        application
            .editor_state
            .editor_locations
            .current(view)
            .filter(|session| {
                session
                    .model
                    .as_ref()
                    .is_some_and(|model| model.targets().len() == SCSS_REFERENCES)
            })
            .and_then(|session| session.preview)
    };
    step_until(application, context, "peek preview", |application, _| {
        preview_of(application).is_some_and(|preview| body_rect(context, preview).is_some())
    });
    let preview = preview_of(application).unwrap();
    let body = crate::editor_context_menu::body(context, preview).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    step(application, context, Vec::new());
    preview
}

#[test]
fn 실제_app의_peek_안_찾기_창도_원본처럼_미리보기_위에_겹쳐_본문의_자리를_줄이지_않는다() {
    let (mut panes, view, _) = scss_editor_ready("peek-find");
    let context = panes.context.clone();
    let application = panes.fixture.application.as_mut().unwrap();
    let usage = SCSS_SOURCE.rfind(SCSS_RENAMED).unwrap() + 1;
    focus_scss_usage(application, &context, view, usage);
    let preview = peek_focused_preview(application, &context, &panes.ids, view);
    let before = body_rect(&context, preview).unwrap();
    let command = egui::Modifiers::MAC_CMD | egui::Modifiers::COMMAND;
    step(
        application,
        &context,
        crate::application::inlay_hints_tests::key(egui::Key::F, command),
    );
    step_until(application, &context, "peek find", |application, _| {
        application
            .editor_state
            .editor_locations
            .preview_find_visible(view)
    });
    let mut output = step(application, &context, Vec::new());
    for _ in 0..FIND_SLIDE_FRAMES {
        output = step(application, &context, Vec::new());
    }
    assert_eq!(body_rect(&context, preview), Some(before));
    let close = node_rect(&output, "Close", before).expect("peek 안의 찾기 창");
    assert_eq!(close.min.y - before.top(), 10.0);
}

#[test]
fn 실제_app의_peek_본문에_초점이_있어도_찾기_옵션_단축키가_듣고_escape는_찾기_창과_peek를_차례로_닫는다()
 {
    let (mut panes, view, _) = scss_editor_ready("peek-find-keys");
    let context = panes.context.clone();
    let application = panes.fixture.application.as_mut().unwrap();
    let usage = SCSS_SOURCE.rfind(SCSS_RENAMED).unwrap() + 1;
    focus_scss_usage(application, &context, view, usage);
    let preview = peek_focused_preview(application, &context, &panes.ids, view);
    let body = crate::editor_context_menu::body(&context, preview).unwrap();
    let press = |application: &mut NativeApplication, key, modifiers| {
        let mut events = vec![egui::Event::ModifiersChanged(modifiers)];
        events.extend(crate::application::inlay_hints_tests::key(key, modifiers));
        events.push(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
        step(application, &context, events);
        for _ in 0..SETTLE_FRAMES {
            step(application, &context, Vec::new());
        }
    };
    let find = |application: &NativeApplication| {
        application
            .editor_state
            .editor_locations
            .current(view)
            .map(|session| (session.find.visible, session.find.options.is_regex))
    };
    let command = egui::Modifiers::MAC_CMD | egui::Modifiers::COMMAND;
    press(application, egui::Key::F, command);
    assert_eq!(find(application), Some((true, false)));

    context.memory_mut(|memory| memory.request_focus(body));
    step(application, &context, Vec::new());
    assert!(context.memory(|memory| memory.has_focus(body)));
    press(application, egui::Key::R, command | egui::Modifiers::ALT);
    assert_eq!(find(application), Some((true, true)));
    assert!(context.memory(|memory| memory.has_focus(body)));

    press(application, egui::Key::Escape, egui::Modifiers::NONE);
    assert_eq!(find(application), Some((false, true)));
    assert!(context.memory(|memory| memory.has_focus(body)));

    press(application, egui::Key::Escape, egui::Modifiers::NONE);
    assert_eq!(find(application), None);
    assert_eq!(scss_text(application, view), SCSS_SOURCE);
}

struct PeekFind {
    panes: Panes,
    view: ViewId,
    preview: ViewId,
    within: egui::Rect,
}

impl PeekFind {
    const COMMAND: egui::Modifiers = egui::Modifiers {
        alt: false,
        ctrl: false,
        shift: false,
        mac_cmd: true,
        command: true,
    };

    fn new(name: &str) -> Self {
        let (mut panes, view, _) = scss_editor_ready(name);
        let context = panes.context.clone();
        let application = panes.fixture.application.as_mut().unwrap();
        let usage = SCSS_SOURCE.rfind(SCSS_RENAMED).unwrap() + 1;
        focus_scss_usage(application, &context, view, usage);
        let preview = peek_focused_preview(application, &context, &panes.ids, view);
        let within = body_rect(&context, preview).unwrap();
        Self {
            panes,
            view,
            preview,
            within,
        }
    }

    fn application(&self) -> &NativeApplication {
        self.panes.fixture.application.as_ref().unwrap()
    }

    fn frame(&mut self, events: Vec<egui::Event>) -> egui::FullOutput {
        let application = self.panes.fixture.application.as_mut().unwrap();
        step(application, &self.panes.context, events)
    }

    fn settle(&mut self) -> egui::FullOutput {
        for _ in 0..FIND_SLIDE_FRAMES {
            self.frame(Vec::new());
        }
        self.frame(Vec::new())
    }

    fn press(&mut self, key: egui::Key, modifiers: egui::Modifiers) -> egui::FullOutput {
        let mut events = vec![egui::Event::ModifiersChanged(modifiers)];
        events.extend(crate::application::inlay_hints_tests::key(key, modifiers));
        events.push(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
        self.frame(events);
        self.settle()
    }

    fn click(
        &mut self,
        position: egui::Pos2,
        button: egui::PointerButton,
        count: usize,
    ) -> egui::FullOutput {
        self.frame(vec![egui::Event::PointerMoved(position)]);
        for _ in 0..count {
            for pressed in [true, false] {
                self.frame(vec![egui::Event::PointerButton {
                    pos: position,
                    button,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                }]);
            }
        }
        self.settle()
    }

    fn click_button(&mut self, output: &egui::FullOutput, name: &str) -> egui::FullOutput {
        let button = node_rect(output, name, self.within).unwrap_or_else(|| panic!("{name}"));
        self.click(button.center(), egui::PointerButton::Primary, 1)
    }

    fn open(&mut self) -> egui::FullOutput {
        let body = self.body();
        self.panes
            .context
            .memory_mut(|memory| memory.request_focus(body));
        self.press(egui::Key::F, Self::COMMAND);
        self.frame(vec![egui::Event::Text(SCSS_RENAMED.into())]);
        self.settle()
    }

    fn body(&self) -> egui::Id {
        crate::editor_context_menu::body(&self.panes.context, self.preview).unwrap()
    }

    fn focused(&self) -> Option<egui::Id> {
        self.panes.context.memory(|memory| memory.focused())
    }

    fn find(&self) -> Option<&taide_native_ui::editor_find::EditorFind> {
        let locations = &self.application().editor_state.editor_locations;
        locations.current(self.view).map(|session| &session.find)
    }

    fn preview(
        &self,
    ) -> (
        taide_native_editor::view::SelectionSet,
        taide_native_editor::view::ScrollPosition,
    ) {
        let state = self.application().store.views().get(self.preview).unwrap();
        (state.selection.clone(), state.scroll.clone())
    }

    fn selected(&self) -> (usize, usize) {
        let (selection, _) = self.preview();
        let primary = selection.selections[selection.primary];
        (primary.anchor, primary.head)
    }

    fn text(&self) -> String {
        scss_text(self.application(), self.view)
    }

    fn assert_find_keys_work(&mut self, pressed: &str) {
        let is_regex = self.find().unwrap().options.is_regex;
        self.press(egui::Key::R, Self::COMMAND | egui::Modifiers::ALT);
        let options = &self.find().unwrap().options;
        assert_eq!(options.is_regex, !is_regex, "{pressed}: ⌥⌘R");
        self.press(egui::Key::Escape, egui::Modifiers::NONE);
        let find = self
            .find()
            .unwrap_or_else(|| panic!("{pressed}: 닫힌 peek"));
        assert!(!find.visible, "{pressed}: Escape");
        assert_eq!(self.focused(), Some(self.body()), "{pressed}: 닫은 뒤 초점");
    }
}

#[test]
fn 실제_app의_peek_안_찾기_창은_빈_곳을_눌러도_본문을_건드리지_않고_찾기_키와_escape가_듣는다() {
    const EDGE: f32 = 1.5;
    const CLOSE_TOP: f32 = 14.0;
    const BLANK_LEFT: f32 = 100.0;
    const FIND_HEIGHT: f32 = 33.0;
    let mut peek = PeekFind::new("peek-find-blank");
    for (name, inset) in [("위", EDGE), ("아래", FIND_HEIGHT - EDGE)] {
        let output = peek.open();
        let close = node_rect(&output, "Close", peek.within).unwrap().center();
        let blank = close + egui::vec2(-BLANK_LEFT, inset - CLOSE_TOP);
        let before = (peek.preview(), peek.focused());
        for (button, count) in [
            (egui::PointerButton::Primary, 2),
            (egui::PointerButton::Secondary, 1),
        ] {
            peek.click(blank, button, count);
            let after = (peek.preview(), peek.focused());
            assert_eq!(after, before, "{name} {button:?}");
        }
        peek.assert_find_keys_work(name);
    }
    peek.press(egui::Key::Escape, egui::Modifiers::NONE);
    assert!(peek.find().is_none());
    assert_eq!(peek.text(), SCSS_SOURCE);
}

#[test]
fn 실제_app의_peek_안_찾기_창_단추를_마우스로_누른_뒤에도_enter와_찾기_키와_escape가_듣는다() {
    let usage = SCSS_SOURCE.rfind(SCSS_RENAMED).unwrap();
    let first = (0, SCSS_RENAMED.len());
    let last = (usage, usage + SCSS_RENAMED.len());
    let one_replaced = format!("{}{}", &SCSS_SOURCE[..last.0], &SCSS_SOURCE[last.1..]);
    let all_replaced = SCSS_SOURCE.replace(SCSS_RENAMED, "");
    let end = (usage - SCSS_RENAMED.len(), usage - SCSS_RENAMED.len());
    let found = |selected: (usize, usize)| (selected, (false, false), SCSS_SOURCE.to_owned());
    let replaced =
        |selected: (usize, usize), text: &str| (selected, (true, false), text.to_owned());
    for (name, clicked, entered) in [
        ("Match Case", found(last), found(first)),
        ("Match Whole Word", found(last), found(first)),
        ("Use Regular Expression", found(last), found(last)),
        ("Next Match", found(first), found(last)),
        ("Previous Match", found(first), found(last)),
        (
            "Find in Selection",
            (last, (false, true), SCSS_SOURCE.to_owned()),
            found(last),
        ),
        ("Toggle Replace", replaced(last, SCSS_SOURCE), found(last)),
        (
            "Preserve Case",
            replaced(last, SCSS_SOURCE),
            replaced(first, &one_replaced),
        ),
        (
            "Replace",
            replaced(first, &one_replaced),
            replaced((0, 0), &all_replaced),
        ),
        (
            "Replace All",
            replaced(end, &all_replaced),
            replaced(end, &all_replaced),
        ),
    ] {
        let mut peek = PeekFind::new("peek-find-buttons");
        let mut output = peek.open();
        if matches!(name, "Preserve Case" | "Replace" | "Replace All") {
            output = peek.click_button(&output, "Toggle Replace");
        }
        let state = |peek: &PeekFind| {
            let find = peek.find().unwrap();
            let toggles = (find.replace_visible, !find.scopes().is_empty());
            (peek.selected(), toggles, peek.text())
        };
        peek.click_button(&output, name);
        assert_eq!(state(&peek), clicked, "{name}: 누름");
        peek.press(egui::Key::Enter, egui::Modifiers::NONE);
        assert_eq!(state(&peek), entered, "{name}: Enter");
        peek.assert_find_keys_work(name);
    }
}

#[test]
fn 실제_app의_peek_안_찾기_창_닫기_단추를_마우스로_누르면_미리보기_본문에_초점이_돌아간다() {
    let mut peek = PeekFind::new("peek-find-close");
    let output = peek.open();
    peek.click_button(&output, "Close");
    assert!(!peek.find().unwrap().visible);
    assert_eq!(peek.focused(), Some(peek.body()));
    peek.press(egui::Key::R, PeekFind::COMMAND | egui::Modifiers::ALT);
    assert!(peek.find().unwrap().options.is_regex);
    peek.press(egui::Key::Escape, egui::Modifiers::NONE);
    assert!(peek.find().is_none());
    assert_eq!(peek.text(), SCSS_SOURCE);
}

#[test]
fn 실제_app은_peek_안_찾기_위젯과_context_menu_그리기_panic을_그_pane만_fallback으로_바꾸고_peek를_닫으며_재시도로_본문을_새로_mount한다()
 {
    let (mut panes, view, _) = scss_editor_ready("peek-chrome");
    let context = panes.context.clone();
    let application = panes.fixture.application.as_mut().unwrap();
    let left_pane = egui::Id::new(&panes.ids.panes[0]);
    let usage = SCSS_SOURCE.rfind(SCSS_RENAMED).unwrap() + 1;
    let command = egui::Modifiers::MAC_CMD | egui::Modifiers::COMMAND;
    for point in [
        crate::editor_locations::PREVIEW_FIND_PAINT_POINT,
        crate::editor_locations::PREVIEW_CONTEXT_MENU_PAINT_POINT,
    ] {
        focus_scss_usage(application, &context, view, usage);
        let preview = peek_focused_preview(application, &context, &panes.ids, view);
        let preview_body = body_rect(&context, preview).unwrap();
        if point == crate::editor_locations::PREVIEW_FIND_PAINT_POINT {
            let mut open_find = vec![egui::Event::ModifiersChanged(command)];
            open_find.extend(crate::application::inlay_hints_tests::key(
                egui::Key::F,
                command,
            ));
            step(application, &context, open_find);
            step_until(application, &context, "peek find", |application, _| {
                application
                    .editor_state
                    .editor_locations
                    .preview_find_visible(view)
            });
        } else {
            step(
                application,
                &context,
                crate::application::inlay_hints_tests::key(egui::Key::F10, egui::Modifiers::SHIFT),
            );
            step_until(application, &context, "peek menu", |_, _| {
                egui::Popup::is_any_open(&context)
            });
        }

        taide_native_ui::error_boundary::inject_paint_panic_at(
            &context,
            Region::EditorArea,
            left_pane,
            point,
        );
        let output = step(application, &context, Vec::new());
        assert_left_fallback(
            application,
            &context,
            &output,
            &panes.ids,
            preview_body.center(),
        );
        assert!(
            application
                .editor_state
                .editor_locations
                .current(view)
                .is_none(),
            "{point}"
        );
        for _ in 0..SETTLE_FRAMES {
            let output = step(application, &context, Vec::new());
            assert!(alert(&output).is_some(), "{point}");
            assert!(!egui::Popup::is_any_open(&context), "{point}");
        }
        assert_eq!(scss_text(application, view), SCSS_SOURCE);

        retry(application, &context);
        step_until(application, &context, "remount", |_, output| {
            alert(output).is_none() && body_rect(&context, view).is_some()
        });
        for _ in 0..SETTLE_FRAMES {
            step(application, &context, Vec::new());
            assert!(
                application
                    .editor_state
                    .editor_locations
                    .current(view)
                    .is_none(),
                "{point}"
            );
            assert!(
                !application
                    .editor_state
                    .editor_locations
                    .preview_find_visible(view)
            );
            assert!(!egui::Popup::is_any_open(&context), "{point}");
        }
        assert_eq!(scss_text(application, view), SCSS_SOURCE);
    }
}

fn conflict_file(root: &std::path::Path) -> TabKind {
    let empty = diff_hooks_directory(root);
    let path = root.join(CONFLICT_FILE);
    let git = |args: &[&str]| crate::application::domains::git::fixture::git(root, &empty, args);
    crate::application::domains::git::fixture::repository(
        root,
        &empty,
        &[(CONFLICT_FILE, CONFLICT_BASE)],
    );
    git(&["checkout", "-q", "-b", CONFLICT_BRANCH]);
    std::fs::write(&path, CONFLICT_THEIRS).unwrap();
    git(&["commit", "-q", "-am", "test(fixture): theirs"]);
    git(&["checkout", "-q", "main"]);
    std::fs::write(&path, CONFLICT_OURS).unwrap();
    git(&["commit", "-q", "-am", "test(fixture): ours"]);
    let merged = std::process::Command::new("git")
        .current_dir(root)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_TERMINAL_PROMPT", "0")
        .arg("-c")
        .arg(format!("core.hooksPath={}", empty.display()))
        .arg("-c")
        .arg("core.fsmonitor=false")
        .args(["merge", "--no-edit", CONFLICT_BRANCH])
        .output()
        .unwrap();
    assert!(!merged.status.success(), "충돌 병합이어야 합니다");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), CONFLICT_MERGED);
    TabKind::File {
        path: path.to_str().unwrap().to_owned(),
    }
}

fn conflict_compare_texts(application: &NativeApplication, pane: &PaneId) -> Option<[String; 2]> {
    let editor = application.git_state.editors.get(pane)?;
    let owner = &editor.conflicts.compare.as_ref()?.owner;
    let [original, modified] =
        VIRTUAL_SIDES_FOR_TEST.map(|side| diff_text(application, owner, side));
    Some([original?, modified?])
}

/// Presses the conflict's lane in the left pane and lets the resolve dialog settle; answers a
/// point inside the left pane and the settled frame.
fn open_conflict_resolve(
    application: &mut NativeApplication,
    context: &egui::Context,
    panes: &Ids,
) -> (egui::Pos2, egui::FullOutput) {
    let pane = &panes.panes[0];
    let regions = |application: &NativeApplication| {
        application
            .git_state
            .editors
            .get(pane)
            .map_or(0, |editor| editor.conflicts.regions().len())
    };
    let output = step_until(application, context, "conflict", |application, output| {
        has_text(output, CONFLICT_MARKER)
            && regions(application) == 1
            && right_ready(context, application, panes)
    });
    let inside = left_inside(context, application, panes);
    step(
        application,
        context,
        pointer(
            diff_lane(&output, CONFLICT_MARKER, CONFLICT_MARKER_LINE),
            egui::PointerButton::Primary,
        ),
    );
    let compare = label(application, "git.compareChanges");
    let mut output = step_until(application, context, "resolve dialog", |_, output| {
        node_rect(output, &compare, egui::Rect::EVERYTHING).is_some()
    });
    let settled = Instant::now() + DIALOG_SETTLE;
    while Instant::now() < settled {
        output = step(application, context, Vec::new());
        crate::idle_step::idle(context);
    }
    (inside, output)
}

fn assert_conflict_compare_panic(name: &str, point: &'static str) {
    let Panes {
        mut fixture,
        context,
        ids: panes,
    } = panes_at(name, conflict_file, |_| {});
    let application = fixture.application.as_mut().unwrap();
    let left_pane = egui::Id::new(&panes.panes[0]);
    let pane = panes.panes[0].clone();
    let (inside, output) = open_conflict_resolve(application, &context, &panes);
    let compare = label(application, "git.compareChanges");
    let button = node_rect(&output, &compare, egui::Rect::EVERYTHING).unwrap();
    step(
        application,
        &context,
        pointer(button.center(), egui::PointerButton::Primary),
    );
    step_until(application, &context, "compare", |application, output| {
        has_text(output, &compare)
            && conflict_compare_texts(application, &pane)
                .is_some_and(|texts| texts.contains(&CONFLICT_OURS.to_owned()))
    });
    let texts = conflict_compare_texts(application, &pane).unwrap();
    assert!(texts.contains(&CONFLICT_THEIRS.to_owned()));

    inject_diff_panic(&context, (Region::EditorArea, left_pane), point);
    let output = step(application, &context, Vec::new());
    assert_left_fallback(application, &context, &output, &panes, inside);
    assert!(
        !has_text(&output, &compare),
        "대화상자는 그 pane과 함께 내려갑니다"
    );
    assert_eq!(
        conflict_compare_texts(application, &pane),
        Some(texts),
        "panic pass는 비교 문서를 바꾸지 않습니다"
    );
    for _ in 0..SETTLE_FRAMES {
        let output = step(application, &context, Vec::new());
        assert!(alert(&output).is_some());
        assert!(!has_text(&output, &compare));
    }
    assert!(conflict_compare_texts(application, &pane).is_none());

    retry(application, &context);
    step_until(application, &context, "remount", |_, output| {
        alert(output).is_none() && has_text(output, CONFLICT_MARKER)
    });
    for _ in 0..SETTLE_FRAMES {
        let output = step(application, &context, Vec::new());
        assert!(!has_text(&output, &compare));
    }
    assert_eq!(
        std::fs::read_to_string(diff_project_root(&panes).join(CONFLICT_FILE)).unwrap(),
        CONFLICT_MERGED
    );
}

#[test]
fn 실제_app은_충돌_비교_대화상자의_diff_본문_그리기_panic을_그_pane만_fallback으로_바꾸고_대화상자를_전환_없이_내리며_재시도로_편집기를_새로_mount한다()
 {
    assert_conflict_compare_panic(
        "conflict-compare",
        taide_native_ui::diff_view::CHROME_PAINT_POINT,
    );
}

#[test]
fn 실제_app은_diff_탭_side_편집기의_스크롤바_조각_panic을_그_pane만_fallback으로_바꾸고_재시도로_같은_diff를_새로_mount한다()
 {
    let Panes {
        mut fixture,
        context,
        ids: panes,
    } = panes_at(
        "diff-scrollbar",
        |root| TabKind::Diff {
            path: diff_repository(root, &[DIFF_COMMITTED], DIFF_EDITED),
            staged: false,
            compare_with: None,
            rev: None,
            parent_rev: None,
            before_path: None,
        },
        |_| {},
    );
    let application = fixture.application.as_mut().unwrap();
    let left_pane = egui::Id::new(&panes.panes[0]);
    step_until(application, &context, "diff", |application, output| {
        has_text(output, DIFF_CHANGED)
            && has_text(output, DIFF_REMOVED)
            && right_ready(&context, application, &panes)
    });
    let texts = VIRTUAL_SIDES_FOR_TEST.map(|side| diff_text(application, &panes.left, side));
    let inside = left_inside(&context, application, &panes);

    inject_diff_panic(
        &context,
        (Region::EditorArea, left_pane),
        taide_native_ui::editor_surface::SCROLLBAR_PAINT_POINT,
    );
    let output = step(application, &context, Vec::new());
    assert_left_fallback(application, &context, &output, &panes, inside);
    assert!(!has_text(&output, DIFF_CHANGED));
    assert_eq!(
        VIRTUAL_SIDES_FOR_TEST.map(|side| diff_text(application, &panes.left, side)),
        texts
    );
    for _ in 0..SETTLE_FRAMES {
        let output = step(application, &context, Vec::new());
        assert!(alert(&output).is_some());
        assert!(!has_text(&output, DIFF_CHANGED));
    }

    retry(application, &context);
    step_until(application, &context, "remount", |_, output| {
        alert(output).is_none() && has_text(output, DIFF_CHANGED)
    });
}

const READ_ONLY_TYPED: &str = "x";
const TIP_SLACK: f32 = 1.0;

fn message_alert(output: &egui::FullOutput, text: &str) -> Option<egui::Rect> {
    let update = output.platform_output.accesskit_update.as_ref()?;
    update.nodes.iter().find_map(|(_, node)| {
        (node.role() == egui::accesskit::Role::Alert && node.label() == Some(text))
            .then(|| node.bounds())
            .flatten()
            .map(|bounds| {
                egui::Rect::from_min_max(
                    egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                    egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
                )
            })
    })
}

fn escape() -> Vec<egui::Event> {
    crate::application::inlay_hints_tests::key(egui::Key::Escape, egui::Modifiers::NONE)
}

#[test]
fn 실제_app의_diff_탭_읽기전용_side에_입력하면_그_side_커서에_원본_문구_말풍선과_alert를_띄우고_escape로_닫는다()
 {
    let Panes {
        mut fixture,
        context,
        ids: panes,
    } = panes_at(
        "diff-message",
        |root| TabKind::Diff {
            path: diff_repository(root, &[DIFF_COMMITTED], DIFF_EDITED),
            staged: false,
            compare_with: None,
            rev: None,
            parent_rev: None,
            before_path: None,
        },
        |_| {},
    );
    let application = fixture.application.as_mut().unwrap();
    let message = taide_native_ui::editor_message::READ_ONLY_EDITOR;
    let output = step_until(application, &context, "diff", |application, output| {
        has_text(output, DIFF_CHANGED) && right_ready(&context, application, &panes)
    });
    let texts = VIRTUAL_SIDES_FOR_TEST.map(|side| diff_text(application, &panes.left, side));
    let caret = diff_text_start(&output, DIFF_CHANGED);
    step(
        application,
        &context,
        pointer(caret, egui::PointerButton::Primary),
    );
    let output = step(application, &context, Vec::new());
    assert!(!has_text(&output, message));

    step(
        application,
        &context,
        vec![egui::Event::Text(READ_ONLY_TYPED.into())],
    );
    let output = step_until(application, &context, "read-only message", |_, output| {
        has_text(output, message) && message_alert(output, message).is_some()
    });
    let bubble = message_alert(&output, message).unwrap();
    assert!(
        bubble.left() < caret.x && caret.x < bubble.right(),
        "{bubble:?} {caret:?}"
    );
    assert_eq!(
        VIRTUAL_SIDES_FOR_TEST.map(|side| diff_text(application, &panes.left, side)),
        texts,
        "읽기 전용 side는 문서를 바꾸지 않습니다"
    );
    assert!(
        !application
            .failure_log
            .logged
            .iter()
            .any(|logged| logged.contains("ReadOnly"))
    );

    step(application, &context, escape());
    let output = step_until(application, &context, "message closed", |_, output| {
        !has_text(output, message)
    });
    assert!(message_alert(&output, message).is_none());
    assert!(has_text(&output, DIFF_CHANGED));
    assert_eq!(
        VIRTUAL_SIDES_FOR_TEST.map(|side| diff_text(application, &panes.left, side)),
        texts
    );
}

#[test]
fn 실제_app의_peek_내장_편집기에서_읽기전용_편집을_시도하면_그_편집기에_말풍선을_띄우고_escape는_말풍선만_닫으며_그리기_panic은_말풍선과_peek를_함께_내린다()
 {
    let (mut panes, view, _) = scss_editor_ready("peek-message");
    let context = panes.context.clone();
    let application = panes.fixture.application.as_mut().unwrap();
    crate::application::inlay_hints_tests::quiesce_file_observations(
        application,
        &context,
        &panes.ids.project,
    );
    let left_pane = egui::Id::new(&panes.ids.panes[0]);
    let message = taide_native_ui::editor_message::READ_ONLY_EDITOR;
    let preview = peek_focused_preview(application, &context, &panes.ids, view);
    let document = application.store.views().get(preview).unwrap().document;
    let DocumentKey::File(path) = application
        .store
        .documents()
        .snapshot(document)
        .unwrap()
        .key
        .clone()
    else {
        panic!("peek preview shows a file");
    };
    let mut file = taide_file::service::open_file(&path, &[], false).unwrap();
    file.read_only = true;
    application
        .store
        .observe_file(document, &path, file)
        .unwrap();
    step(application, &context, Vec::new());

    for phase in ["escape", "panic"] {
        step(
            application,
            &context,
            vec![egui::Event::Text(READ_ONLY_TYPED.into())],
        );
        let output = step_until(application, &context, phase, |application, output| {
            application
                .editor_state
                .editor_locations
                .messages
                .visible_text(preview)
                == Some(message)
                && has_text(output, message)
                && message_alert(output, message).is_some()
        });
        assert_eq!(
            application.editor_state.surface.message.visible_text(view),
            None
        );
        let preview_body = body_rect(&context, preview).unwrap();
        let painted = application
            .editor_state
            .editor_locations
            .messages
            .painted(preview)
            .unwrap();
        assert!(
            preview_body.expand(TIP_SLACK).contains(painted.tip),
            "{preview_body:?} {painted:?}"
        );
        assert_eq!(message_alert(&output, message), Some(painted.message));
        assert_eq!(scss_text(application, view), SCSS_SOURCE);
        if phase == "escape" {
            step(application, &context, escape());
            assert_eq!(
                application
                    .editor_state
                    .editor_locations
                    .messages
                    .visible_text(preview),
                None
            );
            assert!(
                application
                    .editor_state
                    .editor_locations
                    .current(view)
                    .is_some_and(|session| session.shown),
                "Escape는 말풍선만 닫고 peek는 남깁니다"
            );
            step_until(application, &context, "message closed", |_, output| {
                !has_text(output, message)
            });
            continue;
        }
        taide_native_ui::error_boundary::inject_paint_panic_at(
            &context,
            Region::EditorArea,
            left_pane,
            crate::editor_locations::PREVIEW_MESSAGE_PAINT_POINT,
        );
        let output = step(application, &context, Vec::new());
        assert_left_fallback(
            application,
            &context,
            &output,
            &panes.ids,
            preview_body.center(),
        );
        assert!(!has_text(&output, message));
        assert!(message_alert(&output, message).is_none());
        assert!(
            application
                .editor_state
                .editor_locations
                .current(view)
                .is_none()
        );
        assert_eq!(
            application
                .editor_state
                .editor_locations
                .messages
                .painted(preview),
            None
        );
        retry(application, &context);
        let output = step_until(application, &context, "remount", |_, output| {
            alert(output).is_none() && body_rect(&context, view).is_some()
        });
        assert!(!has_text(&output, message));
        assert_eq!(scss_text(application, view), SCSS_SOURCE);
    }
}

#[test]
fn 실제_app은_충돌_비교_대화상자_틀_그리기_panic을_그_pane만_fallback으로_바꾸고_대화상자를_전환_없이_내리며_재시도로_편집기를_새로_mount한다()
 {
    assert_conflict_compare_panic(
        "conflict-compare-frame",
        crate::application::domains::git::CONFLICT_COMPARE_PAINT_POINT,
    );
}

#[test]
fn 실제_app은_충돌_해결_대화상자가_열린_pane의_git_footer_그리기_panic에서_대화상자를_전환_없이_내리고_재시도_뒤_다시_열지_않는다()
 {
    let Panes {
        mut fixture,
        context,
        ids: panes,
    } = panes_at("conflict-resolve", conflict_file, |_| {});
    let application = fixture.application.as_mut().unwrap();
    let left_pane = egui::Id::new(&panes.panes[0]);
    let (inside, output) = open_conflict_resolve(application, &context, &panes);
    let title = label(application, "git.resolveConflictTitle");
    assert!(has_text(&output, &title));

    taide_native_ui::error_boundary::inject_paint_panic_at(
        &context,
        Region::EditorArea,
        left_pane,
        GIT_FOOTER_PAINT_POINT,
    );
    let output = step(application, &context, Vec::new());
    assert_left_fallback(application, &context, &output, &panes, inside);
    assert!(
        !has_text(&output, &title),
        "해결 대화상자는 그 pane과 함께 전환 없이 내려갑니다"
    );
    for _ in 0..SETTLE_FRAMES {
        let output = step(application, &context, Vec::new());
        assert!(alert(&output).is_some());
        assert!(!has_text(&output, &title));
    }
    assert!(application.git_state.editors.get(&panes.panes[0]).is_none());

    retry(application, &context);
    step_until(application, &context, "remount", |_, output| {
        alert(output).is_none() && has_text(output, CONFLICT_MARKER)
    });
    for _ in 0..SETTLE_FRAMES {
        let output = step(application, &context, Vec::new());
        assert!(!has_text(&output, &title));
    }
    assert_eq!(
        std::fs::read_to_string(diff_project_root(&panes).join(CONFLICT_FILE)).unwrap(),
        CONFLICT_MERGED
    );
}

#[path = "application-sash-tests.rs"]
mod sash_tests;
