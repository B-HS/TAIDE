use super::*;
use crate::application::inlay_hints_tests::{
    body_view, fixture_with_view_state, key, paint, quiesce_file_observations, wait,
};
use crate::application::selection_ranges_tests::run_palette;
use crate::navigation_history::{Cause, Location, SAME_FILE_LINE_DISTANCE};
use taide_native_editor::view::{Selection, SelectionSet};
use taide_native_ui::commands::ShellMutation;

const BACK: &str = "navigation.back";
const FORWARD: &str = "navigation.forward";
const CROSS_FILE_MODE: &str = "--native-locations-cross-file";
const SOURCE_LINE: u32 = 10;
const SOURCE_TEXT_LINES: usize = 12;
const DEFINITION_LINE: u32 = 2;
const TYPED_LINES: usize = 25;
const NEAR_LINES: u32 = SAME_FILE_LINE_DISTANCE;
const FAR_LINES: u32 = SAME_FILE_LINE_DISTANCE + 1;
const FIRST_LINE: u32 = 1;
const ECHOED_CONTROL_UNDERSCORE: &str = "^_";
const ALPHA_FILES: [&str; 2] = ["a.txt", "c.txt"];
const BETA_FILE: &str = "b.txt";
const TWO_PROJECTS: [&str; 2] = ["alpha", "beta"];
const CURSOR_UNDO: &str = "monaco.cursorUndo";

type Entries = Vec<(String, u32)>;

fn control_minus(shift: bool) -> Vec<egui::Event> {
    key_events(
        egui::Key::Minus,
        egui::Modifiers {
            ctrl: true,
            shift,
            ..Default::default()
        },
    )
}

fn name_of(path: &str) -> String {
    std::path::Path::new(path)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default()
        .to_owned()
}

fn entries(application: &NativeApplication, viewport: egui::ViewportId) -> Entries {
    application
        .navigation
        .get(viewport)
        .map(|history| {
            history
                .entries()
                .map(|location| (name_of(&location.path), location.line))
                .collect()
        })
        .unwrap_or_default()
}

fn recorded(application: &NativeApplication, viewport: egui::ViewportId) -> Option<(String, u32)> {
    let history = application.navigation.get(viewport)?;
    let current = history.current()?;
    (!history.is_moving_to(current)).then(|| (name_of(&current.path), current.line))
}

fn shown(
    application: &NativeApplication,
    project: &ProjectId,
    auxiliary: Option<u32>,
) -> Option<(String, u32)> {
    let layouts = application.services.state.layouts.read();
    let layout = layouts.get(project)?;
    let (root, pane) = match auxiliary {
        None => (&layout.root, &layout.focused_pane),
        Some(slot) => layout
            .auxiliary_windows
            .iter()
            .find(|window| window.slot == slot)
            .map(|window| (&window.root, &window.focused_pane))?,
    };
    let tab = taide_native_ui::snapshot::active_tab(root, pane)?;
    let TabKind::File { path } = &tab.kind else {
        return None;
    };
    let view = application.store.views().find(&ViewKey {
        window: crate::application::WINDOW_LABEL.into(),
        pane: pane.clone(),
        tab: tab.id.clone(),
    })?;
    let state = application.store.views().get(view)?;
    let snapshot = application
        .store
        .documents()
        .snapshot(state.document)
        .ok()?;
    let head = state.selection.selections[state.selection.primary].head;
    let position = taide_native_editor::lsp::byte_to_position(&snapshot, head).ok()?;
    Some((name_of(path), position.line + 1))
}

fn at(name: &str, line: u32) -> Option<(String, u32)> {
    Some((name.to_owned(), line))
}

fn listed(items: &[(&str, u32)]) -> Entries {
    items
        .iter()
        .map(|(name, line)| ((*name).to_owned(), *line))
        .collect()
}

fn visible_toasts(application: &mut NativeApplication) -> Vec<String> {
    application
        .toasts
        .main()
        .inspection()
        .into_iter()
        .filter(|toast| !toast.is_dismissed)
        .map(|toast| toast.title)
        .collect()
}

fn repeated(key: egui::Key, modifiers: egui::Modifiers, count: u32) -> Vec<egui::Event> {
    (0..count)
        .flat_map(|_| key_events(key, modifiers))
        .collect()
}

impl Scene {
    fn auxiliary_slot(&self) -> Option<u32> {
        self.auxiliary.as_ref().map(|_| AUXILIARY_SLOT)
    }

