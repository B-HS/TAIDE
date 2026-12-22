use std::path::PathBuf;
use std::time::Duration;

use taide_layout::service::{default_layout, load_layout, open_tab};
use taide_model::ids::{ProjectId, TabId};
use taide_model::layout::{ProjectLayout, Tab, TabKind};
use taide_model::paths::AppPaths;
use taide_runtime::layout_actions::{flush_dirty_layouts, flush_layouts_periodically};
use taide_runtime::{AppState, TaskSupervisor};
use uuid::Uuid;

const FIXTURE_TIMEOUT_MS: u64 = 2_000;
const TICK_MS: u64 = 5;
const SETTLE_MS: u64 = 60;
const POLL_MS: u64 = 1;
const TICKER_ONLY: usize = 1;

struct Fixture {
    base: PathBuf,
    state: AppState,
    project_id: ProjectId,
}

impl Fixture {
    fn new() -> Self {
        let base = std::env::temp_dir().join(format!("taide-periodic-flush-recovery-{}", Uuid::new_v4()));
        let state = AppState::new(AppPaths::new(base.clone()));
        let project_id = ProjectId::new();
        state.layouts.write().insert(project_id.clone(), default_layout());
        state.dirty_layouts.write().insert(project_id.clone());
        Self { base, state, project_id }
    }

    fn layout(&self) -> ProjectLayout {
        self.state.layouts.read()[&self.project_id].clone()
    }

    fn layout_file(&self) -> PathBuf {
        self.state.paths.layout_file(&self.project_id)
    }

    fn block_layout_file(&self) {
        std::fs::create_dir_all(self.layout_file()).unwrap();
    }

    fn unblock_layout_file(&self) {
        std::fs::remove_dir(self.layout_file()).unwrap();
    }

    fn start(&self) -> TaskSupervisor {
        let tasks = TaskSupervisor::new(tokio::runtime::Handle::current());
        assert!(tasks.spawn(
            "layout-flush",
            flush_layouts_periodically(self.state.clone(), tasks.clone(), Duration::from_millis(TICK_MS))
        ));
        tasks
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        if self.base.exists() {
            std::fs::remove_dir_all(&self.base).expect("자기 UUID fixture만 정리");
        }
    }
}

fn with_file_tab(mut layout: ProjectLayout, path: &str) -> ProjectLayout {
    let pane = layout.focused_pane.clone();
    let tab = Tab {
        id: TabId::new(),
        kind: TabKind::File { path: path.to_string() },
        title: path.to_string(),
        pinned: false,
        preview: false,
        dirty: false,
        view_state: None,
    };
    open_tab(&mut layout, &pane, tab, false).unwrap();
    layout
}

async fn settle() {
    tokio::time::sleep(Duration::from_millis(SETTLE_MS)).await;
}

