use std::cell::Cell;
use std::collections::HashMap;
use std::os::unix::fs::PermissionsExt;

use super::*;
use taide_native_ui::commands::ShellMutation;
use taide_native_ui::toast::Kind;

const NEW_UNTITLED: &str = "file.newUntitled";
const SAVE_AS: &str = "file.saveAs";
const SAVE_ALL: &str = "file.saveAll";
const COPY_FILE: &str = "copy.txt";
const NAMED_FILE: &str = "named.txt";
const OUTSIDE_FILE: &str = "outside.txt";
const CREATED_FILE: &str = "created.txt";
const LOCKED_DIRECTORY: &str = "locked";
const LOCKED_MODE: u32 = 0o555;
const UNLOCKED_MODE: u32 = 0o755;
const TRAILING_WHITESPACE: &str = "  \n";
const EDIT_PREFIX: &str = "edited-";
const EXTERNAL_TEXT: &str = "changed outside\n";
const SAVE_ALL_PROJECTS: [&str; 2] = ["alpha", "beta"];
const ALPHA_FILES: [&str; 4] = ["a.txt", "b.txt", "c.txt", "d.txt"];
const BETA_FILES: [&str; 3] = ["e.txt", "g.txt", "locked/f.txt"];

pub(super) fn focus_tree(scene: &mut Scene) -> egui::Id {
    assert!(
        scene.wait(|scene| scene.is_editor_focused(Start::Left)),
        "the editor never took keyboard focus"
    );
    let tree = egui::Id::new(("native-tree-focus", &scene.project));
    scene
        .context
        .memory_mut(|memory| memory.request_focus(tree));
    assert!(
        scene.wait(|scene| scene.context.memory(|memory| memory.has_focus(tree))),
        "the explorer tree never took keyboard focus"
    );
    tree
}

pub(super) fn launch_single_empty_project(
    name: &str,
) -> (Fixture, egui::Context, ProjectId, PathBuf) {
    let directory = std::env::temp_dir().canonicalize().unwrap().join(format!(
        "taide-native-file-commands-{name}-{}",
        ProjectId::new()
    ));
    std::fs::create_dir_all(directory.join("data")).unwrap();
    let mut fixture = Fixture {
        directory,
        application: None,
    };
    let root = fixture.directory.join(PROJECT_NAME);
    std::fs::create_dir_all(&root).unwrap();
    let state = isolated_state(fixture.directory.join("data"));
    let project = ProjectId::new();
    insert_project(&state, &project, &root, PROJECT_NAME, false);
    {
        let mut layouts = state.layouts.write();
        let layout = layouts.get_mut(&project).unwrap();
        let pane = PaneId::new();
        layout.root = leaf(&pane, Vec::new());
        layout.focused_pane = pane;
    }
    let slot = ShellSlotId::new();
    {
        let mut session = state.session.write();
        session.projects = vec![project_ref(&project, &root, PROJECT_NAME)];
        session.active_project = Some(project.clone());
        session.shell_slots = Some(ShellSlotTree::Leaf {
            slot_id: slot.clone(),
            project_id: project.clone(),
        });
        session.focused_shell_slot = Some(slot);
    }
    let context = launch(&mut fixture, state);
    (fixture, context, project, root)
}

fn focused_leaf(
    application: &NativeApplication,
    project: &ProjectId,
) -> (PaneId, Vec<Tab>, Option<TabId>) {
    let layout = application.controller.snapshot().layouts[project].clone();
    let Some(PaneNode::Leaf { id, tabs, active }) =
        taide_layout::service::find_leaf(&layout.root, &layout.focused_pane)
    else {
        panic!("the focused pane is not a leaf");
    };
    (id.clone(), tabs.clone(), active.clone())
}

