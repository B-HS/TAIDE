use taide_model::task::TaskSource;

#[test]
fn bun_lock이_있는_npm_스크립트는_bun_run_명령이_된다() {
    let root = std::env::temp_dir().join(format!("taide-task-boundary-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&root).expect("fixture 디렉터리 생성");
    std::fs::write(root.join("package.json"), r#"{"scripts":{"build and test":"vitest run"}}"#).expect("package fixture 기록");
    std::fs::write(root.join("bun.lock"), "").expect("bun lock fixture 기록");

    let tasks = taide_task::service::detect_tasks(&root);
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0].source, TaskSource::Npm);
    assert_eq!(tasks[0].command, "bun run 'build and test'");

    std::fs::remove_dir_all(root).expect("fixture 정리");
}
