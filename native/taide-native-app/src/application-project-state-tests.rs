use crate::application::NativeApplication;
use crate::application::inlay_hints_tests::key;
use crate::application::project_rail_tests::{Fixture, isolated_state, node_rect};
use eframe::egui;
use egui::accesskit::Role;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use taide_model::ids::ProjectId;
use taide_model::layout::{Tab, TabKind};
use taide_native_ui::commands::ShellMutation;
use taide_native_ui::presentation;
use taide_native_ui::shell::{PROJECT_RAIL_WIDTH, TAB_HEIGHT, TITLE_HEIGHT};
use taide_runtime::TaskSupervisor;

const DEADLINE: Duration = Duration::from_secs(20);
const WINDOW: egui::Vec2 = egui::vec2(1200.0, 800.0);
const COMMAND: egui::Modifiers = egui::Modifiers {
    alt: false,
    ctrl: false,
    shift: false,
    mac_cmd: true,
    command: true,
};
const RESTARTS: usize = 2;
const OPENED_PROJECTS: usize = 12;
const DISK: &str = "disk line\n";
const DRAFT: &str = "초안 줄\n두 번째 줄";
const LAST_WORDS: &str = "\n끄기 직전 줄";
const AUTO_SAVE_MS: u32 = 60_000;
const DRAFT_FILE: &str = "draft.txt";
const CLEAN_FILE: &str = "clean.txt";

struct Workspace {
    fixture: Fixture,
    context: egui::Context,
}

impl Workspace {
    fn new(name: &str) -> Self {
        let directory =
            std::env::temp_dir().join(format!("taide-native-{name}-{}", ProjectId::new()));
        std::fs::create_dir_all(directory.join("data")).unwrap();
        let directory = directory.canonicalize().unwrap();
        drop(isolated_state(directory.join("data")));
        let mut workspace = Self {
            fixture: Fixture {
                directory,
                application: None,
            },
            context: egui::Context::default(),
        };
        workspace.start();
        workspace
    }

    fn application(&mut self) -> &mut NativeApplication {
        self.fixture.application.as_mut().unwrap()
    }

    fn start(&mut self) {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .unwrap();
        let tasks = TaskSupervisor::new(runtime.handle().clone());
        let (state, warnings) = runtime
            .block_on(crate::bootstrap::restore(
                crate::bootstrap::LaunchConfig {
                    data_dir: self.fixture.directory.join("data"),
                },
                &tasks,
            ))
            .unwrap();
        assert!(warnings.is_empty(), "{warnings:?}");
        self.context = egui::Context::default();
        self.context.enable_accesskit();
        self.fixture.application = Some(
            NativeApplication::new(
                &eframe::CreationContext::_new_kittest(self.context.clone()),
                runtime,
                state,
                tasks,
                self.fixture.directory.join("bin/taide"),
                warnings,
            )
            .unwrap(),
        );
    }

    fn quit(&mut self) {
        let mut application = self.fixture.application.take().unwrap();
        eframe::App::on_exit(&mut application);
        assert_eq!(application.services.tasks.tracked_count(), 0);
    }

    fn restart(&mut self) {
        self.quit();
        self.start();
    }