fn run_palette(application: &mut NativeApplication, context: &egui::Context, command: &str) {
    application
        .commands_state
        .palette
        .open(context, PaletteEntry::Commands);
    step_until(
        application,
        context,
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
        .command(command)
        .unwrap()
        .label(&application.locale);
    step(application, context, vec![egui::Event::Text(label)]);
    step_until(
        application,
        context,
        "the command row is selected",
        |application| {
            application
                .commands_state
                .palette
                .inspection()
                .rows
                .iter()
                .any(|row| row.key == command && row.is_enabled && row.is_selected)
        },
    );
    step(
        application,
        context,
        key_events(egui::Key::Enter, egui::Modifiers::NONE),
    );
}

fn names_path(tab: &Tab, path: &std::path::Path) -> bool {
    matches!(&tab.kind, TabKind::File { path: tab_path } if std::path::Path::new(tab_path) == path)
}

impl Scene {
    fn left_leaf(&self) -> (Vec<Tab>, Option<TabId>) {
        let application = self.fixture.application.as_ref().unwrap();
        let layouts = application.services.state.layouts.read();
        let (root, _) = self.window_tree(&layouts[&self.project]).unwrap();
        let Some(PaneNode::Leaf { tabs, active, .. }) =
            taide_layout::service::find_leaf(root, &self.panes[Start::Left as usize])
        else {
            panic!("the left pane is gone");
        };
        (tabs.clone(), active.clone())
    }

    fn first_view(&self) -> taide_native_editor::view::ViewId {
        let application = self.fixture.application.as_ref().unwrap();
        let document = application.files[self.first_file.to_str().unwrap()].id;
        application
            .store
            .views()
            .for_document(document)
            .next()
            .unwrap()
            .id
    }

    fn press_id(&mut self, id: &str) {
        for stroke in default_strokes(id) {
            self.step(stroke);
        }
    }

    fn root(&self) -> PathBuf {
        self.first_file.parent().unwrap().to_owned()
    }
}

#[test]
fn 실제_app_cmd_n은_빈_pane_포커스에서_그_pane에_활성_untitled_탭을_하나_열고_팔레트_실행도_같은_pane에_하나_더_연다()
 {
    let (mut fixture, context, project, _) = launch_single_empty_project("empty-pane");
    let application = fixture.application.as_mut().unwrap();
    for _ in 0..SETTLE_FRAMES {
        step(application, &context, Vec::new());
    }
    let (pane, tabs, _) = focused_leaf(application, &project);
    assert!(tabs.is_empty(), "the project starts with an empty pane");
    let untitled_in_pane = |application: &NativeApplication| {
        let (_, tabs, active) = focused_leaf(application, &project);
        let untitled = tabs
            .iter()
            .filter(|tab| matches!(tab.kind, TabKind::Untitled { .. }))
            .map(|tab| tab.id.clone())
            .collect::<Vec<_>>();
        (untitled, active)
    };
    press_default(application, &context, NEW_UNTITLED);
    step_until(
        application,
        &context,
        "the key opens one untitled tab",
        |application| {
            let (untitled, active) = untitled_in_pane(application);
            untitled.len() == 1
                && active.as_ref() == untitled.first()
                && application.untitled.contains_key(&untitled[0])
        },
    );
    let (keyed, _) = untitled_in_pane(application);
    run_palette(application, &context, NEW_UNTITLED);
    step_until(
        application,
        &context,
        "the palette opens a second untitled tab",
        |application| {
            let (untitled, active) = untitled_in_pane(application);
            untitled.len() == 2
                && untitled[0] == keyed[0]
                && active.as_ref() == untitled.get(1)
                && application.untitled.contains_key(&untitled[1])
        },
    );
    assert_eq!(focused_leaf(application, &project).0, pane);
    assert!(application.toasts.inspection().is_empty());
}

#[test]
fn 실제_app_프로젝트가_없을_때_cmd_n은_터미널_열기와_같은_프로젝트_먼저_열기_안내만_보인다() {
    let (mut fixture, context) = launch_without_projects("new-untitled-empty");
    let application = fixture.application.as_mut().unwrap();
    for _ in 0..SETTLE_FRAMES {
        step(application, &context, Vec::new());
    }
    let notice = crate::presentation::message(&application.locale, "app.openProjectFirst", &[]);
    for id in [NEW_UNTITLED, "new-terminal"] {
        application.toasts.clear();
        press_default(application, &context, id);
        step_until(
            application,
            &context,
            "the open-project notice shows",
            |application| application.toasts.is_showing(Kind::Info, &notice),
        );
        assert_eq!(application.toasts.inspection().len(), 1, "{id}");
    }
    assert!(application.untitled.is_empty());
}

#[test]
fn 실제_app_탐색기_포커스의_cmd_n은_탐색기의_새_파일_입력을_시작하고_untitled_탭을_만들지_않는다() {
    let mut scene = launch_scene(Focus::Nothing, Start::Left);
    let tree = focus_tree(&mut scene);
    let before = scene.probe();
    scene.press_id(NEW_UNTITLED);
    assert!(
        scene.wait(|scene| {
            let focused = scene.context.memory(|memory| memory.focused());
            focused.is_some() && focused != Some(tree)
        }),
        "the explorer never moved focus to its new-file input"
    );
    scene.step(vec![egui::Event::Text(CREATED_FILE.into())]);
    scene.step(key_events(egui::Key::Enter, egui::Modifiers::NONE));
    let created = scene.root().join(CREATED_FILE);
    assert!(
        scene.wait(|_| created.is_file()),
        "the explorer's new file was never created"
    );
    let after = scene.probe();
    assert!(before.untitled.is_empty());
    assert_eq!(after.untitled, before.untitled);
    let (tabs, _) = scene.left_leaf();
    let added = tabs
        .iter()
        .filter(|tab| {
            !before
                .leaves
                .iter()
                .flat_map(|leaf| &leaf.tabs)
                .any(|(id, _)| *id == tab.id)
        })
        .collect::<Vec<_>>();
    assert!(
        added.iter().all(|tab| names_path(tab, &created)),
        "{added:?}"
    );
}

#[test]
fn 실제_app_shift_cmd_s는_취소하면_그대로이고_다른_경로를_고르면_지금_내용을_써서_같은_pane에_보통_탭으로_열며_원래_탭과_파일은_그대로_둔다()
 {
    let mut scene = launch_scene(Focus::Editor, Start::Left);
    let copy = scene.root().join(COPY_FILE);
    let application = scene.fixture.application.as_mut().unwrap();
    scene.save_requests = scripted_save_picker(application, vec![None, Some(copy.clone())]);
    prepare(&mut scene, Focus::Editor, Start::Left, "save").unwrap();
    let view = scene.first_view();
    let application = scene.application();
    application
        .services
        .state
        .settings
        .write()
        .trim_trailing_whitespace_on_save = true;
    taide_native_editor::editing::replace_selections(
        &mut application.store,
        view,
        TRAILING_WHITESPACE,
        None,
    )
    .unwrap();
    let before = scene.probe();
    let document = before.document.clone().unwrap();
    assert!(document.contains(TRAILING_WHITESPACE));
    scene.press_id(SAVE_AS);
    assert!(scene.wait(|scene| scene.probe().save_requests == 1));
    scene.settle();
    assert_eq!(
        Probe {
            save_requests: before.save_requests,
            ..scene.probe()
        },
        before,
        "cancelling the dialog changed something"
    );
    assert!(!copy.exists());
    scene.press_id(SAVE_AS);
    assert!(
        scene.wait(|scene| {
            let (tabs, active) = scene.left_leaf();
            std::fs::read_to_string(&copy).ok().as_deref() == Some(document.as_str())
                && tabs.iter().any(|tab| {
                    Some(&tab.id) == active.as_ref() && names_path(tab, &copy) && !tab.preview
                })
        }),
        "the copy never opened as the active tab of the same pane"
    );
    let after = scene.probe();
    assert_eq!(after.save_requests, 2);
    assert_eq!(after.disk, FILE_TEXT);
    assert_eq!(after.document.as_deref(), Some(document.as_str()));
    let (tabs, _) = scene.left_leaf();
    assert!(
        tabs.iter()
            .any(|tab| names_path(tab, &scene.first_file) && tab.dirty),
        "the source tab lost its unsaved mark"
    );
    let requests = scene.save_requests.lock().unwrap();
    let title = crate::presentation::message(
        &scene.fixture.application.as_ref().unwrap().locale,
        "tab.saveAsTitle",
        &[],
    );
    for request in requests.iter() {
        assert_eq!(request.directory, scene.root());
        assert_eq!(request.name, LEFT_FILES[0]);
        assert_eq!(request.title, title);
    }
}

#[test]
fn 실제_app_shift_cmd_s에서_지금_경로를_고르면_cmd_s처럼_저장해_변경_표시가_사라지고_새_탭을_열지_않는다()
 {
    let mut scene = launch_scene(Focus::Editor, Start::Left);
    let first = scene.first_file.clone();
    let application = scene.fixture.application.as_mut().unwrap();
    scene.save_requests = scripted_save_picker(application, vec![Some(first)]);
    prepare(&mut scene, Focus::Editor, Start::Left, "save").unwrap();
    let before = scene.probe();
    let document = before.document.clone().unwrap();
    scene.press_id(SAVE_AS);
    assert!(
        scene.wait(|scene| scene.probe().disk == document && !scene.is_first_file_dirty()),
        "choosing the same path never saved like cmd-s"
    );
    let after = scene.probe();
    assert_eq!(after.leaves, before.leaves);
    assert_eq!(after.save_requests, 1);
}

#[test]
fn 실제_app_untitled_탭의_shift_cmd_s는_기존_untitled_저장으로_그_탭을_고른_경로의_파일로_바꾸고_탭을_더하지_않는다()
 {
    let mut scene = launch_scene(Focus::Nothing, Start::Left);
    let named = scene.root().join(NAMED_FILE);
    let application = scene.fixture.application.as_mut().unwrap();
    scene.save_requests = scripted_save_picker(application, vec![Some(named.clone())]);
    prepare(&mut scene, Focus::Nothing, Start::Left, "").unwrap();
    scene.press_id(NEW_UNTITLED);
    assert!(scene.wait(|scene| {
        let (tabs, active) = scene.left_leaf();
        tabs.iter().any(|tab| {
            Some(&tab.id) == active.as_ref()
                && matches!(tab.kind, TabKind::Untitled { .. })
                && scene
                    .fixture
                    .application
                    .as_ref()
                    .unwrap()
                    .untitled
                    .contains_key(&tab.id)
        })
    }));
    let (tabs, _) = scene.left_leaf();
    let title = tabs
        .iter()
        .find(|tab| matches!(tab.kind, TabKind::Untitled { .. }))
        .unwrap()
        .title
        .clone();
    scene.press_id(SAVE_AS);
    assert!(
        scene.wait(|scene| {
            let (after, _) = scene.left_leaf();
            named.is_file()
                && after.len() == tabs.len()
                && !after
                    .iter()
                    .any(|tab| matches!(tab.kind, TabKind::Untitled { .. }))
                && after.iter().any(|tab| names_path(tab, &named))
        }),
        "the untitled tab never became the chosen file"
    );
    let requests = scene.save_requests.lock().unwrap();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].directory, scene.root());
    assert_eq!(requests[0].name, title);
}

