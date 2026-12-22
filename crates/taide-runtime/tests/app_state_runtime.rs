use taide_model::paths::AppPaths;
use taide_runtime::AppState;

#[test]
fn 새_상태는_비어있고_종료_중이_아니다() {
    let state = AppState::new(AppPaths::new(std::env::temp_dir()));

    assert!(state.projects.read().is_empty());
    assert!(state.layouts.read().is_empty());
    assert!(!state.is_shutting_down());
}

#[test]
fn runtime_crate는_tauri에_의존하지_않는다() {
    let manifest = include_str!("../Cargo.toml");

    assert!(manifest.contains("taide-infra ="));
    assert!(!manifest.contains("tauri ="));
}