    fn shown(&self) -> Option<(String, u32)> {
        shown(
            self.fixture.application.as_ref().unwrap(),
            &self.project,
            self.auxiliary_slot(),
        )
    }

    fn recorded(&self) -> Option<(String, u32)> {
        recorded(
            self.fixture.application.as_ref().unwrap(),
            self.window_viewport(),
        )
    }

    fn entries(&self) -> Entries {
        entries(
            self.fixture.application.as_ref().unwrap(),
            self.window_viewport(),
        )
    }

    fn named_tab(&self, name: &str) -> Option<TabId> {
        let application = self.fixture.application.as_ref().unwrap();
        let layouts = application.services.state.layouts.read();
        let (root, _) = self.window_tree(&layouts[&self.project])?;
        crate::tabs::tabs_in(root)
            .into_iter()
            .find_map(|tab| match &tab.kind {
                TabKind::File { path } if name_of(path) == name => Some(tab.id.clone()),
                _ => None,
            })
    }

    fn expect_at(&mut self, phase: &str, name: &str, line: u32) {
        let expected = at(name, line);
        assert!(
            self.wait(|scene| scene.shown() == expected && scene.recorded() == expected),
            "phase={phase}; shown={:?}; recorded={:?}; entries={:?}",
            self.shown(),
            self.recorded(),
            self.entries()
        );
    }

    fn activate(&mut self, name: &str) {
        let tab = self
            .named_tab(name)
            .unwrap_or_else(|| panic!("{name} is not open"));
        self.application()
            .controller
            .submit(ShellMutation::ActivateTab(tab))
            .unwrap();
        self.expect_at(&format!("{name} is activated"), name, FIRST_LINE);
    }

    fn navigate(&mut self, id: &str, name: &str, line: u32) {
        for stroke in default_strokes(id) {
            self.step(stroke);
        }
        self.expect_at(&format!("{id} reaches {name}"), name, line);
    }

    fn location(&self, name: &str, line: u32) -> Location {
        Location {
            project: self.project.clone(),
            path: self
                .first_file
                .with_file_name(name)
                .to_str()
                .unwrap()
                .into(),
            line,
            column: FIRST_LINE,
        }
    }

    fn close_tab(&mut self, name: &str) {
        let tab = self.named_tab(name).unwrap();
        assert!(self.application().submit(HostCommand::Editor(
            crate::domains::editor::Command::CloseTab {
                tab,
                discard: false,
            }
        )));
        let closed = name.to_owned();
        assert!(
            self.wait(|scene| scene.named_tab(&closed).is_none()),
            "{name} never closed"
        );
    }

    fn assert_no_effect(&mut self, before: &Probe) {
        for stroke in default_strokes(SENTINEL_KEY) {
            self.step(stroke);
        }
        assert!(
            self.wait(|scene| scene.probe().collapsed != before.collapsed),
            "the sentinel never toggled the sidebar"
        );
        let after = self.probe();
        assert_eq!(
            Probe {
                collapsed: before.collapsed,
                ..after.clone()
            },
            *before,
            "a navigation key changed state"
        );
    }
}

