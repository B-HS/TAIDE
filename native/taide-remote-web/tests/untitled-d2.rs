use serde_json::json;
use taide_model::ids::{PaneId, ProjectId, TabId};
use taide_native_editor::store::EditorLimits;
use taide_native_editor::view::{ScrollPosition, Selection, SelectionSet, ViewKey};
use taide_remote_web::files::{
    FileViews, convert_untitled_call, prune_mirrors_call, prune_untitled_mirrors_call,
};
use taide_remote_web::mirrors::{MirrorState, UntitledMirror};
use taide_remote_web::{InvokeError, ResponsePayload};

fn limits() -> EditorLimits {
    EditorLimits {
        max_documents: 4,
        max_views: 4,
        max_undo_groups: 8,
        max_document_bytes: 4096,
    }
}

fn key(tab: &TabId) -> ViewKey {
    ViewKey {
        window: "remote".into(),
        pane: PaneId::new(),
        tab: tab.clone(),
    }
}

#[test]
fn untitled_바인딩은_초안을_복원하고_같은_탭의_뷰를_재사용한다() {
    let mut files = FileViews::new(limits()).unwrap();
    let project = ProjectId::new();
    let tab = TabId::new();
    let view_key = key(&tab);
    let view = files
        .bind_untitled(
            project.clone(),
            view_key.clone(),
            tab.clone(),
            Some("hello"),
        )
        .unwrap();
    assert_eq!(files.untitled_content(&tab).as_deref(), Some("hello"));
    let again = files
        .bind_untitled(project, view_key, tab.clone(), Some("ignored"))
        .unwrap();
    assert_eq!(view, again);
    assert_eq!(files.untitled_content(&tab).as_deref(), Some("hello"));
}

#[test]
fn untitled_미러_읽기와_쓰기는_명령_인자와_목록을_보존한다() {
    let mut mirrors = MirrorState::default();
    let project = ProjectId::new();
    let tab = TabId::new();
    mirrors.request_untitled(project.clone());
    assert_eq!(mirrors.next_untitled_reads(), vec![project.clone()]);
    let call = MirrorState::untitled_read_call(&project);
    assert_eq!(call.command, "file_list_untitled_mirrors");
    assert_eq!(call.args, json!({"projectId": project}));
    mirrors.untitled_sent(project.clone(), 7);
    let entries = vec![UntitledMirror {
        tab_id: tab.clone(),
        content: "draft".into(),
        saved_at_ms: 1.0,
    }];
    assert!(mirrors.untitled_response(
        7,
        &Ok(ResponsePayload::Json(
            serde_json::to_value(&entries).unwrap()
        ))
    ));
    assert_eq!(mirrors.untitled_mirrors(&project), Some(entries.as_slice()));
    mirrors.record_untitled_write(&project, entries[0].clone());
    assert_eq!(mirrors.untitled_mirrors(&project).unwrap().len(), 1);
    mirrors.settle_untitled(&project, &tab);
    assert!(mirrors.untitled_mirrors(&project).unwrap().is_empty());
}

#[test]
fn prune와_convert_명령은_원본_인자를_보낸다() {
    let project = ProjectId::new();
    let tab = TabId::new();
    let prune = prune_mirrors_call(&project, vec!["/root/a.txt".into()]);
    assert_eq!(prune.command, "file_prune_mirrors");
    assert_eq!(
        prune.args,
        json!({"projectId": project, "keepPaths": ["/root/a.txt"]})
    );
    let untitled = prune_untitled_mirrors_call(&project, vec![tab.clone()]);
    assert_eq!(untitled.command, "file_prune_untitled_mirrors");
    assert_eq!(
        untitled.args,
        json!({"projectId": project, "keepTabIds": [tab.clone()]})
    );
    let convert = convert_untitled_call(&tab, "/root/b.txt");
    assert_eq!(convert.command, "layout_convert_untitled");
    assert_eq!(convert.args, json!({"tabId": tab, "path": "/root/b.txt"}));
}

