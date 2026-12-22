use taide_model::settings::Settings;
use taide_sync::service;

#[test]
fn 동기화_패치는_기기별_설정을_빼고_깨진_payload를_거절한다() {
    assert_eq!(service::format_unix_utc_iso8601(0), "1970-01-01T00:00:00Z");

    let patch = service::settings_to_sync_patch(&Settings::default());
    assert!(patch.remote_access_enabled.is_none());
    assert!(patch.remote_allowed_hosts.is_none());
    assert!(patch.shell_override.is_none());

    assert!(service::parse_synced_payload("{").is_none());
}
