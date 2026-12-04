use std::collections::HashMap;

use egui::{Context, RawInput, Rect, Vec2, pos2};
use serde_json::{Value, json};
use taide_model::error::AppError;
use taide_model::git::{GitChangeKind, GitStatus, StatusRow};
use taide_model::ids::{PaneId, ProjectGroupId, ProjectId, ShellSlotId, TabId};
use taide_model::layout::{
    DropEdge, LAYOUT_SCHEMA_VERSION, PaneNode, ProjectLayout, Tab, TabKind, TabWindowTarget,
};
use taide_model::project::{
    ProjectDisplay, ProjectDisplayPatch, ProjectRef, SessionShellState, ShellSlotEdge,
    ShellSlotTree, WindowChrome,
};
use taide_model::theme::ResolvedTheme;
use taide_native_ui::commands::{ShellIntent, ShellMutation};
use taide_native_ui::intents::git::Intent as GitIntent;
use taide_native_ui::presentation;
use taide_native_ui::shell::{NativeShell, WindowScope};
use taide_native_ui::snapshot::ShellSnapshot;
use taide_native_ui::surfaces::git::GitSurfaces;

use crate::remote_surfaces::{RemoteActions, RemoteState, RemoteSurfaces};

const PROJECT: &str = "prj-synthetic";
const PANE: &str = "pane-synthetic";
const SLOT: &str = "slot-synthetic";
const TAB: &str = "tab-synthetic";
const SETTINGS_TAB: &str = "tab-settings";
const GROUP: &str = "group-synthetic";
const ROOT: &str = "/synthetic";
const PATH: &str = "/synthetic/src/main.rs";
const SCREEN_WIDTH: f32 = 1280.0;
const SCREEN_HEIGHT: f32 = 720.0;

#[derive(Default)]
struct Recorder {
    calls: Vec<(String, Value)>,
    toasts: Vec<String>,
    errors: Vec<String>,
    copy_fails: bool,
    tabs: Vec<(ProjectId, PaneId, TabId)>,
}

impl RemoteActions for Recorder {
    fn invoke(&mut self, command: &str, args: Value) -> Result<u32, crate::InvokeError> {
        self.calls.push((command.into(), args));
        Ok(self.calls.len().try_into().unwrap())
    }

    fn notify_error(&mut self, _: AppError) {}

    fn toast_info(&mut self, message: String) {
        self.toasts.push(message);
    }

    fn toast_error(&mut self, message: String) {
        self.errors.push(message);
    }

    fn copy_text(&mut self, _: &str) -> Result<(), ()> {
        if self.copy_fails { Err(()) } else { Ok(()) }
    }

    fn open_keybindings(&mut self, _: &Context) -> bool {
        true
    }

    fn show_tab(
        &mut self,
        _: &mut egui::Ui,
        project: &ProjectId,
        pane: &PaneId,
        tab: &Tab,
    ) -> bool {
        self.tabs
            .push((project.clone(), pane.clone(), tab.id.clone()));
        true
    }

    fn git_stage_selection(
        &self,
        pane: &PaneId,
        tab: &taide_model::ids::TabId,
    ) -> Option<(ProjectId, String, u32, u32)> {
        (pane == &PaneId(PANE.into()) && tab == &taide_model::ids::TabId(TAB.into()))
            .then(|| (project(), "/synthetic/a.txt".into(), 2, 4))
    }
}

fn project() -> ProjectId {
    ProjectId(PROJECT.into())
}

fn tab(id: &str, kind: TabKind, title: &str) -> Tab {
    Tab {
        id: TabId(id.into()),
        kind,
        title: title.into(),
        pinned: false,
        preview: false,
        dirty: false,
        view_state: None,
    }
}

