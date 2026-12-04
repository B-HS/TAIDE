use super::*;
use crate::application::domains::{commands, explorer_search, git, shell};
use crate::application::project_rail_tests::{
    self, insert_project, isolated_state, launch, project_ref, step,
};
use crate::git_cache::Request;
use crate::host::HostCommand;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use taide_infra::perf::{self, SpanSlot};
use taide_model::ids::ShellSlotId;
use taide_model::project::ShellSlotTree;
use taide_native_ui::toast::Kind;

const DEADLINE: Duration = Duration::from_secs(10);
const SETTLE_FRAMES: usize = 3;
const OFF_SETTLE: Duration = Duration::from_millis(250);
const POLL: Duration = Duration::from_millis(2);
const OFF_FILE: &str = "off.txt";
const OPENED_FILE_PREFIX: &str = "opened-";
const TEXT: &str = "body\n";
const SUBDIRECTORY: &str = "src";
const SECOND_PROJECT: &str = "beta";
const GIT_INIT_ARGUMENTS: [&str; 2] = ["init", "-q"];
const MEASUREMENT_ATTEMPTS: usize = 7;

static MEASUREMENT_LOCK: Mutex<()> = Mutex::new(());

struct Scene {
    fixture: project_rail_tests::Fixture,
    context: egui::Context,
    project: ProjectId,
    root: PathBuf,
}

impl Scene {
    fn new(name: &str, is_git_repository: bool) -> Self {
        crate::perf_latency::global();
        let mut fixture = project_rail_tests::Fixture {
            directory: std::env::temp_dir().join(format!(
                "taide-native-perf-local-{name}-{}",
                ProjectId::new()
            )),
            application: None,
        };
        let data = fixture.directory.join("data");
        let root = fixture.directory.join("alpha");
        std::fs::create_dir_all(&data).unwrap();
        std::fs::create_dir_all(root.join(SUBDIRECTORY)).unwrap();
        std::fs::write(root.join(OFF_FILE), TEXT).unwrap();
        std::fs::create_dir_all(fixture.directory.join(SECOND_PROJECT)).unwrap();
        if is_git_repository {
            let status = std::process::Command::new("git")
                .args(GIT_INIT_ARGUMENTS)
                .current_dir(&root)
                .status()
                .unwrap();
            assert!(status.success());
        }
        let root = root.canonicalize().unwrap();
        let state = isolated_state(data);
        let project = ProjectId::new();
        insert_project(&state, &project, &root, "alpha", false);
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
        let mut scene = Self {
            fixture,
            context,
            project,
            root,
        };
        scene.paint(SETTLE_FRAMES);
        scene
    }

    fn application(&mut self) -> &mut NativeApplication {
        self.fixture.application.as_mut().unwrap()
    }

    fn paint(&mut self, frames: usize) {
        let context = self.context.clone();
        for _ in 0..frames {
            let _ = step(self.application(), &context, Vec::new());
        }
    }
}

fn lock() -> std::sync::MutexGuard<'static, ()> {
    MEASUREMENT_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn count(slot: SpanSlot) -> u64 {
    perf::global().span_sample(slot).count
}

fn recorded(slot: SpanSlot) -> bool {
    count(slot) >= 1
}

fn total(slots: &[SpanSlot]) -> u64 {
    slots.iter().map(|slot| count(*slot)).sum()
}

fn failures(application: &NativeApplication) -> Vec<String> {
    application
        .failure_log
        .logged
        .iter()
        .cloned()
        .chain(
            application
                .toasts
                .inspection()
                .into_iter()
                .filter(|toast| toast.kind == Kind::Error)
                .map(|toast| toast.title),
        )
        .collect()
}

fn settled() -> bool {
    std::thread::sleep(OFF_SETTLE);
    true
}

fn wait(phase: &str, mut ready: impl FnMut() -> bool) {
    let deadline = Instant::now() + DEADLINE;
    while !ready() {
        assert!(Instant::now() < deadline, "phase={phase}");
        std::thread::sleep(POLL);
    }
}

fn settle(
    scene: &mut Scene,
    phase: &str,
    submit: impl FnOnce(&mut NativeApplication),
    ready: impl Fn(&NativeApplication) -> bool,
) {
    submit(scene.application());
    let deadline = Instant::now() + DEADLINE;
    loop {
        let context = scene.context.clone();
        let application = scene.application();
        let is_ready = ready(application);
        let _ = step(application, &context, Vec::new());
        if is_ready {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "phase={phase}, failures={:?}",
            failures(application)
        );
        std::thread::sleep(POLL);
    }
}

fn measure_disabled(
    slots: &[SpanSlot],
    mut action: impl FnMut(),
    ready: impl FnMut() -> bool,
) -> u64 {
    let _lock = lock();
    perf::global().set_enabled(false);
    perf::global().reset();
    action();
    wait("gate off", ready);
    total(slots)
}

fn measure_alone(slot: SpanSlot, mut action: impl FnMut()) -> u64 {
    let _lock = lock();
    for _ in 1..=MEASUREMENT_ATTEMPTS {
        perf::global().set_enabled(true);
        perf::global().reset();
        action();
        wait("gate on", || recorded(slot));
        let measured = count(slot);
        perf::global().set_enabled(false);
        if measured <= 1 {
            return measured;
        }
    }
    count(slot)
}

fn measure_disabled_painted(
    slots: &[SpanSlot],
    scene: &mut Scene,
    phase: &str,
    submit: impl Fn(&mut NativeApplication),
    ready: impl Fn(&NativeApplication) -> bool,
) -> u64 {
    let _lock = lock();
    perf::global().set_enabled(false);
    perf::global().reset();
    settle(scene, phase, &submit, &ready);
    scene.paint(SETTLE_FRAMES);
    total(slots)
}

