use super::*;
use crate::application::project_rail_tests::click_label;
use taide_native_ui::commands::ShellMutation;

const WRAP_WORD: &str = "wrapword";
const WRAP_WORDS: usize = 120;
const ECHOED_OPTION_Z: &str = "^[z";
const WORD_WRAP: &str = "view.toggleWordWrap";
const TOGGLE_PROBLEMS: &str = "view.toggleProblems";
const TOGGLE_PANEL: &str = "view.togglePanel";
const PROBLEM_TOGGLES: [&str; 2] = [TOGGLE_PROBLEMS, TOGGLE_PANEL];
const REBOUND_PANEL: &str = r#"[{"actionId":"view.togglePanel","key":"l","mods":["mod"]}]"#;
const UNBOUND_PANEL: &str = r#"[{"actionId":"view.togglePanel","key":"","mods":[]}]"#;
const SLOT_PROJECTS: [&str; 2] = ["alpha", "beta"];

fn flat_texts(output: &egui::FullOutput) -> Vec<String> {
    let mut pending = output
        .shapes
        .iter()
        .map(|clipped| &clipped.shape)
        .collect::<Vec<_>>();
    let mut texts = Vec::new();
    while let Some(shape) = pending.pop() {
        match shape {
            egui::Shape::Vec(shapes) => pending.extend(shapes),
            egui::Shape::Text(text) => texts.push(text.galley.text().to_owned()),
            _ => (),
        }
    }
    texts
}

fn wrapped_rows(output: &egui::FullOutput) -> usize {
    flat_texts(output)
        .iter()
        .filter(|text| text.contains(WRAP_WORD))
        .count()
}

impl Scene {
    fn paint(&mut self, events: Vec<egui::Event>) -> egui::FullOutput {
        let context = self.context.clone();
        step(self.application(), &context, events)
    }

    fn wait_painted(&mut self, phase: &str, ready: impl Fn(&Scene, &egui::FullOutput) -> bool) {
        let deadline = Instant::now() + DEADLINE;
        loop {
            let output = self.paint(Vec::new());
            if ready(self, &output) {
                return;
            }
            assert!(Instant::now() < deadline, "phase={phase}");
            crate::idle_step::idle(&self.context);
        }
    }

    fn press(&mut self, id: &str) {
        for stroke in default_strokes(id) {
            self.step(stroke);
        }
    }

    fn saved_word_wrap(&self) -> Option<bool> {
        let application = self.fixture.application.as_ref().unwrap();
        let path = application.services.state.paths.settings_file();
        let saved = std::fs::read_to_string(path).ok()?;
        serde_json::from_str::<taide_model::settings::Settings>(&saved)
            .ok()
            .map(|settings| settings.editor_word_wrap)
    }

    pub(super) fn terminal_screen(&self) -> String {
        let application = self.fixture.application.as_ref().unwrap();
        let layouts = application.services.state.layouts.read();
        let session = crate::tabs::tabs_in(&layouts[&self.project].root)
            .into_iter()
            .find_map(|tab| match &tab.kind {
                TabKind::Terminal { session_id, .. } => application
                    .terminal_agent_state
                    .terminals
                    .hub()
                    .get(session_id),
                _ => None,
            });
        session
            .and_then(|session| {
                session
                    .snapshot(|snapshot| {
                        snapshot
                            .core
                            .content()
                            .ok()
                            .map(|content| content.display_iter.map(|cell| cell.c).collect())
                    })
                    .ok()
                    .flatten()
            })
            .unwrap_or_default()
    }

    fn assert_no_later_effect(&mut self, before: &Probe) {
        self.press(SENTINEL_KEY);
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
            "a key changed state it does not own"
        );
    }
}

#[test]
fn 실제_app_편집기_포커스의_option_z는_줄바꿈_설정을_뒤집어_저장하고_열린_편집기를_다시_그리며_글자를_넣지_않고_한번_더_누르면_되돌린다()
 {
    let mut scene = launch_scene(Focus::Editor, Start::Left);
    prepare(&mut scene, Focus::Editor, Start::Left, "").unwrap();
    let line = (0..WRAP_WORDS)
        .map(|index| format!("{WRAP_WORD}{index:03}"))
        .collect::<Vec<_>>()
        .join(" ");
    scene.step(vec![egui::Event::Text(line)]);
    scene.wait_painted("one unwrapped row", |scene, output| {
        !scene.probe().word_wrap && wrapped_rows(output) == 1
    });
    let document = scene.probe().document;
    assert!(
        document
            .as_deref()
            .is_some_and(|text| text.contains(WRAP_WORD))
    );
    for wrapped in [true, false] {
        scene.press(WORD_WRAP);
        scene.wait_painted("the editor follows the toggled setting", |scene, output| {
            let rows = wrapped_rows(output);
            scene.probe().word_wrap == wrapped
                && scene.saved_word_wrap() == Some(wrapped)
                && if wrapped { rows >= 2 } else { rows == 1 }
        });
        assert_eq!(
            scene.probe().document,
            document,
            "option-z typed into the code editor"
        );
    }
}

