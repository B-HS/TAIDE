use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde::Deserialize;
use serde_json::{Value, json};
use taide_model::file::MirrorEntry;
use taide_model::ids::{ProjectId, TabId};
use taide_model::layout::ProjectLayout;

use crate::shell::{Call, Failure};
use crate::{InvokeError, ResponsePayload};

const DRIVE_PREFIX_BYTES: usize = 2;

#[derive(Debug, Clone, PartialEq, Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UntitledMirror {
    pub tab_id: TabId,
    pub content: String,
    pub saved_at_ms: f64,
}

#[derive(Default)]
struct UntitledEntry {
    mirrors: Option<Vec<UntitledMirror>>,
    failure: Option<Failure>,
}

#[derive(Default)]
struct Entry {
    mirrors: Option<Vec<MirrorEntry>>,
    failure: Option<Failure>,
}

struct Pending {
    project: ProjectId,
    valid: bool,
}

#[derive(Default)]
pub struct MirrorState {
    entries: BTreeMap<ProjectId, Entry>,
    untitled: BTreeMap<ProjectId, UntitledEntry>,
    dirty: BTreeSet<ProjectId>,
    untitled_dirty: BTreeSet<ProjectId>,
    pending: BTreeMap<u32, Pending>,
    untitled_pending: BTreeMap<u32, ProjectId>,
    auxiliary_slots: BTreeMap<ProjectId, BTreeSet<u32>>,
}

impl MirrorState {
    pub fn request(&mut self, project: ProjectId) {
        if !self.entries.contains_key(&project) {
            self.entries.insert(project.clone(), Entry::default());
            self.dirty.insert(project);
        }
    }

    pub fn mirrors(&self, project: &ProjectId) -> Option<&[MirrorEntry]> {
        let entry = self.entries.get(project)?;
        if self.dirty.contains(project) || entry.failure.is_some() {
            return None;
        }
        entry.mirrors.as_deref()
    }

    pub fn failure(&self, project: &ProjectId) -> Option<&Failure> {
        self.entries.get(project)?.failure.as_ref()
    }

    pub fn record_write(&mut self, project: &ProjectId, mirror: MirrorEntry) {
        self.invalidate_pending(project);
        if let Some(mirrors) = self
            .entries
            .get_mut(project)
            .and_then(|entry| entry.mirrors.as_mut())
        {
            mirrors.retain(|entry| entry.path != mirror.path);
            mirrors.push(mirror);
        }
    }

    pub fn settle_path(&mut self, project: &ProjectId, path: &str) {
        self.invalidate_pending(project);
        if let Some(mirrors) = self
            .entries
            .get_mut(project)
            .and_then(|entry| entry.mirrors.as_mut())
        {
            mirrors.retain(|entry| entry.path != path);
        }
    }

    fn invalidate_pending(&mut self, project: &ProjectId) {
        if self
            .pending
            .values()
            .any(|pending| &pending.project == project)
        {
            self.refresh(project);
        }
    }

    pub fn refresh(&mut self, project: &ProjectId) {
        if let Some(entry) = self.entries.get_mut(project) {
            entry.failure = None;
            self.dirty.insert(project.clone());
            for pending in self
                .pending
                .values_mut()
                .filter(|pending| &pending.project == project)
            {
                pending.valid = false;
            }
        }
    }

    pub fn refresh_all(&mut self) {
        for project in self.entries.keys().cloned().collect::<Vec<_>>() {
            self.refresh(&project);
        }
        for (project, entry) in &mut self.untitled {
            entry.failure = None;
            self.untitled_dirty.insert(project.clone());
        }
    }

    pub fn event(&mut self, name: &str) {
        if name == "fs:rescan-required" {
            self.refresh_all();
        }
    }

    pub fn reconcile_layouts(&mut self, layouts: &HashMap<ProjectId, ProjectLayout>) {
        for project in self.entries.keys().cloned().collect::<Vec<_>>() {
            let Some(layout) = layouts.get(&project) else {
                continue;
            };
            let slots = layout
                .auxiliary_windows
                .iter()
                .map(|window| window.slot)
                .collect::<BTreeSet<_>>();
            if self
                .auxiliary_slots
                .get(&project)
                .is_some_and(|previous| previous.iter().any(|slot| !slots.contains(slot)))
            {
                self.refresh(&project);
            }
            self.auxiliary_slots.insert(project, slots);
        }
    }

