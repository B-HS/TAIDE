use super::*;

use std::time::Duration;

use taide_model::paths::AppPaths;

const DEADLINE: Duration = Duration::from_secs(5);
const PROJECTS: usize = RECENT_DISPLAY_LIMIT + 2;
const GENERATION: u64 = 1;

fn locale() -> ResolvedLocale {
    ResolvedLocale {
        id: "en".into(),
        name: "English".into(),
        warnings: Vec::new(),
        messages: serde_json::from_str(include_str!(
            "../../../crates/taide-locale/resources/locales/en.json"
        ))
        .unwrap(),
    }
}

fn project(index: usize, root: &std::path::Path, missing: bool) -> Project {
    let root = if missing {
        root.join(format!("missing-{index}"))
    } else {
        root.to_path_buf()
    };
    Project {
        id: ProjectId::new(),
        root: root.to_string_lossy().into_owned(),
        name: format!("project-{index}"),
        capabilities: Vec::new(),
        root_missing: false,
        last_opened_at: index as f64,
        display: Default::default(),
    }
}

#[test]
fn welcome_단축키는_원본_순서와_재지정_해제와_번역을_반영한다() {
    let mut state = State::default();
    let rows = state.shortcuts(None, &locale(), true).unwrap();
    assert_eq!(
        rows.iter()
            .map(|row| (row.description.as_str(), row.label.as_str()))
            .collect::<Vec<_>>(),
        [
            ("Quick Open File", "⌘P"),
            ("Command Palette", "⇧⌘P"),
            ("Search", "⇧⌘F"),
            ("Toggle Terminal", "⌃`"),
            ("Toggle Sidebar", "⌘B"),
            ("Save", "⌘S"),
        ]
    );
    let overrides = r#"[{"actionId":"save","key":"","mods":[]},{"actionId":"quick-open","key":"o","mods":["mod","alt"]}]"#;
    let rows = state.shortcuts(Some(overrides), &locale(), false).unwrap();
    assert_eq!(rows[0].label, "Ctrl+Alt+O");
    assert_eq!(rows[5].description, "Save");
    assert_eq!(rows[5].label, "");
    let cached = state.shortcuts(Some(overrides), &locale(), false).unwrap();
    assert!(Arc::ptr_eq(&rows, &cached));
}

#[tokio::test]
async fn welcome_최근목록은_자기를_제외하고_상한과_root누락과_실패를_구분한다() {
    let directory = std::env::temp_dir().join(format!("taide-welcome-{}", ProjectId::new()));
    let root = directory.join("root");
    std::fs::create_dir_all(&root).unwrap();
    let paths = AppPaths::new(directory.join("data"));
    let projects = (0..PROJECTS)
        .map(|index| project(index, &root, index == PROJECTS - 2))
        .collect::<Vec<_>>();
    for project in &projects {
        let file = paths.project_file(&project.id);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, serde_json::to_vec(project).unwrap()).unwrap();
    }
    let app = AppState::new(paths);
    let tasks = TaskSupervisor::new(tokio::runtime::Handle::current());
    let context = eframe::egui::Context::default();
    let mut state = State::default();
    assert_eq!(state.content(None, &[]).recent, Some(Vec::new()));
    state.tick(GENERATION, &app, &tasks, &context);
    tokio::time::timeout(DEADLINE, async {
        while state.recent.is_none() {
            crate::idle_step::idle_async(&context).await;
            state.tick(GENERATION, &app, &tasks, &context);
        }
    })
    .await
    .unwrap();
    let newest = &projects[PROJECTS - 1];
    let recent = state.content(Some(&newest.id), &[]).recent.unwrap();
    assert_eq!(recent.len(), RECENT_DISPLAY_LIMIT);
    assert!(recent.iter().all(|row| row.id != newest.id));
    assert_eq!(recent[0].name, format!("project-{}", PROJECTS - 2));
    assert!(recent[0].root_missing);
    assert!(recent[1..].iter().all(|row| !row.root_missing));
    assert_eq!(state.content(None, &[]).recent.unwrap()[0].id, newest.id);
    state.tick(GENERATION, &app, &tasks, &context);
    assert!(state.pending.is_none(), "the same snapshot does not reload");
    state.recent = Some(Err(()));
    assert_eq!(state.content(None, &[]).recent, None);
    state.clear();
    tokio::time::timeout(DEADLINE, async {
        while tasks.tracked_count() != 0 {
            crate::idle_step::idle_async(&context).await;
        }
    })
    .await
    .unwrap();
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn rail_추가메뉴_최근목록은_열린_프로젝트를_빼고_원본_순서로_10개까지_4코드포인트_표시라벨을_쓴다()
{
    const LONG_LABEL: &str = "  가나다라마  ";
    const CLAMPED_LABEL: &str = "가나다라";
    const BLANK_LABEL: &str = "   ";
    const EXTRA_PROJECTS: usize = 4;
    let root = std::env::temp_dir().join("taide-welcome-rail-synthetic");
    let mut projects = (0..RECENT_MENU_LIMIT + EXTRA_PROJECTS)
        .map(|index| project(index, &root, false))
        .collect::<Vec<_>>();
    projects[1].display.label = Some(LONG_LABEL.into());
    projects[2].display.label = Some(BLANK_LABEL.into());
    projects[3].root_missing = true;
    let open = [&projects[0], &projects[4]].map(|project| taide_model::project::ProjectRef {
        id: project.id.clone(),
        root: project.root.clone(),
        name: project.name.clone(),
        display: Default::default(),
        root_missing: false,
    });
    let mut state = State::default();
    assert!(
        state.rail(&open).is_empty(),
        "nothing before the first load"
    );
    state.recent = Some(Ok(Arc::new(projects.clone())));

    let rows = state.rail(&open);
    let expected = projects
        .iter()
        .filter(|candidate| open.iter().all(|project| project.id != candidate.id))
        .take(RECENT_MENU_LIMIT)
        .map(|candidate| candidate.id.clone())
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), RECENT_MENU_LIMIT);
    assert_eq!(
        rows.iter().map(|row| row.id.clone()).collect::<Vec<_>>(),
        expected
    );
    assert_eq!(rows[0].name, CLAMPED_LABEL);
    assert_eq!(rows[1].name, projects[2].name);
    assert_eq!(rows[2].name, projects[3].name);
    assert!(rows[2].root_missing);
    assert!(rows.iter().all(|row| row.root == root.to_string_lossy()));
    assert!(rows[3..].iter().all(|row| !row.root_missing));

    state.recent = Some(Err(()));
    assert!(state.rail(&open).is_empty(), "a failed load offers no rows");
}

