use egui::Context;
use taide_native_ui::intents::git::Intent;
use taide_native_ui::snapshot::ShellSnapshot;

use crate::remote_surfaces::{RemoteActions, Strings};

#[derive(Default)]
pub struct State {}

pub fn apply_intent(
    _state: &mut State,
    _actions: &mut dyn RemoteActions,
    _strings: &Strings,
    _snapshot: &ShellSnapshot,
    _context: &Context,
    intent: Intent,
) {
    match intent {
        Intent::ShowView { .. } => {}
        Intent::ShowAuxiliaryView { .. } => {}
        Intent::Shown { .. } => {}
        Intent::ToggleSection { .. } => {}
        Intent::Init(_) => {}
        Intent::Stage { .. } => {}
        Intent::Unstage { .. } => {}
        Intent::RequestDiscard { .. } => {}
        Intent::ResolveDiscard { .. } => {}
        Intent::OpenFile { .. } => {}
        Intent::OpenChanges { .. } => {}
        Intent::Select { .. } => {}
        Intent::RowMenu { .. } => {}
        Intent::CheckoutBranch { .. } => {}
        Intent::CheckoutRemoteBranch { .. } => {}
        Intent::CreateBranch { .. } => {}
        Intent::Sync(_) => {}
        Intent::StashPush(_) => {}
        Intent::StashApply { .. } => {}
        Intent::StashDrop { .. } => {}
        Intent::SetCommitMessage { .. } => {}
        Intent::RequestCommit { .. } => {}
        Intent::ResolveStageAll { .. } => {}
        Intent::GenerateCommitMessage { .. } => {}
        Intent::DiffShown { .. } => {}
        Intent::ToggleDiffSideBySide(_) => {}
        Intent::StageHunk { .. } => {}
        Intent::OpenTabChanges { .. } => {}
        Intent::SelectCommit { .. } => {}
        Intent::GraphMenu { .. } => {}
        Intent::Revert { .. } => {}
        Intent::RevertHead(_) => {}
        Intent::RequestCreateTag { .. } => {}
        Intent::CreateTagOnHead { .. } => {}
        Intent::CreateAuxiliaryTagOnHead { .. } => {}
        Intent::CloseTagDialog { .. } => {}
        Intent::CreateTag { .. } => {}
        Intent::DeleteTag { .. } => {}
        Intent::ResizeGraph { .. } => {}
        Intent::OpenCommitFile { .. } => {}
        Intent::ClaudeDiffShown { .. } => {}
        Intent::ResolveClaudeDiff { .. } => {}
        Intent::RevertClaudeDiff { .. } => {}
        Intent::OpenFileHistory { .. } => {}
        Intent::EditorLanePress { .. } => {}
        Intent::ResolveHunkDiscard { .. } => {}
        Intent::ResolveConflict { .. } => {}
        Intent::CloseConflictCompare { .. } => {}
        Intent::ToggleBlame { .. } => {}
        Intent::StageSelection { .. } => {}
    }
}