#[test]
fn 실제_app_shift_cmd_s의_프로젝트_밖_경로와_쓰기_실패는_untitled_저장과_cmd_s의_쓰기와_같은_오류_toast를_내고_새_탭을_열지_않는다()
 {
    let mut scene = launch_scene(Focus::Editor, Start::Left);
    let outside = scene.fixture.directory.join(OUTSIDE_FILE);
    let locked = scene.root().join(LOCKED_DIRECTORY);
    std::fs::create_dir_all(&locked).unwrap();
    let blocked = locked.join(COPY_FILE);
    let application = scene.fixture.application.as_mut().unwrap();
    scene.save_requests = scripted_save_picker(
        application,
        vec![Some(outside.clone()), Some(blocked.clone())],
    );
    prepare(&mut scene, Focus::Editor, Start::Left, "save").unwrap();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(LOCKED_MODE)).unwrap();
    let application = scene.application();
    let state = &application.services.state;
    let outside_error =
        taide_infra::root_guard::resolve_owning_project(&state.projects.read(), &outside)
            .unwrap_err();
    let write_error =
        taide_runtime::file_actions::save_file_within_open_projects(state, &blocked, FILE_TEXT)
            .unwrap_err();
    let expected = [outside_error, write_error]
        .map(|error| crate::toast::describe_error(&application.locale, &error));
    let before = scene.probe();
    for (index, message) in expected.iter().enumerate() {
        scene.application().toasts.clear();
        scene.press_id(SAVE_AS);
        assert!(
            scene.wait(|scene| scene
                .fixture
                .application
                .as_ref()
                .unwrap()
                .toasts
                .is_showing(Kind::Error, message)),
            "case {index}: no matching error toast"
        );
        scene.settle();
        let after = scene.probe();
        assert_eq!(after.leaves, before.leaves, "case {index}");
        assert_eq!(after.document, before.document, "case {index}");
        assert_eq!(after.disk, FILE_TEXT, "case {index}");
    }
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(UNLOCKED_MODE)).unwrap();
    assert!(!outside.exists());
    assert!(!blocked.exists());
}

