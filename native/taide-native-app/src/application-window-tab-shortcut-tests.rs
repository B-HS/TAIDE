use super::file_command_tests::{launch_single_empty_project, tree_focus};
use super::*;
use crate::app_menu::{Model, Row, Shortcut, Standard};

const NEW_WINDOW: &str = "tab.moveToNewWindow";
const CLOSE_WINDOW: &str = "window.close";
const FULL_SCREEN: &str = "window.toggleFullScreen";
const TOGGLE_PIN: &str = "tab.togglePin";
const ZEN: &str = "toggle-zen-mode";
const CREATED_FOLDER: &str = "created";
const MENU_ACCELERATORS: [(Standard, &str); 4] = [
    (Standard::Hide, r#"{"key":"h","mods":["mod"]}"#),
    (Standard::HideOthers, r#"{"key":"h","mods":["mod","alt"]}"#),
    (Standard::Minimize, r#"{"key":"m","mods":["mod"]}"#),
    (Standard::Fullscreen, r#"{"key":"f","mods":["ctrl","mod"]}"#),
];
const QUIT_ACCELERATOR: &str = r#"{"key":"q","mods":["mod"]}"#;
const PALETTE_BADGES: [(&str, &str); 4] = [
    (NEW_WINDOW, "⇧⌘N"),
    (CLOSE_WINDOW, "⇧⌘W"),
    (FULL_SCREEN, "⌃⌘F"),
    (TOGGLE_PIN, "⌘K ⇧ENTER"),
];

fn press(scene: &mut Scene, id: &str) {
    for stroke in default_strokes(id) {
        scene.step(stroke);
    }
}

fn root_frame(
    scene: &mut Scene,
    root: egui::ViewportInfo,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    let context = scene.context.clone();
    let application = scene.application();
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(MAIN_WINDOW_SCREEN[0], MAIN_WINDOW_SCREEN[1]),
            )),
            viewports: std::iter::once((egui::ViewportId::ROOT, root)).collect(),
            events,
            ..Default::default()
        },
        |ui| {
            eframe::App::logic(application, ui.ctx(), &mut eframe::Frame::_new_kittest());
            eframe::App::ui(application, ui, &mut eframe::Frame::_new_kittest());
        },
    );
    output.textures_delta.clear();
    scene.window_commands.extend(window_commands(&output));
    output
}

#[derive(Default)]
struct OsWindow {
    fullscreen: bool,
    requests: Vec<bool>,
}

impl OsWindow {
    fn frame(&mut self, scene: &mut Scene, events: Vec<egui::Event>) {
        let output = root_frame(
            scene,
            egui::ViewportInfo {
                fullscreen: Some(self.fullscreen),
                ..Default::default()
            },
            events,
        );
        for (viewport, command) in window_commands(&output) {
            if let (egui::ViewportId::ROOT, egui::ViewportCommand::Fullscreen(value)) =
                (viewport, command)
            {
                self.fullscreen = value;
                self.requests.push(value);
            }
        }
    }

    fn press(&mut self, scene: &mut Scene, id: &str) {
        for stroke in default_strokes(id) {
            self.frame(scene, stroke);
        }
    }

    fn until(&mut self, scene: &mut Scene, phase: &str, ready: impl Fn(&Scene, &Self) -> bool) {
        let deadline = Instant::now() + DEADLINE;
        loop {
            self.frame(scene, Vec::new());
            if ready(scene, self) {
                return;
            }
            assert!(Instant::now() < deadline, "phase={phase}");
            crate::idle_step::idle(&scene.context);
        }
    }

    fn settle(&mut self, scene: &mut Scene) {
        for _ in 0..SETTLE_FRAMES {
            self.frame(scene, Vec::new());
        }
    }

    fn toggle_zen(&mut self, scene: &mut Scene, zen: bool) {
        self.press(scene, ZEN);
        self.until(scene, "zen changes", |scene, _| scene.probe().zen == zen);
        self.settle(scene);
    }
}