    fn frame(&mut self, events: Vec<egui::Event>) -> egui::FullOutput {
        let context = self.context.clone();
        let application = self.application();
        eframe::App::logic(application, &context, &mut eframe::Frame::_new_kittest());
        let mut output = context.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, WINDOW)),
                events,
                ..Default::default()
            },
            |ui| eframe::App::ui(application, ui, &mut eframe::Frame::_new_kittest()),
        );
        output.textures_delta.clear();
        output
    }

    fn until(
        &mut self,
        phase: &str,
        ready: impl Fn(&NativeApplication, &egui::FullOutput) -> bool,
    ) -> egui::FullOutput {
        let deadline = Instant::now() + DEADLINE;
        loop {
            let output = self.frame(Vec::new());
            if ready(self.application(), &output) {
                return output;
            }
            assert!(
                Instant::now() < deadline,
                "phase={phase} texts={:?}",
                texts(&output)
            );
            crate::idle_step::idle(&self.context);
        }
    }

    fn folder(&self, name: &str, files: &[(&str, &str)]) -> PathBuf {
        let root = self.fixture.directory.join(name);
        std::fs::create_dir_all(&root).unwrap();
        for (file, text) in files {
            std::fs::write(root.join(file), text).unwrap();
        }
        root
    }

    fn open(&mut self, root: &Path) -> ProjectId {
        self.application().submit(crate::host::HostCommand::Shell(
            crate::domains::shell::Command::OpenProject(root.to_str().unwrap().into()),
        ));
        let expected = root.to_str().unwrap().to_owned();
        self.until("project opened", |application, _| {
            let snapshot = application.controller.snapshot();
            snapshot
                .focused_project()
                .and_then(|focused| snapshot.project(focused))
                .is_some_and(|project| project.root == expected)
        });
        let snapshot = self.application().controller.snapshot();
        snapshot.focused_project().unwrap().clone()
    }

    fn open_file(&mut self, project: &ProjectId, path: &Path) {
        self.application().submit(crate::host::HostCommand::Editor(
            crate::domains::editor::Command::OpenFileTab {
                project: project.clone(),
                pane: None,
                path: path.to_str().unwrap().into(),
                preview: false,
            },
        ));
        let path = path.to_str().unwrap().to_owned();
        self.until("file opened", |application, _| {
            application.files.contains_key(&path)
        });
    }

    fn message(&mut self, key: &str) -> String {
        presentation::message(&self.application().locale, key, &[])
    }

    fn settled(&mut self, label: &str, within: egui::Rect) -> egui::Pos2 {
        let previous = std::cell::Cell::new(None);
        let output = self.until(label, |_, output| {
            let current = node_rect(output, label, within);
            current.is_some() && previous.replace(current) == current
        });
        node_rect(&output, label, within).unwrap().center()
    }

    fn press(&mut self, label: &str, within: egui::Rect, button: egui::PointerButton) {
        let position = self.settled(label, within);
        self.frame(vec![egui::Event::PointerMoved(position)]);
        for pressed in [true, false] {
            self.frame(vec![egui::Event::PointerButton {
                pos: position,
                button,
                pressed,
                modifiers: egui::Modifiers::NONE,
            }]);
        }
    }

    fn click(&mut self, label: &str, within: egui::Rect) {
        self.press(label, within, egui::PointerButton::Primary);
    }

    fn close_from_menu(&mut self, project: &str) {
        self.press(project, rail(), egui::PointerButton::Secondary);
        let close = self.message("project.close");
        self.click(&close, egui::Rect::EVERYTHING);
    }
}

fn rail() -> egui::Rect {
    egui::Rect::from_min_max(
        egui::Pos2::ZERO,
        egui::pos2(PROJECT_RAIL_WIDTH, f32::INFINITY),
    )
}

fn texts(output: &egui::FullOutput) -> Vec<String> {
    output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
            _ => None,
        })
        .collect()
}

fn selected_sidebar_view(output: &egui::FullOutput, labels: &[String]) -> Option<String> {
    output
        .platform_output
        .accesskit_update
        .as_ref()?
        .nodes
        .iter()
        .filter(|(_, node)| node.role() == Role::Tab && node.is_selected() == Some(true))
        .find_map(|(_, node)| {
            node.label()
                .filter(|label| labels.iter().any(|view| view == label))
                .map(str::to_owned)
        })
}

fn tab_of(application: &NativeApplication, path: &str) -> Option<Tab> {
    application
        .controller
        .snapshot()
        .layouts
        .values()
        .flat_map(taide_layout::service::all_roots)
        .flat_map(crate::tabs::tabs_in)
        .find(|tab| matches!(&tab.kind, TabKind::File { path: open } if open == path))
        .cloned()
}

fn mirrors(application: &NativeApplication, project: &ProjectId) -> Vec<String> {
    taide_file::service::list_mirrors(&application.services.state.paths, project)
        .unwrap()
        .into_iter()
        .map(|mirror| mirror.content)
        .collect()
}

#[test]
fn 실제_app_명령_b로_접은_사이드바는_다시_켜도_접힌_채로_남고_프로젝트_레일은_보인다() {
    let mut workspace = Workspace::new("rail-restart");
    let root = workspace.folder("alpha", &[(CLEAN_FILE, DISK)]);
    let project = workspace.open(&root);
    let files = workspace.message("explorer.title");
    workspace.until("sidebar shown", |_, output| {
        node_rect(output, &files, egui::Rect::EVERYTHING).is_some()
    });
    workspace.frame(key(egui::Key::B, COMMAND));
    let is_collapsed = |application: &NativeApplication, output: &egui::FullOutput| {
        application.controller.snapshot().layouts[&project]
            .shell_view
            .sidebar_collapsed
            && node_rect(output, &files, egui::Rect::EVERYTHING).is_none()
            && node_rect(output, "alpha", rail()).is_some()
    };
    workspace.until("sidebar collapsed", is_collapsed);
    for restart in 0..RESTARTS {
        workspace.restart();
        workspace.until(&format!("restart {restart}"), is_collapsed);
    }
}

