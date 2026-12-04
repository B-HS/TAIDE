use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde::Deserialize;
use serde_json::{Value, json};
use taide_model::ids::{ProjectId, ShellSlotId};
use taide_model::tree::TreeRowPage;
use taide_native_ui::explorer::{Appearance, Explorer};
use taide_native_ui::icons::glyphs::Icons;
use taide_native_ui::shell::ExplorerMount;

use crate::InvokeError;
use crate::shell::Call;

const TREE_OFFSET: u32 = 0;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MountKey {
    Main {
        project: ProjectId,
        slot: ShellSlotId,
    },
    Auxiliary {
        project: ProjectId,
        slot: u32,
    },
}

impl MountKey {
    pub fn new(project: &ProjectId, mount: ExplorerMount<'_>) -> Self {
        match mount {
            ExplorerMount::Slot(slot) => Self::Main {
                project: project.clone(),
                slot: slot.clone(),
            },
            ExplorerMount::Auxiliary(slot) => Self::Auxiliary {
                project: project.clone(),
                slot,
            },
        }
    }

    pub fn project(&self) -> &ProjectId {
        match self {
            Self::Main { project, .. } | Self::Auxiliary { project, .. } => project,
        }
    }
}

pub struct SlotState {
    pub explorer: Explorer,
    pub mount: ShellSlotId,
    pub icons: Option<Icons>,
    pub page: Option<TreeRowPage>,
    pub appearance: Option<Appearance>,
}

pub enum Request {
    Rows {
        key: MountKey,
    },
    Toggle {
        key: MountKey,
        path: String,
    },
    Refresh {
        key: MountKey,
        dir: String,
    },
    Collapse {
        key: MountKey,
    },
    Reveal {
        key: MountKey,
        path: String,
    },
    Open {
        project: ProjectId,
        path: String,
        title: String,
        preview: bool,
    },
}

impl Request {
    pub fn call(&self) -> Call {
        match self {
            Self::Rows { key } => rows_call(key),
            Self::Toggle { key, path } => Call {
                command: "tree_toggle",
                args: json!({"projectId": key.project(), "path": path}),
            },
            Self::Refresh { key, dir } => Call {
                command: "tree_refresh",
                args: json!({"projectId": key.project(), "dir": dir}),
            },
            Self::Collapse { key } => Call {
                command: "tree_collapse_all",
                args: json!({"projectId": key.project()}),
            },
            Self::Reveal { key, path } => Call {
                command: "tree_reveal",
                args: json!({"projectId": key.project(), "path": path}),
            },
            Self::Open {
                project,
                path,
                title,
                preview,
            } => Call {
                command: "layout_open_tab",
                args: json!({
                    "projectId": project,
                    "kind": {"kind": "file", "path": path},
                    "title": title,
                    "target": Value::Null,
                    "preview": preview,
                }),
            },
        }
    }
}

pub fn rows_call(key: &MountKey) -> Call {
    Call {
        command: "tree_rows",
        args: json!({
            "projectId": key.project(),
            "offset": TREE_OFFSET,
            "limit": Value::Null,
        }),
    }
}

pub struct ExplorerFrame {
    pub slot: Option<SlotState>,
    pub requests: Vec<Request>,
    key: Option<MountKey>,
}

impl ExplorerFrame {
    pub fn empty() -> Self {
        Self {
            slot: None,
            requests: Vec::new(),
            key: None,
        }
    }

    pub fn push(&mut self, request: Request) {
        self.requests.push(request);
    }
}

enum Pending {
    Page(MountKey),
}

#[derive(Default)]
pub struct ExplorerUi {
    slots: HashMap<MountKey, SlotState>,
    requested_rows: BTreeSet<MountKey>,
    pending: BTreeMap<u32, Pending>,
    errors: Vec<String>,
}

impl ExplorerUi {
    pub fn begin(
        &mut self,
        project: &ProjectId,
        mount: ExplorerMount<'_>,
        appearance: Option<Appearance>,
    ) -> ExplorerFrame {
        let key = MountKey::new(project, mount);
        let mut slot = self.slots.remove(&key).unwrap_or_else(|| SlotState {
            explorer: Explorer::default(),
            mount: ShellSlotId::new(),
            icons: Icons::new().ok(),
            page: None,
            appearance: None,
        });
        slot.appearance = appearance;
        let mut frame = ExplorerFrame {
            slot: Some(slot),
            requests: Vec::new(),
            key: Some(key.clone()),
        };
        let has_page = frame.slot.as_ref().is_some_and(|slot| slot.page.is_some());
        if !has_page && self.requested_rows.insert(key.clone()) {
            frame.requests.push(Request::Rows { key });
        }
        frame
    }

