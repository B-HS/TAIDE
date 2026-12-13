use std::collections::{HashMap, HashSet};

use egui::Context;
use serde_json::{Value, json};
use taide_model::ai::AiTextResponse;
use taide_model::error::AppError;
use taide_model::git::{
    CommitFile, DiffSides, GitBranch, GitStatus, LogEntry, StagedDiffText, TagInfo,
};
use taide_model::ids::{ProjectId, ShellSlotId, TabId};
use taide_model::layout::TabKind;
use taide_native_ui::git_scm_model::{Collapsed, CommitGate, commit_gate};
use taide_native_ui::intents::git::{Intent, RowKey};
use taide_native_ui::snapshot::ShellSnapshot;

use crate::ResponsePayload;
use crate::remote_surfaces::{RemoteActions, Strings};

const LOG_PAGE_SIZE: u32 = 100;
const HEAD_REV: &str = "HEAD";

#[derive(Clone, Debug, PartialEq, Eq)]
enum Pending {
    Status,
    Branches,
    Log,
    FileLog(String),
    CommitFiles(String),
    Tags,
    DiffFile(TabId),
    DiffStagedText(TabId),
    ShowOriginal(TabId),
    ShowModified(TabId),
    AiDiff {
        project: ProjectId,
        slot: ShellSlotId,
        request_id: String,
    },
    AiText {
        project: ProjectId,
        slot: ShellSlotId,
    },
}

#[derive(Default)]
pub struct State {
    drafts: HashMap<(ProjectId, ShellSlotId), String>,
    collapsed: HashMap<(ProjectId, ShellSlotId), Collapsed>,
    selected: HashMap<(ProjectId, ShellSlotId), Vec<RowKey>>,
    menu: HashMap<(ProjectId, ShellSlotId), RowKey>,
    discard: HashMap<(ProjectId, ShellSlotId), Vec<String>>,
    stage_all: HashSet<(ProjectId, ShellSlotId)>,
    branch: HashMap<ProjectId, String>,
    status: HashMap<ProjectId, GitStatus>,
    status_errors: HashMap<ProjectId, AppError>,
    log: HashMap<ProjectId, Vec<LogEntry>>,
    file_logs: HashMap<(ProjectId, String), Vec<LogEntry>>,
    commit_files: HashMap<(ProjectId, String), Vec<CommitFile>>,
    tags: HashMap<ProjectId, Vec<TagInfo>>,
    diff_sides: HashMap<TabId, DiffSides>,
    diff_parts: HashMap<TabId, (Option<String>, Option<String>)>,
    diff_staged_text: HashMap<TabId, String>,
    diff_side_by_side: HashMap<TabId, bool>,
    selected_commit: HashMap<(ProjectId, ShellSlotId), Option<String>>,
    graph_menu: HashMap<(ProjectId, ShellSlotId), String>,
    graph_height: HashMap<(ProjectId, ShellSlotId), Option<f32>>,
    tag_target: HashMap<(ProjectId, ShellSlotId), String>,
    next_request: u64,
    pending: HashMap<u32, (Pending, ProjectId)>,
}

impl State {
    pub fn branch(&self, project: &ProjectId) -> Option<&str> {
        self.branch.get(project).map(String::as_str)
    }

    pub fn status(&self, project: &ProjectId) -> Option<&GitStatus> {
        self.status.get(project)
    }

    /// The error of the latest `git_status` read, which the SCM view shows as "not a repository".
    pub fn status_error(&self, project: &ProjectId) -> Option<&AppError> {
        self.status_errors.get(project)
    }

    pub fn log(&self, project: &ProjectId) -> &[LogEntry] {
        self.log.get(project).map_or(&[], Vec::as_slice)
    }

    pub fn file_log(&self, project: &ProjectId, path: &str) -> &[LogEntry] {
        self.file_logs
            .get(&(project.clone(), path.to_owned()))
            .map_or(&[], Vec::as_slice)
    }

    pub fn diff_sides(&self, tab: &TabId) -> Option<&DiffSides> {
        self.diff_sides.get(tab)
    }

    pub fn is_side_by_side(&self, tab: &TabId) -> bool {
        self.diff_side_by_side.get(tab).copied().unwrap_or(true)
    }

    pub fn selected_commit(&self, project: &ProjectId, slot: &ShellSlotId) -> Option<&str> {
        self.selected_commit
            .get(&(project.clone(), slot.clone()))
            .and_then(Option::as_deref)
    }

