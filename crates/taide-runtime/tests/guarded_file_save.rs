use taide_file::service;
use taide_model::error::AppErrorKind;
use taide_model::ids::ProjectId;
use taide_model::paths::AppPaths;
use taide_model::project::Project;
use taide_runtime::file_actions::save_file_replacing_drafts;
use taide_runtime::AppState;
use uuid::Uuid;

#[test]
fn guarded_save는_루트_가드와_미러_정리를_함께_수행한다() {
    let dir = std::env::temp_dir().join(format!("taide-file-guarded-save-{}", Uuid::new_v4()));
    let root = dir.join("project");
    std::fs::create_dir_all(&root).expect("프로젝트 디렉터리 생성");
    let target = root.join("a.txt");
    std::fs::write(&target, "old").expect("초기 파일 저장");

    let state = AppState::new(AppPaths::new(dir.join("data")));
    let project_id = ProjectId::new();
    state.projects.write().insert(
        project_id.clone(),
        Project {
            id: project_id.clone(),
            root: root.to_string_lossy().into_owned(),
            name: "project".to_string(),
            capabilities: Vec::new(),
            root_missing: false,
            last_opened_at: 0.0,
            display: Default::default(),
        },
    );

    let outside = dir.join("outside.txt");
    std::fs::write(&outside, "x").expect("외부 파일 저장");
    assert!(
        taide_runtime::save_file_within_open_projects(&state, &outside, "new").is_err_and(|error| error.kind() == AppErrorKind::Forbidden)
    );
    assert_eq!(std::fs::read_to_string(&outside).expect("외부 파일 읽기"), "x");

    let resolved = std::fs::canonicalize(&target).expect("저장 경로 해석");
    service::mirror_dirty(&state.paths, &project_id, &resolved, &target.to_string_lossy(), "dirty").expect("미러 생성");
    assert_eq!(service::list_mirrors(&state.paths, &project_id).expect("미러 목록").len(), 1);

    taide_runtime::save_file_within_open_projects(&state, &target, "new content").expect("루트 안 저장");
    assert_eq!(std::fs::read_to_string(&target).expect("저장 파일 읽기"), "new content");
    assert!(service::list_mirrors(&state.paths, &project_id).expect("미러 목록").is_empty());

    service::mirror_dirty(&state.paths, &project_id, &resolved, &target.to_string_lossy(), "unrestored").expect("미러 생성");
    save_file_replacing_drafts(&state, &target, "kept draft", &[]).expect("초안을 남기는 저장");
    assert_eq!(std::fs::read_to_string(&target).expect("저장 파일 읽기"), "kept draft");
    assert_eq!(
        service::list_mirrors(&state.paths, &project_id).expect("미러 목록")[0].content,
        "unrestored"
    );
    save_file_replacing_drafts(&state, &target, "replaced draft", std::slice::from_ref(&project_id)).expect("초안을 대신하는 저장");
    assert!(service::list_mirrors(&state.paths, &project_id).expect("미러 목록").is_empty());

    std::fs::remove_dir_all(&dir).expect("테스트 디렉터리 정리");
}