#[test]
fn 실제_app_터미널_포커스의_option_z는_줄바꿈을_바꾸지_않고_터미널에_원래_가던_esc_z를_보낸다() {
    let mut scene = launch_scene(Focus::Terminal, Start::Left);
    prepare(&mut scene, Focus::Terminal, Start::Left, "").unwrap();
    let before = scene.probe();
    scene.press(WORD_WRAP);
    assert!(
        scene.wait(|scene| scene.terminal_screen().contains(ECHOED_OPTION_Z)),
        "the terminal never echoed option-z as ESC z: {:?}",
        scene.terminal_screen()
    );
    scene.assert_no_later_effect(&before);
}

#[test]
fn 실제_app_팔레트_입력칸의_option_z는_줄바꿈을_바꾸지_않고_입력칸에_글자를_넣는다() {
    let mut scene = launch_scene(Focus::Palette, Start::Left);
    prepare(&mut scene, Focus::Palette, Start::Left, "").unwrap();
    let before = scene.probe();
    scene.press(WORD_WRAP);
    let typed = before
        .palette
        .as_ref()
        .map(|query| format!("{query}{}", option_text("z")));
    assert!(
        scene.wait(|scene| scene.probe().palette == typed),
        "the palette input never received the option-z text"
    );
    let typed_probe = scene.probe();
    scene.assert_no_later_effect(&typed_probe);
    assert_eq!(scene.probe().word_wrap, before.word_wrap);
}

