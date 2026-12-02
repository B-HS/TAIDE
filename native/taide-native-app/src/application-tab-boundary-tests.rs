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
const SCREEN: egui::Vec2 = egui::vec2(1400.0, 1800.0);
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
    eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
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
        std::thread::yield_now();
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
    assert!(node_rect(output, RIGHT_FILE, explorer_panel()).is_some());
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
    assert!(application.editor_rename.state.prepared().is_none());

    retry(application, &context);
    step_until(application, &context, "remount", |_, output| {
        alert(output).is_none() && body_rect(&context, view).is_some()
    });
    for _ in 0..SETTLE_FRAMES {
        step(application, &context, Vec::new());
        assert!(application.editor_rename.state.prepared().is_none());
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

    application.problems.toggle(&slot);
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
        application.problems.active_severities(&slot),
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
    assert!(application.problems.is_open(&slot));
    assert_eq!(
        application.problems.active_severities(&slot),
        Some([true; 4])
    );
    for _ in 0..SETTLE_FRAMES {
        let output = step(application, &context, Vec::new());
        assert!(alert(&output).is_some());
        assert!(application.problems.is_open(&slot));
    }

    retry(application, &context);
    let output = step_until(application, &context, "problems remount", |_, output| {
        alert(output).is_none() && has_text(output, &title)
    });
    assert_eq!(
        application.problems.active_severities(&slot),
        Some([true; 4])
    );
    let close = node_rect(&output, &close_label, header).expect("problems close after retry");
    step(
        application,
        &context,
        pointer(close.center(), egui::PointerButton::Primary),
    );
    assert!(!application.problems.is_open(&slot));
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
        assert!(!application.problems.is_open(&slot));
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
    assert!(application.problems.is_open(&slot));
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
    assert!(application.restore_notices.contains_key(&panes.left));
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
        !application.restore_notices.contains_key(&panes.left) && !has_text(output, &notice)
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
                .editor_markdown
                .is_enabled(viewport, &panes.panes[0])
                && application
                    .editor_markdown
                    .geometry(viewport, &panes.panes[0])
                    .2
                    .is_some_and(|preview| preview_has_heading(output, preview))
        },
    );
    let preview = application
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
                .editor_markdown
                .geometry(viewport, &panes.panes[0])
                .2
                .is_some_and(|preview| text_rect(output, MARKDOWN_LINK, preview).is_some())
        },
    );
    let preview = application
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
    application.document_edits.push((
        panes.left.clone(),
        DocumentEdit::Find(taide_native_ui::editor_find::FindCommand::Open),
    ));
    step_until(application, context, "find open", |application, _| {
        application
            .editor_find
            .get(&view)
            .is_some_and(|find| find.visible && find.search == OCCURRENCE)
    });
    let find = application.editor_find.get_mut(&view).unwrap();
    find.replace_visible = true;
    find.replacement = REPLACEMENT.into();
    let output = step_until(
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
    assert!(!application.editor_find.contains_key(&view));
    assert_eq!(
        selected_ranges(application, view),
        vec![0..OCCURRENCE.len()]
    );
    assert_eq!(document_text(application, view), OCCURRENCES_TEXT);
    for _ in 0..SETTLE_FRAMES {
        let output = step(application, &context, Vec::new());
        assert!(alert(&output).is_some());
        assert!(!application.editor_find.contains_key(&view));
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
        .message
        .open(&mut application.store, view, message.to_owned())
        .unwrap();
    step_until(application, &context, "message", |application, output| {
        application.editor_state.message.painted(view).is_some() && has_text(output, message)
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
    assert_eq!(application.editor_state.message.visible_text(view), None);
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
    assert_eq!(application.editor_state.message.painted(view), None);
    assert_eq!(document_text(application, view), OCCURRENCES_TEXT);
}
