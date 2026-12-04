use std::collections::{HashMap, HashSet};

use egui::Context;
use serde_json::{Value, json};
use taide_model::error::AppError;
use taide_model::git::{GitBranch, GitStatus};
use taide_model::ids::{ProjectId, ShellSlotId};
use taide_native_ui::git_scm_model::{Collapsed, CommitGate, commit_gate};
use taide_native_ui::intents::git::{Intent, RowKey};
use taide_native_ui::snapshot::ShellSnapshot;

use crate::ResponsePayload;
use crate::remote_surfaces::{RemoteActions, Strings};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pending {
    Status,
    Branches,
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
    pending: HashMap<u32, (Pending, ProjectId)>,
}

impl State {
    pub fn branch(&self, project: &ProjectId) -> Option<&str> {
        self.branch.get(project).map(String::as_str)
    }

    pub fn status(&self, project: &ProjectId) -> Option<&GitStatus> {
        self.status.get(project)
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

    /// Fills the cached branch and status from a `git_status`/`git_branches` response.
    pub fn response(&mut self, seq: u32, result: &Result<ResponsePayload, Value>) {
        let Some((kind, project)) = self.pending.remove(&seq) else {
            return;
        };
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
    _snapshot: &ShellSnapshot,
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
        Intent::GenerateCommitMessage { .. }
        | Intent::DiffShown { .. }
        | Intent::ToggleDiffSideBySide(_)
        | Intent::StageHunk { .. }
        | Intent::OpenTabChanges { .. }
        | Intent::SelectCommit { .. }
        | Intent::GraphMenu { .. }
        | Intent::Revert { .. }
        | Intent::RevertHead(_)
        | Intent::RequestCreateTag { .. }
        | Intent::CreateTagOnHead { .. }
        | Intent::CreateAuxiliaryTagOnHead { .. }
        | Intent::CloseTagDialog { .. }
        | Intent::CreateTag { .. }
        | Intent::DeleteTag { .. }
        | Intent::ResizeGraph { .. }
        | Intent::OpenCommitFile { .. }
        | Intent::ClaudeDiffShown { .. }
        | Intent::ResolveClaudeDiff { .. }
        | Intent::RevertClaudeDiff { .. }
        | Intent::OpenFileHistory { .. }
        | Intent::EditorLanePress { .. }
        | Intent::ResolveHunkDiscard { .. }
        | Intent::ResolveConflict { .. }
        | Intent::CloseConflictCompare { .. }
        | Intent::ToggleBlame { .. }
        | Intent::StageSelection { .. } => {}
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
