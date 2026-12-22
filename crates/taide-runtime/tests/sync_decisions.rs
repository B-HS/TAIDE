use taide_infra::secret::test_support::InMemorySecretStore;
use taide_model::error::AppError;
use taide_model::settings::Settings;
use taide_runtime::sync_actions::{
    current_status_snapshot, decide_download_apply, load_token, overlay_sync_bookkeeping, DownloadApplyDecision,
};

#[test]
fn 연결_안됐고_gist도_없으면_상태는_전부_비어있다() {
    let status = current_status_snapshot(&Settings::default(), false);
    assert!(!status.connected);
    assert!(!status.has_gist);
    assert_eq!(status.last_synced_at, None);
    assert_eq!(status.remote_newer, None);
}

#[test]
fn gist_아이디와_마지막_동기화_시각이_상태에_반영된다() {
    let settings = Settings {
        sync_gist_id: Some("gist-1".to_string()),
        sync_last_synced_at: Some("2026-08-11T00:00:00Z".to_string()),
        ..Settings::default()
    };
    let status = current_status_snapshot(&settings, true);

    assert!(status.connected);
    assert!(status.has_gist);
    assert_eq!(status.last_synced_at, Some("2026-08-11T00:00:00Z".to_string()));
}

#[test]
fn 토큰이_없으면_업로드_다운로드는_연결_필요_에러를_반환한다() {
    let store = InMemorySecretStore::default();
    let result = load_token(&store);
    assert!(matches!(result, Err(AppError::InvalidArgument(_))));
}

fn settings_with_sync(gist_id: Option<&str>, last_synced_at: Option<&str>) -> Settings {
    Settings {
        sync_gist_id: gist_id.map(str::to_string),
        sync_last_synced_at: last_synced_at.map(str::to_string),
        ..Settings::default()
    }
}

#[test]
fn 업로드_되쓰기는_라운드트립_중_disconnect가_지운_gist를_되살리지_않는다() {
    let live = settings_with_sync(None, None);
    assert_eq!(
        overlay_sync_bookkeeping(&live, Some("gist-1"), "gist-1", "2026-08-19T01:00:00Z"),
        None,
        "disconnect 가 라이브 gist id 를 지웠으면 되쓰기를 건너뛰어야 한다"
    );
}

#[test]
fn 업로드_되쓰기는_라운드트립_중_재지정된_gist를_덮지_않는다() {
    let live = settings_with_sync(Some("gist-2"), Some("2026-08-19T00:00:00Z"));
    assert_eq!(
        overlay_sync_bookkeeping(&live, Some("gist-1"), "gist-1", "2026-08-19T01:00:00Z"),
        None,
        "라이브 gist 가 다른 대상으로 바뀌었으면 되쓰기를 건너뛰어야 한다"
    );
}

#[test]
fn 업로드_되쓰기는_신규_생성_경합으로_이미_기록된_gist를_덮지_않는다() {
    let live = settings_with_sync(Some("gist-other"), Some("2026-08-19T00:30:00Z"));
    assert_eq!(
        overlay_sync_bookkeeping(&live, None, "gist-mine", "2026-08-19T01:00:00Z"),
        None,
        "스냅샷이 None 이었는데 라이브에 이미 gist 가 기록됐으면 되쓰기를 건너뛰어야 한다"
    );
}

#[test]
fn 업로드_되쓰기는_스냅샷과_라이브가_일치하면_북키핑만_갱신하고_라이브_필드를_보존한다() {
    let live = Settings {
        editor_font_size: 19,
        ..settings_with_sync(Some("gist-1"), Some("2026-08-19T00:00:00Z"))
    };
    let updated = overlay_sync_bookkeeping(&live, Some("gist-1"), "gist-1", "2026-08-19T01:00:00Z").expect("일치하면 되써야 한다");

    assert_eq!(updated.sync_gist_id.as_deref(), Some("gist-1"));
    assert_eq!(updated.sync_last_synced_at.as_deref(), Some("2026-08-19T01:00:00Z"));
    assert_eq!(updated.editor_font_size, 19, "북키핑 외 필드는 라이브 값을 보존해야 한다");
}

#[test]
fn 다운로드는_라운드트립_중_gist가_바뀌면_재시도를_요구한다() {
    assert_eq!(
        decide_download_apply(
            Some("gist-2"),
            Some("2026-08-19T00:00:00Z"),
            "gist-1",
            Some("2026-08-19T00:00:00Z"),
            "2026-08-19T00:00:00Z",
            false,
        ),
        DownloadApplyDecision::RetryGistChanged
    );
}

#[test]
fn 다운로드는_라운드트립_중_다른_sync가_완료되면_stale_적용_대신_재시도를_요구한다() {
    assert_eq!(
        decide_download_apply(
            Some("gist-1"),
            Some("2026-08-19T01:00:00Z"),
            "gist-1",
            Some("2026-08-19T00:00:00Z"),
            "2026-08-19T00:00:00Z",
            false,
        ),
        DownloadApplyDecision::RetrySyncCompleted,
        "동시 업로드가 last_synced_at 을 전진시켰으면 fetch 시점 payload 는 stale 이다"
    );
}

#[test]
fn 다운로드는_원격이_더_새로우면_충돌을_보고한다() {
    assert_eq!(
        decide_download_apply(
            Some("gist-1"),
            Some("2026-08-19T00:00:00Z"),
            "gist-1",
            Some("2026-08-19T00:00:00Z"),
            "2026-08-19T02:00:00Z",
            false,
        ),
        DownloadApplyDecision::Conflict
    );
}

#[test]
fn 다운로드는_force면_충돌_검사를_건너뛰고_적용한다() {
    assert_eq!(
        decide_download_apply(
            Some("gist-1"),
            Some("2026-08-19T00:00:00Z"),
            "gist-1",
            Some("2026-08-19T00:00:00Z"),
            "2026-08-19T02:00:00Z",
            true,
        ),
        DownloadApplyDecision::Apply
    );
}

#[test]
fn 다운로드는_스냅샷과_라이브가_일치하고_원격이_새롭지_않으면_적용한다() {
    assert_eq!(
        decide_download_apply(
            Some("gist-1"),
            Some("2026-08-19T02:00:00Z"),
            "gist-1",
            Some("2026-08-19T02:00:00Z"),
            "2026-08-19T02:00:00Z",
            false,
        ),
        DownloadApplyDecision::Apply
    );
}
