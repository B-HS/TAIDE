use taide_model::sync::{
    SyncDownloadResult, SyncLocaleEntry, SyncPayload, SyncStatus, SyncThemeEntry, SYNC_GIST_DESCRIPTION, SYNC_GIST_FILENAME,
};

#[test]
fn sync_payload의_기존_wire와_기본값을_유지한다() {
    let payload: SyncPayload = serde_json::from_value(serde_json::json!({
        "schemaVersion": 1,
        "updatedAt": "2026-09-24T00:00:00Z",
        "settings": {
            "themeId": "taide-dark"
        }
    }))
    .expect("구버전 sync payload");
    assert_eq!(payload.schema_version, 1);
    assert_eq!(payload.settings.theme_id.as_deref(), Some("taide-dark"));
    assert!(payload.themes.is_empty());
    assert!(payload.locales.is_empty());

    let theme: SyncThemeEntry = SyncThemeEntry {
        id: "theme".to_string(),
        json: "{}".to_string(),
    };
    let locale: SyncLocaleEntry = SyncLocaleEntry {
        id: "ko".to_string(),
        json: "{}".to_string(),
    };
    assert_eq!(serde_json::to_value(theme).expect("theme 직렬화")["id"], "theme");
    assert_eq!(serde_json::to_value(locale).expect("locale 직렬화")["id"], "ko");
    assert_eq!(SYNC_GIST_FILENAME, "taide-settings.json");
    assert!(SYNC_GIST_DESCRIPTION.starts_with("TAIDE sync payload"));
}

#[test]
fn sync_status와_download_result의_기존_wire를_유지한다() {
    let status: SyncStatus = serde_json::from_value(serde_json::json!({
        "connected": true,
        "hasGist": true,
        "lastSyncedAt": null,
        "remoteNewer": false
    }))
    .expect("sync status");
    assert!(status.connected);
    assert_eq!(status.remote_newer, Some(false));

    let result: SyncDownloadResult = serde_json::from_value(serde_json::json!({
        "kind": "conflict",
        "remoteUpdatedAt": "2026-09-24T01:00:00Z"
    }))
    .expect("sync conflict");
    assert_eq!(
        serde_json::to_value(result).expect("download result 직렬화"),
        serde_json::json!({
            "kind": "conflict",
            "remoteUpdatedAt": "2026-09-24T01:00:00Z"
        })
    );
}
