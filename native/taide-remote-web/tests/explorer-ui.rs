use std::collections::{BTreeSet, HashMap};

use egui::{Context, Ui};
use serde_json::{Value, json};
use taide_model::error::AppError;
use taide_model::ids::{PaneId, ProjectId, ShellSlotId, TabId};
use taide_model::layout::{LAYOUT_SCHEMA_VERSION, PaneNode, ProjectLayout, Tab, TabKind};
use taide_model::project::{
    ProjectDisplay, ProjectRef, SessionShellState, ShellSlotTree, WindowChrome,
};
use taide_model::tree::TreeEntryKind;
use taide_native_ui::delete_dialog::Request as DeleteRequest;
use taide_native_ui::explorer::{
    ClipboardEntry, ClipboardMode, CreateRequest, PasteRequest, RenameRequest,
};
use taide_native_ui::shell::ExplorerMount;
use taide_native_ui::snapshot::ShellSnapshot;
use taide_native_ui::surfaces::explorer_search::ExplorerSearchSurfaces;
use taide_remote_web::explorer_ui::{ExplorerUi, MountKey, Request};
use taide_remote_web::remote_surfaces::{RemoteActions, RemoteState, RemoteSurfaces};
use taide_remote_web::{InvokeError, ResponsePayload};

const PROJECT: &str = "prj-synthetic";
const SLOT: &str = "slot-synthetic";
const PANE: &str = "pane-synthetic";
const TAB: &str = "tab-synthetic";
const ROOT: &str = "/synthetic";

#[derive(Default)]
struct Recorder {
    calls: Vec<(String, Value)>,
    explorer: ExplorerUi,
}

impl RemoteActions for Recorder {
    fn invoke(&mut self, command: &str, args: Value) -> Result<u32, InvokeError> {
        self.calls.push((command.into(), args));
        Ok(self.calls.len().try_into().unwrap())
    }

    fn notify_error(&mut self, _: AppError) {}

    fn toast_info(&mut self, _: String) {}

    fn open_keybindings(&mut self, _: &Context) -> bool {
        true
    }

    fn show_tab(&mut self, _: &mut Ui, _: &ProjectId, _: &PaneId, _: &Tab) -> bool {
        true
    }

    fn explorer_ui(&mut self) -> Option<&mut ExplorerUi> {
        Some(&mut self.explorer)
    }
}

fn project() -> ProjectId {
    ProjectId(PROJECT.into())
}

fn slot() -> ShellSlotId {
    ShellSlotId(SLOT.into())
}

fn page() -> taide_model::tree::TreeRowPage {
    serde_json::from_value(json!({
        "total": 1,
        "rows": [{
            "path": "/synthetic/src/main.rs",
            "name": "main.rs",
            "kind": "file",
            "depth": 0,
            "expanded": false,
            "hasChildren": false,
        }],
    }))
    .unwrap()
}

fn snapshot() -> ShellSnapshot {
    let project = project();
    let pane = PaneId(PANE.into());
    let slot = slot();
    ShellSnapshot {
        projects: vec![ProjectRef {
            id: project.clone(),
            root: ROOT.into(),
            name: "Synthetic".into(),
            display: ProjectDisplay::default(),
            root_missing: false,
        }],
        groups: Vec::new(),
        shell: SessionShellState {
            tree: Some(ShellSlotTree::Leaf {
                slot_id: slot.clone(),
                project_id: project.clone(),
            }),
            focused: Some(slot),
            window_chrome: WindowChrome::default(),
        },
        layouts: HashMap::from([(
            project,
            ProjectLayout {
                version: LAYOUT_SCHEMA_VERSION,
                root: PaneNode::Leaf {
                    id: pane.clone(),
                    tabs: vec![Tab {
                        id: TabId(TAB.into()),
                        kind: TabKind::File {
                            path: "/synthetic/src/main.rs".into(),
                        },
                        title: "main.rs".into(),
                        pinned: false,
                        preview: false,
                        dirty: false,
                        view_state: None,
                    }],
                    active: Some(TabId(TAB.into())),
                },
                focused_pane: pane,
                revision: 1,
                closed_tabs: Vec::new(),
                auxiliary_windows: Vec::new(),
                shell_view: Default::default(),
            },
        )]),
        hide_status_in_zen: false,
        resizer_thickness: 4.0,
        welcome_on_empty_editor: false,
    }
}

#[test]
fn tree_rows_응답은_프로젝트_slot_페이지로_반영된다() {
    let snapshot = snapshot();
    let project = project();
    let slot = slot();
    let mount = ExplorerMount::Slot(&slot);
    let key = MountKey::new(&project, mount);
    let mut recorder = Recorder::default();
    let context = Context::default();
    let mut state = RemoteState::default();
    {
        let mut surfaces = RemoteSurfaces::new(&mut recorder, &snapshot, None, &mut state);
        let frame = surfaces.begin_explorer(&project, mount);
        surfaces.finish_explorer(&context, &project, mount, frame);
    }
    assert_eq!(recorder.calls.len(), 1);
    assert_eq!(recorder.calls[0].0, "tree_rows");
    assert_eq!(
        recorder.calls[0].1,
        json!({"projectId": PROJECT, "offset": 0, "limit": null})
    );
    let result = Ok(ResponsePayload::Json(json!({
        "total": 1,
        "rows": [{
            "path": "/synthetic/src/main.rs",
            "name": "main.rs",
            "kind": "file",
            "depth": 0,
            "expanded": false,
            "hasChildren": false,
        }],
    })));
    assert!(recorder.explorer.response(1, &result));
    let page = recorder.explorer.page(&key).expect("page cached");
    assert_eq!(page.total, 1);
    assert_eq!(page.rows[0].path, "/synthetic/src/main.rs");
}