#[tokio::test]
async fn welcome_invalidate는_진행중_조회_결과를_버리고_같은_snapshot에서도_다시_조회한다() {
    let directory = std::env::temp_dir().join(format!("taide-welcome-{}", ProjectId::new()));
    let app = AppState::new(AppPaths::new(directory.join("data")));
    let tasks = TaskSupervisor::new(tokio::runtime::Handle::current());
    let context = eframe::egui::Context::default();
    let mut state = State::default();
    let (stale, receiver) = oneshot::channel();
    state.pending = Some((GENERATION, receiver));
    state.invalidate();
    let _ = stale.send(Ok(Arc::new(Vec::new())));
    state.rail(&[]);
    state.tick(GENERATION, &app, &tasks, &context);
    assert!(
        state.recent.is_none(),
        "the result requested before reload is dropped"
    );
    assert!(
        state.pending.is_some(),
        "reload fetches again for the same snapshot"
    );
    state.clear();
    tokio::time::timeout(DEADLINE, async {
        while tasks.tracked_count() != 0 {
            crate::idle_step::idle_async(&context).await;
        }
    })
    .await
    .unwrap();
    let _ = std::fs::remove_dir_all(directory);
}

#[tokio::test]
async fn welcome_최근목록은_snapshot_번호가_바뀔_때마다_다시_읽고_같은_번호에서는_읽지_않는다() {
    const GENERATIONS: u64 = 3;
    let directory = std::env::temp_dir().join(format!("taide-welcome-{}", ProjectId::new()));
    let app = AppState::new(AppPaths::new(directory.join("data")));
    let tasks = TaskSupervisor::new(tokio::runtime::Handle::current());
    let context = eframe::egui::Context::default();
    let mut state = State::default();
    for generation in 0..GENERATIONS {
        state.rail(&[]);
        state.tick(generation, &app, &tasks, &context);
        assert!(state.pending.is_some(), "generation {generation} is read");
        tokio::time::timeout(DEADLINE, async {
            while state.pending.is_some() {
                crate::idle_step::idle_async(&context).await;
                state.tick(generation, &app, &tasks, &context);
            }
        })
        .await
        .unwrap();
        state.rail(&[]);
        state.tick(generation, &app, &tasks, &context);
        assert!(state.pending.is_none(), "generation {generation} is kept");
    }
    tokio::time::timeout(DEADLINE, async {
        while tasks.tracked_count() != 0 {
            crate::idle_step::idle_async(&context).await;
        }
    })
    .await
    .unwrap();
    let _ = std::fs::remove_dir_all(directory);
}