fn left_tabs(scene: &Scene) -> (Vec<Tab>, Option<TabId>) {
    let application = scene.fixture.application.as_ref().unwrap();
    let layouts = application.services.state.layouts.read();
    let (root, _) = scene.window_tree(&layouts[&scene.project]).unwrap();
    let Some(PaneNode::Leaf { tabs, active, .. }) =
        taide_layout::service::find_leaf(root, &scene.panes[Start::Left as usize])
    else {
        panic!("the left pane is gone");
    };
    (tabs.clone(), active.clone())
}

fn shortcut_keys(json: &str) -> (String, std::collections::BTreeSet<String>) {
    let value: Value = serde_json::from_str(json).unwrap();
    let mods = value["mods"]
        .as_array()
        .unwrap()
        .iter()
        .map(|modifier| modifier.as_str().unwrap().to_owned())
        .collect();
    (value["key"].as_str().unwrap().to_lowercase(), mods)
}

#[test]
fn 실제_app_shift_cmd_n은_편집기의_활성_탭을_새_보조_창으로_옮기고_탐색기_포커스에서는_새_폴더_입력을_시작한다()
 {
    let mut scene = launch_scene(Focus::Editor, Start::Left);
    let _viewports = install_viewports(&scene.context);
    prepare(&mut scene, Focus::Editor, Start::Left, NEW_WINDOW).unwrap();
    let before = scene.probe();
    let moved = scene
        .start_leaf(&before, Start::Left)
        .and_then(|leaf| leaf.active.clone())
        .unwrap();
    press(&mut scene, NEW_WINDOW);
    assert!(
        scene.wait(|scene| {
            let application = scene.fixture.application.as_ref().unwrap();
            scene.probe().windows.iter().any(|(slot, tabs)| {
                tabs.as_slice() == std::slice::from_ref(&moved)
                    && application
                        .shell_state
                        .auxiliary_windows
                        .find(&scene.project, *slot)
                        .is_some()
            })
        }),
        "the active tab never opened in a new auxiliary window"
    );
    let after = scene.probe();
    assert_eq!(after.windows.len(), before.windows.len() + 1);
    assert!(
        !scene
            .start_leaf(&after, Start::Left)
            .unwrap()
            .tabs
            .iter()
            .any(|(id, _)| *id == moved)
    );

    let mut scene = launch_scene(Focus::Nothing, Start::Left);
    scene.settle();
    let tree = tree_focus(&scene.project);
    scene
        .context
        .memory_mut(|memory| memory.request_focus(tree));
    assert!(
        scene.wait(|scene| scene.context.memory(|memory| memory.has_focus(tree))),
        "the explorer tree never took keyboard focus"
    );
    let before = scene.probe();
    press(&mut scene, NEW_WINDOW);
    assert!(
        scene.wait(|scene| {
            let focused = scene.context.memory(|memory| memory.focused());
            focused.is_some() && focused != Some(tree)
        }),
        "the explorer never moved focus to its new-folder input"
    );
    scene.step(vec![egui::Event::Text(CREATED_FOLDER.into())]);
    scene.step(key_events(egui::Key::Enter, egui::Modifiers::NONE));
    let created = scene.first_file.parent().unwrap().join(CREATED_FOLDER);
    assert!(
        scene.wait(|_| created.is_dir()),
        "the explorer's new folder was never created"
    );
    scene.settle();
    let after = scene.probe();
    assert_eq!(after.windows, before.windows);
    assert_eq!(after.leaves, before.leaves);
}