async fn wait_until(phase: &str, ready: impl Fn() -> bool) {
    tokio::time::timeout(Duration::from_millis(FIXTURE_TIMEOUT_MS), async {
        while !ready() {
            tokio::time::sleep(Duration::from_millis(POLL_MS)).await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("phase={phase}"));
}

#[test]
fn 저장에_실패한_프로젝트만_dirty로_남고_나머지는_저장된다() {
    let fixture = Fixture::new();
    let other = ProjectId::new();
    fixture.state.layouts.write().insert(other.clone(), default_layout());
    fixture.state.dirty_layouts.write().insert(other.clone());
    fixture.block_layout_file();

    flush_dirty_layouts(&fixture.state);

    assert_eq!(
        fixture.state.dirty_layouts.read().iter().cloned().collect::<Vec<_>>(),
        vec![fixture.project_id.clone()]
    );
    assert!(fixture.state.paths.layout_file(&other).is_file());
}

#[tokio::test]
async fn 저장에_실패한_layout은_새_변경이_없어도_다음_주기에_저장된다() {
    let fixture = Fixture::new();
    fixture.block_layout_file();
    let tasks = fixture.start();
    settle().await;
    assert!(fixture.layout_file().is_dir());

    fixture.unblock_layout_file();
    wait_until("retry", || fixture.layout_file().is_file()).await;
    wait_until("clean", || fixture.state.dirty_layouts.read().is_empty()).await;
    tasks.shutdown().await;

    assert_eq!(load_layout(&fixture.state.paths, &fixture.project_id), fixture.layout());
}

#[tokio::test]
async fn 저장에_실패한_뒤_닫힌_프로젝트는_dirty에서_빠지고_다시_만들어지지_않는다() {
    let fixture = Fixture::new();
    fixture.block_layout_file();
    let tasks = fixture.start();
    settle().await;

    {
        let _guard = fixture.state.begin_mutation().await;
        fixture.state.layouts.write().remove(&fixture.project_id);
        std::fs::remove_dir_all(fixture.state.paths.project_dir(&fixture.project_id)).unwrap();
    }
    wait_until("closed project leaves the dirty set", || {
        fixture.state.dirty_layouts.read().is_empty()
    })
    .await;
    settle().await;
    tasks.shutdown().await;

    assert!(fixture.state.dirty_layouts.read().is_empty());
    assert!(!fixture.state.paths.project_dir(&fixture.project_id).exists());
}

#[tokio::test]
async fn 변경이_확정되기_전의_주기는_이전_layout을_저장하지_않고_확정된_layout을_저장한다() {
    let fixture = Fixture::new();
    let committed = with_file_tab(fixture.layout(), "committed.rs");
    let guard = fixture.state.begin_mutation().await;
    let tasks = fixture.start();
    settle().await;
    assert!(fixture.state.dirty_layouts.read().contains(&fixture.project_id));
    assert!(!fixture.layout_file().exists());

    fixture
        .state
        .layouts
        .write()
        .insert(fixture.project_id.clone(), committed.clone());
    drop(guard);
    wait_until("committed layout", || fixture.layout_file().is_file()).await;
    tasks.shutdown().await;

    assert_eq!(load_layout(&fixture.state.paths, &fixture.project_id), committed);
}

#[tokio::test]
async fn 닫는_중에_온_주기는_닫힌_프로젝트의_폴더를_만들지_않는다() {
    let fixture = Fixture::new();
    let guard = fixture.state.begin_mutation().await;
    let tasks = fixture.start();
    settle().await;
    fixture.state.layouts.write().remove(&fixture.project_id);
    drop(guard);

    wait_until("closed project leaves the dirty set", || {
        fixture.state.dirty_layouts.read().is_empty()
    })
    .await;
    tasks.shutdown().await;

    assert!(!fixture.state.paths.project_dir(&fixture.project_id).exists());
}

#[tokio::test]
async fn 바뀐_layout이_없는_주기는_디스크에_쓰지_않고_worker도_만들지_않는다() {
    let fixture = Fixture::new();
    let tasks = fixture.start();
    wait_until("first save", || {
        fixture.layout_file().is_file() && tasks.tracked_count() == TICKER_ONLY
    })
    .await;
    std::fs::remove_file(fixture.layout_file()).unwrap();

    let deadline = tokio::time::Instant::now() + Duration::from_millis(SETTLE_MS);
    while tokio::time::Instant::now() < deadline {
        assert_eq!(tasks.tracked_count(), TICKER_ONLY);
        tokio::time::sleep(Duration::from_millis(POLL_MS)).await;
    }
    assert!(!fixture.layout_file().exists());

    let changed = with_file_tab(fixture.layout(), "changed.rs");
    fixture
        .state
        .layouts
        .write()
        .insert(fixture.project_id.clone(), changed.clone());
    fixture.state.dirty_layouts.write().insert(fixture.project_id.clone());
    wait_until("next save", || fixture.layout_file().is_file()).await;
    tasks.shutdown().await;
    assert_eq!(load_layout(&fixture.state.paths, &fixture.project_id), changed);
}