fn launch_two_slots(name: &str) -> (Fixture, egui::Context, [ShellSlotId; 2]) {
    let directory = std::env::temp_dir().canonicalize().unwrap().join(format!(
        "taide-native-view-toggle-{name}-{}",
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
    let roots = SLOT_PROJECTS.map(|project| fixture.directory.join(project));
    for ((id, root), project) in ids.iter().zip(&roots).zip(SLOT_PROJECTS) {
        std::fs::create_dir_all(root).unwrap();
        insert_project(&state, id, root, project, false);
    }
    {
        let mut session = state.session.write();
        session.projects = ids
            .iter()
            .zip(&roots)
            .zip(SLOT_PROJECTS)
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
    (fixture, context, slots)
}

fn open_panels(application: &NativeApplication, slots: &[ShellSlotId; 2]) -> [bool; 2] {
    slots
        .each_ref()
        .map(|slot| application.editor_state.problems.is_open(slot))
}

#[test]
fn 실제_app_shift_cmd_m과_cmd_j는_포커스된_slot의_문제_패널만_상태바_버튼과_같은_상태로_여닫는다() {
    let (mut fixture, context, slots) = launch_two_slots("problems");
    let application = fixture.application.as_mut().unwrap();
    for _ in 0..SETTLE_FRAMES {
        step(application, &context, Vec::new());
    }
    assert_eq!(open_panels(application, &slots), [false, false]);
    for id in PROBLEM_TOGGLES {
        press_default(application, &context, id);
        step_until(
            application,
            &context,
            "the focused slot opens",
            |application| open_panels(application, &slots) == [true, false],
        );
        press_default(application, &context, id);
        step_until(
            application,
            &context,
            "the focused slot closes",
            |application| open_panels(application, &slots) == [false, false],
        );
    }
    application
        .controller
        .submit(ShellMutation::FocusSlot(slots[1].clone()))
        .unwrap();
    step_until(
        application,
        &context,
        "the other slot is focused",
        |application| application.controller.snapshot().shell.focused.as_ref() == Some(&slots[1]),
    );
    press_default(application, &context, TOGGLE_PANEL);
    step_until(
        application,
        &context,
        "only the newly focused slot opens",
        |application| open_panels(application, &slots) == [false, true],
    );
    let label = crate::presentation::message(&application.locale, "problems.toggleAriaLabel", &[]);
    click_label(application, &context, &label, |_| egui::Rect::EVERYTHING);
    step_until(
        application,
        &context,
        "the status bar button closes what the key opened",
        |application| open_panels(application, &slots) == [false, false],
    );
    assert!(application.toasts.inspection().is_empty());
}

#[test]
fn 실제_app_프로젝트가_없으면_문제_보기와_패널_토글_키는_안내_없이_아무것도_하지_않는다() {
    let (mut fixture, context) = launch_without_projects("view-toggle-empty");
    let application = fixture.application.as_mut().unwrap();
    for _ in 0..SETTLE_FRAMES {
        step(application, &context, Vec::new());
    }
    for id in PROBLEM_TOGGLES {
        press_default(application, &context, id);
        for _ in 0..SETTLE_FRAMES {
            step(application, &context, Vec::new());
        }
    }
    assert!(
        application
            .services
            .state
            .session
            .read()
            .shell_slots
            .is_none()
    );
    assert!(application.toasts.inspection().is_empty());
    assert!(!application.commands_state.palette.is_open());
}

#[test]
fn 실제_app은_재지정한_패널_토글_키로만_문제_패널을_여닫고_해제하면_키가_없으며_초기화하면_cmd_j로_돌아온다()
 {
    let mut scene = launch_scene(Focus::Nothing, Start::Left);
    prepare(&mut scene, Focus::Nothing, Start::Left, "").unwrap();
    let rebound_key = key_events(egui::Key::L, command(false));
    scene
        .application()
        .services
        .state
        .settings
        .write()
        .keymap_overrides = Some(REBOUND_PANEL.into());
    let before = scene.probe();
    scene.press(TOGGLE_PANEL);
    scene.assert_no_later_effect(&before);
    scene.step(rebound_key.clone());
    assert!(scene.wait(|scene| scene.probe().problems != before.problems));
    let rebound = scene.probe();
    scene.press(TOGGLE_PROBLEMS);
    assert!(scene.wait(|scene| scene.probe().problems == before.problems));
    scene
        .application()
        .services
        .state
        .settings
        .write()
        .keymap_overrides = Some(UNBOUND_PANEL.into());
    let unbound = scene.probe();
    scene.press(TOGGLE_PANEL);
    scene.step(rebound_key);
    scene.assert_no_later_effect(&unbound);
    scene
        .application()
        .services
        .state
        .settings
        .write()
        .keymap_overrides = None;
    let reset = scene.probe();
    scene.press(TOGGLE_PANEL);
    assert!(scene.wait(|scene| scene.probe().problems != reset.problems));
    assert_ne!(rebound.problems, before.problems);
}

const USER_KEYS: &str = r#"[{"actionId":"view.welcome","key":"j","mods":["mod"]},{"actionId":"monaco.editor.action.deleteLines","key":"m","mods":["mod","shift"]}]"#;

impl Scene {
    fn welcome_tabs(&self) -> usize {
        let application = self.fixture.application.as_ref().unwrap();
        let layouts = application.services.state.layouts.read();
        crate::tabs::tabs_in(&layouts[&self.project].root)
            .into_iter()
            .filter(|tab| tab.kind == TabKind::Welcome)
            .count()
    }
}

#[test]
fn 실제_app은_저장된_사용자_단축키가_새_기본_키와_겹치면_사용자가_정한_줄_삭제와_welcome을_실행하고_문제_패널은_그대로_둔다()
 {
    const FIRST_LINE: &str = "kept";
    let mut scene = launch_scene(Focus::Editor, Start::Left);
    prepare(&mut scene, Focus::Editor, Start::Left, "").unwrap();
    scene
        .application()
        .services
        .state
        .settings
        .write()
        .keymap_overrides = Some(USER_KEYS.into());
    scene.step(vec![egui::Event::Text(format!("{FIRST_LINE}\nremoved "))]);
    assert!(scene.wait(|scene| {
        scene
            .probe()
            .document
            .is_some_and(|document| document.contains("removed"))
    }));
    let before = scene.probe();
    let welcome = scene.welcome_tabs();

    scene.press(TOGGLE_PROBLEMS);
    assert!(
        scene.wait(|scene| {
            scene.probe().document.is_some_and(|document| {
                document.contains(FIRST_LINE) && !document.contains("removed")
            })
        }),
        "the saved key never deleted the line: {:?}",
        scene.probe().document
    );
    assert_eq!(scene.probe().problems, before.problems);

    scene.press(TOGGLE_PANEL);
    assert!(
        scene.wait(|scene| scene.welcome_tabs() == welcome + 1),
        "the saved key never opened Welcome"
    );
    scene.settle();
    assert_eq!(scene.probe().problems, before.problems);

    scene.press(TOGGLE_PROBLEMS);
    assert!(
        scene.wait(|scene| scene.probe().problems != before.problems),
        "outside the editor the added default still toggles the panel"
    );
}
