use super::*;
use crate::application::domains::{commands, explorer_search, shell};
use crate::application::project_rail_tests::{
    self, insert_project, isolated_state, launch, project_ref, step,
};
use crate::git_cache::Key;
use crate::host::HostCommand;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use taide_infra::perf::{self, SpanSlot};
use taide_model::app_event::AppEvent;
use taide_model::ids::ShellSlotId;
use taide_model::project::ShellSlotTree;
use taide_model::tree::TreeEntryKind;
use taide_native_ui::toast::Kind;

const DEADLINE: Duration = Duration::from_secs(10);
const SETTLE_FRAMES: usize = 3;
const POLL: Duration = Duration::from_millis(2);
const OFF_FILE: &str = "off.txt";
const ON_FILE: &str = "on.txt";
const CREATED_FILE: &str = "created.txt";
const TEXT: &str = "body\n";
const OFF_DIRECTORY: &str = "src";
const ON_DIRECTORY: &str = "lib";
const OFF_PROJECT: &str = "beta";
const ON_PROJECT: &str = "gamma";
const GIT_INIT_ARGUMENTS: [&str; 2] = ["init", "-q"];
const CHILD_ENV: &str = "TAIDE_NATIVE_PERF_LOCAL_CHILD";
const CHILD_ARGUMENTS: [&str; 2] = ["--exact", "--test-threads=1"];
const CHILD_PASSED: &str = "1 passed";
const GATE_PHASES: [(bool, u64); 2] = [(false, 0), (true, 1)];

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
        for directory in [OFF_DIRECTORY, ON_DIRECTORY] {
            std::fs::create_dir_all(root.join(directory)).unwrap();
            std::fs::write(root.join(directory).join(OFF_FILE), TEXT).unwrap();
        }
        for file in [OFF_FILE, ON_FILE] {
            std::fs::write(root.join(file), TEXT).unwrap();
        }
        for project in [OFF_PROJECT, ON_PROJECT] {
            std::fs::create_dir_all(fixture.directory.join(project)).unwrap();
        }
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

    fn path(&self, relative: &str) -> String {
        self.root.join(relative).to_str().unwrap().to_owned()
    }

    fn paint(&mut self, frames: usize) {
        let context = self.context.clone();
        for _ in 0..frames {
            let _ = step(self.application(), &context, Vec::new());
        }
    }

    fn settle(
        &mut self,
        phase: &str,
        submit: impl FnOnce(&mut NativeApplication),
        done: impl Fn(&NativeApplication) -> bool,
    ) {
        submit(self.application());
        let deadline = Instant::now() + DEADLINE;
        loop {
            let context = self.context.clone();
            let application = self.application();
            let _ = step(application, &context, Vec::new());
            if done(application) {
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

    fn measure(
        &mut self,
        (is_enabled, slot): (bool, SpanSlot),
        submit: impl FnOnce(&mut NativeApplication),
        done: impl Fn(&NativeApplication) -> bool,
    ) -> u64 {
        perf::global().set_enabled(is_enabled);
        perf::global().reset();
        self.settle(&format!("gate={is_enabled}"), submit, done);
        let at_done = count(slot);
        self.paint(SETTLE_FRAMES);
        perf::global().set_enabled(false);
        assert_eq!(
            count(slot),
            at_done,
            "gate={is_enabled}: 완료 신호 뒤에 구간이 기록됨"
        );
        at_done
    }
}

fn runs_in_child(test: &str) -> bool {
    if std::env::var_os(CHILD_ENV).is_some() {
        return false;
    }
    let module = module_path!()
        .split_once("::")
        .map_or(module_path!(), |(_, path)| path);
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .arg(format!("{module}::{test}"))
        .args(CHILD_ARGUMENTS)
        .env(CHILD_ENV, "1")
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && stdout.contains(CHILD_PASSED),
        "child={test}\nstdout={stdout}\nstderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    true
}

fn count(slot: SpanSlot) -> u64 {
    perf::global().span_sample(slot).count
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

fn submit(command: HostCommand) -> impl FnOnce(&mut NativeApplication) {
    move |application| assert!(application.submit(command))
}

fn toggle(project: &ProjectId, path: &str) -> impl FnOnce(&mut NativeApplication) {
    submit(HostCommand::ExplorerSearch(
        explorer_search::Command::TreeToggle {
            project: project.clone(),
            path: path.to_owned(),
        },
    ))
}

fn is_expanded(project: &ProjectId, path: &str) -> impl Fn(&NativeApplication) -> bool {
    let project = project.clone();
    let path = path.to_owned();
    move |application| {
        application
            .explorer_search_state
            .trees
            .get(&project)
            .is_some_and(|page| page.rows.iter().any(|row| row.path == path && row.expanded))
    }
}

fn open_project_then_toggle(
    root: &str,
    project: &ProjectId,
    path: &str,
) -> impl FnOnce(&mut NativeApplication) {
    let open = submit(HostCommand::Shell(shell::Command::OpenProject(
        root.to_owned(),
    )));
    let toggle = toggle(project, path);
    move |application| {
        open(application);
        toggle(application);
    }
}

fn is_opened_and_expanded(
    root: &str,
    project: &ProjectId,
    path: &str,
) -> impl Fn(&NativeApplication) -> bool {
    let root = root.to_owned();
    let is_toggled = is_expanded(project, path);
    move |application| {
        application
            .services
            .state
            .projects
            .read()
            .values()
            .any(|project| project.root == root)
            && is_toggled(application)
    }
}

fn observe_status(project: &ProjectId) -> impl FnOnce(&mut NativeApplication) {
    let project = project.clone();
    move |application| {
        application
            .git_state
            .cache
            .observe(&project, Key::Status, Instant::now())
    }
}

fn refetch_status(project: &ProjectId) -> impl FnOnce(&mut NativeApplication) {
    let project = project.clone();
    move |application| {
        let cache = &mut application.git_state.cache;
        cache.refetch(&project, &Key::Status);
        cache.observe(&project, Key::Status, Instant::now());
    }
}

fn is_status_fetched_after(
    project: &ProjectId,
    before: Option<Instant>,
) -> impl Fn(&NativeApplication) -> bool {
    let project = project.clone();
    move |application| {
        application
            .git_state
            .cache
            .fetched_at(&project, &Key::Status)
            .is_some_and(|fetched| before.is_none_or(|before| fetched > before))
    }
}

fn status_fetched_at(application: &NativeApplication, project: &ProjectId) -> Option<Instant> {
    application
        .git_state
        .cache
        .fetched_at(project, &Key::Status)
}

fn request_file_index(project: &ProjectId) -> impl FnOnce(&mut NativeApplication) {
    let project = project.clone();
    move |application| {
        let indexes = &mut application.commands_state.palette_files;
        indexes.invalidate(&project);
        let stale = indexes.observe(Some(&project), true, Instant::now());
        assert_eq!(stale.as_ref(), Some(&project));
        assert!(
            application.submit(HostCommand::Commands(commands::Command::ListProjectFiles(
                project
            ),))
        );
    }
}

fn file_index_revision(application: &NativeApplication, project: &ProjectId) -> u64 {
    application
        .commands_state
        .palette_files
        .view(Some(project), None)
        .revision
}

fn is_file_index_after(project: &ProjectId, before: u64) -> impl Fn(&NativeApplication) -> bool {
    let project = project.clone();
    move |application| file_index_revision(application, &project) > before
}

#[test]
fn 실제_app의_로컬_파일_열기는_file_open_슬롯을_게이트_on에서만_1_늘린다() {
    if runs_in_child("실제_app의_로컬_파일_열기는_file_open_슬롯을_게이트_on에서만_1_늘린다")
    {
        return;
    }
    let mut scene = Scene::new("file-open", false);
    let project = scene.project.clone();
    for ((is_enabled, expected), file) in GATE_PHASES.into_iter().zip([OFF_FILE, ON_FILE]) {
        let path = scene.path(file);
        let loaded = path.clone();
        let measured = scene.measure(
            (is_enabled, SpanSlot::FileOpen),
            submit(HostCommand::Commands(commands::Command::OpenPaletteFile {
                project: project.clone(),
                pane: None,
                path,
            })),
            move |application| application.files.contains_key(&loaded),
        );
        assert_eq!(measured, expected, "gate={is_enabled}");
    }
}

#[test]
fn 실제_app의_로컬_프로젝트_열기는_project_open_슬롯을_게이트_on에서만_1_늘린다() {
    if runs_in_child("실제_app의_로컬_프로젝트_열기는_project_open_슬롯을_게이트_on에서만_1_늘린다")
    {
        return;
    }
    let mut scene = Scene::new("project-open", false);
    let project = scene.project.clone();
    for ((is_enabled, expected), (name, directory)) in GATE_PHASES
        .into_iter()
        .zip([(OFF_PROJECT, OFF_DIRECTORY), (ON_PROJECT, ON_DIRECTORY)])
    {
        let root = scene.fixture.directory.join(name).canonicalize().unwrap();
        let root = root.to_str().unwrap().to_owned();
        let path = scene.path(directory);
        let measured = scene.measure(
            (is_enabled, SpanSlot::ProjectOpen),
            open_project_then_toggle(&root, &project, &path),
            is_opened_and_expanded(&root, &project, &path),
        );
        assert_eq!(measured, expected, "gate={is_enabled}");
    }
}

#[test]
fn 메인_창_기록은_hook이_남긴_시작_시각으로_게이트_on에서만_setup_main_window를_1_늘린다() {
    if runs_in_child(
        "메인_창_기록은_hook이_남긴_시작_시각으로_게이트_on에서만_setup_main_window를_1_늘린다",
    ) {
        return;
    }
    let directory = std::env::temp_dir().join(format!(
        "taide-native-perf-local-main-window-{}",
        ProjectId::new()
    ));
    perf::global().set_enabled(true);
    let hook =
        crate::window_state::main_window_hook(directory, crate::window_state::Monitors::default());
    let _ = hook(egui::ViewportBuilder::default());
    for (is_enabled, expected) in GATE_PHASES {
        perf::global().set_enabled(is_enabled);
        perf::global().reset();
        crate::window_state::record_main_window_created();
        assert_eq!(
            count(SpanSlot::SetupMainWindow),
            expected,
            "gate={is_enabled}"
        );
    }
    perf::global().set_enabled(false);
}

#[test]
fn 실제_app의_로컬_트리_펼치기는_tree_toggle_슬롯을_게이트_on에서만_1_늘린다() {
    if runs_in_child("실제_app의_로컬_트리_펼치기는_tree_toggle_슬롯을_게이트_on에서만_1_늘린다")
    {
        return;
    }
    let mut scene = Scene::new("tree-toggle", false);
    let project = scene.project.clone();
    for ((is_enabled, expected), directory) in
        GATE_PHASES.into_iter().zip([OFF_DIRECTORY, ON_DIRECTORY])
    {
        let path = scene.path(directory);
        let measured = scene.measure(
            (is_enabled, SpanSlot::TreeToggle),
            toggle(&project, &path),
            is_expanded(&project, &path),
        );
        assert_eq!(measured, expected, "gate={is_enabled}");
    }
}

#[test]
fn 실제_app의_로컬_git_status는_git_status_슬롯을_게이트_on에서만_1_늘린다() {
    if runs_in_child("실제_app의_로컬_git_status는_git_status_슬롯을_게이트_on에서만_1_늘린다")
    {
        return;
    }
    let mut scene = Scene::new("git-status", true);
    let project = scene.project.clone();
    scene.settle(
        "initial status",
        observe_status(&project),
        is_status_fetched_after(&project, None),
    );
    scene.paint(SETTLE_FRAMES);
    for (is_enabled, expected) in GATE_PHASES {
        let before = status_fetched_at(scene.application(), &project);
        let measured = scene.measure(
            (is_enabled, SpanSlot::GitStatus),
            refetch_status(&project),
            is_status_fetched_after(&project, before),
        );
        assert_eq!(measured, expected, "gate={is_enabled}");
    }
}

#[test]
fn 실제_app의_로컬_검색은_search_list_files_슬롯을_게이트_on에서만_1_늘린다() {
    if runs_in_child("실제_app의_로컬_검색은_search_list_files_슬롯을_게이트_on에서만_1_늘린다")
    {
        return;
    }
    let mut scene = Scene::new("search-list-files", false);
    let project = scene.project.clone();
    for (is_enabled, expected) in GATE_PHASES {
        let before = file_index_revision(scene.application(), &project);
        let measured = scene.measure(
            (is_enabled, SpanSlot::SearchListFiles),
            request_file_index(&project),
            is_file_index_after(&project, before),
        );
        assert_eq!(measured, expected, "gate={is_enabled}");
    }
}

#[test]
fn 실제_app_시작의_워처_복원_예약은_setup_deferred_restore를_게이트_on에서만_1_늘린다() {
    if runs_in_child(
        "실제_app_시작의_워처_복원_예약은_setup_deferred_restore를_게이트_on에서만_1_늘린다",
    ) {
        return;
    }
    for (is_enabled, expected) in GATE_PHASES {
        perf::global().set_enabled(is_enabled);
        perf::global().reset();
        let mut scene = Scene::new("deferred-restore", false);
        let project = scene.project.clone();
        let path = scene.path(OFF_DIRECTORY);
        scene.settle(
            "after restore dispatch",
            toggle(&project, &path),
            is_expanded(&project, &path),
        );
        perf::global().set_enabled(false);
        assert_eq!(
            count(SpanSlot::SetupDeferredRestore),
            expected,
            "gate={is_enabled}"
        );
    }
}

struct LayoutRevealProbe(Mutex<Vec<u64>>);

impl taide_runtime::EventSink for LayoutRevealProbe {
    fn publish(&self, event: AppEvent) {
        if matches!(event, AppEvent::LayoutChanged { .. }) {
            self.0.lock().unwrap().push(count(SpanSlot::TreeReveal));
        }
    }
}

#[test]
fn 탐색기_새_파일_만들기의_tree_reveal_구간은_탭_열기_layout_기록_전에_끝난다() {
    if runs_in_child("탐색기_새_파일_만들기의_tree_reveal_구간은_탭_열기_layout_기록_전에_끝난다")
    {
        return;
    }
    let directory = std::env::temp_dir().join(format!(
        "taide-native-perf-local-create-{}",
        ProjectId::new()
    ));
    let data = directory.join("data");
    let root = directory.join("alpha");
    std::fs::create_dir_all(&data).unwrap();
    std::fs::create_dir_all(&root).unwrap();
    let root = root.canonicalize().unwrap();
    let state = isolated_state(data);
    let project = ProjectId::new();
    insert_project(&state, &project, &root, "alpha", false);
    let probe = Arc::new(LayoutRevealProbe(Mutex::new(Vec::new())));
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let tasks = taide_runtime::TaskSupervisor::new(tokio::runtime::Handle::current());
            let services = crate::bootstrap::services(state, tasks.clone(), probe.clone());
            let request = crate::explorer::CreateRequest {
                token: 1,
                mount: None,
                path: root.join(CREATED_FILE).to_str().unwrap().into(),
                parent: root.to_str().unwrap().into(),
                kind: TreeEntryKind::File,
            };
            perf::global().set_enabled(true);
            perf::global().reset();
            let created = crate::explorer::create_entry(&services, &project, &request)
                .await
                .unwrap();
            perf::global().set_enabled(false);
            assert!(created.layout.is_some());
            assert!(created.page.rows.iter().any(|row| row.path == request.path));
            tasks.shutdown().await;
        });
    assert_eq!(*probe.0.lock().unwrap(), vec![1]);
    assert_eq!(count(SpanSlot::TreeReveal), 1);
    std::fs::remove_dir_all(&directory).unwrap();
}
