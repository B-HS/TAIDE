use taide_model::project::{Project, SessionState, ShellSlotTree};

#[test]
fn 구버전_프로젝트와_세션은_기본값을_유지한다() {
    let project: Project = serde_json::from_value(serde_json::json!({
        "id": "prj-old", "root": "/workspace", "name": "Legacy"
    }))
    .expect("기존 project.json");
    assert!(project.capabilities.is_empty());
    assert!(!project.root_missing);
    assert_eq!(project.last_opened_at, 0.0);
    assert_eq!(project.display.icon, None);

    let legacy = serde_json::json!({
        "version": 1,
        "projects": [{ "id": "prj-old", "root": "/workspace", "name": "Legacy" }],
        "activeProject": "prj-old"
    });
    let session: SessionState = serde_json::from_value(legacy).expect("기존 session.json");
    assert_eq!(session.projects.len(), 1);
    assert_eq!(session.projects[0].display.icon, None);
    assert!(!session.projects[0].root_missing);
    assert!(session.shell_slots.is_none());
    assert!(session.focused_shell_slot.is_none());
    assert!(!session.window_chrome.zen);
    assert!(session.groups.is_empty());
    assert_eq!(SessionState::default().version, 1);
}

#[test]
fn 셸_슬롯_트리는_방향과_자식의_기존_wire를_유지한다() {
    let wire = serde_json::json!({
        "node": "split", "dir": "horizontal", "sizes": [50.0, 50.0],
        "children": [
            { "node": "leaf", "slotId": "slot-1", "projectId": "prj-first" },
            { "node": "leaf", "slotId": "slot-2", "projectId": "prj-second" }
        ]
    });
    let tree: ShellSlotTree = serde_json::from_value(wire.clone()).expect("기존 셸 슬롯 트리");
    assert_eq!(serde_json::to_value(tree).expect("셸 슬롯 트리 직렬화"), wire);
}

#[test]
fn 구버전_프로젝트_그룹은_선택_필드를_기본값으로_읽는다() {
    let group: taide_model::project::ProjectGroup = serde_json::from_value(serde_json::json!({
        "id": "grp-old", "name": "Legacy"
    }))
    .expect("기존 프로젝트 그룹");
    assert!(group.members.is_empty());
    assert!(!group.collapsed);
    assert!(group.color.is_none());
}
