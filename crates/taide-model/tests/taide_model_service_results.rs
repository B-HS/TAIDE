use taide_model::file::{MirrorEntry, UntitledMirrorEntry};
use taide_model::git::AheadBehind;
use taide_model::ids::TabId;

#[test]
fn 서비스_결과의_기존_camel_case_wire를_유지한다() {
    let ahead_behind = AheadBehind { ahead: 2, behind: 1 };
    assert_eq!(
        serde_json::to_value(ahead_behind).unwrap(),
        serde_json::json!({ "ahead": 2, "behind": 1 })
    );

    let mirror = MirrorEntry {
        path: "/repo/file.rs".to_string(),
        content: "draft".to_string(),
        saved_at_ms: 42.0,
        disk_modified_ms: None,
        conflict: false,
        source_missing: true,
    };
    assert_eq!(
        serde_json::to_value(mirror).unwrap(),
        serde_json::json!({
            "path": "/repo/file.rs",
            "content": "draft",
            "savedAtMs": 42.0,
            "diskModifiedMs": null,
            "conflict": false,
            "sourceMissing": true
        })
    );

    let untitled = UntitledMirrorEntry {
        tab_id: TabId("tab-fixed".to_string()),
        content: "draft".to_string(),
        saved_at_ms: 42.0,
    };
    assert_eq!(
        serde_json::to_value(untitled).unwrap(),
        serde_json::json!({ "tabId": "tab-fixed", "content": "draft", "savedAtMs": 42.0 })
    );
}