#[test]
fn 실제_app_shift_cmd_w는_메인_창에_닫기_요청을_한번_보내_닫기_버튼과_같은_종료_흐름을_타고_cmd_w는_탭만_닫는다()
 {
    let mut scene = launch_scene(Focus::Editor, Start::Left);
    prepare(&mut scene, Focus::Editor, Start::Left, "").unwrap();
    let active = left_tabs(&scene).1.unwrap();
    press(&mut scene, "close-tab");
    assert!(
        scene.wait(|scene| !left_tabs(scene).0.iter().any(|tab| tab.id == active)),
        "the tab close key never closed the active tab"
    );
    scene.settle();
    assert!(scene.window_commands.is_empty());

    let mut scene = launch_scene(Focus::Editor, Start::Left);
    prepare(&mut scene, Focus::Editor, Start::Left, "save").unwrap();
    press(&mut scene, CLOSE_WINDOW);
    let close = (egui::ViewportId::ROOT, egui::ViewportCommand::Close);
    assert!(
        scene.wait(|scene| scene.window_commands.contains(&close)),
        "the window close key never asked the main window to close"
    );
    scene.settle();
    assert_eq!(scene.window_commands, std::slice::from_ref(&close));
    {
        let application = scene.application();
        assert!(application.closing.is_none() && !application.is_exit_ready);
    }
    let output = root_frame(
        &mut scene,
        egui::ViewportInfo {
            events: vec![egui::ViewportEvent::Close],
            ..Default::default()
        },
        Vec::new(),
    );
    assert!(
        output.viewport_output[&egui::ViewportId::ROOT]
            .commands
            .contains(&egui::ViewportCommand::CancelClose)
    );
    {
        let application = scene.application();
        assert!(application.closing.is_some() || application.is_exit_ready);
        assert!(application.editor_state.pending_tab_close.is_none());
    }
    let deadline = Instant::now() + DEADLINE;
    while scene.window_commands.len() < 2 {
        root_frame(&mut scene, egui::ViewportInfo::default(), Vec::new());
        assert!(Instant::now() < deadline, "phase=the exit finishes");
        crate::idle_step::idle(&scene.context);
    }
    assert!(scene.application().is_exit_ready);
    assert_eq!(scene.window_commands, [close.clone(), close]);
    let mirrors = taide_file::service::list_mirrors(
        &scene
            .fixture
            .application
            .as_ref()
            .unwrap()
            .services
            .state
            .paths,
        &scene.project,
    )
    .unwrap();
    assert!(
        mirrors
            .iter()
            .any(|mirror| std::path::Path::new(&mirror.path) == scene.first_file),
        "the unsaved file was not kept as a draft"
    );
}

#[test]
fn 실제_app_보조_창_포커스의_shift_cmd_w는_그_보조_창에만_닫기_요청을_보내_그_창만_닫고_메인_창은_그대로다()
 {
    let mut scene = launch_scene(Focus::AuxiliaryEditor, Start::Left);
    prepare(&mut scene, Focus::AuxiliaryEditor, Start::Left, "").unwrap();
    let viewport = scene.window_viewport();
    let returned = left_tabs(&scene).1.unwrap();
    let before = scene.probe();
    press(&mut scene, CLOSE_WINDOW);
    let close = (viewport, egui::ViewportCommand::Close);
    assert!(
        scene.wait(|scene| scene.window_commands.contains(&close)),
        "the window close key never asked the auxiliary window to close"
    );
    scene.settle();
    assert_eq!(scene.window_commands, [close]);
    assert_eq!(scene.probe().main_window, before.main_window);
    scene
        .auxiliary
        .as_ref()
        .unwrap()
        .viewports
        .borrow_mut()
        .close
        .insert(viewport);
    assert!(
        scene.wait(|scene| {
            let application = scene.fixture.application.as_ref().unwrap();
            let layouts = application.services.state.layouts.read();
            let layout = &layouts[&scene.project];
            application
                .shell_state
                .auxiliary_windows
                .find(&scene.project, AUXILIARY_SLOT)
                .is_none()
                && layout.auxiliary_windows.is_empty()
                && crate::tabs::tabs_in(&layout.root)
                    .into_iter()
                    .any(|tab| tab.id == returned)
        }),
        "the auxiliary window never closed and returned its tabs"
    );
    let application = scene.application();
    assert!(application.closing.is_none() && !application.is_exit_ready);
    assert!(
        !scene
            .window_commands
            .iter()
            .any(|(target, _)| *target == egui::ViewportId::ROOT)
    );
}