#[test]
fn toggle_요청은_tree_toggle_path_인자를_보낸다() {
    let snapshot = snapshot();
    let project = project();
    let slot = slot();
    let mount = ExplorerMount::Slot(&slot);
    let key = MountKey::new(&project, mount);
    let mut recorder = Recorder::default();
    recorder.explorer.set_page(key.clone(), page());
    let context = Context::default();
    let mut state = RemoteState::default();
    {
        let mut surfaces = RemoteSurfaces::new(&mut recorder, &snapshot, None, &mut state);
        let mut frame = surfaces.begin_explorer(&project, mount);
        frame.push(Request::Toggle {
            key: key.clone(),
            path: "/synthetic/src".into(),
        });
        surfaces.finish_explorer(&context, &project, mount, frame);
    }
    assert_eq!(
        recorder.calls,
        vec![(
            "tree_toggle".into(),
            json!({"projectId": PROJECT, "path": "/synthetic/src"})
        )]
    );
}

#[test]
fn fs_changed는_해당_프로젝트_페이지를_무효화하고_rows를_다시_요청한다() {
    let project = project();
    let slot = slot();
    let key = MountKey::new(&project, ExplorerMount::Slot(&slot));
    let mut ui = ExplorerUi::default();
    ui.set_page(key.clone(), page());
    assert!(ui.page(&key).is_some());
    let calls = ui.event("fs:changed", &json!({"projectId": PROJECT}).to_string());
    assert!(ui.page(&key).is_none());
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].0, key);
    assert_eq!(calls[0].1.command, "tree_rows");
    assert_eq!(
        calls[0].1.args,
        json!({"projectId": PROJECT, "offset": 0, "limit": null})
    );
}

#[test]
fn delete_확정은_file_delete와_deleted_path_change를_보낸다() {
    let project = project();
    let key = MountKey::new(&project, ExplorerMount::Slot(&slot()));
    let request = DeleteRequest {
        project: project.clone(),
        path: "/synthetic/a.rs".into(),
        name: "a.rs".into(),
    };
    let call = Request::Delete {
        key: key.clone(),
        request: request.clone(),
    }
    .call();
    assert_eq!(call.command, "file_delete");
    assert_eq!(call.args, json!({"path": "/synthetic/a.rs"}));

    let mut ui = ExplorerUi::default();
    ui.sent_delete(1, request);
    assert!(ui.response(1, &Ok(ResponsePayload::Json(json!({})))));
    let follow = ui.take_follow_ups();
    assert_eq!(follow.len(), 1);
    let change = follow[0].call();
    assert_eq!(change.command, "layout_apply_path_change");
    assert_eq!(
        change.args,
        json!({
            "projectId": PROJECT,
            "change": {"kind": "deleted", "path": "/synthetic/a.rs"},
        })
    );
}

#[test]
fn create는_file_create_is_dir_인자를_보낸다() {
    let project = project();
    let key = MountKey::new(&project, ExplorerMount::Slot(&slot()));
    let request = CreateRequest {
        token: 1,
        mount: None,
        path: "/synthetic/new.rs".into(),
        parent: "/synthetic".into(),
        kind: TreeEntryKind::File,
    };
    let call = Request::Create { key, request }.call();
    assert_eq!(call.command, "file_create");
    assert_eq!(
        call.args,
        json!({"path": "/synthetic/new.rs", "isDir": false})
    );
}

#[test]
fn rename은_file_rename과_renamed_path_change_인자를_보낸다() {
    let project = project();
    let key = MountKey::new(&project, ExplorerMount::Slot(&slot()));
    let request = RenameRequest {
        token: 1,
        mount: None,
        from: "/synthetic/old.rs".into(),
        to: "/synthetic/new.rs".into(),
    };
    let call = Request::Rename {
        key: key.clone(),
        request: request.clone(),
    }
    .call();
    assert_eq!(call.command, "file_rename");
    assert_eq!(
        call.args,
        json!({"from": "/synthetic/old.rs", "to": "/synthetic/new.rs"})
    );

    let mut ui = ExplorerUi::default();
    ui.sent(2, Request::Rename { key, request });
    assert!(ui.response(2, &Ok(ResponsePayload::Json(json!({})))));
    let follow = ui.take_follow_ups();
    assert_eq!(follow.len(), 2);
    let change = follow[0].call();
    assert_eq!(change.command, "layout_apply_path_change");
    assert_eq!(
        change.args,
        json!({
            "projectId": PROJECT,
            "change": {"kind": "renamed", "from": "/synthetic/old.rs", "to": "/synthetic/new.rs"},
        })
    );
    let refresh = follow[1].call();
    assert_eq!(refresh.command, "tree_refresh");
    assert_eq!(
        refresh.args,
        json!({"projectId": PROJECT, "dir": "/synthetic"})
    );
}

#[test]
fn paste는_충돌_이름을_붙인_file_copy_인자를_보낸다() {
    let project = project();
    let key = MountKey::new(&project, ExplorerMount::Slot(&slot()));
    let request = PasteRequest {
        token: 1,
        entry: ClipboardEntry {
            mode: ClipboardMode::Copy,
            path: "/synthetic/main.rs".into(),
            kind: TreeEntryKind::File,
        },
        target: "/synthetic".into(),
        sibling_names: BTreeSet::from(["main.rs".into()]),
        conflict_suffix: "copy".into(),
    };
    let call = Request::Paste { key, request }.call();
    assert_eq!(call.command, "file_copy");
    assert_eq!(
        call.args,
        json!({"from": "/synthetic/main.rs", "to": "/synthetic/main copy.rs"})
    );
}