#[test]
fn 실제_app_폴더가_사라진_프로젝트의_탭은_닫히고_초안은_보이며_폴더가_돌아오면_이어서_쓴다() {
    let mut workspace = Workspace::new("gone-root");
    let root = workspace.folder("gone", &[(DRAFT_FILE, DISK), (CLEAN_FILE, DISK)]);
    let project = workspace.open(&root);
    let [draft, clean] = [DRAFT_FILE, CLEAN_FILE].map(|file| root.join(file));
    workspace.open_file(&project, &draft);
    let [draft, clean] = [draft, clean].map(|path| path.to_str().unwrap().to_owned());
    let application = workspace.application();
    let document = application.files[&draft].id;
    let view = application
        .store
        .views()
        .for_document(document)
        .next()
        .unwrap()
        .id;
    taide_native_editor::editing::replace_selections(&mut application.store, view, DRAFT, None)
        .unwrap();
    let edited = application
        .store
        .documents()
        .snapshot(document)
        .unwrap()
        .rope
        .to_string();
    workspace.open_file(&project, Path::new(&clean));
    workspace.quit();
    let moved = workspace.fixture.directory.join("moved");
    std::fs::rename(&root, &moved).unwrap();

    workspace.start();
    workspace.until("clean tab restored", |application, _| {
        tab_of(application, &clean).is_some()
    });
    let tab = tab_of(workspace.application(), &clean).unwrap().id;
    workspace.application().request_tab_close(tab);
    workspace.until("clean tab closed", |application, _| {
        tab_of(application, &clean).is_none()
    });
    let tab = tab_of(workspace.application(), &draft).unwrap().id;
    workspace
        .application()
        .controller
        .submit(ShellMutation::ActivateTab(tab.clone()))
        .unwrap();
    let banner = workspace.message("editor.sourceDeleted");
    workspace.until("draft shown", |application, output| {
        let shown = texts(output);
        shown.contains(&banner)
            && shown.iter().any(|text| text.contains("초안 줄"))
            && tab_of(application, &draft).is_some_and(|tab| tab.dirty)
    });
    assert_eq!(
        mirrors(workspace.application(), &project),
        std::slice::from_ref(&edited)
    );

    std::fs::rename(&moved, &root).unwrap();
    let reopen = workspace.message("explorer.reopenProject");
    workspace.click(&reopen, egui::Rect::EVERYTHING);
    workspace.until(
        "draft continued after the folder returned",
        |application, _| {
            application.files.get(&draft).is_some_and(|file| {
                application
                    .store
                    .documents()
                    .snapshot(file.id)
                    .is_ok_and(|document| document.dirty && document.rope == edited)
            })
        },
    );

    workspace.quit();
    std::fs::rename(&root, &moved).unwrap();
    workspace.start();
    workspace.until("draft shown again", |_, output| {
        texts(output).contains(&banner)
    });
    let tab = tab_of(workspace.application(), &draft).unwrap().id;
    workspace.application().request_tab_close(tab);
    let discard = workspace.message("tab.confirmCloseDirtyDiscard");
    workspace.click(&discard, egui::Rect::EVERYTHING);
    workspace.until("draft tab discarded", |application, _| {
        tab_of(application, &draft).is_none()
    });
    assert!(mirrors(workspace.application(), &project).is_empty());
}