    pub fn graph_height(&self, project: &ProjectId, slot: &ShellSlotId) -> Option<f32> {
        self.graph_height
            .get(&(project.clone(), slot.clone()))
            .copied()
            .flatten()
    }

    pub fn diff_staged_text(&self, tab: &TabId) -> Option<&str> {
        self.diff_staged_text.get(tab).map(String::as_str)
    }

    fn draft(&self, project: &ProjectId, slot: &ShellSlotId) -> String {
        self.drafts
            .get(&(project.clone(), slot.clone()))
            .cloned()
            .unwrap_or_default()
    }

    fn send(
        &mut self,
        actions: &mut dyn RemoteActions,
        command: &str,
        args: Value,
        pending: Option<(Pending, &ProjectId)>,
    ) {
        match actions.invoke(command, args) {
            Ok(seq) => {
                if let Some((kind, project)) = pending {
                    self.pending.insert(seq, (kind, project.clone()));
                }
            }
            Err(error) => actions.notify_error(AppError::Internal(format!("{command}: {error:?}"))),
        }
    }

    fn request_status(&mut self, actions: &mut dyn RemoteActions, project: &ProjectId) {
        self.send(
            actions,
            "git_status",
            json!({"projectId": project}),
            Some((Pending::Status, project)),
        );
    }

    fn request_branches(&mut self, actions: &mut dyn RemoteActions, project: &ProjectId) {
        self.send(
            actions,
            "git_branches",
            json!({"projectId": project}),
            Some((Pending::Branches, project)),
        );
    }

    fn request_log(&mut self, actions: &mut dyn RemoteActions, project: &ProjectId) {
        self.send(
            actions,
            "git_log",
            json!({"projectId": project, "skip": 0, "take": LOG_PAGE_SIZE}),
            Some((Pending::Log, project)),
        );
    }

    fn request_file_log(
        &mut self,
        actions: &mut dyn RemoteActions,
        project: &ProjectId,
        path: &str,
    ) {
        self.send(
            actions,
            "git_file_log",
            json!({"projectId": project, "path": path, "skip": 0, "take": LOG_PAGE_SIZE}),
            Some((Pending::FileLog(path.to_owned()), project)),
        );
    }

    fn request_commit_files(
        &mut self,
        actions: &mut dyn RemoteActions,
        project: &ProjectId,
        rev: &str,
    ) {
        self.send(
            actions,
            "git_commit_files",
            json!({"projectId": project, "rev": rev}),
            Some((Pending::CommitFiles(rev.to_owned()), project)),
        );
    }

    fn request_tags(&mut self, actions: &mut dyn RemoteActions, project: &ProjectId) {
        self.send(
            actions,
            "git_tags",
            json!({"projectId": project}),
            Some((Pending::Tags, project)),
        );
    }

    fn request_diff_file(
        &mut self,
        actions: &mut dyn RemoteActions,
        project: &ProjectId,
        tab: &TabId,
        path: String,
        staged: bool,
        before_path: Option<String>,
    ) {
        self.send(
            actions,
            "git_diff_file",
            json!({
                "projectId": project,
                "path": path,
                "mode": if staged { "indexVsHead" } else { "workdirVsIndex" },
                "beforePath": before_path,
            }),
            Some((Pending::DiffFile(tab.clone()), project)),
        );
    }

    fn request_show_file(
        &mut self,
        actions: &mut dyn RemoteActions,
        project: &ProjectId,
        tab: &TabId,
        rev: String,
        path: String,
        is_original: bool,
    ) {
        self.send(
            actions,
            "git_show_file",
            json!({"projectId": project, "rev": rev, "path": path}),
            Some((
                if is_original {
                    Pending::ShowOriginal(tab.clone())
                } else {
                    Pending::ShowModified(tab.clone())
                },
                project,
            )),
        );
    }

    /// Applies a server push: a status push re-reads the status (which carries the branch), and a
    /// refs push re-reads the branch list.
    pub fn event(&mut self, name: &str, payload: &str, actions: &mut dyn RemoteActions) {
        let Ok(event) = serde_json::from_str::<GitEvent>(payload) else {
            return;
        };
        match name {
            "git:status-changed" => self.request_status(actions, &event.project_id),
            "git:refs-changed" => self.request_branches(actions, &event.project_id),
            _ => {}
        }
    }