struct SaveAllScene {
    fixture: Fixture,
    context: egui::Context,
    projects: [ProjectId; 2],
    roots: [PathBuf; 2],
    alpha_panes: [PaneId; 2],
    tabs: HashMap<String, TabId>,
}

fn file_tab(root: &std::path::Path, name: &str) -> Tab {
    let path = root.join(name);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, FILE_TEXT).unwrap();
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

fn launch_save_all() -> SaveAllScene {
    let directory = std::env::temp_dir()
        .canonicalize()
        .unwrap()
        .join(format!("taide-native-save-all-{}", ProjectId::new()));
    std::fs::create_dir_all(directory.join("data")).unwrap();
    let mut fixture = Fixture {
        directory,
        application: None,
    };
    let state = isolated_state(fixture.directory.join("data"));
    let projects = [ProjectId::new(), ProjectId::new()];
    let slots = [ShellSlotId::new(), ShellSlotId::new()];
    let roots = SAVE_ALL_PROJECTS.map(|name| fixture.directory.join(name));
    for ((id, root), name) in projects.iter().zip(&roots).zip(SAVE_ALL_PROJECTS) {
        std::fs::create_dir_all(root).unwrap();
        insert_project(&state, id, root, name, false);
    }
    let mut tabs = HashMap::new();
    let mut make = |root: &std::path::Path, name: &str| {
        let tab = file_tab(root, name);
        tabs.insert(name.to_owned(), tab.id.clone());
        tab
    };
    let alpha = ALPHA_FILES.map(|name| make(&roots[0], name));
    let beta = BETA_FILES.map(|name| make(&roots[1], name));
    let alpha_panes = [PaneId::new(), PaneId::new()];
    {
        let mut layouts = state.layouts.write();
        let [a, b, c, d] = alpha;
        let layout = layouts.get_mut(&projects[0]).unwrap();
        layout.root = PaneNode::Split {
            id: PaneId::new(),
            dir: SplitDir::Horizontal,
            children: vec![
                leaf(&alpha_panes[0], vec![a, b]),
                leaf(&alpha_panes[1], vec![c]),
            ],
            sizes: vec![HALF, HALF],
        };
        layout.focused_pane = alpha_panes[0].clone();
        let auxiliary_pane = PaneId::new();
        layout.auxiliary_windows = vec![AuxWindowLayout {
            slot: AUXILIARY_SLOT,
            root: leaf(&auxiliary_pane, vec![d]),
            focused_pane: auxiliary_pane,
        }];
        let layout = layouts.get_mut(&projects[1]).unwrap();
        let beta_panes = [PaneId::new(), PaneId::new(), PaneId::new()];
        layout.root = PaneNode::Split {
            id: PaneId::new(),
            dir: SplitDir::Horizontal,
            children: beta_panes
                .iter()
                .zip(beta)
                .map(|(pane, tab)| leaf(pane, vec![tab]))
                .collect(),
            sizes: vec![HALF; BETA_FILES.len()],
        };
        layout.focused_pane = beta_panes[0].clone();
    }
    {
        let mut session = state.session.write();
        session.projects = projects
            .iter()
            .zip(&roots)
            .zip(SAVE_ALL_PROJECTS)
            .map(|((id, root), name)| project_ref(id, root, name))
            .collect();
        session.active_project = Some(projects[0].clone());
        session.shell_slots = Some(ShellSlotTree::Split {
            dir: SplitDir::Horizontal,
            children: projects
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
    install_viewports(&context);
    SaveAllScene {
        fixture,
        context,
        projects,
        roots,
        alpha_panes,
        tabs,
    }
}

impl SaveAllScene {
    fn application(&mut self) -> &mut NativeApplication {
        self.fixture.application.as_mut().unwrap()
    }

    fn path(&self, name: &str) -> PathBuf {
        let root = if ALPHA_FILES.contains(&name) {
            &self.roots[0]
        } else {
            &self.roots[1]
        };
        root.join(name)
    }

    fn document(&self, name: &str) -> Option<taide_native_editor::document::DocumentId> {
        let application = self.fixture.application.as_ref().unwrap();
        Some(application.files.get(self.path(name).to_str()?)?.id)
    }

    fn text(&self, name: &str) -> Option<(String, bool)> {
        let application = self.fixture.application.as_ref().unwrap();
        let snapshot = application
            .store
            .documents()
            .snapshot(self.document(name)?)
            .ok()?;
        Some((snapshot.rope.to_string(), snapshot.dirty))
    }

    fn is_tab_dirty(&self, name: &str) -> bool {
        let application = self.fixture.application.as_ref().unwrap();
        let tab = &self.tabs[name];
        application
            .services
            .state
            .layouts
            .read()
            .values()
            .flat_map(taide_layout::service::all_roots)
            .flat_map(crate::tabs::tabs_in)
            .any(|candidate| &candidate.id == tab && candidate.dirty)
    }

    fn edit(&mut self, document: taide_native_editor::document::DocumentId, text: &str) {
        let application = self.application();
        let views = application
            .store
            .views()
            .for_document(document)
            .map(|view| (view.id, view.key.tab.clone()))
            .collect::<Vec<_>>();
        taide_native_editor::editing::replace_selections(
            &mut application.store,
            views[0].0,
            text,
            None,
        )
        .unwrap();
        for (_, tab) in views {
            assert!(application.submit(HostCommand::Editor(
                crate::domains::editor::Command::SetDirty { tab, dirty: true }
            )));
        }
    }

    fn step_until(&mut self, phase: &str, ready: impl Fn(&SaveAllScene) -> bool) {
        let deadline = Instant::now() + DEADLINE;
        loop {
            let context = self.context.clone();
            step(self.application(), &context, Vec::new());
            if ready(self) {
                return;
            }
            assert!(Instant::now() < deadline, "phase={phase}");
            crate::idle_step::idle(&context);
        }
    }
}

#[test]
fn 실제_app_option_cmd_s는_두_프로젝트_두_pane_보조_창의_변경_파일_탭을_모두_저장하고_untitled와_충돌_탭과_쓰기_실패_탭만_남긴다()
 {
    const SAVED: [&str; 4] = ["a.txt", "c.txt", "d.txt", "g.txt"];
    let mut scene = launch_save_all();
    let edited = ["a.txt", "c.txt", "d.txt", "e.txt", "g.txt", "locked/f.txt"];
    scene.step_until("every edited file loads", |scene| {
        edited.iter().all(|name| scene.text(name).is_some())
    });
    for name in edited {
        let document = scene.document(name).unwrap();
        scene.edit(document, &format!("{EDIT_PREFIX}{name}"));
    }
    scene.step_until("every edit marks its tab", |scene| {
        edited.iter().all(|name| scene.is_tab_dirty(name))
    });
    let b_tab = scene.tabs["b.txt"].clone();
    scene
        .application()
        .controller
        .submit(ShellMutation::ActivateTab(b_tab))
        .unwrap();
    let project = scene.projects[0].clone();
    let pane = scene.alpha_panes[1].clone();
    assert!(scene.application().submit(HostCommand::Editor(
        crate::domains::editor::Command::NewUntitled { project, pane }
    )));
    scene.step_until("the untitled tab loads", |scene| {
        let application = scene.fixture.application.as_ref().unwrap();
        application.untitled.values().any(|document| {
            application
                .store
                .views()
                .for_document(document.id)
                .next()
                .is_some()
        })
    });
    let untitled = scene.application().untitled.values().next().unwrap().id;
    scene.edit(untitled, EDIT_PREFIX);
    let conflict = scene.path("e.txt");
    std::fs::write(&conflict, EXTERNAL_TEXT).unwrap();
    let opened = taide_file::service::open_file(&conflict, &[], false).unwrap();
    let document = scene.document("e.txt").unwrap();
    assert!(
        scene
            .application()
            .store
            .observe_file(document, &conflict, opened)
            .unwrap()
    );
    let locked = scene.roots[1].join(LOCKED_DIRECTORY);
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(LOCKED_MODE)).unwrap();
    let failure = {
        let blocked = scene.path("locked/f.txt");
        let application = scene.application();
        let error = taide_runtime::file_actions::save_file_within_open_projects(
            &application.services.state,
            &blocked,
            FILE_TEXT,
        )
        .unwrap_err();
        crate::toast::describe_error(&application.locale, &error)
    };
    let requests = scripted_save_picker(scene.application(), Vec::new());
    let expected = edited.map(|name| (name, scene.text(name).unwrap().0));
    for name in ["a.txt", "c.txt"] {
        assert!(
            scene.text(name).unwrap().1,
            "{name} is an inactive dirty tab"
        );
    }
    let context = scene.context.clone();
    press_default(scene.application(), &context, SAVE_ALL);
    let is_failure_reported = Cell::new(false);
    scene.step_until(
        "the saveable tabs are written and the failed write reports the cmd-s error",
        |scene| {
            let application = scene.fixture.application.as_ref().unwrap();
            if application.toasts.is_showing(Kind::Error, &failure) {
                is_failure_reported.set(true);
            }
            is_failure_reported.get()
                && SAVED.iter().all(|name| {
                    std::fs::read_to_string(scene.path(name)).ok()
                        == expected
                            .iter()
                            .find(|(edited, _)| edited == name)
                            .map(|(_, text)| text.clone())
                        && !scene.is_tab_dirty(name)
                })
        },
    );
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(UNLOCKED_MODE)).unwrap();
    assert_eq!(
        std::fs::read_to_string(&conflict).unwrap(),
        EXTERNAL_TEXT,
        "a tab with a disk conflict was overwritten"
    );
    for name in ["e.txt", "locked/f.txt"] {
        assert!(
            scene.text(name).unwrap().1,
            "{name} lost its unsaved change"
        );
        assert!(scene.is_tab_dirty(name), "{name} lost its unsaved mark");
    }
    assert_eq!(
        std::fs::read_to_string(scene.path("locked/f.txt")).unwrap(),
        FILE_TEXT
    );
    let application = scene.fixture.application.as_ref().unwrap();
    assert!(
        application
            .store
            .documents()
            .snapshot(untitled)
            .unwrap()
            .dirty,
        "the untitled tab was saved"
    );
    assert!(
        requests.lock().unwrap().is_empty(),
        "save all asked for a path"
    );
    assert_eq!(
        std::fs::read_to_string(scene.path("b.txt")).unwrap(),
        FILE_TEXT
    );
}