    pub fn finish(&mut self, mut frame: ExplorerFrame) -> Vec<Request> {
        if let (Some(key), Some(slot)) = (frame.key.take(), frame.slot.take()) {
            self.slots.insert(key, slot);
        }
        std::mem::take(&mut frame.requests)
    }

    pub fn discard(&mut self, frame: ExplorerFrame) {
        if let Some(key) = frame.key {
            let _ = self.slots.remove(&key);
        }
    }

    pub fn sent(&mut self, seq: u32, request: Request) {
        match request {
            Request::Rows { key } | Request::Reveal { key, .. } => {
                self.pending.insert(seq, Pending::Page(key));
            }
            Request::Open { .. }
            | Request::Toggle { .. }
            | Request::Refresh { .. }
            | Request::Collapse { .. } => {}
        }
    }

    pub fn failed(&mut self, request: Request, error: InvokeError) {
        if let Request::Rows { key } = request {
            self.requested_rows.remove(&key);
        }
        self.errors.push(format!("{error:?}"));
    }

    pub fn response(&mut self, seq: u32, result: &Result<crate::ResponsePayload, Value>) -> bool {
        let Some(Pending::Page(key)) = self.pending.remove(&seq) else {
            return false;
        };
        self.requested_rows.remove(&key);
        if let Ok(crate::ResponsePayload::Json(value)) = result
            && let Ok(page) = serde_json::from_value::<TreeRowPage>(value.clone())
            && let Some(slot) = self.slots.get_mut(&key)
        {
            slot.page = Some(page);
        }
        true
    }

    pub fn invalidate_project(&mut self, project: &ProjectId) -> Vec<(MountKey, Call)> {
        let keys: Vec<_> = self
            .slots
            .keys()
            .filter(|key| key.project() == project)
            .cloned()
            .collect();
        for key in &keys {
            if let Some(slot) = self.slots.get_mut(key) {
                slot.page = None;
            }
            self.requested_rows.insert(key.clone());
        }
        self.pending.retain(|_, pending| match pending {
            Pending::Page(key) => !keys.contains(key),
        });
        keys.into_iter()
            .map(|key| (key.clone(), rows_call(&key)))
            .collect()
    }

    pub fn event(&mut self, name: &str, payload: &str) -> Vec<(MountKey, Call)> {
        if name != "fs:changed" && name != "fs:rescan-required" {
            return Vec::new();
        }
        let Ok(event) = serde_json::from_str::<FsEvent>(payload) else {
            return Vec::new();
        };
        self.invalidate_project(&event.project_id)
    }

    pub fn disconnected(&mut self) {
        self.requested_rows.clear();
        self.pending.clear();
    }

    pub fn take_errors(&mut self) -> Vec<String> {
        std::mem::take(&mut self.errors)
    }

    pub fn page(&self, key: &MountKey) -> Option<&TreeRowPage> {
        self.slots.get(key)?.page.as_ref()
    }

    pub fn set_page(&mut self, key: MountKey, page: TreeRowPage) {
        let slot = self.slots.entry(key).or_insert_with(|| SlotState {
            explorer: Explorer::default(),
            mount: ShellSlotId::new(),
            icons: None,
            page: None,
            appearance: None,
        });
        slot.page = Some(page);
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FsEvent {
    project_id: ProjectId,
}

pub fn reveal(
    actions: &mut dyn crate::remote_surfaces::RemoteActions,
    key: MountKey,
    path: String,
) {
    let request = Request::Reveal {
        key: key.clone(),
        path,
    };
    let call = request.call();
    if let Ok(seq) = actions.invoke(call.command, call.args)
        && let Some(ui) = actions.explorer_ui()
    {
        ui.sent(seq, request);
    }
}

pub fn ensure_rows(actions: &mut dyn crate::remote_surfaces::RemoteActions, key: MountKey) {
    let call = rows_call(&key);
    let Ok(seq) = actions.invoke(call.command, call.args) else {
        return;
    };
    if let Some(ui) = actions.explorer_ui() {
        ui.sent(seq, Request::Rows { key });
    }
}

pub fn reveal_call(project: &ProjectId, path: &str) -> Call {
    Call {
        command: "tree_reveal",
        args: json!({"projectId": project, "path": path}),
    }
}