fn measure_painted(
    slot: SpanSlot,
    scene: &mut Scene,
    submit: impl Fn(&mut NativeApplication, usize),
) -> u64 {
    let _lock = lock();
    for attempt in 1..=MEASUREMENT_ATTEMPTS {
        perf::global().set_enabled(true);
        perf::global().reset();
        settle(
            scene,
            "gate on",
            |application| submit(application, attempt),
            |_| recorded(slot),
        );
        scene.paint(SETTLE_FRAMES);
        let measured = count(slot);
        perf::global().set_enabled(false);
        if measured <= 1 {
            return measured;
        }
    }
    count(slot)
}

#[test]
fn 실제_app의_로컬_파일_열기는_file_open_슬롯을_게이트_on에서만_1_늘린다() {
    let mut scene = Scene::new("file-open", false);
    let project = scene.project.clone();
    let root = scene.root.clone();
    let off_path = root.join(OFF_FILE);
    let off_path = off_path.to_str().unwrap().to_owned();
    let is_loaded = |application: &NativeApplication| application.files.contains_key(&off_path);
    assert_eq!(
        measure_disabled_painted(
            &[SpanSlot::FileOpen],
            &mut scene,
            "file open off",
            |application| {
                assert!(application.submit(HostCommand::Commands(
                    commands::Command::OpenPaletteFile {
                        project: project.clone(),
                        pane: None,
                        path: off_path.clone(),
                    }
                )));
            },
            is_loaded,
        ),
        0
    );
    assert_eq!(
        measure_painted(SpanSlot::FileOpen, &mut scene, |application, attempt| {
            let name = format!("{OPENED_FILE_PREFIX}{attempt}.txt");
            std::fs::write(root.join(&name), TEXT).unwrap();
            let path = root.join(name);
            let path = path.to_str().unwrap().to_owned();
            assert!(application.submit(HostCommand::Commands(
                commands::Command::OpenPaletteFile {
                    project: project.clone(),
                    pane: None,
                    path,
                }
            )));
        }),
        1
    );
}

#[test]
fn 실제_app의_로컬_프로젝트_열기는_project_open_슬롯을_게이트_on에서만_1_늘린다() {
    let mut scene = Scene::new("project-open", false);
    let beta = scene
        .fixture
        .directory
        .join(SECOND_PROJECT)
        .canonicalize()
        .unwrap();
    let path = beta.to_str().unwrap().to_owned();
    let is_open = |application: &NativeApplication| {
        application
            .services
            .state
            .projects
            .read()
            .values()
            .any(|project| project.root == path)
    };
    assert_eq!(
        measure_disabled_painted(
            &[SpanSlot::ProjectOpen],
            &mut scene,
            "project open off",
            |application| {
                assert!(
                    application.submit(HostCommand::Shell(shell::Command::OpenProject(
                        path.clone()
                    )))
                );
            },
            is_open,
        ),
        0
    );
    assert_eq!(
        measure_painted(SpanSlot::ProjectOpen, &mut scene, |application, _| {
            assert!(
                application.submit(HostCommand::Shell(shell::Command::OpenProject(
                    path.clone()
                )))
            );
        }),
        1
    );
}

#[test]
fn 게이트가_꺼진_메인_창_기록은_아무것도_세지_않는다() {
    let _lock = lock();
    perf::global().set_enabled(false);
    perf::global().reset();
    crate::window_state::record_main_window_created();
    assert_eq!(count(SpanSlot::SetupMainWindow), 0);
}

#[test]
fn 실제_app의_로컬_트리_펼치기는_tree_toggle_슬롯을_게이트_on에서만_1_늘린다() {
    let mut scene = Scene::new("tree-toggle", false);
    let path = scene.root.join(SUBDIRECTORY);
    let path = path.to_str().unwrap().to_owned();
    let project = scene.project.clone();
    let application = scene.application();
    let mut toggle = || {
        assert!(application.submit(HostCommand::ExplorerSearch(
            explorer_search::Command::TreeToggle {
                project: project.clone(),
                path: path.clone(),
            }
        )));
    };
    assert_eq!(
        measure_disabled(&[SpanSlot::TreeToggle], &mut toggle, settled),
        0
    );
    assert_eq!(measure_alone(SpanSlot::TreeToggle, &mut toggle), 1);
}

#[test]
fn 실제_app의_로컬_git_status는_git_status_슬롯을_게이트_on에서만_1_늘린다() {
    let mut scene = Scene::new("git-status", true);
    let project = scene.project.clone();
    let application = scene.application();
    let mut read = || {
        assert!(
            application.submit(HostCommand::Git(git::Command::Read(Request {
                project: project.clone(),
                key: crate::git_cache::Key::Status,
                generation: 0,
            })))
        );
    };
    assert_eq!(
        measure_disabled(&[SpanSlot::GitStatus], &mut read, settled),
        0
    );
    assert_eq!(measure_alone(SpanSlot::GitStatus, &mut read), 1);
}

#[test]
fn 실제_app의_로컬_검색은_search_list_files_슬롯을_게이트_on에서만_1_늘린다() {
    let mut scene = Scene::new("search-list-files", false);
    let project = scene.project.clone();
    let application = scene.application();
    let mut list =
        || {
            assert!(application.submit(HostCommand::Commands(
                commands::Command::ListProjectFiles(project.clone()),
            )));
        };
    assert_eq!(
        measure_disabled(&[SpanSlot::SearchListFiles], &mut list, settled),
        0
    );
    assert_eq!(measure_alone(SpanSlot::SearchListFiles, &mut list), 1);
}