#[test]
fn view_state는_커서와_스크롤을_모나코_모양으로_왕복한다() {
    let mut first = FileViews::new(limits()).unwrap();
    let project = ProjectId::new();
    let tab = TabId::new();
    let view = first
        .bind_untitled(project, key(&tab), tab.clone(), Some("a\nbc"))
        .unwrap();
    first
        .store_mut()
        .set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections: vec![
                    Selection { anchor: 2, head: 4 },
                    Selection { anchor: 0, head: 1 },
                ],
            },
            ScrollPosition { x: 3.0, y: 7.0 },
            Vec::new(),
        )
        .unwrap();
    let saved = first.view_state_json(view).expect("persisted view state");
    let parsed: serde_json::Value = serde_json::from_str(&saved).unwrap();
    assert_eq!(parsed["cursorState"][0]["position"]["lineNumber"], 2);
    assert_eq!(parsed["cursorState"][0]["position"]["column"], 3);
    assert_eq!(parsed["viewState"]["scrollLeft"], 3.0);
    assert_eq!(parsed["viewState"]["scrollTopWithoutViewZones"], 7.0);

    let mut second = FileViews::new(limits()).unwrap();
    let other_tab = TabId::new();
    let other = second
        .bind_untitled(
            ProjectId::new(),
            key(&other_tab),
            other_tab.clone(),
            Some("a\nbc"),
        )
        .unwrap();
    second.restore_view_state(other, Some(&saved)).unwrap();
    let state = second.store().views().get(other).unwrap();
    assert_eq!(
        state.selection,
        SelectionSet {
            primary: 0,
            selections: vec![
                Selection { anchor: 2, head: 4 },
                Selection { anchor: 0, head: 1 },
            ],
        }
    );
    assert_eq!(state.scroll, ScrollPosition { x: 3.0, y: 7.0 });
}

#[test]
fn new_untitled_intent는_layout_open_untitled를_보낸다() {
    let project = ProjectId::new();
    let pane = PaneId::new();
    let call = taide_remote_web::remote_editor::new_untitled_call(&project, &pane);
    assert_eq!(call.command, "layout_open_untitled");
    assert_eq!(call.args, json!({"projectId": project, "target": pane}));
}

#[test]
fn mirror_retain은_활성_프로젝트의_untitled_항목만_남긴다() {
    let mut mirrors = MirrorState::default();
    let active = ProjectId::new();
    let inactive = ProjectId::new();
    mirrors.request_untitled(active.clone());
    mirrors.request_untitled(inactive.clone());
    mirrors.retain(|project| project == &active);
    assert_eq!(mirrors.next_untitled_reads(), vec![active]);
    assert!(mirrors.next_untitled_reads().iter().all(|p| p != &inactive));
}

#[test]
fn flush_status는_untitled_대기를_포함한다() {
    use std::time::Duration;
    use taide_remote_web::mirror_writes::{MirrorFlushStatus, MirrorWrites};
    let mut writes = MirrorWrites::default();
    let project = ProjectId::new();
    let tab = TabId::new();
    let mut files = FileViews::new(limits()).unwrap();
    files
        .bind_untitled(project.clone(), key(&tab), tab.clone(), Some("draft"))
        .unwrap();
    let document = files.untitled_document(&tab).unwrap();
    writes.observe_untitled(project.clone(), tab.clone(), document, 1, Duration::ZERO);
    assert_eq!(writes.flush_status(), MirrorFlushStatus::Pending);
    writes
        .prepare_untitled(&project, &tab, "draft".into())
        .expect("request");
    writes.untitled_committed(&project, &tab, 1, Duration::ZERO);
    assert_eq!(writes.flush_status(), MirrorFlushStatus::Ready);
}

#[test]
fn untitled_쓰기_디바운스는_마지막_내용을_한_번만_준비한다() {
    use std::time::Duration;
    use taide_remote_web::mirror_writes::{MirrorWrites, UNTITLED_MIRROR_DEBOUNCE};
    let mut writes = MirrorWrites::default();
    let project = ProjectId::new();
    let tab = TabId::new();
    let mut files = FileViews::new(limits()).unwrap();
    files
        .bind_untitled(project.clone(), key(&tab), tab.clone(), Some("draft"))
        .unwrap();
    let document = files.untitled_document(&tab).unwrap();
    writes.observe_untitled(project.clone(), tab.clone(), document, 1, Duration::ZERO);
    assert!(writes.ready_untitled(Duration::ZERO).is_empty());
    assert_eq!(
        writes.ready_untitled(UNTITLED_MIRROR_DEBOUNCE),
        vec![(project.clone(), tab.clone())]
    );
    let request = writes
        .prepare_untitled(&project, &tab, "draft".into())
        .expect("request");
    assert_eq!(request.call().command, "file_mirror_untitled");
    assert_eq!(
        request.call().args,
        json!({"projectId": project, "tabId": tab, "content": "draft"})
    );
    let _ = InvokeError::Closed;
}