fn snapshot() -> ShellSnapshot {
    let project = project();
    let pane = PaneId(PANE.into());
    let slot = ShellSlotId(SLOT.into());
    let file = tab(TAB, TabKind::File { path: PATH.into() }, "main.rs");
    let settings = tab(SETTINGS_TAB, TabKind::Settings, "Settings");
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
            project.clone(),
            ProjectLayout {
                version: LAYOUT_SCHEMA_VERSION,
                root: PaneNode::Leaf {
                    id: pane.clone(),
                    tabs: vec![file, settings],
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

fn theme() -> ResolvedTheme {
    let keys = [
        "app.background",
        "app.foreground",
        "appSidebar.background",
        "appSidebar.iconDefault",
        "app.border",
        "app.focusBorder",
        "tabBar.tabActiveBackground",
        "tabBar.tabInactiveBackground",
        "tabBar.tabActiveIndicator",
        "editor.background",
        "editor.foreground",
        "editor.lineNumber",
        "editor.selection",
        "editor.cursor",
        "editor.lineHighlight",
    ];
    let colors: serde_json::Map<String, Value> = keys
        .into_iter()
        .map(|key| (key.into(), json!("#102030")))
        .collect();
    serde_json::from_value(json!({
        "id": "synthetic",
        "name": "Synthetic",
        "type": "dark",
        "colors": colors,
        "syntax": {},
        "terminal": {},
    }))
    .unwrap()
}

fn dispatch(intent: ShellIntent) -> (Vec<(String, Value)>, Vec<String>) {
    let snapshot = snapshot();
    let mut recorder = Recorder::default();
    let mut state = RemoteState::default();
    {
        let mut surfaces = RemoteSurfaces::new(&mut recorder, &snapshot, None, &mut state);
        surfaces.dispatch(&Context::default(), vec![intent]);
    }
    (recorder.calls, recorder.toasts)
}

#[test]
fn 영역_밖_24개_변형은_명령과_인자_또는_무동작으로_연결된다() {
    let pane = PaneId(PANE.into());
    let tab_id = TabId(TAB.into());
    let slot = ShellSlotId(SLOT.into());
    let group = ProjectGroupId(GROUP.into());
    let patch = ProjectDisplayPatch {
        icon: None,
        label: Some("Synthetic".into()),
        color: None,
    };
    let cases: Vec<(ShellIntent, Option<(&str, Value)>)> = vec![
        (
            ShellIntent::Mutate(ShellMutation::ActivateProject(project())),
            Some(("project_activate", json!({"projectId": PROJECT}))),
        ),
        (ShellIntent::OpenFolder, None),
        (ShellIntent::OpenProjectByPath, None),
        (
            ShellIntent::SelectRecentProject {
                project: project(),
                root: ROOT.into(),
            },
            Some(("project_activate", json!({"projectId": PROJECT}))),
        ),
        (
            ShellIntent::OpenFile {
                project: project(),
                pane: pane.clone(),
            },
            None,
        ),
        (
            ShellIntent::OpenWelcome {
                project: project(),
                pane: pane.clone(),
            },
            Some((
                "layout_open_tab",
                json!({
                    "projectId": PROJECT,
                    "kind": "welcome",
                    "title": "Welcome",
                    "target": PANE,
                    "preview": false,
                }),
            )),
        ),
        (ShellIntent::CopyText(PATH.into()), None),
        (
            ShellIntent::RevealPath(PATH.into()),
            Some(("system_reveal_path", json!({"path": PATH}))),
        ),
        (
            ShellIntent::MoveTabToWindow {
                tab: tab_id.clone(),
                target: TabWindowTarget::NewAuxiliary,
            },
            Some((
                "layout_move_tab_to_window",
                json!({"tabId": TAB, "target": {"kind": "newAuxiliary"}}),
            )),
        ),
        (
            ShellIntent::OpenPath(PATH.into()),
            Some(("system_open_path", json!({"path": PATH}))),
        ),
        (
            ShellIntent::CloseProject(project()),
            Some(("project_close", json!({"projectId": PROJECT}))),
        ),
        (
            ShellIntent::OpenProjectInSlot {
                project: project(),
                slot: slot.clone(),
                edge: ShellSlotEdge::Right,
            },
            Some((
                "project_open_in_slot",
                json!({"request": {
                    "path": null,
                    "projectId": PROJECT,
                    "targetSlot": SLOT,
                    "edge": "right",
                }}),
            )),
        ),
        (
            ShellIntent::SetProjectGroupMembers {
                group: group.clone(),
                members: vec![project()],
            },
            Some((
                "project_group_set_members",
                json!({"groupId": GROUP, "members": [PROJECT]}),
            )),
        ),
        (
            ShellIntent::ReorderProjects(vec![project()]),
            Some(("project_reorder", json!({"ids": [PROJECT]}))),
        ),
        (
            ShellIntent::ReorderProjectGroups(vec![group.clone()]),
            Some(("project_group_reorder", json!({"ids": [GROUP]}))),
        ),
        (ShellIntent::NewProjectGroup(project()), None),
        (
            ShellIntent::OpenProjectGroup(group.clone()),
            Some(("project_group_open", json!({"groupId": GROUP}))),
        ),
        (ShellIntent::EditProjectGroup(group.clone()), None),
        (ShellIntent::DeleteProjectGroup(group), None),
        (ShellIntent::EditProjectDisplay(project()), None),
        (
            ShellIntent::SetProjectDisplay {
                project: project(),
                patch,
            },
            Some((
                "project_set_display",
                json!({
                    "projectId": PROJECT,
                    "patch": {"icon": null, "label": "Synthetic", "color": null},
                }),
            )),
        ),
        (ShellIntent::ShowOpenProjectNotice, None),
        (ShellIntent::RequestCloseTab(tab_id.clone()), None),
        (ShellIntent::RequestCloseTabs(vec![tab_id]), None),
    ];
    assert_eq!(cases.len(), 24);
    for (intent, expected) in cases {
        let expects_notice = matches!(&intent, ShellIntent::ShowOpenProjectNotice);
        let (calls, toasts) = dispatch(intent);
        match expected {
            Some((command, args)) => {
                assert_eq!(calls, vec![(command.into(), args)]);
                assert!(toasts.is_empty(), "{toasts:?}");
            }
            None => {
                assert!(calls.is_empty(), "{calls:?}");
                if expects_notice {
                    assert_eq!(toasts, vec!["app.openProjectFirst"]);
                } else {
                    assert!(toasts.is_empty(), "{toasts:?}");
                }
            }
        }
    }
}

#[test]
fn 고정_snapshot으로_native_shell_한_프레임을_렌더한다() {
    let snapshot = snapshot();
    let colors = presentation::shell_colors(&theme()).unwrap();
    let shell = NativeShell {
        scope: WindowScope::Main,
        colors,
        has_title_bar: false,
    };
    let mut recorder = Recorder::default();
    let mut state = RemoteState::default();
    let mut surfaces = RemoteSurfaces::new(&mut recorder, &snapshot, None, &mut state);
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(
            pos2(0.0, 0.0),
            Vec2::new(SCREEN_WIDTH, SCREEN_HEIGHT),
        )),
        ..Default::default()
    };
    let mut output = Context::default().run_ui(input, |ui| {
        let intents = shell.show(ui, &snapshot, &mut surfaces);
        assert!(intents.is_empty());
    });
    output.textures_delta.clear();
    assert!(!output.shapes.is_empty());
    assert_eq!(recorder.tabs.len(), 1);
    assert_eq!(recorder.tabs[0].0, project());
    assert_eq!(recorder.tabs[0].1, PaneId(PANE.into()));
    assert_eq!(recorder.tabs[0].2, TabId(TAB.into()));
}

#[test]
fn 최근_project_변형은_열려_있지_않으면_root로_연다() {
    let snapshot = snapshot();
    let mut recorder = Recorder::default();
    let mut state = RemoteState::default();
    {
        let mut surfaces = RemoteSurfaces::new(&mut recorder, &snapshot, None, &mut state);
        surfaces.dispatch(
            &Context::default(),
            vec![ShellIntent::SelectRecentProject {
                project: ProjectId("prj-not-open".into()),
                root: "/elsewhere".into(),
            }],
        );
    }
    assert_eq!(
        recorder.calls,
        vec![("project_open".into(), json!({"path": "/elsewhere"}))]
    );
}

#[test]
fn drop_edge는_기존_분할_인자로_전달된다() {
    let (calls, _) = dispatch(ShellIntent::Mutate(ShellMutation::SplitTab {
        pane: PaneId(PANE.into()),
        edge: DropEdge::Right,
        tab: TabId(TAB.into()),
    }));
    assert_eq!(
        calls,
        vec![(
            "layout_split".into(),
            json!({"paneId": PANE, "edge": "right", "tabId": TAB}),
        )]
    );
}

#[test]
fn copy_text_실패는_common_copy_failed_오류_toast를_보인다() {
    let snapshot = snapshot();
    let mut recorder = Recorder {
        copy_fails: true,
        ..Default::default()
    };
    {
        let mut state = RemoteState::default();
        let mut surfaces = RemoteSurfaces::new(&mut recorder, &snapshot, None, &mut state);
        surfaces.dispatch(
            &Context::default(),
            vec![ShellIntent::CopyText(PATH.into())],
        );
    }
    assert_eq!(recorder.errors, vec!["common.copyFailed"]);
}

fn git_dispatch(
    state: &mut crate::remote_surfaces::RemoteState,
    recorder: &mut Recorder,
    intents: Vec<GitIntent>,
) {
    let snapshot = snapshot();
    let mut surfaces = RemoteSurfaces::new(recorder, &snapshot, None, state);
    surfaces.dispatch(
        &Context::default(),
        intents.into_iter().map(ShellIntent::Git).collect(),
    );
}

fn staged_status() -> GitStatus {
    GitStatus {
        rows: vec![StatusRow {
            path: "a.txt".into(),
            abs_path: format!("{ROOT}/a.txt"),
            orig_path: None,
            orig_abs_path: None,
            staged: Some(GitChangeKind::Modified),
            unstaged: None,
            is_conflicted: false,
        }],
        branch: Some("main".into()),
        ahead: 0,
        behind: 0,
        has_remote: true,
    }
}

fn unstaged_status() -> GitStatus {
    GitStatus {
        rows: vec![StatusRow {
            path: "a.txt".into(),
            abs_path: format!("{ROOT}/a.txt"),
            orig_path: None,
            orig_abs_path: None,
            staged: None,
            unstaged: Some(GitChangeKind::Modified),
            is_conflicted: false,
        }],
        branch: Some("main".into()),
        ahead: 0,
        behind: 0,
        has_remote: true,
    }
}

fn status_event(state: &mut crate::remote_surfaces::RemoteState, recorder: &mut Recorder) {
    state.git.event(
        "git:status-changed",
        &json!({"projectId": PROJECT}).to_string(),
        recorder,
    );
}

fn status_response(state: &mut crate::remote_surfaces::RemoteState, seq: u32, status: GitStatus) {
    state.git.response(
        seq,
        &Ok(crate::ResponsePayload::Json(
            serde_json::to_value(status).unwrap(),
        )),
    );
}

#[test]
fn git_stage와_unstage는_project와_경로를_그대로_보낸다() {
    let mut state = crate::remote_surfaces::RemoteState::default();
    let mut recorder = Recorder::default();
    git_dispatch(
        &mut state,
        &mut recorder,
        vec![
            GitIntent::Stage {
                project: project(),
                paths: vec!["a.txt".into(), "b.txt".into()],
            },
            GitIntent::Unstage {
                project: project(),
                paths: vec!["c.txt".into()],
            },
        ],
    );
    assert_eq!(
        recorder.calls,
        vec![
            (
                "git_stage".into(),
                json!({"projectId": PROJECT, "paths": ["a.txt", "b.txt"]}),
            ),
            (
                "git_unstage".into(),
                json!({"projectId": PROJECT, "paths": ["c.txt"]}),
            ),
        ]
    );
}

#[test]
fn commit_draft와_스테이징된_status는_git_commit의_message와_opts로_간다() {
    let mut state = crate::remote_surfaces::RemoteState::default();
    let mut recorder = Recorder::default();
    status_event(&mut state, &mut recorder);
    status_response(&mut state, 1, staged_status());
    git_dispatch(
        &mut state,
        &mut recorder,
        vec![
            GitIntent::SetCommitMessage {
                project: project(),
                slot: ShellSlotId(SLOT.into()),
                message: "  fix: message  ".into(),
            },
            GitIntent::RequestCommit {
                project: project(),
                slot: ShellSlotId(SLOT.into()),
            },
        ],
    );
    assert_eq!(recorder.calls.len(), 2);
    assert_eq!(recorder.calls[1].0, "git_commit");
    assert_eq!(
        recorder.calls[1].1,
        json!({
            "projectId": PROJECT,
            "message": "  fix: message  ",
            "opts": {"amend": false, "stageAll": false},
        })
    );
}

#[test]
fn 스테이징이_없으면_커밋은_확인_뒤_stage_all로_보낸다() {
    let mut state = crate::remote_surfaces::RemoteState::default();
    let mut recorder = Recorder::default();
    status_event(&mut state, &mut recorder);
    status_response(&mut state, 1, unstaged_status());
    git_dispatch(
        &mut state,
        &mut recorder,
        vec![
            GitIntent::SetCommitMessage {
                project: project(),
                slot: ShellSlotId(SLOT.into()),
                message: "topic".into(),
            },
            GitIntent::RequestCommit {
                project: project(),
                slot: ShellSlotId(SLOT.into()),
            },
        ],
    );
    assert_eq!(recorder.calls.len(), 1);
    git_dispatch(
        &mut state,
        &mut recorder,
        vec![GitIntent::ResolveStageAll {
            project: project(),
            slot: ShellSlotId(SLOT.into()),
            confirmed: true,
        }],
    );
    assert_eq!(recorder.calls.len(), 2);
    assert_eq!(recorder.calls[1].0, "git_commit");
    assert_eq!(
        recorder.calls[1].1,
        json!({
            "projectId": PROJECT,
            "message": "topic",
            "opts": {"amend": false, "stageAll": true},
        })
    );
}

#[test]
fn checkout_create_stash는_원본_인자_모양으로_보낸다() {
    let mut state = crate::remote_surfaces::RemoteState::default();
    let mut recorder = Recorder::default();
    git_dispatch(
        &mut state,
        &mut recorder,
        vec![
            GitIntent::CheckoutBranch {
                project: project(),
                name: "feature".into(),
            },
            GitIntent::CheckoutRemoteBranch {
                project: project(),
                remote_ref: "origin/topic".into(),
            },
            GitIntent::CreateBranch {
                project: project(),
                name: "next".into(),
            },
            GitIntent::StashPush(project()),
            GitIntent::StashApply {
                project: project(),
                index: 0,
            },
            GitIntent::StashDrop {
                project: project(),
                index: 1,
            },
            GitIntent::Sync(project()),
        ],
    );
    assert_eq!(
        recorder.calls,
        vec![
            (
                "git_branch_checkout".into(),
                json!({"projectId": PROJECT, "name": "feature"}),
            ),
            (
                "git_checkout_remote_branch".into(),
                json!({"projectId": PROJECT, "remoteRef": "origin/topic"}),
            ),
            (
                "git_branch_create".into(),
                json!({"projectId": PROJECT, "name": "next", "checkout": true}),
            ),
            (
                "git_stash_push".into(),
                json!({"projectId": PROJECT, "message": null}),
            ),
            (
                "git_stash_apply".into(),
                json!({"projectId": PROJECT, "index": 0}),
            ),
            (
                "git_stash_drop".into(),
                json!({"projectId": PROJECT, "index": 1}),
            ),
            ("git_pull".into(), json!({"projectId": PROJECT})),
        ]
    );
}

#[test]
fn status_changed는_status를_다시_읽어_브랜치를_갱신한다() {
    let mut state = crate::remote_surfaces::RemoteState::default();
    let mut recorder = Recorder::default();
    status_event(&mut state, &mut recorder);
    assert_eq!(
        recorder.calls,
        vec![("git_status".into(), json!({"projectId": PROJECT}))]
    );
    assert_eq!(state.git.branch(&project()), None);
    status_response(&mut state, 1, staged_status());
    assert_eq!(state.git.branch(&project()), Some("main"));
    let snapshot = snapshot();
    let surfaces = RemoteSurfaces::new(&mut recorder, &snapshot, None, &mut state);
    assert_eq!(surfaces.branch(&project()).as_deref(), Some("main"));
}

#[test]
fn refs_changed는_branches를_다시_읽어_head_브랜치를_갱신한다() {
    let mut state = crate::remote_surfaces::RemoteState::default();
    let mut recorder = Recorder::default();
    state.git.event(
        "git:refs-changed",
        &json!({"projectId": PROJECT}).to_string(),
        &mut recorder,
    );
    assert_eq!(
        recorder.calls,
        vec![("git_branches".into(), json!({"projectId": PROJECT}))]
    );
    state.git.response(
        1,
        &Ok(crate::ResponsePayload::Json(json!([
            {"name": "old", "isHead": false, "isRemote": false, "upstream": null},
            {"name": "main", "isHead": true, "isRemote": false, "upstream": null},
        ]))),
    );
    assert_eq!(state.git.branch(&project()), Some("main"));
}

#[test]
fn git_shown은_status_branches_log_tags를_읽는다() {
    let mut state = crate::remote_surfaces::RemoteState::default();
    let mut recorder = Recorder::default();
    git_dispatch(
        &mut state,
        &mut recorder,
        vec![GitIntent::Shown {
            project: project(),
            slot: ShellSlotId(SLOT.into()),
        }],
    );
    assert_eq!(
        recorder.calls,
        vec![
            ("git_status".into(), json!({"projectId": PROJECT})),
            ("git_branches".into(), json!({"projectId": PROJECT})),
            (
                "git_log".into(),
                json!({"projectId": PROJECT, "skip": 0, "take": 100}),
            ),
            ("git_tags".into(), json!({"projectId": PROJECT})),
        ]
    );
    state.git.response(
        3,
        &Ok(crate::ResponsePayload::Json(json!([
            {
                "id": "abc",
                "parents": [],
                "summary": "subject",
                "author": "A",
                "timeUnix": 1.0,
                "refs": [],
            }
        ]))),
    );
    assert_eq!(state.git.log(&project()).len(), 1);
}

#[test]
fn select_commit과_graph_menu는_상태를_두고_commit_files를_읽는다() {
    let mut state = crate::remote_surfaces::RemoteState::default();
    let mut recorder = Recorder::default();
    git_dispatch(
        &mut state,
        &mut recorder,
        vec![
            GitIntent::SelectCommit {
                project: project(),
                slot: ShellSlotId(SLOT.into()),
                commit: Some("abc".into()),
            },
            GitIntent::GraphMenu {
                project: project(),
                slot: ShellSlotId(SLOT.into()),
                commit: "abc".into(),
            },
        ],
    );
    assert_eq!(
        state
            .git
            .selected_commit(&project(), &ShellSlotId(SLOT.into())),
        Some("abc")
    );
    assert_eq!(
        recorder.calls,
        vec![
            (
                "git_commit_files".into(),
                json!({"projectId": PROJECT, "rev": "abc"}),
            ),
            ("git_tags".into(), json!({"projectId": PROJECT})),
        ]
    );
}

#[test]
fn open_file_history는_file_log를_읽는다() {
    let mut state = crate::remote_surfaces::RemoteState::default();
    let mut recorder = Recorder::default();
    git_dispatch(
        &mut state,
        &mut recorder,
        vec![GitIntent::OpenFileHistory {
            project: project(),
            path: "a.txt".into(),
        }],
    );
    assert_eq!(
        recorder.calls,
        vec![(
            "git_file_log".into(),
            json!({"projectId": PROJECT, "path": "a.txt", "skip": 0, "take": 100}),
        )]
    );
}

#[test]
fn diff_shown은_diff_file과_staged_text를_읽고_저장한다() {
    let mut state = crate::remote_surfaces::RemoteState::default();
    let mut recorder = Recorder::default();
    let tab = TabId(TAB.into());
    git_dispatch(
        &mut state,
        &mut recorder,
        vec![GitIntent::DiffShown {
            project: project(),
            tab: tab.clone(),
            path: "a.txt".into(),
            staged: true,
            compare_with: None,
            before_path: None,
            rev: None,
            parent_rev: None,
        }],
    );
    assert_eq!(
        recorder.calls,
        vec![
            (
                "git_diff_file".into(),
                json!({
                    "projectId": PROJECT,
                    "path": "a.txt",
                    "mode": "indexVsHead",
                    "beforePath": null,
                }),
            ),
            ("git_diff_staged_text".into(), json!({"projectId": PROJECT}),),
        ]
    );
    state.git.response(
        1,
        &Ok(crate::ResponsePayload::Json(json!({
            "original": "a",
            "modified": "b",
            "languageId": "rust",
        }))),
    );
    state.git.response(
        2,
        &Ok(crate::ResponsePayload::Json(json!({
            "diffText": "--- a\n+++ b",
            "truncated": false,
            "skippedFiles": [],
            "usedFallback": false,
        }))),
    );
    assert_eq!(
        state
            .git
            .diff_sides(&tab)
            .map(|sides| sides.modified.as_str()),
        Some("b")
    );
    assert_eq!(state.git.diff_staged_text(&tab), Some("--- a\n+++ b"));
}

#[test]
fn stage_hunk는_staged에_따라_stage_unstage_hunk로_간다() {
    let mut state = crate::remote_surfaces::RemoteState::default();
    let mut recorder = Recorder::default();
    git_dispatch(
        &mut state,
        &mut recorder,
        vec![
            GitIntent::StageHunk {
                project: project(),
                path: "a.txt".into(),
                start: 2,
                end: 5,
                staged: false,
            },
            GitIntent::StageHunk {
                project: project(),
                path: "a.txt".into(),
                start: 7,
                end: 8,
                staged: true,
            },
        ],
    );
    assert_eq!(
        recorder.calls,
        vec![
            (
                "git_stage_hunk".into(),
                json!({"projectId": PROJECT, "path": "a.txt", "hunkStart": 2, "hunkEnd": 5}),
            ),
            (
                "git_unstage_hunk".into(),
                json!({"projectId": PROJECT, "path": "a.txt", "hunkStart": 7, "hunkEnd": 8}),
            ),
        ]
    );
}

#[test]
fn toggle_diff_side_by_side는_탭별_상태를_뒤집는다() {
    let mut state = crate::remote_surfaces::RemoteState::default();
    let mut recorder = Recorder::default();
    let tab = TabId(TAB.into());
    assert!(state.git.is_side_by_side(&tab));
    git_dispatch(
        &mut state,
        &mut recorder,
        vec![GitIntent::ToggleDiffSideBySide(tab.clone())],
    );
    assert!(!state.git.is_side_by_side(&tab));
    git_dispatch(
        &mut state,
        &mut recorder,
        vec![GitIntent::ToggleDiffSideBySide(tab.clone())],
    );
    assert!(state.git.is_side_by_side(&tab));
}

#[test]
fn stage_selection은_선택_줄을_git_stage_lines로_보낸다() {
    let mut state = crate::remote_surfaces::RemoteState::default();
    let mut recorder = Recorder::default();
    git_dispatch(
        &mut state,
        &mut recorder,
        vec![GitIntent::StageSelection {
            pane: PaneId(PANE.into()),
            tab: TabId(TAB.into()),
        }],
    );
    assert_eq!(
        recorder.calls,
        vec![(
            "git_stage_lines".into(),
            json!({
                "projectId": PROJECT,
                "path": "/synthetic/a.txt",
                "lineStart": 2,
                "lineEnd": 4,
            }),
        )]
    );
}

#[test]
fn 선택이_없으면_stage_selection은_무동작이다() {
    let mut state = crate::remote_surfaces::RemoteState::default();
    let mut recorder = Recorder::default();
    git_dispatch(
        &mut state,
        &mut recorder,
        vec![GitIntent::StageSelection {
            pane: PaneId("other".into()),
            tab: TabId(TAB.into()),
        }],
    );
    assert!(recorder.calls.is_empty());
}

#[test]
fn open_commit_file과_open_tab_changes는_layout_open_tab으로_연다() {
    let mut state = crate::remote_surfaces::RemoteState::default();
    let mut recorder = Recorder::default();
    git_dispatch(
        &mut state,
        &mut recorder,
        vec![
            GitIntent::OpenCommitFile {
                project: project(),
                kind: TabKind::Diff {
                    path: "a.txt".into(),
                    staged: false,
                    compare_with: None,
                    rev: Some("abc".into()),
                    parent_rev: None,
                    before_path: None,
                },
                title: "a.txt (diff)".into(),
            },
            GitIntent::OpenTabChanges {
                project: project(),
                path: "b.txt".into(),
                title: "b.txt (diff)".into(),
                window: None,
            },
        ],
    );
    assert_eq!(
        recorder.calls,
        vec![
            (
                "layout_open_tab".into(),
                json!({
                    "projectId": PROJECT,
                    "kind": {
                        "kind": "diff",
                        "path": "a.txt",
                        "staged": false,
                        "compareWith": null,
                        "rev": "abc",
                        "parentRev": null,
                        "beforePath": null,
                    },
                    "title": "a.txt (diff)",
                    "target": PANE,
                    "preview": true,
                }),
            ),
            (
                "layout_open_tab".into(),
                json!({
                    "projectId": PROJECT,
                    "kind": {
                        "kind": "diff",
                        "path": "b.txt",
                        "staged": false,
                        "compareWith": null,
                        "rev": null,
                        "parentRev": null,
                        "beforePath": null,
                    },
                    "title": "b.txt (diff)",
                    "target": PANE,
                    "preview": true,
                }),
            ),
        ]
    );
}

#[test]
fn generate_commit_message는_staged_diff를_읽고_ai_commit_message로_잇는다() {
    let mut state = crate::remote_surfaces::RemoteState::default();
    let mut recorder = Recorder::default();
    git_dispatch(
        &mut state,
        &mut recorder,
        vec![GitIntent::GenerateCommitMessage {
            project: project(),
            slot: ShellSlotId(SLOT.into()),
        }],
    );
    assert_eq!(
        recorder.calls,
        vec![("git_diff_staged_text".into(), json!({"projectId": PROJECT}),)]
    );
    state.git.response_with(
        1,
        &Ok(crate::ResponsePayload::Json(json!({
            "diffText": "--- a\n+++ b",
            "truncated": false,
            "skippedFiles": [],
            "usedFallback": false,
        }))),
        &mut recorder,
    );
    assert_eq!(recorder.calls.len(), 2);
    assert_eq!(recorder.calls[1].0, "ai_commit_message");
    assert_eq!(recorder.calls[1].1["request"]["diffText"], "--- a\n+++ b");
    assert_eq!(recorder.calls[1].1["request"]["recentCommits"], "");
    let request_id = recorder.calls[1].1["request"]["requestId"]
        .as_str()
        .unwrap()
        .to_owned();
    state.git.response_with(
        2,
        &Ok(crate::ResponsePayload::Json(json!({
            "requestId": request_id,
            "text": "feat: generated",
        }))),
        &mut recorder,
    );
    git_dispatch(
        &mut state,
        &mut recorder,
        vec![GitIntent::RequestCommit {
            project: project(),
            slot: ShellSlotId(SLOT.into()),
        }],
    );
    assert_eq!(recorder.calls.len(), 3);
    assert_eq!(recorder.calls[2].0, "git_commit");
    assert_eq!(recorder.calls[2].1["message"], "feat: generated");
}

#[test]
fn revert와_tag는_원본_인자로_보낸다() {
    let mut state = crate::remote_surfaces::RemoteState::default();
    let mut recorder = Recorder::default();
    git_dispatch(
        &mut state,
        &mut recorder,
        vec![
            GitIntent::Revert {
                project: project(),
                rev: "abc".into(),
            },
            GitIntent::RevertHead(project()),
            GitIntent::RequestCreateTag {
                project: project(),
                slot: ShellSlotId(SLOT.into()),
                target: "abc".into(),
            },
            GitIntent::CreateTag {
                project: project(),
                slot: ShellSlotId(SLOT.into()),
                name: "v1".into(),
                message: "release".into(),
            },
            GitIntent::DeleteTag {
                project: project(),
                name: "v1".into(),
            },
        ],
    );
    assert_eq!(
        recorder.calls,
        vec![
            (
                "git_revert_commit".into(),
                json!({"projectId": PROJECT, "rev": "abc"}),
            ),
            ("git_undo_last_commit".into(), json!({"projectId": PROJECT}),),
            (
                "git_tag_create".into(),
                json!({
                    "projectId": PROJECT,
                    "name": "v1",
                    "target": "abc",
                    "opts": {"annotated": true, "message": "release"},
                }),
            ),
            (
                "git_tag_delete".into(),
                json!({"projectId": PROJECT, "name": "v1"}),
            ),
        ]
    );
}