#[test]
fn 실제_app_ctrl_cmd_f는_전체_화면을_켜고_끄며_zen_전에_켠_전체_화면은_zen을_나와도_남고_zen_안에서_끈_결과는_초록_버튼과_같다()
 {
    let mut scene = launch_scene(Focus::Nothing, Start::Left);
    prepare(&mut scene, Focus::Nothing, Start::Left, "").unwrap();
    scene
        .application()
        .services
        .state
        .settings
        .write()
        .zen_fullscreen = true;
    let mut window = OsWindow::default();
    window.settle(&mut scene);
    assert!(window.requests.is_empty());
    for expected in [true, false] {
        window.press(&mut scene, FULL_SCREEN);
        window.until(&mut scene, "the key toggles full screen", |_, window| {
            window.fullscreen == expected
        });
        window.settle(&mut scene);
    }
    assert_eq!(window.requests, [true, false]);

    window.press(&mut scene, FULL_SCREEN);
    window.until(&mut scene, "full screen before zen", |_, window| {
        window.fullscreen
    });
    window.toggle_zen(&mut scene, true);
    assert!(window.fullscreen);
    let exit = window.requests.len();
    window.toggle_zen(&mut scene, false);
    assert!(
        window.requests[exit..].is_empty(),
        "zen undid a full screen it did not make: {:?}",
        window.requests
    );
    assert!(window.fullscreen);
    window.press(&mut scene, FULL_SCREEN);
    window.until(&mut scene, "full screen ends", |_, window| {
        !window.fullscreen
    });
    window.settle(&mut scene);

    let mut exits = Vec::new();
    for by_command in [true, false] {
        window.toggle_zen(&mut scene, true);
        assert!(window.fullscreen, "zen enters full screen");
        if by_command {
            window.press(&mut scene, FULL_SCREEN);
            window.until(
                &mut scene,
                "the key leaves full screen inside zen",
                |_, window| !window.fullscreen,
            );
        } else {
            window.fullscreen = false;
        }
        window.settle(&mut scene);
        let exit = window.requests.len();
        window.toggle_zen(&mut scene, false);
        exits.push((window.requests[exit..].to_vec(), window.fullscreen));
    }
    assert_eq!(exits[0], exits[1]);
    assert_eq!(exits[0], (vec![false], false));
}

#[test]
fn 실제_app은_메뉴가_받은_ctrl_cmd_f의_키_놓기만_오면_전체_화면을_다시_바꾸지_않고_메뉴_가속키는_추가한_다른_키와_겹치지_않는다()
 {
    let mut scene = launch_scene(Focus::Nothing, Start::Left);
    prepare(&mut scene, Focus::Nothing, Start::Left, "").unwrap();
    let released = default_strokes(FULL_SCREEN)
        .concat()
        .into_iter()
        .filter(|event| matches!(event, egui::Event::Key { pressed: false, .. }))
        .collect::<Vec<_>>();
    assert_eq!(released.len(), 1);
    scene.step(released);
    scene.settle();
    assert!(scene.window_commands.is_empty());

    let bar = Model::new(&scene.application().locale, &[]).bar();
    let mut standards = Vec::new();
    let mut shortcuts = Vec::new();
    let mut rows = bar
        .iter()
        .flat_map(|menu| menu.rows.iter())
        .collect::<Vec<_>>();
    while let Some(row) = rows.pop() {
        match row {
            Row::Standard(standard) => standards.push(*standard),
            Row::Item {
                shortcut: Some(shortcut),
                ..
            } => shortcuts.push(*shortcut),
            Row::Submenu { rows: nested, .. } => rows.extend(nested),
            Row::Item { .. } | Row::Separator => {}
        }
    }
    assert!(standards.contains(&Standard::Fullscreen));
    assert_eq!(shortcuts, [Shortcut::CommandQ]);
    let menu_keys = MENU_ACCELERATORS
        .iter()
        .filter(|(standard, _)| standards.contains(standard))
        .map(|(standard, json)| (Some(*standard), shortcut_keys(json)))
        .chain([(None, shortcut_keys(QUIT_ACCELERATOR))])
        .collect::<Vec<_>>();
    for addition in taide_native_ui::keymap::NATIVE_ADDITIONS {
        let owners = menu_keys
            .iter()
            .filter(|(_, keys)| *keys == shortcut_keys(addition.binding))
            .map(|(standard, _)| *standard)
            .collect::<Vec<_>>();
        let expected = if addition.id == FULL_SCREEN {
            vec![Some(Standard::Fullscreen)]
        } else {
            Vec::new()
        };
        assert_eq!(owners, expected, "{}", addition.id);
    }
}