#[test]
fn 실제_app_켜_둔_채_폴더가_사라져도_저장하지_않은_본문을_이어서_고치고_마지막_입력까지_초안으로_남긴다()
 {
    let mut workspace = Workspace::new("lost-root");
    let root = workspace.folder("lost", &[(DRAFT_FILE, DISK)]);
    let project = workspace.open(&root);
    let draft = root.join(DRAFT_FILE);
    workspace.open_file(&project, &draft);
    let draft = draft.to_str().unwrap().to_owned();
    let application = workspace.application();
    application
        .services
        .state
        .settings
        .write()
        .auto_save_delay_ms = AUTO_SAVE_MS;
    let document = application.files[&draft].id;
    let view = application
        .store
        .views()
        .for_document(document)
        .next()
        .unwrap()
        .id;
    let type_text = |application: &mut NativeApplication, text: &str| {
        taide_native_editor::editing::replace_selections(&mut application.store, view, text, None)
            .unwrap();
        application
            .editor_state
            .editor_menu_changes
            .insert(document, view);
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string()
    };
    type_text(application, DRAFT);
    assert!(!application.auto_save_delay(document).is_zero());

    let moved = workspace.fixture.directory.join("moved");
    std::fs::rename(&root, &moved).unwrap();
    workspace.application().queue_project_observations(&project);
    workspace.until("missing folder observed", |application, _| {
        application
            .editor_state
            .homeless_documents
            .contains(&document)
    });
    let edited = type_text(workspace.application(), DRAFT);
    workspace.until("draft kept in the app data", |application, output| {
        crate::application::inlay_hints_tests::text_contains(output, "초안 줄")
            && !application.editor_state.failed.contains_key(&draft)
            && mirrors(application, &project) == std::slice::from_ref(&edited)
    });
    assert!(workspace.application().auto_save_delay(document).is_zero());
    let edited = type_text(workspace.application(), LAST_WORDS);
    workspace.quit();

    std::fs::rename(&moved, &root).unwrap();
    assert_eq!(std::fs::read_to_string(&draft).unwrap(), DISK);
    workspace.start();
    workspace.until("draft continued after the restart", |application, _| {
        application.files.get(&draft).is_some_and(|file| {
            application
                .store
                .documents()
                .snapshot(file.id)
                .is_ok_and(|document| document.dirty && document.rope == edited)
        })
    });
}

#[test]
fn 실제_app_프로젝트를_열고_닫을_때마다_환영_화면과_추가_메뉴의_최근_항목이_갱신된다() {
    let mut workspace = Workspace::new("recent-refresh");
    let mut opened: Vec<(String, ProjectId)> = Vec::new();
    for index in 0..OPENED_PROJECTS {
        let name = format!("recent-{index:02}");
        let root = workspace.folder(&name, &[]);
        let project = workspace.open(&root);
        let expected = opened
            .iter()
            .rev()
            .take(crate::welcome::RECENT_DISPLAY_LIMIT)
            .map(|(name, _)| name.clone())
            .collect::<Vec<_>>();
        workspace.until(&format!("welcome after {name}"), |application, _| {
            application
                .shell_state
                .welcome
                .content(Some(&project), &[])
                .recent
                .is_some_and(|recent| {
                    recent.into_iter().map(|row| row.name).collect::<Vec<_>>() == expected
                })
        });
        opened.push((name, project));
    }
    let mut closed = Vec::new();
    while opened.len() > 1 {
        let (name, _) = opened.pop().unwrap();
        workspace.close_from_menu(&name);
        closed.push(name.clone());
        let limit = closed.len().min(crate::welcome::RECENT_MENU_LIMIT);
        workspace.until(
            &format!("add menu after closing {name}"),
            |application, _| {
                let rows = application
                    .shell_state
                    .welcome
                    .rail(&application.controller.snapshot().projects);
                rows.len() == limit && rows.iter().all(|row| closed.contains(&row.name))
            },
        );
    }
}

#[test]
fn 실제_app_프로젝트를_바꿔도_사이드바는_고른_보기로_남는다() {
    let mut workspace = Workspace::new("sidebar-view");
    let roots = ["alpha", "beta"].map(|name| workspace.folder(name, &[(CLEAN_FILE, DISK)]));
    for root in &roots {
        workspace.open(root);
    }
    let labels = [
        "explorer.title",
        "search.title",
        "git.title",
        "outline.title",
    ]
    .map(|key| workspace.message(key));
    let switcher = egui::Rect::from_min_size(
        egui::pos2(PROJECT_RAIL_WIDTH, TITLE_HEIGHT),
        egui::vec2(WINDOW.x, TAB_HEIGHT),
    );
    for (index, view) in labels.iter().enumerate().rev() {
        workspace.click(view, switcher);
        for name in ["alpha", "beta"] {
            workspace.click(name, rail());
            let phase = format!("{view} in {name}");
            workspace.until(&phase, |application, _| {
                let snapshot = application.controller.snapshot();
                snapshot
                    .focused_project()
                    .and_then(|project| snapshot.project(project))
                    .is_some_and(|project| project.name == name)
            });
            let output = workspace.frame(Vec::new());
            assert_eq!(
                selected_sidebar_view(&output, &labels).as_ref(),
                Some(view),
                "{phase} ({index})"
            );
        }
    }
}
