use taide_project::service;

#[test]
fn 구버전_빈_세션은_프로젝트_없이_이관된다() {
    let restored =
        service::migrate_session(serde_json::json!({ "version": 1, "projects": [], "activeProject": null })).expect("구버전 세션");
    assert!(service::list_projects(&restored).is_empty());
}