    pub fn request_untitled(&mut self, project: ProjectId) {
        if !self.untitled.contains_key(&project) {
            self.untitled
                .insert(project.clone(), UntitledEntry::default());
        }
        self.untitled_dirty.insert(project);
    }

    pub fn untitled_mirrors(&self, project: &ProjectId) -> Option<&[UntitledMirror]> {
        let entry = self.untitled.get(project)?;
        if self.untitled_dirty.contains(project) || entry.failure.is_some() {
            return None;
        }
        entry.mirrors.as_deref()
    }

    pub fn next_untitled_reads(&self) -> Vec<ProjectId> {
        self.untitled_dirty
            .iter()
            .filter(|project| {
                !self
                    .untitled_pending
                    .values()
                    .any(|pending| pending == *project)
            })
            .cloned()
            .collect()
    }

    pub fn untitled_read_call(project: &ProjectId) -> Call {
        Call {
            command: "file_list_untitled_mirrors",
            args: json!({"projectId": project}),
        }
    }

    pub fn untitled_sent(&mut self, project: ProjectId, seq: u32) {
        self.untitled_dirty.remove(&project);
        if let Some(entry) = self.untitled.get_mut(&project) {
            entry.failure = None;
            entry.mirrors = None;
        }
        self.untitled_pending.insert(seq, project);
    }

    pub fn untitled_invocation_failed(&mut self, project: ProjectId, error: InvokeError) {
        self.untitled_dirty.remove(&project);
        if let Some(entry) = self.untitled.get_mut(&project) {
            entry.failure = Some(Failure::Invocation(error));
        }
    }

    fn untitled_response(&mut self, seq: u32, result: &Result<ResponsePayload, Value>) -> bool {
        let Some(project) = self.untitled_pending.remove(&seq) else {
            return false;
        };
        if self.untitled_dirty.contains(&project) {
            return true;
        }
        let Some(entry) = self.untitled.get_mut(&project) else {
            return true;
        };
        let parsed = match result {
            Ok(ResponsePayload::Json(value)) => {
                serde_json::from_value::<Vec<UntitledMirror>>(value.clone())
                    .map_err(|_| Failure::MalformedResponse)
            }
            Ok(ResponsePayload::Binary(_)) => Err(Failure::MalformedResponse),
            Err(error) => Err(Failure::Remote(error.clone())),
        };
        match parsed {
            Ok(mirrors) => {
                entry.mirrors = Some(mirrors);
                entry.failure = None;
            }
            Err(error) => entry.failure = Some(error),
        }
        true
    }

    pub fn record_untitled_write(&mut self, project: &ProjectId, mirror: UntitledMirror) {
        if let Some(mirrors) = self
            .untitled
            .get_mut(project)
            .and_then(|entry| entry.mirrors.as_mut())
        {
            mirrors.retain(|entry| entry.tab_id != mirror.tab_id);
            mirrors.push(mirror);
        }
    }

    pub fn settle_untitled(&mut self, project: &ProjectId, tab: &TabId) {
        if let Some(mirrors) = self
            .untitled
            .get_mut(project)
            .and_then(|entry| entry.mirrors.as_mut())
        {
            mirrors.retain(|entry| &entry.tab_id != tab);
        }
    }

    pub fn untitled_ready(&self, project: &ProjectId) -> bool {
        self.untitled.get(project).is_some_and(|entry| {
            !self.untitled_dirty.contains(project)
                && (entry.mirrors.is_some() || entry.failure.is_some())
        })
    }

    pub fn untitled_projects(&self) -> BTreeSet<ProjectId> {
        self.untitled.keys().cloned().collect()
    }

