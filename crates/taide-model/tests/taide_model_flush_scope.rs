use std::collections::HashSet;

use taide_model::flush::FlushScope;
use taide_model::ids::ProjectId;

#[test]
fn flush_scope는_같은_범위를_한_항목으로_모은다() {
    let mut pending = HashSet::new();
    pending.insert(FlushScope::Project(ProjectId("prj-fixed".to_string())));
    assert!(pending.contains(&FlushScope::Project(ProjectId("prj-fixed".to_string()))));
}

#[test]
fn flush_scope는_기존_외부_태그_wire를_변경하지_않는다() {
    let cases = [
        (serde_json::json!("all"), FlushScope::All),
        (
            serde_json::json!({ "window": "editor-2" }),
            FlushScope::Window("editor-2".to_string()),
        ),
        (
            serde_json::json!({ "project": "prj-fixed" }),
            FlushScope::Project(ProjectId("prj-fixed".to_string())),
        ),
    ];

    for (wire, scope) in cases {
        assert_eq!(serde_json::to_value(&scope).expect("직렬화"), wire);
        let restored: FlushScope = serde_json::from_value(wire).expect("기존 wire 역직렬화");
        assert_eq!(restored, scope);
    }
}