#[test]
fn 실제_app_cmd_k_shift_enter는_활성_탭을_메뉴의_고정처럼_고정_자리로_옮기고_다시_누르면_해제하며_빈_pane에서는_아무것도_하지_않는다()
 {
    let mut scene = launch_scene(Focus::Editor, Start::Left);
    prepare(&mut scene, Focus::Editor, Start::Left, "").unwrap();
    let (tabs, _) = left_tabs(&scene);
    let ids = tabs.iter().map(|tab| tab.id.clone()).collect::<Vec<_>>();
    let last = ids.last().unwrap().clone();
    press(&mut scene, "tab-cycle-prev");
    assert!(
        scene.wait(|scene| left_tabs(scene).1.as_ref() == Some(&last)),
        "the last tab never became active"
    );
    let pinned_order = std::iter::once(last.clone())
        .chain(ids[..ids.len() - 1].iter().cloned())
        .collect::<Vec<_>>();
    let state = |scene: &Scene| {
        let (tabs, active) = left_tabs(scene);
        (
            tabs.iter().map(|tab| tab.id.clone()).collect::<Vec<_>>(),
            tabs.iter()
                .filter(|tab| tab.pinned)
                .map(|tab| tab.id.clone())
                .collect::<Vec<_>>(),
            active,
        )
    };
    press(&mut scene, TOGGLE_PIN);
    assert!(
        scene.wait(|scene| {
            state(scene) == (pinned_order.clone(), vec![last.clone()], Some(last.clone()))
        }),
        "the key never pinned the active tab into the pinned zone: {:?}",
        state(&scene)
    );
    press(&mut scene, TOGGLE_PIN);
    assert!(
        scene.wait(|scene| state(scene) == (pinned_order.clone(), Vec::new(), Some(last.clone()))),
        "the second key never unpinned the tab: {:?}",
        state(&scene)
    );
    assert!(
        scene
            .fixture
            .application
            .as_ref()
            .unwrap()
            .toasts
            .inspection()
            .is_empty()
    );

    let (mut fixture, context, project, _) = launch_single_empty_project("pin-empty");
    let application = fixture.application.as_mut().unwrap();
    for _ in 0..SETTLE_FRAMES {
        step(application, &context, Vec::new());
    }
    press_default(application, &context, TOGGLE_PIN);
    for _ in 0..SETTLE_FRAMES {
        step(application, &context, Vec::new());
    }
    assert!(
        crate::tabs::tabs_in(&application.services.state.layouts.read()[&project].root).is_empty()
    );
    assert!(application.toasts.inspection().is_empty());
}

#[test]
fn 실제_app_명령_팔레트는_창과_탭_네_명령_행에_기본_키_배지를_보인다() {
    let (mut fixture, context) = launch_without_projects("window-tab-palette");
    let application = fixture.application.as_mut().unwrap();
    for _ in 0..SETTLE_FRAMES {
        step(application, &context, Vec::new());
    }
    for (id, badge) in PALETTE_BADGES {
        application
            .commands_state
            .palette
            .open(&context, PaletteEntry::Commands);
        step_until(
            application,
            &context,
            "the palette input takes focus",
            |application| {
                application
                    .commands_state
                    .palette
                    .inspection()
                    .has_input_focus
            },
        );
        let label = crate::command_registry::registry()
            .unwrap()
            .command(id)
            .unwrap()
            .label(&application.locale);
        step(application, &context, vec![egui::Event::Text(label)]);
        step_until(
            application,
            &context,
            "the command row shows",
            |application| {
                application
                    .commands_state
                    .palette
                    .inspection()
                    .rows
                    .iter()
                    .any(|row| row.key == id)
            },
        );
        let shortcut = application
            .commands_state
            .palette
            .inspection()
            .rows
            .iter()
            .find(|row| row.key == id)
            .and_then(|row| row.shortcut.clone());
        assert_eq!(shortcut.as_deref(), Some(badge), "{id}");
        application.commands_state.palette.dismiss(&context);
        step(application, &context, Vec::new());
    }
}
