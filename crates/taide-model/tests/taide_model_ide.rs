use taide_model::ide::{IdeDiagnostic, IdeDiagnosticSeverity, IdeDiffOutcome, IdeSelectionInput, IdeStatus};

#[test]
fn ide_status와_diagnostic의_기존_wire를_유지한다() {
    let status: IdeStatus = serde_json::from_value(serde_json::json!({
        "running": true,
        "port": 41000,
        "connected": false,
        "clientCount": 0
    }))
    .expect("IDE 상태");
    assert!(status.running);
    assert_eq!(status.client_count, 0);

    let diagnostic: IdeDiagnostic = serde_json::from_value(serde_json::json!({
        "path": "/repo/main.rs",
        "severity": "warning",
        "startLine": 1,
        "startCharacter": 0,
        "endLine": 1,
        "endCharacter": 4,
        "message": "warning"
    }))
    .expect("IDE 진단");
    assert_eq!(diagnostic.severity, IdeDiagnosticSeverity::Warning);
    assert_eq!(diagnostic.source, None);
}

#[test]
fn ide_selection과_diff_outcome의_기존_wire를_유지한다() {
    let selection: IdeSelectionInput = serde_json::from_value(serde_json::json!({
        "projectId": "prj-1",
        "path": "/repo/main.rs",
        "text": "test",
        "startLine": 1,
        "startCharacter": 0,
        "endLine": 1,
        "endCharacter": 4,
        "isEmpty": false
    }))
    .expect("IDE 선택 영역");
    assert_eq!(selection.text, "test");

    let outcome: IdeDiffOutcome = serde_json::from_str("\"tabClosed\"").expect("IDE diff 결과");
    assert_eq!(outcome, IdeDiffOutcome::TabClosed);
}