#[test]
fn 실제_app_정의로_다른_파일에_간_뒤_ctrl_빼기는_떠난_파일의_10행으로_ctrl_shift_빼기는_정의_위치로_가고_오류_toast가_없다()
 {
    let text = (1..=SOURCE_TEXT_LINES)
        .map(|line| format!("line{line}"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut fixture = fixture_with_view_state(
        CROSS_FILE_MODE,
        false,
        |application, project, document| {
            application.editor_state.lsp.as_ref().is_some_and(|lsp| {
                !lsp.location_providers(
                    project,
                    &application.store.documents().snapshot(document).unwrap(),
                    taide_native_editor::symbol_locations::Kind::Definition,
                )
                .is_empty()
            })
        },
        None,
        &text,
    );
    let context = fixture.context.clone();
    let project = fixture.project.clone();
    let (source_name, peek_name) = (name_of(&fixture.path), name_of(&fixture.peek_path));
    let application = fixture.application.as_mut().unwrap();
    quiesce_file_observations(application, &context, &project);
    let source = body_view(application, &fixture.path, &fixture.tab);
    let toasts = visible_toasts(application);
    let line_start = text
        .lines()
        .take(SOURCE_LINE as usize - 1)
        .map(|line| line.len() + 1)
        .sum::<usize>();
    let current = application.store.views().get(source).unwrap().clone();
    application
        .store
        .set_view_state(
            source,
            SelectionSet {
                primary: 0,
                selections: vec![Selection {
                    anchor: line_start,
                    head: line_start,
                }],
            },
            current.scroll,
            current.folds,
        )
        .unwrap();
    paint(application, &context, Vec::new());
    let body = crate::editor_context_menu::body(&context, source).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    let main = egui::ViewportId::ROOT;
    let source_at = at(&source_name, SOURCE_LINE);
    wait(
        application,
        &context,
        "the source line is recorded",
        |application| recorded(application, main) == source_at,
    );
    paint(
        application,
        &context,
        key(egui::Key::F12, egui::Modifiers::NONE),
    );
    let definition_at = at(&peek_name, DEFINITION_LINE);
    wait(
        application,
        &context,
        "definition navigation",
        |application| {
            shown(application, &project, None) == definition_at
                && recorded(application, main) == definition_at
        },
    );
    let jumped = listed(&[(&source_name, SOURCE_LINE), (&peek_name, DEFINITION_LINE)]);
    assert_eq!(entries(application, main), jumped);
    paint(application, &context, control_minus(false));
    wait(
        application,
        &context,
        "back to the source line",
        |application| {
            shown(application, &project, None) == source_at
                && recorded(application, main) == source_at
        },
    );
    paint(application, &context, control_minus(true));
    wait(
        application,
        &context,
        "forward to the definition",
        |application| {
            shown(application, &project, None) == definition_at
                && recorded(application, main) == definition_at
        },
    );
    assert_eq!(entries(application, main), jumped);
    assert_eq!(visible_toasts(application), toasts);
}

#[test]
fn 실제_app_탭_세_개를_차례로_활성화하면_ctrl_빼기_두_번은_첫_탭이고_ctrl_shift_빼기는_둘째_탭이며_그_뒤의_새_위치는_앞으로_항목을_지운다()
 {
    let mut scene = launch_scene(Focus::Editor, Start::Left);
    prepare(&mut scene, Focus::Editor, Start::Left, "").unwrap();
    scene.expect_at("the first tab is recorded", LEFT_FILES[0], FIRST_LINE);
    scene.activate(LEFT_FILES[1]);
    scene.activate(LEFT_FILES[2]);
    assert_eq!(
        scene.entries(),
        listed(&LEFT_FILES.map(|name| (name, FIRST_LINE)))
    );
    scene.navigate(BACK, LEFT_FILES[1], FIRST_LINE);
    scene.navigate(BACK, LEFT_FILES[0], FIRST_LINE);
    scene.navigate(FORWARD, LEFT_FILES[1], FIRST_LINE);
    let bottom = scene.panes[Start::Bottom as usize].clone();
    scene
        .application()
        .controller
        .submit(ShellMutation::FocusPane(bottom))
        .unwrap();
    let bottom_at = at(BOTTOM_FILE, FIRST_LINE);
    assert!(
        scene.wait(|scene| scene.recorded() == bottom_at),
        "the bottom pane is never recorded"
    );
    let truncated = listed(&[
        (LEFT_FILES[0], FIRST_LINE),
        (LEFT_FILES[1], FIRST_LINE),
        (BOTTOM_FILE, FIRST_LINE),
    ]);
    assert_eq!(scene.entries(), truncated);
    let before = scene.probe();
    for stroke in default_strokes(FORWARD) {
        scene.step(stroke);
    }
    scene.assert_no_effect(&before);
    assert_eq!(scene.entries(), truncated);
    assert_eq!(scene.recorded(), bottom_at);
}

#[test]
fn 실제_app_같은_파일의_글자_입력은_기록하지_않고_커서_명령은_10줄_이하면_기록하지_않으며_11줄이면_기록한다()
 {
    let mut scene = launch_scene(Focus::Editor, Start::Left);
    prepare(&mut scene, Focus::Editor, Start::Left, "").unwrap();
    let name = LEFT_FILES[0];
    scene.expect_at("the first line is recorded", name, FIRST_LINE);
    let typed_line = FIRST_LINE + TYPED_LINES as u32;
    scene.step(repeated(
        egui::Key::Enter,
        egui::Modifiers::NONE,
        TYPED_LINES as u32,
    ));
    scene.expect_at("typing moves the recorded caret", name, typed_line);
    assert_eq!(scene.entries(), listed(&[(name, typed_line)]));
    scene.step(key_events(egui::Key::ArrowUp, command(false)));
    scene.expect_at("the cursor command jumps to the top", name, FIRST_LINE);
    assert_eq!(
        scene.entries(),
        listed(&[(name, typed_line), (name, FIRST_LINE)])
    );
    let near = FIRST_LINE + NEAR_LINES;
    scene.step(repeated(
        egui::Key::ArrowDown,
        egui::Modifiers::NONE,
        NEAR_LINES,
    ));
    scene.expect_at("ten lines down", name, near);
    assert_eq!(scene.entries(), listed(&[(name, typed_line), (name, near)]));
    let far = near + FAR_LINES;
    scene.step(repeated(
        egui::Key::ArrowDown,
        egui::Modifiers::NONE,
        FAR_LINES,
    ));
    scene.expect_at("eleven lines down", name, far);
    let moved = listed(&[(name, typed_line), (name, near), (name, far)]);
    assert_eq!(scene.entries(), moved);
    scene.navigate(BACK, name, near);
    assert_eq!(scene.entries(), moved);
}

#[test]
fn 실제_app_팔레트로_실행해_다음_프레임에_적용되는_커서_명령도_11줄_넘게_옮기면_사용자_이동으로_기록한다()
 {
    let mut scene = launch_scene(Focus::Editor, Start::Left);
    prepare(&mut scene, Focus::Editor, Start::Left, "").unwrap();
    let name = LEFT_FILES[0];
    scene.expect_at("the first line is recorded", name, FIRST_LINE);
    let typed_line = FIRST_LINE + TYPED_LINES as u32;
    scene.step(repeated(
        egui::Key::Enter,
        egui::Modifiers::NONE,
        TYPED_LINES as u32,
    ));
    scene.expect_at("typing moves the recorded caret", name, typed_line);
    scene.step(key_events(egui::Key::ArrowUp, command(false)));
    scene.expect_at("the cursor command jumps to the top", name, FIRST_LINE);
    let context = scene.context.clone();
    run_palette(scene.application(), &context, CURSOR_UNDO);
    scene.expect_at("the palette cursor command returns", name, typed_line);
    assert_eq!(
        scene.entries(),
        listed(&[(name, typed_line), (name, FIRST_LINE), (name, typed_line)])
    );
}

#[test]
fn 실제_app_닫은_탭의_위치로_ctrl_빼기를_누르면_그_파일을_포커스된_pane에_다시_열고_오류_toast가_없다()
 {
    let mut scene = launch_scene(Focus::Editor, Start::Left);
    prepare(&mut scene, Focus::Editor, Start::Left, "").unwrap();
    scene.expect_at("the first tab is recorded", LEFT_FILES[0], FIRST_LINE);
    scene.activate(LEFT_FILES[1]);
    scene.activate(LEFT_FILES[2]);
    scene.close_tab(LEFT_FILES[1]);
    let toasts = visible_toasts(scene.application());
    scene.navigate(BACK, LEFT_FILES[1], FIRST_LINE);
    let reopened = scene.named_tab(LEFT_FILES[1]).unwrap();
    let probe = scene.probe();
    assert!(
        scene
            .start_leaf(&probe, Start::Left)
            .is_some_and(|leaf| leaf.active.as_ref() == Some(&reopened)),
        "{probe:?}"
    );
    assert_eq!(visible_toasts(scene.application()), toasts);
    assert_eq!(
        scene.entries(),
        listed(&LEFT_FILES.map(|name| (name, FIRST_LINE)))
    );
}

#[test]
fn 실제_app_지운_파일의_위치는_ctrl_빼기에서_오류_toast_없이_이력에서_빼고_그_앞_항목으로_간다() {
    let mut scene = launch_scene(Focus::Editor, Start::Left);
    prepare(&mut scene, Focus::Editor, Start::Left, "").unwrap();
    scene.expect_at("the first tab is recorded", LEFT_FILES[0], FIRST_LINE);
    scene.activate(LEFT_FILES[1]);
    scene.activate(LEFT_FILES[2]);
    scene.close_tab(LEFT_FILES[1]);
    std::fs::remove_file(scene.first_file.with_file_name(LEFT_FILES[1])).unwrap();
    let toasts = visible_toasts(scene.application());
    scene.navigate(BACK, LEFT_FILES[0], FIRST_LINE);
    assert!(scene.named_tab(LEFT_FILES[1]).is_none());
    assert_eq!(visible_toasts(scene.application()), toasts);
    assert_eq!(
        scene.entries(),
        listed(&[(LEFT_FILES[0], FIRST_LINE), (LEFT_FILES[2], FIRST_LINE)])
    );
}

#[test]
fn 실제_app_보조_창의_이력은_main_창과_따로이고_보조_창의_ctrl_빼기는_그_창만_움직인다() {
    let mut scene = launch_scene(Focus::AuxiliaryEditor, Start::Left);
    prepare(&mut scene, Focus::AuxiliaryEditor, Start::Left, "").unwrap();
    scene.expect_at("the auxiliary tab is recorded", LEFT_FILES[0], FIRST_LINE);
    let main_at = at(MAIN_WINDOW_FILE, FIRST_LINE);
    assert!(
        scene.wait(|scene| recorded(
            scene.fixture.application.as_ref().unwrap(),
            egui::ViewportId::ROOT
        ) == main_at),
        "the main window is never recorded"
    );
    scene.activate(LEFT_FILES[1]);
    assert_eq!(
        scene.entries(),
        listed(&[(LEFT_FILES[0], FIRST_LINE), (LEFT_FILES[1], FIRST_LINE)])
    );
    let main_entries = listed(&[(MAIN_WINDOW_FILE, FIRST_LINE)]);
    let main_before = scene.probe().main_window;
    scene.navigate(BACK, LEFT_FILES[0], FIRST_LINE);
    let application = scene.fixture.application.as_ref().unwrap();
    assert_eq!(entries(application, egui::ViewportId::ROOT), main_entries);
    assert_eq!(recorded(application, egui::ViewportId::ROOT), main_at);
    assert_eq!(scene.probe().main_window, main_before);
}

#[test]
fn 실제_app_터미널_포커스의_ctrl_빼기와_ctrl_shift_빼기는_이력을_움직이지_않고_터미널로_간다() {
    let mut scene = launch_scene(Focus::Terminal, Start::Left);
    prepare(&mut scene, Focus::Terminal, Start::Left, "").unwrap();
    let now = Instant::now();
    let seeded = [LEFT_FILES[0], LEFT_FILES[1]].map(|name| scene.location(name, FIRST_LINE));
    let history = scene
        .application()
        .navigation
        .history(egui::ViewportId::ROOT);
    for location in seeded {
        history.record(location, Cause::Settle, now);
    }
    let seeded_entries = listed(&[(LEFT_FILES[0], FIRST_LINE), (LEFT_FILES[1], FIRST_LINE)]);
    assert_eq!(scene.entries(), seeded_entries);
    let before = scene.probe();
    scene.step(control_minus(false));
    scene.step(control_minus(true));
    assert!(
        scene.wait(|scene| scene.terminal_screen().contains(ECHOED_CONTROL_UNDERSCORE)),
        "the terminal never echoed control-shift-minus: {:?}",
        scene.terminal_screen()
    );
    scene.assert_no_effect(&before);
    assert_eq!(scene.entries(), seeded_entries);
    assert_eq!(scene.recorded(), at(LEFT_FILES[1], FIRST_LINE));
}

#[test]
fn 실제_app_이력이_비었거나_한_항목뿐이면_ctrl_빼기와_ctrl_shift_빼기는_아무것도_바꾸지_않고_안내도_없다()
 {
    let (mut fixture, context) = launch_without_projects("navigation-empty");
    let application = fixture.application.as_mut().unwrap();
    for _ in 0..SETTLE_FRAMES {
        step(application, &context, Vec::new());
    }
    for id in [BACK, FORWARD] {
        press_default(application, &context, id);
    }
    for _ in 0..SETTLE_FRAMES {
        step(application, &context, Vec::new());
    }
    assert!(application.toasts.inspection().is_empty());
    assert!(entries(application, egui::ViewportId::ROOT).is_empty());
    let mut scene = launch_scene(Focus::Editor, Start::Left);
    prepare(&mut scene, Focus::Editor, Start::Left, "").unwrap();
    scene.expect_at("the only tab is recorded", LEFT_FILES[0], FIRST_LINE);
    let before = scene.probe();
    let toasts = visible_toasts(scene.application());
    for id in [BACK, FORWARD] {
        for stroke in default_strokes(id) {
            scene.step(stroke);
        }
    }
    scene.assert_no_effect(&before);
    assert_eq!(scene.entries(), listed(&[(LEFT_FILES[0], FIRST_LINE)]));
    assert_eq!(visible_toasts(scene.application()), toasts);
}

fn launch_two_projects() -> (Fixture, egui::Context, [ProjectId; 2], [ShellSlotId; 2]) {
    let directory = std::env::temp_dir().canonicalize().unwrap().join(format!(
        "taide-native-navigation-two-projects-{}",
        ProjectId::new()
    ));
    std::fs::create_dir_all(directory.join("data")).unwrap();
    let mut fixture = Fixture {
        directory,
        application: None,
    };
    let state = isolated_state(fixture.directory.join("data"));
    let ids = [ProjectId::new(), ProjectId::new()];
    let slots = [ShellSlotId::new(), ShellSlotId::new()];
    let roots = TWO_PROJECTS.map(|project| fixture.directory.join(project));
    let files: [&[&str]; 2] = [&ALPHA_FILES, &[BETA_FILE]];
    for (((id, root), project), names) in ids.iter().zip(&roots).zip(TWO_PROJECTS).zip(files) {
        std::fs::create_dir_all(root).unwrap();
        insert_project(&state, id, root, project, false);
        let pane = PaneId::new();
        let mut layouts = state.layouts.write();
        let layout = layouts.get_mut(id).unwrap();
        layout.root = leaf(&pane, names.iter().map(|name| tab(root, name)).collect());
        layout.focused_pane = pane;
    }
    {
        let mut session = state.session.write();
        session.projects = ids
            .iter()
            .zip(&roots)
            .zip(TWO_PROJECTS)
            .map(|((id, root), project)| project_ref(id, root, project))
            .collect();
        session.active_project = Some(ids[0].clone());
        session.shell_slots = Some(ShellSlotTree::Split {
            dir: SplitDir::Horizontal,
            children: ids
                .iter()
                .zip(&slots)
                .map(|(id, slot)| ShellSlotTree::Leaf {
                    slot_id: slot.clone(),
                    project_id: id.clone(),
                })
                .collect(),
            sizes: vec![HALF, HALF],
        });
        session.focused_shell_slot = Some(slots[0].clone());
    }
    let context = launch(&mut fixture, state);
    (fixture, context, ids, slots)
}

#[test]
fn 실제_app_닫은_프로젝트의_위치는_ctrl_빼기에서_오류_toast_없이_건너뛰고_그_앞_항목으로_간다() {
    let (mut fixture, context, ids, slots) = launch_two_projects();
    let application = fixture.application.as_mut().unwrap();
    let main = egui::ViewportId::ROOT;
    let [alpha, beta] = ids;
    let alpha_first = at(ALPHA_FILES[0], FIRST_LINE);
    step_until(application, &context, "alpha is recorded", |application| {
        recorded(application, main) == alpha_first
    });
    application
        .controller
        .submit(ShellMutation::FocusSlot(slots[1].clone()))
        .unwrap();
    let beta_at = at(BETA_FILE, FIRST_LINE);
    step_until(application, &context, "beta is recorded", |application| {
        recorded(application, main) == beta_at
    });
    let second = {
        let layouts = application.services.state.layouts.read();
        crate::tabs::tabs_in(&layouts[&alpha].root)
            .into_iter()
            .find(|tab| matches!(&tab.kind, TabKind::File { path } if name_of(path) == ALPHA_FILES[1]))
            .unwrap()
            .id
            .clone()
    };
    application
        .controller
        .submit(ShellMutation::ActivateTab(second))
        .unwrap();
    application
        .controller
        .submit(ShellMutation::FocusSlot(slots[0].clone()))
        .unwrap();
    let alpha_second = at(ALPHA_FILES[1], FIRST_LINE);
    step_until(
        application,
        &context,
        "alpha's second file is recorded",
        |application| recorded(application, main) == alpha_second,
    );
    assert_eq!(
        entries(application, main),
        listed(&[
            (ALPHA_FILES[0], FIRST_LINE),
            (BETA_FILE, FIRST_LINE),
            (ALPHA_FILES[1], FIRST_LINE)
        ])
    );
    application.close_project(beta.clone());
    step_until(application, &context, "beta closes", |application| {
        !application
            .services
            .state
            .projects
            .read()
            .contains_key(&beta)
    });
    let toasts = visible_toasts(application);
    press_default(application, &context, BACK);
    step_until(application, &context, "back skips beta", |application| {
        recorded(application, main) == alpha_first
            && shown(application, &alpha, None) == alpha_first
    });
    assert_eq!(
        entries(application, main),
        listed(&[(ALPHA_FILES[0], FIRST_LINE), (ALPHA_FILES[1], FIRST_LINE)])
    );
    assert_eq!(visible_toasts(application), toasts);
}