    pub fn retain(&mut self, mut active: impl FnMut(&ProjectId) -> bool) {
        let projects = self
            .entries
            .keys()
            .chain(self.untitled.keys())
            .cloned()
            .collect::<BTreeSet<_>>();
        let active = projects
            .into_iter()
            .filter(|project| active(project))
            .collect::<BTreeSet<_>>();
        self.entries.retain(|project, _| active.contains(project));
        self.untitled.retain(|project, _| active.contains(project));
        self.auxiliary_slots
            .retain(|project, _| self.entries.contains_key(project));
        self.dirty
            .retain(|project| self.entries.contains_key(project));
        self.untitled_dirty
            .retain(|project| self.untitled.contains_key(project));
        for pending in self.pending.values_mut() {
            if !self.entries.contains_key(&pending.project) {
                pending.valid = false;
            }
        }
    }

    pub fn next_reads(&self) -> Vec<ProjectId> {
        self.dirty
            .iter()
            .filter(|project| {
                !self
                    .pending
                    .values()
                    .any(|pending| &pending.project == *project)
            })
            .cloned()
            .collect()
    }

    pub fn read_call(project: &ProjectId) -> Call {
        Call {
            command: "file_list_mirrors",
            args: json!({"projectId": project}),
        }
    }

    pub fn sent(&mut self, project: ProjectId, seq: u32) {
        self.dirty.remove(&project);
        if let Some(entry) = self.entries.get_mut(&project) {
            entry.failure = None;
            entry.mirrors = None;
        }
        self.pending.insert(
            seq,
            Pending {
                project,
                valid: true,
            },
        );
    }

    pub fn invocation_failed(&mut self, project: ProjectId, error: InvokeError) {
        self.dirty.remove(&project);
        if let Some(entry) = self.entries.get_mut(&project) {
            entry.failure = Some(Failure::Invocation(error));
        }
    }

    pub fn response(&mut self, seq: u32, result: &Result<ResponsePayload, Value>) -> bool {
        if self.untitled_response(seq, result) {
            return true;
        }
        let Some(pending) = self.pending.remove(&seq) else {
            return false;
        };
        if !pending.valid || self.dirty.contains(&pending.project) {
            return true;
        }
        let Some(entry) = self.entries.get_mut(&pending.project) else {
            return true;
        };
        let parsed = match result {
            Ok(ResponsePayload::Json(value)) => {
                serde_json::from_value::<Vec<MirrorEntry>>(value.clone())
                    .map_err(|_| Failure::MalformedResponse)
            }
            Ok(ResponsePayload::Binary(_)) => Err(Failure::MalformedResponse),
            Err(error) => Err(Failure::Remote(error.clone())),
        };
        match parsed {
            Ok(mirrors) => {
                entry.mirrors = Some(mirrors);
                entry.failure = None;
            }
            Err(error) => {
                entry.failure = Some(error);
            }
        }
        true
    }

    pub fn disconnected(&mut self) {
        self.pending.clear();
        self.dirty.clear();
        self.untitled_pending.clear();
        self.untitled_dirty.clear();
        for entry in self.entries.values_mut() {
            entry.failure = Some(Failure::Invocation(InvokeError::Closed));
        }
        for entry in self.untitled.values_mut() {
            entry.failure = Some(Failure::Invocation(InvokeError::Closed));
        }
    }
}

pub fn is_within_root(path: &str, root: &str) -> bool {
    let path = normalized_path(path);
    let root = normalized_path(root);
    path == root || path.starts_with(&format!("{root}/"))
}

fn normalized_path(path: &str) -> String {
    let unified = path.replace('\\', "/");
    let bytes = unified.as_bytes();
    let drive = bytes.first().is_some_and(u8::is_ascii_alphabetic)
        && bytes.get(1) == Some(&b':')
        && (bytes.len() == DRIVE_PREFIX_BYTES || bytes.get(DRIVE_PREFIX_BYTES) == Some(&b'/'));
    let (anchor, rest) = if drive {
        unified.split_at(DRIVE_PREFIX_BYTES)
    } else if unified.starts_with('/') {
        unified.split_at(1)
    } else {
        ("", unified.as_str())
    };
    let mut segments = Vec::new();
    for segment in rest.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                segments.pop();
            }
            _ => segments.push(segment),
        }
    }
    match anchor {
        "" => segments.join("/"),
        "/" => format!("/{}", segments.join("/")),
        _ => format!("{anchor}/{}", segments.join("/")),
    }
}