    fn store_diff_part(&mut self, tab: TabId, value: Value, is_original: bool) {
        let Ok(text) = serde_json::from_value::<String>(value) else {
            return;
        };
        let parts = self.diff_parts.entry(tab.clone()).or_default();
        if is_original {
            parts.0 = Some(text);
        } else {
            parts.1 = Some(text);
        }
        if let (Some(original), Some(modified)) = (&parts.0, &parts.1) {
            self.diff_sides.insert(
                tab,
                DiffSides {
                    original: original.clone(),
                    modified: modified.clone(),
                    language_id: String::new(),
                },
            );
        }
    }

    /// Fills the cached branch and status from a `git_status`/`git_branches` response.
    pub fn response(&mut self, seq: u32, result: &Result<ResponsePayload, Value>) {
        self.apply_response(seq, result, None);
    }

    /// Applies a response that may need to issue a follow-up request (the AI commit message chain).
    pub fn response_with(
        &mut self,
        seq: u32,
        result: &Result<ResponsePayload, Value>,
        actions: &mut dyn RemoteActions,
    ) {
        self.apply_response(seq, result, Some(actions));
    }

    fn apply_response(
        &mut self,
        seq: u32,
        result: &Result<ResponsePayload, Value>,
        actions: Option<&mut dyn RemoteActions>,
    ) {
        let Some((kind, project)) = self.pending.remove(&seq) else {
            return;
        };
        if let (Pending::Status, Err(value)) = (&kind, result) {
            self.status.remove(&project);
            self.status_errors
                .insert(project, crate::remote_surfaces::rejected_error(value));
            return;
        }
        let Ok(ResponsePayload::Json(value)) = result else {
            return;
        };
        match kind {
            Pending::Status => {
                let Ok(status) = serde_json::from_value::<GitStatus>(value.clone()) else {
                    return;
                };
                if let Some(branch) = &status.branch {
                    self.branch.insert(project.clone(), branch.clone());
                }
                self.status_errors.remove(&project);
                self.status.insert(project, status);
            }
            Pending::Branches => {
                let Ok(branches) = serde_json::from_value::<Vec<GitBranch>>(value.clone()) else {
                    return;
                };
                if let Some(head) = branches.iter().find(|branch| branch.is_head) {
                    self.branch.insert(project, head.name.clone());
                }
            }
            Pending::Log => {
                if let Ok(entries) = serde_json::from_value::<Vec<LogEntry>>(value.clone()) {
                    self.log.insert(project, entries);
                }
            }
            Pending::FileLog(path) => {
                if let Ok(entries) = serde_json::from_value::<Vec<LogEntry>>(value.clone()) {
                    self.file_logs.insert((project, path), entries);
                }
            }
            Pending::CommitFiles(rev) => {
                if let Ok(files) = serde_json::from_value::<Vec<CommitFile>>(value.clone()) {
                    self.commit_files.insert((project, rev), files);
                }
            }
            Pending::Tags => {
                if let Ok(tags) = serde_json::from_value::<Vec<TagInfo>>(value.clone()) {
                    self.tags.insert(project, tags);
                }
            }
            Pending::DiffFile(tab) => {
                if let Ok(sides) = serde_json::from_value::<DiffSides>(value.clone()) {
                    self.diff_sides.insert(tab, sides);
                }
            }
            Pending::DiffStagedText(tab) => {
                if let Ok(staged) = serde_json::from_value::<StagedDiffText>(value.clone()) {
                    self.diff_staged_text.insert(tab, staged.diff_text);
                }
            }
            Pending::ShowOriginal(tab) => self.store_diff_part(tab, value.clone(), true),
            Pending::ShowModified(tab) => self.store_diff_part(tab, value.clone(), false),
            Pending::AiDiff {
                project,
                slot,
                request_id,
            } => {
                let Ok(staged) = serde_json::from_value::<StagedDiffText>(value.clone()) else {
                    return;
                };
                let Some(actions) = actions else {
                    return;
                };
                let recent = taide_native_ui::git_commit::recent_commits(
                    self.log.get(&project).map_or(&[], Vec::as_slice),
                );
                let owner = format!("remote:{}", slot.0);
                self.send(
                    actions,
                    "ai_commit_message",
                    json!({
                        "request": {
                            "requestId": request_id,
                            "owner": owner,
                            "provider": null,
                            "model": null,
                            "diffText": staged.diff_text,
                            "recentCommits": recent,
                        }
                    }),
                    Some((
                        Pending::AiText {
                            project: project.clone(),
                            slot,
                        },
                        &project,
                    )),
                );
            }
            Pending::AiText { project, slot } => {
                if let Ok(response) = serde_json::from_value::<AiTextResponse>(value.clone())
                    && let Some(text) = response.text
                {
                    self.drafts.insert((project, slot), text);
                }
            }
        }
    }
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct GitEvent {
    project_id: ProjectId,
}

pub fn apply_intent(
    state: &mut State,
    actions: &mut dyn RemoteActions,
    _strings: &Strings,
    snapshot: &ShellSnapshot,
    context: &Context,
    intent: Intent,
) {
    match intent {
        Intent::ShowView { project, slot } => {
            state.collapsed.entry((project, slot)).or_insert_with(empty);
        }
        Intent::ShowAuxiliaryView { .. } => {}
        Intent::Shown { project, slot } => {
            state
                .collapsed
                .entry((project.clone(), slot))
                .or_insert_with(empty);
            state.request_status(actions, &project);
            state.request_branches(actions, &project);
            state.request_log(actions, &project);
            state.request_tags(actions, &project);
            context.request_repaint();
        }
        Intent::ToggleSection {
            project,
            slot,
            section,
        } => {
            let collapsed = state.collapsed.entry((project, slot)).or_insert_with(empty);
            *collapsed = collapsed.toggled(section);
            context.request_repaint();
        }
        Intent::Init(project) => {
            state.send(actions, "git_init", json!({"projectId": project}), None);
            state.request_status(actions, &project);
            state.request_branches(actions, &project);
            state.request_log(actions, &project);
            state.request_tags(actions, &project);
        }
        Intent::Stage { project, paths } => state.send(
            actions,
            "git_stage",
            json!({"projectId": project, "paths": paths}),
            None,
        ),
        Intent::Unstage { project, paths } => state.send(
            actions,
            "git_unstage",
            json!({"projectId": project, "paths": paths}),
            None,
        ),
        Intent::RequestDiscard {
            project,
            slot,
            paths,
        } => {
            state.discard.insert((project, slot), paths);
            context.request_repaint();
        }
        Intent::ResolveDiscard {
            project,
            slot,
            confirmed,
        } => {
            if let Some(paths) = state.discard.remove(&(project.clone(), slot))
                && confirmed
            {
                state.send(
                    actions,
                    "git_discard",
                    json!({"projectId": project, "paths": paths}),
                    None,
                );
            }
            context.request_repaint();
        }
        Intent::OpenFile { .. } | Intent::OpenChanges { .. } => {}
        Intent::Select {
            project,
            slot,
            selected,
            anchor: _,
        } => {
            state.selected.insert((project, slot), selected);
            context.request_repaint();
        }
        Intent::RowMenu {
            project,
            slot,
            target,
        } => {
            state.menu.insert((project, slot), target);
            context.request_repaint();
        }
        Intent::CheckoutBranch { project, name } => state.send(
            actions,
            "git_branch_checkout",
            json!({"projectId": project, "name": name}),
            None,
        ),
        Intent::CheckoutRemoteBranch {
            project,
            remote_ref,
        } => state.send(
            actions,
            "git_checkout_remote_branch",
            json!({"projectId": project, "remoteRef": remote_ref}),
            None,
        ),
        Intent::CreateBranch { project, name } => state.send(
            actions,
            "git_branch_create",
            json!({"projectId": project, "name": name, "checkout": true}),
            None,
        ),
        Intent::Sync(project) => {
            state.send(actions, "git_pull", json!({"projectId": project}), None)
        }
        Intent::StashPush(project) => state.send(
            actions,
            "git_stash_push",
            json!({"projectId": project, "message": Value::Null}),
            None,
        ),
        Intent::StashApply { project, index } => state.send(
            actions,
            "git_stash_apply",
            json!({"projectId": project, "index": index}),
            None,
        ),
        Intent::StashDrop { project, index } => state.send(
            actions,
            "git_stash_drop",
            json!({"projectId": project, "index": index}),
            None,
        ),
        Intent::SetCommitMessage {
            project,
            slot,
            message,
        } => {
            state.drafts.insert((project, slot), message);
            context.request_repaint();
        }
        Intent::RequestCommit { project, slot } => {
            request_commit(state, actions, project, slot, context);
        }
        Intent::ResolveStageAll {
            project,
            slot,
            confirmed,
        } => {
            let was_pending = state.stage_all.remove(&(project.clone(), slot.clone()));
            if !was_pending || !confirmed {
                context.request_repaint();
                return;
            }
            let gate = commit_gate(
                state
                    .status
                    .get(&project)
                    .map_or(&[][..], |status| status.rows.as_slice()),
            );
            if gate != CommitGate::BlockedByConflicts {
                commit(
                    state,
                    actions,
                    &project,
                    &slot,
                    gate == CommitGate::ConfirmStageAll,
                );
            }
            context.request_repaint();
        }
        Intent::SelectCommit {
            project,
            slot,
            commit,
        } => {
            state
                .selected_commit
                .insert((project.clone(), slot), commit.clone());
            if let Some(rev) = &commit {
                state.request_commit_files(actions, &project, rev);
            }
            context.request_repaint();
        }
        Intent::GraphMenu {
            project,
            slot,
            commit,
        } => {
            state.graph_menu.insert((project.clone(), slot), commit);
            state.request_tags(actions, &project);
            context.request_repaint();
        }
        Intent::ResizeGraph {
            project,
            slot,
            height,
        } => {
            state.graph_height.insert((project, slot), height);
            context.request_repaint();
        }
        Intent::OpenFileHistory { project, path } => {
            state.request_file_log(actions, &project, &path);
        }
        Intent::OpenCommitFile {
            project,
            kind,
            title,
        } => {
            open_tab(actions, snapshot, &project, kind, title, true, None);
        }
        Intent::OpenTabChanges {
            project,
            path,
            title,
            window,
        } => {
            open_tab(
                actions,
                snapshot,
                &project,
                TabKind::Diff {
                    path,
                    staged: false,
                    compare_with: None,
                    rev: None,
                    parent_rev: None,
                    before_path: None,
                },
                title,
                true,
                window,
            );
        }
        Intent::GenerateCommitMessage { project, slot } => {
            let request_id = format!("remote-{}-{}", slot.0, state.next_request);
            state.next_request = state.next_request.saturating_add(1);
            state.send(
                actions,
                "git_diff_staged_text",
                json!({"projectId": project}),
                Some((
                    Pending::AiDiff {
                        project: project.clone(),
                        slot,
                        request_id,
                    },
                    &project,
                )),
            );
            context.request_repaint();
        }
        Intent::ResolveClaudeDiff {
            tab: _,
            request_id,
            content,
        } => {
            let outcome = if content.is_some() {
                "saved"
            } else {
                "rejected"
            };
            state.send(
                actions,
                "ide_resolve_diff",
                json!({
                    "requestId": request_id,
                    "outcome": outcome,
                    "content": content,
                }),
                None,
            );
        }
        Intent::StageSelection { pane, tab } => {
            if let Some((project, path, start, end)) = actions.git_stage_selection(&pane, &tab) {
                state.send(
                    actions,
                    "git_stage_lines",
                    json!({
                        "projectId": project,
                        "path": path,
                        "lineStart": start,
                        "lineEnd": end,
                    }),
                    None,
                );
            }
        }
        Intent::DiffShown {
            project,
            tab,
            path,
            staged,
            compare_with,
            before_path,
            rev,
            parent_rev,
        } => {
            state.diff_side_by_side.entry(tab.clone()).or_insert(true);
            if let Some(rev) = rev {
                let original_path = before_path.clone().unwrap_or_else(|| path.clone());
                let original_rev = parent_rev.unwrap_or_else(|| rev.clone());
                state.request_show_file(actions, &project, &tab, original_rev, original_path, true);
                state.request_show_file(actions, &project, &tab, rev, path, false);
            } else if compare_with.is_none() {
                state.request_diff_file(actions, &project, &tab, path, staged, before_path);
                if staged {
                    state.send(
                        actions,
                        "git_diff_staged_text",
                        json!({"projectId": project}),
                        Some((Pending::DiffStagedText(tab), &project)),
                    );
                }
            }
            context.request_repaint();
        }
        Intent::ToggleDiffSideBySide(tab) => {
            let current = state.is_side_by_side(&tab);
            state.diff_side_by_side.insert(tab, !current);
            context.request_repaint();
        }
        Intent::StageHunk {
            project,
            path,
            start,
            end,
            staged,
        } => {
            let command = if staged {
                "git_unstage_hunk"
            } else {
                "git_stage_hunk"
            };
            state.send(
                actions,
                command,
                json!({
                    "projectId": project,
                    "path": path,
                    "hunkStart": start,
                    "hunkEnd": end,
                }),
                None,
            );
        }
        Intent::Revert { project, rev } => state.send(
            actions,
            "git_revert_commit",
            json!({"projectId": project, "rev": rev}),
            None,
        ),
        Intent::RevertHead(project) => state.send(
            actions,
            "git_revert_commit",
            json!({"projectId": project, "rev": HEAD_REV}),
            None,
        ),
        Intent::RequestCreateTag {
            project,
            slot,
            target,
        } => {
            state.tag_target.insert((project, slot), target);
            context.request_repaint();
        }
        Intent::CreateTagOnHead { project, slot } => {
            state.tag_target.insert((project, slot), "HEAD".into());
            context.request_repaint();
        }
        Intent::CloseTagDialog { project, slot } => {
            state.tag_target.remove(&(project, slot));
            context.request_repaint();
        }
        Intent::CreateTag {
            project,
            slot,
            name,
            message,
        } => {
            let target = state
                .tag_target
                .get(&(project.clone(), slot.clone()))
                .cloned()
                .unwrap_or_else(|| "HEAD".into());
            state.tag_target.remove(&(project.clone(), slot));
            let message = if message.is_empty() {
                Value::Null
            } else {
                Value::String(message)
            };
            state.send(
                actions,
                "git_tag_create",
                json!({
                    "projectId": project,
                    "name": name,
                    "target": target,
                    "opts": {"annotated": true, "message": message},
                }),
                None,
            );
        }
        Intent::DeleteTag { project, name } => state.send(
            actions,
            "git_tag_delete",
            json!({"projectId": project, "name": name}),
            None,
        ),
        Intent::CreateAuxiliaryTagOnHead { .. }
        | Intent::ClaudeDiffShown { .. }
        | Intent::RevertClaudeDiff { .. }
        | Intent::EditorLanePress { .. }
        | Intent::ResolveHunkDiscard { .. }
        | Intent::ResolveConflict { .. }
        | Intent::CloseConflictCompare { .. }
        | Intent::ToggleBlame { .. } => {}
    }
}

fn open_tab(
    actions: &mut dyn RemoteActions,
    snapshot: &ShellSnapshot,
    project: &ProjectId,
    kind: TabKind,
    title: String,
    preview: bool,
    window: Option<u32>,
) {
    let Some(layout) = snapshot.layouts.get(project) else {
        return;
    };
    let target = window
        .and_then(|slot| {
            layout
                .auxiliary_windows
                .iter()
                .find(|window| window.slot == slot)
                .map(|window| window.focused_pane.clone())
        })
        .unwrap_or_else(|| layout.focused_pane.clone());
    let args = json!({
        "projectId": project,
        "kind": kind,
        "title": title,
        "target": target,
        "preview": preview,
    });
    if actions.invoke("layout_open_tab", args).is_err() {
        actions.notify_error(AppError::Internal("layout_open_tab failed".into()));
    }
}

fn request_commit(
    state: &mut State,
    actions: &mut dyn RemoteActions,
    project: ProjectId,
    slot: ShellSlotId,
    context: &Context,
) {
    let gate = commit_gate(
        state
            .status
            .get(&project)
            .map_or(&[][..], |status| status.rows.as_slice()),
    );
    match gate {
        CommitGate::BlockedByConflicts => {}
        CommitGate::ConfirmStageAll => {
            state.stage_all.insert((project, slot));
        }
        CommitGate::Commit => commit(state, actions, &project, &slot, false),
    }
    context.request_repaint();
}

fn commit(
    state: &mut State,
    actions: &mut dyn RemoteActions,
    project: &ProjectId,
    slot: &ShellSlotId,
    stage_all: bool,
) {
    let message = state.draft(project, slot);
    state.send(
        actions,
        "git_commit",
        json!({
            "projectId": project,
            "message": message,
            "opts": {"amend": false, "stageAll": stage_all},
        }),
        None,
    );
}

fn empty() -> Collapsed {
    Collapsed::from_ids(&[])
}
